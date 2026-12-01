use crate::storage::*;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u8,
    pub agents: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub toolbox: Vec<Tool>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub id: String,
    pub description: String,
    #[serde(default)]
    pub argv: Vec<String>,
    pub file: Option<String>,
    #[serde(default = "dot")]
    pub cwd: String,
    #[serde(default = "yes")]
    pub required: bool,
    #[serde(default = "timeout")]
    pub timeout_secs: u64,
    #[serde(default)]
    pub capture_bytes: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    pub id: String,
    pub description: String,
    pub path: String,
    pub inputs: String,
    pub outputs: String,
    pub usage: String,
    pub check: String,
}
pub fn validate_tools(c: &Config) -> Result<()> {
    let mut ids = BTreeSet::new();
    for t in &c.toolbox {
        id(&t.id)?;
        ensure!(ids.insert(&t.id), "duplicate toolbox id {}", t.id);
        ensure!(safe(&t.path)?.is_file(), "missing toolbox path {}", t.path);
        ensure!(
            c.checks.iter().any(|k| k.id == t.check),
            "unknown toolbox check {}",
            t.check
        );
    }
    Ok(())
}
fn dot() -> String {
    ".".into()
}
fn yes() -> bool {
    true
}
fn timeout() -> u64 {
    120
}
pub fn config() -> Result<Config> {
    let c: Config = toml::from_str(&read(CONFIG)?)?;
    ensure!(c.version == 1, "unsupported configuration version");
    ensure!(!c.agents.is_empty(), "select an agent");
    for a in &c.agents {
        super::install::adapter(a)?;
    }
    let mut ids = BTreeSet::new();
    for k in &c.checks {
        id(&k.id)?;
        ensure!(ids.insert(&k.id), "duplicate check {}", k.id);
        ensure!(
            (1..=3600).contains(&k.timeout_secs) && k.capture_bytes <= 65536,
            "invalid execution limits"
        );
        ensure!(
            safe(&k.cwd)?.is_dir(),
            "missing working directory {}",
            k.cwd
        );
        ensure!(
            k.argv.is_empty() == k.file.is_some(),
            "set exactly one of argv or file"
        );
        if let Some(f) = &k.file {
            safe(f)?;
        } else {
            ensure!(!k.argv[0].is_empty(), "empty executable");
        }
    }
    validate_tools(&c)?;
    Ok(c)
}
fn cmd(id: &str, args: &[&str]) -> Check {
    Check {
        id: id.into(),
        description: args.join(" "),
        argv: args.iter().map(|x| x.to_string()).collect(),
        file: None,
        cwd: dot(),
        required: true,
        timeout_secs: 120,
        capture_bytes: 0,
    }
}
pub fn detect() -> Result<(Vec<String>, Vec<Check>)> {
    let mut found = vec![];
    let mut checks = vec![];
    for (lang, markers) in [
        ("Rust", &["Cargo.toml"][..]),
        (
            "Python",
            &["pyproject.toml", "requirements.txt", "setup.py"],
        ),
        ("JavaScript/TypeScript", &["package.json"]),
        ("Go", &["go.mod"]),
        ("C/C++", &["CMakeLists.txt", "Makefile"]),
        ("Java", &["pom.xml", "build.gradle", "build.gradle.kts"]),
    ] {
        for m in markers {
            if Path::new(m).exists() {
                found.push(format!("{lang} ({m})"));
                break;
            }
        }
    }
    if Path::new("Cargo.toml").exists() {
        for (id, args) in [
            ("fmt", &["cargo", "fmt", "--all", "--", "--check"][..]),
            ("check", &["cargo", "check", "--workspace", "--all-targets"]),
            ("test", &["cargo", "test", "--workspace"]),
            (
                "clippy",
                &[
                    "cargo",
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings",
                ],
            ),
        ] {
            checks.push(cmd(id, args));
        }
    }
    if Path::new("go.mod").exists() {
        checks.push(cmd("go-test", &["go", "test", "./..."]));
    }
    if Path::new("pom.xml").exists() {
        checks.push(cmd("java-test", &["mvn", "test"]));
    }
    if Path::new("package.json").exists() {
        let pkg: serde_json::Value = serde_json::from_str(&read("package.json")?)?;
        let pm = if Path::new("pnpm-lock.yaml").exists() {
            "pnpm"
        } else if Path::new("yarn.lock").exists() {
            "yarn"
        } else if Path::new("bun.lock").exists() {
            "bun"
        } else {
            "npm"
        };
        for s in ["test", "lint", "build"] {
            if pkg["scripts"][s].is_string() {
                checks.push(cmd(&format!("js-{s}"), &[pm, "run", s]));
            }
        }
    }
    Ok((found, checks))
}
