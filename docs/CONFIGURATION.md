# Configuration v1

The project root is the current directory. `.proofloop/config.toml` has a required integer version and a nonempty list of adapter names. Unknown configuration fields fail validation. This example runs a project's own Python test and describes it in the toolbox.

```toml
version = 1
agents = ["codex", "claude"]

[[checks]]
id = "unit"
description = "Exercise the parser"
argv = ["python3", "-B", "tests/parser.py"]
cwd = "."
required = true
timeout_secs = 30
capture_bytes = 2048

[[toolbox]]
id = "parser-regression"
description = "Regression cases for text input"
path = "tests/parser.py"
inputs = "Parser implementation and test cases"
outputs = "Process exit code"
usage = "Run the unit proof check"
check = "unit"
```

Use exactly one of `argv` and `file` per check. File paths resolve from the root. Command working directories must already exist inside it. Timeouts default to 120 seconds, maximum 3600. Capture defaults to zero, maximum 65536 bytes per check. The captured stream may include sensitive data if enabled. All checks default to required. Task-specific check IDs can make additional checks mandatory.

Initialization detects root manifests and known JavaScript scripts. Python and native builds may need manual checks. Edit the config, then run `proofloop doctor` and review `proofloop verify --dry-run`. `proofloop toolbox` exposes path, usage and evidence status. The only learning policy is explicit local approval. State, catalog and integration locations are fixed by schema version.
