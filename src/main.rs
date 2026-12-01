mod cli;
mod config;
mod install;
mod model;
mod proof;
mod storage;
use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use cli::*;
use config::*;
use model::*;
use proof::Verdict;
use serde::Serialize;
use serde_json::json;
use storage::*;
fn print_json<T: Serialize>(v: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}
fn skills(c: &Config, a: SkillAction) -> Result<()> {
    match a {
        SkillAction::Show { name } => print!("{}", install::installed(c, &name)?),
        action => {
            let words = match &action {
                SkillAction::Suggest { description } => description.to_lowercase(),
                _ => String::new(),
            };
            let mut matches = 0;
            for &(n, _) in install::SKILLS {
                let desc = install::description(c, n)?;
                let doc = format!("{n} {desc}").to_lowercase();
                let hits: Vec<_> = words
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|w| w.len() > 2 && doc.contains(w))
                    .collect();
                if matches!(action, SkillAction::List) {
                    println!("{n}: {desc}");
                } else if !hits.is_empty() {
                    println!("{n}: matched {}", hits.join(", "));
                    matches += 1
                }
            }
            if matches!(action, SkillAction::Suggest { .. }) && matches == 0 {
                println!(
                    "proofloop-workflow: no keyword match. Use skills list to choose explicitly."
                )
            }
        }
    }
    Ok(())
}
fn tasks(c: &Config, s: &mut State, a: TaskAction, fp: &str) -> Result<()> {
    match a {
        TaskAction::List => return summary(s, c, fp),
        TaskAction::Show { id } => {
            let t = s.tasks.get(&id).context("unknown task")?;
            return print_json(
                &json!({"task":t,"effective_status":phase(s,c,&id,fp),"criteria_review":"manual"}),
            );
        }
        TaskAction::Add {
            id: k,
            title,
            description,
            priority,
            criterion,
            depends,
            check,
            skill,
        } => {
            id(&k)?;
            ensure!(!s.tasks.contains_key(&k), "duplicate task {k}");
            for n in &skill {
                install::installed(c, n)?;
            }
            for n in &check {
                ensure!(c.checks.iter().any(|x| x.id == *n), "unknown check {n}");
            }
            ensure!(
                criterion.iter().all(|x| !x.trim().is_empty()),
                "empty criterion"
            );
            s.tasks.insert(
                k,
                Task {
                    title,
                    description,
                    priority,
                    dependencies: depends,
                    criteria: criterion,
                    skills: skill,
                    checks: check,
                    status: Phase::Pending,
                    attempts: 0,
                    evidence: None,
                    blocker: None,
                    created: now(),
                    updated: now(),
                },
            );
            validate(s)?;
        }
        TaskAction::Start { id } => {
            ensure!(s.tasks.contains_key(&id), "unknown task");
            ensure!(
                matches!(
                    phase(s, c, &id, fp),
                    Phase::Ready | Phase::Failed | Phase::ImplementedUnverified
                ),
                "task must be ready or retryable"
            );
            let t = s.tasks.get_mut(&id).unwrap();
            t.status = Phase::Running;
            t.attempts += 1;
            t.evidence = None;
            t.updated = now();
            t.blocker = None;
        }
        TaskAction::Complete { id } => {
            ensure!(s.tasks.contains_key(&id), "unknown task");
            ensure!(
                phase(s, c, &id, fp) != Phase::Blocked && passing(s, c, &id, fp),
                "fresh passing proof required. Run verify --task {id}"
            );
            let t = s.tasks.get_mut(&id).unwrap();
            t.status = Phase::Verified;
            t.updated = now();
        }
    }
    save(STATE, s)
}
fn summary(s: &State, c: &Config, fp: &str) -> Result<()> {
    let mut ready = vec![];
    let mut rows = vec![];
    for (k, t) in &s.tasks {
        let p = phase(s, c, k, fp);
        if p == Phase::Ready {
            ready.push((t.priority, k))
        }
        rows.push(json!({"id":k,"title":t.title,"status":p,"skills":t.skills,"proof":required(c,Some(t)),"last_verified_at":(p==Phase::Verified).then_some(t.updated),"blocker":t.blocker,"dependencies":t.dependencies}));
    }
    ready.sort();
    let mut latest = std::collections::BTreeMap::new();
    for r in &s.runs {
        for e in &r.results {
            latest.insert((&e.task, &e.check.id), e);
        }
    }
    let outstanding:Vec<_>=latest.values().filter(|e|e.status!=Verdict::Pass||!fresh(e,fp)).map(|e|json!({"check":e.check.id,"task":e.task,"status":if fresh(e,fp){e.status.clone()}else{Verdict::Stale}})).collect();
    print_json(
        &json!({"tasks":rows,"next_ready":ready.first().map(|r|r.1),"outstanding":outstanding,"approved_lessons":s.lessons.iter().filter(|(_,l)|l.status=="APPLIED").map(|(id,_)|id).collect::<Vec<_>>()}),
    )
}
fn resume(s: &State, c: &Config, fp: &str) -> Result<()> {
    let mut work: Vec<_> = s
        .tasks
        .iter()
        .map(|(id, t)| (phase(s, c, id, fp), t.priority, id, t))
        .collect();
    work.sort_by_key(|(p, priority, id, _)| {
        (
            match p {
                Phase::Running | Phase::Failed | Phase::ImplementedUnverified => 0,
                Phase::Ready => 1,
                Phase::Blocked => 2,
                _ => 3,
            },
            *priority,
            *id,
        )
    });
    let tasks:Vec<_>=work.iter().take(5).map(|(p,_,id,t)|json!({"id":id,"title":t.title,"status":p,"skills":t.skills,"required_checks":required(c,Some(t)),"blocker":t.blocker})).collect();
    let last_verified = work
        .iter()
        .filter(|(p, _, _, _)| *p == Phase::Verified)
        .max_by_key(|(_, _, _, t)| t.updated)
        .map(|(_, _, id, _)| id);
    let next = work
        .iter()
        .find(|(p, _, _, _)| *p == Phase::Ready)
        .map(|(_, _, id, _)| id);
    let lessons: Vec<_> = s
        .lessons
        .iter()
        .filter(|(_, l)| l.status == "APPLIED")
        .map(|(id, _)| id)
        .collect();
    let mut latest = std::collections::BTreeMap::new();
    for r in &s.runs {
        for e in &r.results {
            latest.insert((&e.task, &e.check.id), e);
        }
    }
    let outstanding:Vec<_>=latest.values().filter(|e|e.status!=Verdict::Pass||!fresh(e,fp)).take(8).map(|e|json!({"task":e.task,"check":e.check.id,"status":if fresh(e,fp){e.status.clone()}else{Verdict::Stale}})).collect();
    print_json(
        &json!({"task_count":s.tasks.len(),"tasks":tasks,"next_ready":next,"last_verified":last_verified,"approved_lessons":lessons,"outstanding":outstanding}),
    )
}
fn verify(
    c: &Config,
    s: &mut State,
    task: Option<String>,
    dry: bool,
    approve: Option<String>,
    json_mode: bool,
) -> Result<()> {
    let t = task
        .as_ref()
        .map(|k| s.tasks.get(k).context("unknown task"))
        .transpose()?;
    let ids = required(c, t);
    let selected: Vec<_> = c
        .checks
        .iter()
        .filter(|k| task.is_none() || ids.contains(&k.id))
        .collect();
    let digest = hash(&serde_json::to_vec(&(c, &selected))?);
    if dry {
        return print_json(&json!({"approval":digest,"checks":selected,"required":ids}));
    }
    ensure!(
        !ids.is_empty() && ids.iter().all(|id| selected.iter().any(|k| &k.id == id)),
        "missing mandatory proof definition"
    );
    if selected.iter().any(|k| !k.argv.is_empty()) {
        ensure!(
            approve.as_ref() == Some(&digest),
            "untrusted configuration. Review verify --dry-run and pass --approve DIGEST"
        );
    }
    let fp = fingerprint()?;
    ensure!(
        &config()? == c,
        "configuration changed during review, retry verification"
    );
    if let Some(k) = &task {
        ensure!(
            matches!(
                phase(s, c, k, &fp),
                Phase::Running | Phase::Failed | Phase::ImplementedUnverified | Phase::Verified
            ),
            "start a dependency-ready task first"
        );
        let t = s.tasks.get_mut(k).unwrap();
        t.evidence = None;
        t.status = Phase::ImplementedUnverified;
        save(STATE, s)?;
    }
    let mut results: Vec<_> = selected
        .into_iter()
        .map(|k| proof::execute(k, task.as_deref(), &fp))
        .collect();
    let after = fingerprint()?;
    for e in &mut results {
        if e.status == Verdict::Pass && !fresh(e, &after) {
            e.status = Verdict::Stale;
        }
    }
    let passed = results
        .iter()
        .all(|e| !ids.contains(&e.check.id) || e.status == Verdict::Pass);
    let index = s.runs.len();
    if let Some(k) = &task {
        let t = s.tasks.get_mut(k).unwrap();
        t.evidence = Some(index);
        t.status = if passed {
            Phase::ImplementedUnverified
        } else {
            Phase::Failed
        };
        t.blocker = (!passed).then(|| format!("inspect run {index}"));
        t.updated = now();
    }
    let contract = task.as_ref().map(|k| model::contract(&s.tasks[k]));
    s.runs.push(Run {
        task,
        results,
        contract,
    });
    save(STATE, s)?;
    if json_mode {
        print_json(&json!({"run":index,"proof":s.runs[index],"passed":passed}))?
    } else {
        for e in &s.runs[index].results {
            println!(
                "[{}] {}  {}  {} ms",
                format!("{:?}", e.status).to_uppercase(),
                e.check.id,
                e.actual,
                e.duration_ms
            );
        }
        println!(
            "Run {index}. {}",
            if passed {
                "Required checks passed"
            } else {
                "NOT VERIFIED"
            }
        );
    }
    ensure!(passed, "inspect run {index} with proofloop report");
    Ok(())
}
fn learn(s: &mut State, c: &Config, a: LearnAction) -> Result<()> {
    match a {
        LearnAction::List => return print_json(&s.lessons),
        LearnAction::Propose {
            id: k,
            failure,
            reproduction,
            cause,
            skill,
            procedure,
            improvement,
            run,
            check,
            regression,
        } => {
            id(&k)?;
            ensure!(!s.lessons.contains_key(&k), "duplicate lesson");
            install::installed(c, &skill)?;
            for v in [&failure, &reproduction, &cause, &improvement, &regression] {
                ensure!(
                    !v.trim().is_empty() && !v.contains(['\n', '\r']),
                    "provide single-line learning fields"
                );
            }
            ensure!(safe(&regression)?.is_file(), "missing regression file");
            ensure!(
                s.runs.get(run).is_some_and(|r| r
                    .results
                    .iter()
                    .any(|e| e.check.id == check && e.status == Verdict::Fail)),
                "reference an actual failed check"
            );
            s.lessons.insert(
                k,
                Lesson {
                    failure,
                    reproduction,
                    cause,
                    skill,
                    procedure,
                    diff: format!("+ {improvement}"),
                    improvement,
                    run,
                    check,
                    regression,
                    status: "PROPOSED".into(),
                    changelog: String::new(),
                },
            );
        }
        LearnAction::Approve { id } => {
            let old = supplement(s);
            let l = s.lessons.get_mut(&id).context("unknown lesson")?;
            ensure!(
                l.status == "PROPOSED" && safe(&l.regression)?.is_file(),
                "proposal must be pending with a regression reference"
            );
            l.status = "APPLIED".into();
            l.changelog = format!("{} approved and applied {}", now(), id);
            let next = supplement(s);
            let current = read(".proofloop/learning.md")?;
            ensure!(
                current == old || current == next,
                "managed supplement edited. Review before applying."
            );
            write(".proofloop/learning.md", next.as_bytes())?;
        }
    }
    save(STATE, s)
}
fn run() -> Result<()> {
    let cli = Cli::parse();
    let _guard = lock()?;
    match cli.command {
        Action::Init { agent, .. } => return install::init(agent),
        Action::Detect => {
            let (l, c) = detect()?;
            return print_json(&json!({"detection":l,"suggestions":c}));
        }
        _ => (),
    }
    let c = config()?;
    let mut s = state()?;
    match cli.command {
        Action::Toolbox => {
            let fp = fingerprint()?;
            let items: Vec<_> = c
                .toolbox
                .iter()
                .map(|t| {
                    let latest = s
                        .runs
                        .iter()
                        .rev()
                        .flat_map(|r| &r.results)
                        .find(|e| e.check.id == t.check);
                    let status = latest
                        .map(|e| {
                            if fresh(e, &fp) {
                                e.status.clone()
                            } else {
                                Verdict::Stale
                            }
                        })
                        .unwrap_or(Verdict::NotVerified);
                    json!({"resource":t,"status":status})
                })
                .collect();
            print_json(&items)
        }
        Action::Doctor => {
            install::doctor(&c)?;
            println!("Configuration, tasks, executables and installed skills checked.");
            Ok(())
        }
        Action::Skills { action } => skills(&c, action),
        Action::Task { action } => tasks(&c, &mut s, action, &fingerprint()?),
        Action::Resume => resume(&s, &c, &fingerprint()?),
        Action::Status => summary(&s, &c, &fingerprint()?),
        Action::Verify {
            task,
            dry_run,
            approve,
            json,
        } => verify(&c, &mut s, task, dry_run, approve, json),
        Action::Report => {
            let fp = fingerprint()?;
            for r in &mut s.runs {
                for e in &mut r.results {
                    if e.status == Verdict::Pass && !fresh(e, &fp) {
                        e.status = Verdict::Stale
                    }
                }
            }
            for (k, p) in s
                .tasks
                .keys()
                .map(|k| (k.clone(), phase(&s, &c, k, &fp)))
                .collect::<Vec<_>>()
            {
                s.tasks.get_mut(&k).unwrap().status = p;
            }
            print_json(
                &json!({"state":s,"limitations":"Local evidence is editable. Criteria need human review. External dependencies and host changes require re-verification."}),
            )
        }
        Action::Learn { action } => learn(&mut s, &c, action),
        Action::Uninstall { dry_run, yes } => install::uninstall(&c, dry_run, yes),
        _ => bail!("unsupported operation"),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("proofloop: {e:#}");
        std::process::exit(1);
    }
}
