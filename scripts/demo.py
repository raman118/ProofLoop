#!/usr/bin/env python3
"""Run the input-validation example in an isolated directory and retain its evidence."""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", nargs="?", default="target/release/proofloop")
parser.add_argument("--directory", type=Path, help="Use an existing empty sample directory")
args = parser.parse_args()
binary = Path(args.binary).resolve(strict=True)
repo = args.directory or Path(tempfile.mkdtemp(prefix="proofloop-demo-"))
if not repo.is_dir() or any(repo.iterdir()):
    parser.error("the sample directory must be empty")
print("Project and evidence:", repo, flush=True)


def run(*args, success=True):
    print("$ proofloop", *args, flush=True)
    result = subprocess.run([binary, *args], cwd=repo, text=True, capture_output=True)
    print(result.stdout or result.stderr, end="", flush=True)
    assert (result.returncode == 0) == success, (args, result)
    return result.stdout


(repo / "pyproject.toml").write_text('[project]\nname = "input-example"\nversion = "0.1.0"\n')
(repo / "validator.py").write_text('def valid(text):\n    return True\n')
test = repo / "test_input.py"
test.write_text('from validator import valid\nassert valid("hello")\nassert not valid(""), "empty input was accepted"\n')
run("init", "--agent", "codex")
run("detect")
run("skills", "suggest", "regression testing")
with (repo / ".proofloop/config.toml").open("a") as f:
    f.write('\n[[checks]]\nid="input"\ndescription="Input boundary regression"\nargv=["python3","-B","test_input.py"]\ncapture_bytes=1024\n')
run("task", "add", "input", "Reject empty input", "--criterion", "Empty and whitespace-only values are rejected", "--check", "input", "--skill", "testing")
run("task", "start", "input")
review = json.loads(run("verify", "--dry-run"))
assert [c["argv"] for c in review["checks"]] == [["python3", "-B", "test_input.py"]]
verify = ("verify", "--task", "input", "--approve", review["approval"], "--json")
failed = json.loads(run(*verify, success=False))
assert "empty input was accepted" in failed["proof"]["results"][0]["output"]
run("task", "complete", "input", success=False)
(repo / "validator.py").write_text('def valid(text):\n    return bool(text.strip())\n')
with test.open("a") as f:
    f.write('assert not valid("  ")\n')
run("learn", "propose", "empty-boundary", "--failure", "Empty input accepted", "--reproduction", "Run input check on original implementation", "--cause", "Validator returned true unconditionally", "--skill", "testing", "--procedure", "Only ordinary text had coverage", "--improvement", "For required text inputs, exercise empty and whitespace-only examples.", "--run", str(failed["run"]), "--check", "input", "--regression", "test_input.py")
run("learn", "approve", "empty-boundary")
run(*verify)
run("task", "complete", "input")
context = json.loads(run("resume"))
assert context["tasks"][0]["status"] == "VERIFIED" and "empty-boundary" in context["approved_lessons"]
