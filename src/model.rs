use crate::{
    config::Config,
    proof::{Evidence, Verdict},
    storage::*,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub const LEARNING_HEADER: &str = "# Approved procedural improvements\n";
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub version: u8,
    #[serde(deserialize_with = "unique_ids")]
    pub tasks: BTreeMap<String, Task>,
    pub runs: Vec<Run>,
    #[serde(deserialize_with = "unique_ids")]
    pub lessons: BTreeMap<String, Lesson>,
}
fn unique_ids<'de, D, T>(deserializer: D) -> std::result::Result<BTreeMap<String, T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Unique<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Unique<T> {
        type Value = BTreeMap<String, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object with unique IDs")
        }
        fn visit_map<M: serde::de::MapAccess<'de>>(
            self,
            mut map: M,
        ) -> std::result::Result<Self::Value, M::Error> {
            let mut result = BTreeMap::new();
            while let Some((key, value)) = map.next_entry()? {
                if result.insert(key, value).is_some() {
                    return Err(serde::de::Error::custom("duplicate registry ID"));
                }
            }
            Ok(result)
        }
    }
    deserializer.deserialize_map(Unique(std::marker::PhantomData))
}
impl State {
    pub fn new() -> Self {
        Self {
            version: 1,
            ..Self::default()
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub description: String,
    pub priority: u32,
    pub dependencies: Vec<String>,
    pub criteria: Vec<String>,
    pub skills: Vec<String>,
    pub checks: Vec<String>,
    pub status: Phase,
    pub attempts: u32,
    pub evidence: Option<usize>,
    pub blocker: Option<String>,
    pub created: u64,
    pub updated: u64,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Phase {
    Pending,
    Ready,
    Running,
    Failed,
    Blocked,
    ImplementedUnverified,
    Verified,
}
pub fn contract(t: &Task) -> String {
    hash(
        &serde_json::to_vec(&(
            &t.title,
            &t.description,
            &t.criteria,
            &t.checks,
            &t.dependencies,
            &t.skills,
        ))
        .expect("serializing string vectors"),
    )
}
#[derive(Serialize, Deserialize)]
pub struct Run {
    #[serde(default)]
    pub contract: Option<String>,
    pub task: Option<String>,
    pub results: Vec<Evidence>,
}
#[derive(Serialize, Deserialize)]
pub struct Lesson {
    pub failure: String,
    pub reproduction: String,
    pub cause: String,
    pub skill: String,
    pub procedure: String,
    pub improvement: String,
    pub run: usize,
    pub check: String,
    pub regression: String,
    pub status: String,
    pub diff: String,
    pub changelog: String,
}
pub fn state() -> Result<State> {
    let s: State = load(STATE)?;
    ensure!(s.version == 1, "unsupported registry version");
    validate(&s)?;
    Ok(s)
}
pub fn validate(s: &State) -> Result<()> {
    let mut seen = BTreeSet::new();
    let mut pending = BTreeSet::new();
    fn visit<'a>(
        k: &'a str,
        s: &'a State,
        seen: &mut BTreeSet<&'a str>,
        pending: &mut BTreeSet<&'a str>,
    ) -> Result<()> {
        ensure!(pending.len() < 256, "dependency chain exceeds 255 levels");
        if seen.contains(k) {
            return Ok(());
        }
        id(k)?;
        ensure!(pending.insert(k), "dependency cycle at {k}");
        let t = s.tasks.get(k).context("unknown dependency")?;
        ensure!(
            !t.title.trim().is_empty() && !t.criteria.is_empty(),
            "incomplete task {k}"
        );
        if let Some(i) = t.evidence {
            ensure!(
                s.runs.get(i).is_some_and(|r| r.task.as_deref() == Some(k)),
                "invalid evidence for {k}"
            );
        }
        for d in &t.dependencies {
            visit(d, s, seen, pending)?;
        }
        pending.remove(k);
        seen.insert(k);
        Ok(())
    }
    for k in s.tasks.keys() {
        visit(k, s, &mut seen, &mut pending)?;
    }
    for (k, l) in &s.lessons {
        id(k)?;
        ensure!(
            crate::install::SKILLS.iter().any(|(n, _)| *n == l.skill),
            "invalid lesson skill"
        );
        ensure!(
            matches!(l.status.as_str(), "APPLIED" | "PROPOSED" | "REJECTED"),
            "invalid lesson status"
        );
        ensure!(
            s.runs.get(l.run).is_some_and(|r| r
                .results
                .iter()
                .any(|e| e.check.id == l.check && e.status == Verdict::Fail)),
            "lesson references missing failure"
        );
    }
    Ok(())
}
pub fn required(c: &Config, t: Option<&Task>) -> BTreeSet<String> {
    let mut ids: BTreeSet<_> = c
        .checks
        .iter()
        .filter(|k| k.required)
        .map(|k| k.id.clone())
        .collect();
    if let Some(t) = t {
        ids.extend(t.checks.iter().cloned())
    }
    ids
}
pub fn fresh(e: &Evidence, fp: &str) -> bool {
    e.fingerprint == fp
        && e.check
            .file
            .as_ref()
            .is_none_or(|p| safe(p).is_ok_and(|p| p.is_file()))
}
pub fn passing(s: &State, c: &Config, k: &str, fp: &str) -> bool {
    let t = &s.tasks[k];
    let ids = required(c, Some(t));
    let Some(index) = t.evidence else {
        return false;
    };
    if s.runs
        .iter()
        .skip(index + 1)
        .flat_map(|r| &r.results)
        .any(|e| ids.contains(&e.check.id) && e.status != Verdict::Pass)
    {
        return false;
    }
    !ids.is_empty()
        && t.evidence.and_then(|i| s.runs.get(i)).is_some_and(|r| {
            r.contract.as_deref() == Some(&contract(t))
                && ids.iter().all(|id| {
                    r.results.iter().any(|e| {
                        e.check.id == *id
                            && c.checks.contains(&e.check)
                            && e.status == Verdict::Pass
                            && fresh(e, fp)
                    })
                })
        })
}
pub fn phase(s: &State, c: &Config, k: &str, fp: &str) -> Phase {
    let t = &s.tasks[k];
    let mut ancestors = t.dependencies.iter().collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    while let Some(d) = ancestors.pop() {
        if !visited.insert(d) {
            continue;
        }
        let parent = &s.tasks[d];
        if parent.status != Phase::Verified || !passing(s, c, d, fp) {
            return Phase::Blocked;
        }
        ancestors.extend(&parent.dependencies);
    }
    match t.status {
        Phase::Verified if !passing(s, c, k, fp) => Phase::ImplementedUnverified,
        Phase::Pending | Phase::Blocked => Phase::Ready,
        p => p,
    }
}
pub fn supplement(s: &State) -> String {
    let mut out = LEARNING_HEADER.to_string();
    for (id, l) in &s.lessons {
        if l.status == "APPLIED" {
            out.push_str(&format!(
                "\n- [{} / {}] {} (regression: {})\n",
                id, l.skill, l.improvement, l.regression
            ));
        }
    }
    out
}
