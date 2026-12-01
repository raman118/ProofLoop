use crate::{config::*, model::State, storage::*};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::BufRead, os::unix::fs::PermissionsExt, path::Path};
pub static SKILLS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
const SECTION: &str = "\n<!-- proofloop:begin -->\nUse proofloop resume for the current task. Select a relevant skill with proofloop skills suggest and read it with skills show. Read .proofloop/INDEX.md and .proofloop/learning.md. Agree on acceptance checks, implement, review verify --dry-run, run approved verification, and complete only with fresh evidence. Propose reusable lessons for review.\n<!-- proofloop:end -->\n";
pub fn adapter(a: &str) -> Result<(&'static str, &'static str)> {
    Ok(match a {
        "generic" | "codex" => ("AGENTS.md", ".agents/skills"),
        "claude" => ("CLAUDE.md", ".claude/skills"),
        "copilot" => (".github/copilot-instructions.md", ".github/skills"),
        "opencode" => ("AGENTS.md", ".opencode/skills"),
        _ => bail!("unknown agent {a}"),
    })
}
pub fn metadata<'a>(name: &str, s: &'a str) -> Result<&'a str> {
    let mut l = s.lines();
    ensure!(
        l.next() == Some("---") && l.next() == Some(&format!("name: {name}")),
        "invalid skill {name}"
    );
    let desc = l
        .next()
        .and_then(|s| s.strip_prefix("description: "))
        .context("missing description")?;
    ensure!(
        !desc.trim().is_empty() && desc.len() <= 1024 && l.next() == Some("---"),
        "invalid description or delimiter"
    );
    Ok(desc)
}
fn files(agents: &[String]) -> Result<BTreeMap<String, String>> {
    let mut plan = BTreeMap::new();
    for a in agents {
        let (instructions, dir) = adapter(a)?;
        plan.insert(instructions.into(), SECTION.into());
        for &(name, body) in SKILLS {
            metadata(name, body)?;
            plan.insert(format!("{dir}/{name}/SKILL.md"), body.into());
        }
    }
    Ok(plan)
}
#[derive(Default, Serialize, Deserialize)]
pub struct Manifest {
    version: u8,
    owned: BTreeMap<String, String>,
}
pub fn installed(c: &Config, name: &str) -> Result<String> {
    ensure!(SKILLS.iter().any(|s| s.0 == name), "unknown skill {name}");
    read(&format!("{}/{name}/SKILL.md", adapter(&c.agents[0])?.1))
}
pub fn description(c: &Config, name: &str) -> Result<String> {
    let path = safe(&format!("{}/{name}/SKILL.md", adapter(&c.agents[0])?.1))?;
    let mut lines = std::io::BufReader::new(fs::File::open(path)?).lines();
    let mut header = String::new();
    for line in lines.by_ref().take(4) {
        header.push_str(&line?);
        header.push('\n');
    }
    Ok(metadata(name, &header)?.to_owned())
}
fn executable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
pub fn doctor(c: &Config) -> Result<()> {
    for (p, b) in files(&c.agents)? {
        let s = read(&p)?;
        if b == SECTION {
            ensure!(
                s.matches(SECTION).count() == 1,
                "missing or changed instructions in {p}"
            )
        } else {
            metadata(p.split('/').nth_back(1).unwrap(), &s)?;
        }
    }
    for k in &c.checks {
        if let Some(exe) = k.argv.first() {
            let ok = if exe.contains('/') {
                executable(&Path::new(&k.cwd).join(exe))
            } else {
                std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                    .any(|p| p.is_absolute() && executable(&p.join(exe)))
            };
            ensure!(ok, "missing executable {exe}");
        }
    }
    manifest()?;
    super::model::state()?;
    Ok(())
}
fn manifest() -> Result<Manifest> {
    let m: Manifest = load(MANIFEST)?;
    ensure!(m.version == 1, "invalid manifest version");
    Ok(m)
}
pub fn init(agents: Vec<String>) -> Result<()> {
    let (langs, checks) = detect()?;
    let cfg = if safe(CONFIG)?.exists() {
        let c = config()?;
        ensure!(
            agents.is_empty() || agents == c.agents,
            "edit configured agents before reinitializing"
        );
        c
    } else {
        let toolbox = checks
            .iter()
            .map(|k| {
                let path = match k.argv[0].as_str() {
                    "cargo" => "Cargo.toml",
                    "go" => "go.mod",
                    "mvn" => "pom.xml",
                    _ => "package.json",
                };
                Tool {
                    id: k.id.clone(),
                    description: k.description.clone(),
                    path: path.into(),
                    inputs: "Project sources and manifest".into(),
                    outputs: "Exit status and proof record".into(),
                    usage: format!("Review argv for {} and run proofloop verify", k.id),
                    check: k.id.clone(),
                }
            })
            .collect();
        Config {
            toolbox,
            version: 1,
            agents: if agents.is_empty() {
                {
                    let mut detected = vec![];
                    for (file, agent) in [
                        ("CLAUDE.md", "claude"),
                        (".opencode", "opencode"),
                        (".github/copilot-instructions.md", "copilot"),
                        (".agents/skills", "codex"),
                    ] {
                        if safe(file)?.exists() {
                            detected.push(agent.to_string());
                        }
                    }
                    if detected.is_empty() {
                        detected.push("codex".into());
                    }
                    detected
                }
            } else {
                agents
            },
            checks,
        }
    };
    let plan = files(&cfg.agents)?;
    let mut m = if safe(MANIFEST)?.exists() {
        manifest()?
    } else {
        Manifest {
            version: 1,
            ..Default::default()
        }
    };
    let mut writes = BTreeMap::new();
    for (p, b) in plan {
        let exists = safe(&p)?.exists();
        let old = if exists { read(&p)? } else { String::new() };
        if b == SECTION {
            if old.contains(SECTION) {
                continue;
            }
            ensure!(!old.contains("<!-- proofloop:"), "changed section in {p}");
            writes.insert(p.clone(), old + SECTION);
        } else if exists {
            if old == b {
                continue;
            }
            bail!("skill conflict at {p}, preserve or relocate it before init")
        } else {
            writes.insert(p.clone(), b.clone());
        }
        m.owned.insert(p, hash(b.as_bytes()));
    }
    if safe(STATE)?.exists() {
        super::model::state()?;
    }
    save(MANIFEST, &m)?;
    for (p, b) in writes {
        write(&p, b.as_bytes())?;
    }
    if !safe(CONFIG)?.exists() {
        write(CONFIG, toml::to_string_pretty(&cfg)?.as_bytes())?;
    }
    if !safe(STATE)?.exists() {
        save(STATE, &State::new())?;
    }
    for (p, b) in [
        (
            ".proofloop/INDEX.md",
            "Read config.toml for tools and proof definitions. Keep project conventions and architecture here. Use proofloop resume to continue.\n",
        ),
        (".proofloop/learning.md", super::model::LEARNING_HEADER),
        (".proofloop/.gitignore", "state/\nresults/\n"),
    ] {
        if !safe(p)?.exists() {
            write(p, b.as_bytes())?;
        }
    }
    println!(
        "Initialized {} for {}. Review .proofloop/config.toml, then run proofloop doctor and proofloop verify --dry-run.",
        if langs.is_empty() {
            "project".into()
        } else {
            langs.join(", ")
        },
        cfg.agents.join(", ")
    );
    Ok(())
}
pub fn uninstall(c: &Config, dry: bool, yes: bool) -> Result<()> {
    ensure!(dry || yes, "inspect --dry-run or confirm with --yes");
    let mut m = manifest()?;
    for (p, b) in files(&c.agents)? {
        if m.owned.get(&p) != Some(&hash(b.as_bytes())) || !safe(&p)?.exists() {
            continue;
        }
        let old = read(&p)?;
        if b == SECTION && old.matches(SECTION).count() == 1 {
            println!("Remove section {p}");
            if !dry {
                write(&p, old.replacen(SECTION, "", 1).as_bytes())?;
            }
        } else if b != SECTION && old == b {
            println!("Remove {p}");
            if !dry {
                fs::remove_file(safe(&p)?)?;
            }
        } else {
            println!("Preserve edited {p}");
            continue;
        }
        m.owned.remove(&p);
    }
    if !dry {
        save(MANIFEST, &m)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_metadata() {
        for (n, b) in SKILLS {
            assert!(n.len() <= 64 && !n.contains("--"));
            assert!(metadata(n, b).is_ok());
            for heading in [
                "PURPOSE",
                "WHEN TO USE",
                "INPUTS",
                "PLAYBOOK",
                "RULES",
                "TOOLBOX",
                "PROOF",
                "FAILURE RECOVERY",
                "CHANGELOG",
            ] {
                assert!(b.contains(&format!("## {heading}\n")));
            }
        }
    }
    #[test]
    fn rejects_mismatched_skill_identity() {
        assert!(
            metadata(
                "testing",
                "---\nname: debugging\ndescription: Diagnose.\n---\n"
            )
            .is_err()
        );
    }
}
