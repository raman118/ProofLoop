use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::symlink,
    path::Path,
    process::{Command, Output},
};
use tempfile::TempDir;
const BIN: &str = env!("CARGO_BIN_EXE_proofloop");
struct Repo(TempDir);
impl Repo {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn dir(&self) -> &Path {
        self.0.path()
    }
    fn put(&self, p: &str, text: &str) {
        let path = self.dir().join(p);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn read(&self, p: &str) -> String {
        fs::read_to_string(self.dir().join(p)).unwrap()
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(BIN)
            .current_dir(self.dir())
            .env("HOME", self.dir())
            .args(args)
            .output()
            .unwrap()
    }
    fn expect(&self, args: &[&str], ok: bool) -> String {
        let out = self.run(args);
        assert_eq!(
            out.status.success(),
            ok,
            "{args:?} {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&self.expect(args, true)).unwrap()
    }
    fn init(&self) {
        self.expect(&["init"], true);
    }
    fn cfg(&self, body: &str) {
        self.put(
            ".proofloop/config.toml",
            &format!("version=1\nagents=['codex']\n{body}"),
        );
    }
    fn digest(&self) -> String {
        self.json(&["verify", "--dry-run"])["approval"]
            .as_str()
            .unwrap()
            .to_owned()
    }
    fn add(&self, k: &str) {
        self.expect(
            &["task", "add", k, k, "--criterion", "Check public result"],
            true,
        );
    }
}
#[test]
fn adapters_and_safe_uninstall() {
    let r = Repo::new();
    for p in ["AGENTS.md", "CLAUDE.md", ".github/copilot-instructions.md"] {
        r.put(p, "original\n");
    }
    let args = [
        "init",
        "--agent",
        "codex,claude,opencode,copilot,generic",
        "--noninteractive",
    ];
    r.expect(&args, true);
    let before = r.read("AGENTS.md");
    r.expect(&args, true);
    assert_eq!(before, r.read("AGENTS.md"));
    assert_eq!(before.matches("proofloop:begin").count(), 1);
    let skill = ".agents/skills/debugging/SKILL.md";
    for d in [".github", ".claude", ".opencode"] {
        assert_eq!(
            r.read(skill),
            r.read(&format!("{d}/skills/debugging/SKILL.md"))
        );
    }
    r.expect(&["doctor"], true);
    r.put(skill, "human edit");
    r.expect(&args, false);
    r.expect(&["uninstall", "--dry-run"], true);
    assert_eq!(before, r.read("AGENTS.md"));
    r.expect(&["uninstall"], false);
    r.expect(&["uninstall", "--yes"], true);
    assert_eq!(r.read("AGENTS.md"), "original\n");
    assert_eq!(r.read(skill), "human edit");
    assert!(r.dir().join(".proofloop/state/registry.json").exists());
}
#[test]
fn conflict_preflight() {
    let r = Repo::new();
    r.put(".agents/skills/testing/SKILL.md", "keep");
    r.expect(&["init"], false);
    assert!(!r.dir().join("AGENTS.md").exists());
    assert_eq!(r.read(".agents/skills/testing/SKILL.md"), "keep");
}
#[test]
fn traversal_symlink_and_corruption() {
    let r = Repo::new();
    let other = Repo::new();
    symlink(other.dir(), r.dir().join(".proofloop")).unwrap();
    r.expect(&["init"], false);
    assert_eq!(fs::read_dir(other.dir()).unwrap().count(), 0);
    fs::remove_file(r.dir().join(".proofloop")).unwrap();
    r.init();
    for field in [
        "file='../x'",
        "file='/tmp/x'",
        "argv=['true']\ncwd='missing'",
    ] {
        r.cfg(&format!("[[checks]]\nid='x'\ndescription='x'\n{field}"));
        r.expect(&["verify", "--dry-run"], false);
    }
    r.cfg("");
    r.put(".proofloop/state/registry.json", "{");
    r.expect(&["init"], false);
    assert_eq!(r.read(".proofloop/state/registry.json"), "{");
    r.cfg("unknown=2");
    r.expect(&["doctor"], false);
}
#[test]
fn router_and_metadata() {
    let r = Repo::new();
    r.init();
    assert!(
        r.expect(&["skills", "list"], true)
            .contains("engineering-discipline")
    );
    assert!(
        r.expect(&["skills", "suggest", "regression testing"], true)
            .contains("testing: matched")
    );
    assert!(
        r.expect(&["skills", "suggest", "zzz"], true)
            .contains("no keyword")
    );
    assert!(
        r.expect(&["skills", "show", "testing"], true)
            .contains("## PROOF")
    );
    r.put(".agents/skills/testing/SKILL.md", "missing");
    r.expect(&["doctor"], false);
}
#[test]
fn registry_and_freshness() {
    let r = Repo::new();
    r.init();
    r.cfg("[[checks]]\nid='file'\ndescription='artifact'\nfile='result'");
    r.add("a");
    r.expect(&["task", "add", "a", "x", "--criterion", "x"], false);
    r.expect(
        &[
            "task",
            "add",
            "b",
            "x",
            "--criterion",
            "x",
            "--depends",
            "missing",
        ],
        false,
    );
    r.expect(
        &[
            "task",
            "add",
            "b",
            "b",
            "--criterion",
            "x",
            "--depends",
            "a",
        ],
        true,
    );
    r.expect(&["task", "start", "b"], false);
    r.expect(&["task", "start", "a"], true);
    r.expect(&["task", "complete", "a"], false);
    r.expect(&["verify", "--task", "a"], false);
    r.put("result", "first");
    r.expect(&["verify", "--task", "a"], true);
    r.expect(&["task", "complete", "a"], true);
    r.expect(&["task", "start", "b"], true);
    r.put("result", "changed");
    r.expect(&["task", "complete", "a"], false);
    assert_eq!(
        r.json(&["task", "show", "b"])["effective_status"],
        "BLOCKED"
    );
    r.cfg("");
    r.expect(&["verify", "--task", "a"], false);
    let path = ".proofloop/state/registry.json";
    let mut s: Value = serde_json::from_str(&r.read(path)).unwrap();
    s["tasks"]["a"]["dependencies"] = json!(["b"]);
    r.put(path, &s.to_string());
    r.expect(&["status"], false);
}
#[test]
fn trust_limits_and_missing_tools() {
    let r = Repo::new();
    r.init();
    let body = "[[checks]]\nid='x'\ndescription='bounded'\nargv=['python3','-c','print(123456789)']\ncapture_bytes=4";
    r.cfg(body);
    let digest = r.digest();
    r.expect(&["verify"], false);
    let v = r.json(&["verify", "--approve", &digest, "--json"]);
    assert_eq!(v["proof"]["results"][0]["output"], "1234");
    r.cfg(&body.replace("python3", "missing-proofloop-executable"));
    r.expect(&["verify", "--approve", &digest], false);
    r.expect(&["doctor"], false);
    let failed = r.expect(&["verify", "--approve", &r.digest(), "--json"], false);
    assert!(failed.contains("FAIL"));
}
#[test]
fn process_group_timeout() {
    let r = Repo::new();
    r.init();
    r.cfg("[[checks]]\nid='slow'\ndescription='deadline'\nargv=['sh','-c','(sleep 2 && touch escaped) & wait']\ntimeout_secs=1");
    let out = r.expect(&["verify", "--approve", &r.digest()], false);
    assert!(out.contains("TIMEOUT"));
    std::thread::sleep(std::time::Duration::from_millis(1200));
    assert!(!r.dir().join("escaped").exists());
}
#[test]
fn executable_learning_demo() {
    let sample = Repo::new();
    let o = Command::new("python3")
        .args([
            concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/demo.py"),
            BIN,
            "--directory",
            sample.dir().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{} {}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}
#[test]
fn mixed_detection_is_inert() {
    let r = Repo::new();
    r.put("package.json", r#"{"scripts":{"test":"touch executed"}}"#);
    r.put("go.mod", "module test");
    r.put("requirements.txt", "");
    let v = r.json(&["detect"]);
    assert_eq!(v["detection"].as_array().unwrap().len(), 3);
    assert_eq!(v["suggestions"].as_array().unwrap().len(), 2);
    r.init();
    r.expect(&["status"], true);
    assert!(!r.dir().join("executed").exists());
}

#[test]
fn learning_is_scoped_and_requires_failure() {
    let r = Repo::new();
    r.init();
    r.cfg("[[checks]]\nid='x'\ndescription='required artifact'\nfile='missing'");
    let config = r.read(".proofloop/config.toml");
    r.put("regression.py", "assert True");
    let mut args = vec![
        "learn",
        "propose",
        "lesson",
        "--failure",
        "missing file",
        "--cause",
        "bad path",
        "--reproduction",
        "verify",
        "--improvement",
        "Check artifact path.",
        "--run",
        "0",
        "--check",
        "x",
        "--regression",
        "regression.py",
        "--skill",
        "testing",
    ];
    r.expect(&args, false);
    r.expect(&["verify"], false);
    let last = args.len() - 1;
    args[last] = "../outside";
    r.expect(&args, false);
    args[last] = "testing";
    r.expect(&args, true);
    r.put(".proofloop/learning.md", "human supplement");
    r.expect(&["learn", "approve", "lesson"], false);
    assert_eq!(r.read(".proofloop/learning.md"), "human supplement");
    r.put(
        ".proofloop/learning.md",
        "# Approved procedural improvements\n",
    );
    r.expect(&["learn", "approve", "lesson"], true);
    assert_eq!(config, r.read(".proofloop/config.toml"));
    let lessons = r.json(&["learn", "list"]);
    assert_eq!(lessons["lesson"]["status"], "APPLIED");
    assert!(lessons["lesson"]["diff"].as_str().unwrap().starts_with('+'));
}
#[test]
fn toolbox_references_checked() {
    let r = Repo::new();
    r.put("Cargo.toml", "");
    r.init();
    let tools = r.json(&["toolbox"]);
    assert_eq!(tools[0]["status"], "NOT_VERIFIED");
    fs::remove_file(r.dir().join("Cargo.toml")).unwrap();
    r.expect(&["doctor"], false);
}
#[test]
fn changed_task_contract_invalidates_proof() {
    let r = Repo::new();
    r.init();
    r.cfg("[[checks]]\nid='x'\ndescription='file'\nfile='AGENTS.md'");
    r.add("a");
    r.expect(&["task", "start", "a"], true);
    r.expect(&["verify", "--task", "a"], true);
    let p = ".proofloop/state/registry.json";
    let mut s: Value = serde_json::from_str(&r.read(p)).unwrap();
    s["tasks"]["a"]["criteria"] = json!(["Changed requirement"]);
    r.put(p, &s.to_string());
    r.expect(&["task", "complete", "a"], false);
}
#[test]
fn locking_and_interrupted_write() {
    let r = Repo::new();
    r.init();
    let lock = fs::File::open(r.dir()).unwrap();
    lock.lock().unwrap();
    r.expect(&["task", "add", "x", "x", "--criterion", "x"], false);
    drop(lock);
    r.put(".proofloop/state/.incomplete", "{");
    assert!(
        r.json(&["task", "list"])["tasks"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}
#[test]
fn later_failure_supersedes_task_pass() {
    let r = Repo::new();
    r.init();
    r.cfg("[[checks]]\nid='artifact'\ndescription='build output'\nfile='target/out'");
    r.add("build");
    r.expect(&["task", "start", "build"], true);
    r.put("target/out", "ok");
    r.expect(&["verify", "--task", "build"], true);
    r.expect(&["task", "complete", "build"], true);
    fs::remove_file(r.dir().join("target/out")).unwrap();
    r.expect(&["verify"], false);
    r.put("target/out", "restored");
    r.expect(&["task", "complete", "build"], false);
}
