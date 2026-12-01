{
  "limitations": "Local evidence is editable. Criteria need human review. External dependencies and host changes require re-verification.",
  "state": {
    "lessons": {
      "toml-append": {
        "cause": "Empty checks array and appended array-of-tables redefined the same TOML key",
        "changelog": "1796158404 approved and applied toml-append",
        "check": "test",
        "diff": "+ Exercise the first documented customization against the exact file emitted by init.",
        "failure": "First check could not be appended after Python initialization",
        "improvement": "Exercise the first documented customization against the exact file emitted by init.",
        "procedure": "Tested initialization and config parsing separately",
        "regression": "tests/workflows.rs",
        "reproduction": "Run executable_learning_demo against the initial serializer",
        "run": 1,
        "skill": "testing",
        "status": "APPLIED"
      }
    },
    "runs": [
      {
        "contract": null,
        "results": [
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "fmt",
                "--all",
                "--",
                "--check"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Rust formatting",
              "file": null,
              "id": "fmt",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 35,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "fdaca936588959d934406bb584139f7b8dce2abcc9f094f62ebb51f2365a7505",
            "output": "",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158310
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "check",
                "--workspace",
                "--all-targets"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Check all targets",
              "file": null,
              "id": "check",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 1706,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "fdaca936588959d934406bb584139f7b8dce2abcc9f094f62ebb51f2365a7505",
            "output": "    Checking serde_core v1.0.229\n    Checking typenum v1.20.1\n    Checking utf8parse v0.2.2\n    Checking cfg-if v1.0.5\n    Checking colorchoice v1.0.5\n    Checking anstyle v1.0.14\n    Checking anstyle-query v1.1.5\n    Checking is_terminal_polyfill v1.70.2\n    Checking bitflags v2.13.2\n    Checking strsim v0.11.1\n    Checking libc v0.2.191\n    Checking winnow v1.0.5\n    Checking linux-raw-sys v0.12.1\n    Checking clap_lex v1.1.2\n    Checking zmij v1.0.23\n    Checking same-file v1.0.6\n    Checking memchr v2.8.3\n    Checking toml_writer v1.2.0+spec-1.1.0\n    Checking itoa v1.0.19\n    Checking anstyle-parse v1.0.0\n    Checking fastrand v2.5.0\n    Checking cpufeatures v0.2.17\n    Checking once_cell v1.21.4\n    Checking walkdir v2.5.1\n    Checking anyhow v1.0.105\n    Checking anstream v1.0.0\n    Checking clap_builder v4.6.10\n    Checking rustix v1.1.6\n    Checking toml_parser v1.1.7+spec-1.1.0\n    Checking generic-array v0.14.7\n    Checking getrandom v0.4.3\n    Checking crypto-common v0.1.7\n    Checking block-buffer v0.10.4\n    Checking digest v0.10.7\n    Checking sha2 v0.10.9\n    Checking toml_datetime v1.1.3+spec-1.1.0\n    Checking serde_spanned v1.1.3\n    Checking serde v1.0.229\n    Checking serde_json v1.0.154\n    Checking tempfile v3.27.0\n    Checking clap v4.6.10\n    Checking toml v1.2.3+spec-1.1.0\n    Checking proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.69s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158310
          },
          {
            "actual": "exit status: 101",
            "check": {
              "argv": [
                "cargo",
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Fail on compiler lint warnings",
              "file": null,
              "id": "clippy",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 498,
            "exit": 101,
            "expected": "exit code 0",
            "fingerprint": "fdaca936588959d934406bb584139f7b8dce2abcc9f094f62ebb51f2365a7505",
            "output": "   Compiling proofloop v0.1.0 (/home/raman/openso/ProofLoop)\nerror: enclosing `Ok` and `?` operator are unneeded\n  --> src/storage.rs:62:5\n   |\n62 |     Ok(serde_json::from_str(&read(p)?).with_context(|| format!(\"invalid JSON in {p}\"))?)\n   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\n   |\n   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_question_mark\n   = note: `-D clippy::needless-question-mark` implied by `-D warnings`\n   = help: to override `-D warnings` add `#[allow(clippy::needless_question_mark)]`\nhelp: remove the enclosing `Ok` and `?` operator\n   |\n62 -     Ok(serde_json::from_str(&read(p)?).with_context(|| format!(\"invalid JSON in {p}\"))?)\n62 +     serde_json::from_str(&read(p)?).with_context(|| format!(\"invalid JSON in {p}\"))\n   |\n\nerror: could not compile `proofloop` (bin \"proofloop\") due to 1 previous error\nwarning: build failed, waiting for other jobs to finish...\nerror: could not compile `proofloop` (bin \"proofloop\" test) due to 1 previous error\n",
            "status": "FAIL",
            "task": "release",
            "timestamp": 1796158311
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "test",
                "--workspace"
              ],
              "capture_bytes": 16384,
              "cwd": ".",
              "description": "Unit, integration and acceptance tests",
              "file": null,
              "id": "test",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 442,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "fdaca936588959d934406bb584139f7b8dce2abcc9f094f62ebb51f2365a7505",
            "output": "   Compiling proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.43s\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n     Running unittests src/main.rs (target/debug/build/proofloop/526ee7d947b711fc/out/proofloop-526ee7d947b711fc)\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158312
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "build",
                "--release",
                "--locked"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Optimized executable",
              "file": null,
              "id": "release",
              "required": true,
              "timeout_secs": 360
            },
            "duration_ms": 7757,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "fdaca936588959d934406bb584139f7b8dce2abcc9f094f62ebb51f2365a7505",
            "output": "   Compiling proc-macro2 v1.0.107\n   Compiling quote v1.0.47\n   Compiling unicode-ident v1.0.27\n   Compiling serde_core v1.0.229\n   Compiling version_check v0.9.5\n   Compiling typenum v1.20.1\n   Compiling libc v0.2.191\n   Compiling utf8parse v0.2.2\n   Compiling rustix v1.1.6\n   Compiling colorchoice v1.0.5\n   Compiling zmij v1.0.23\n   Compiling anstyle v1.0.14\n   Compiling getrandom v0.4.3\n   Compiling anstyle-query v1.1.5\n   Compiling is_terminal_polyfill v1.70.2\n   Compiling cfg-if v1.0.5\n   Compiling anstyle-parse v1.0.0\n   Compiling serde v1.0.229\n   Compiling bitflags v2.13.2\n   Compiling strsim v0.11.1\n   Compiling anyhow v1.0.105\n   Compiling serde_json v1.0.154\n   Compiling linux-raw-sys v0.12.1\n   Compiling winnow v1.0.5\n   Compiling clap_lex v1.1.2\n   Compiling anstream v1.0.0\n   Compiling heck v0.5.0\n   Compiling same-file v1.0.6\n   Compiling generic-array v0.14.7\n   Compiling itoa v1.0.19\n   Compiling toml_writer v1.2.0+spec-1.1.0\n   Compiling cpufeatures v0.2.17\n   Compiling once_cell v1.21.4\n   Compiling clap_builder v4.6.10\n   Compiling fastrand v2.5.0\n   Compiling proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n   Compiling memchr v2.8.3\n   Compiling walkdir v2.5.1\n   Compiling toml_parser v1.1.7+spec-1.1.0\n   Compiling syn v3.0.10\n   Compiling block-buffer v0.10.4\n   Compiling crypto-common v0.1.7\n   Compiling digest v0.10.7\n   Compiling sha2 v0.10.9\n   Compiling tempfile v3.27.0\n   Compiling toml_datetime v1.1.3+spec-1.1.0\n   Compiling serde_spanned v1.1.3\n   Compiling toml v1.2.3+spec-1.1.0\n   Compiling clap_derive v4.6.9\n   Compiling serde_derive v1.0.229\n   Compiling clap v4.6.10\n    Finished `release` profile [optimized] target(s) in 7.74s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158312
          }
        ],
        "task": "release"
      },
      {
        "contract": null,
        "results": [
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "fmt",
                "--all",
                "--",
                "--check"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Rust formatting",
              "file": null,
              "id": "fmt",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 41,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "2a4b7f041e136272429fc94eaf1234a51fe566b9f5ec8cb71745d3025c201c1d",
            "output": "",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158383
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "check",
                "--workspace",
                "--all-targets"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Check all targets",
              "file": null,
              "id": "check",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 142,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "2a4b7f041e136272429fc94eaf1234a51fe566b9f5ec8cb71745d3025c201c1d",
            "output": "    Checking proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158383
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Fail on compiler lint warnings",
              "file": null,
              "id": "clippy",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 412,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "2a4b7f041e136272429fc94eaf1234a51fe566b9f5ec8cb71745d3025c201c1d",
            "output": "    Checking proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.38s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158383
          },
          {
            "actual": "exit status: 101",
            "check": {
              "argv": [
                "cargo",
                "test",
                "--workspace"
              ],
              "capture_bytes": 16384,
              "cwd": ".",
              "description": "Unit, integration and acceptance tests",
              "file": null,
              "id": "test",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 2262,
            "exit": 101,
            "expected": "exit code 0",
            "fingerprint": "2a4b7f041e136272429fc94eaf1234a51fe566b9f5ec8cb71745d3025c201c1d",
            "output": "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s\n     Running unittests src/main.rs (target/debug/build/proofloop/526ee7d947b711fc/out/proofloop-526ee7d947b711fc)\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\nrunning 9 tests\ntest conflict_preflight ... ok\n     Running tests/workflows.rs (target/debug/build/proofloop/69bf60521d7717da/out/workflows-69bf60521d7717da)\ntest mixed_detection_is_inert ... ok\ntest router_and_metadata ... ok\ntest traversal_symlink_and_corruption ... ok\ntest adapters_and_safe_uninstall ... ok\ntest trust_limits_and_missing_tools ... ok\ntest registry_and_freshness ... ok\ntest executable_learning_demo ... FAILED\ntest process_group_timeout ... ok\n\nfailures:\n\n---- executable_learning_demo stdout ----\n\nthread 'executable_learning_demo' (3119601) panicked at tests/workflows.rs:246:5:\nProject and evidence: /tmp/proofloop-demo-vh5lwsio\n$ proofloop init --agent codex\nInitialized Python (pyproject.toml) for codex. Review .proofloop/config.toml, then run proofloop doctor and proofloop verify --dry-run.\n$ proofloop detect\n{\n  \"detection\": [\n    \"Python (pyproject.toml)\"\n  ],\n  \"suggestions\": []\n}\n$ proofloop skills suggest regression testing\ntesting: matched regression, testing\n$ proofloop task add input Reject empty input --criterion Empty and whitespace-only values are rejected --check input --skill testing\nproofloop: TOML parse error at line 5, column 3\n  |\n5 | [[checks]]\n  |   ^^^^^^\nduplicate key\n\n Traceback (most recent call last):\n  File \"/home/raman/openso/ProofLoop/scripts/demo.py\", line 34, in <module>\n    run(\"task\", \"add\", \"input\", \"Reject empty input\", \"--criterion\", \"Empty and whitespace-only values are rejected\", \"--check\", \"input\", \"--skill\", \"testing\")\n    ~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\n  File \"/home/raman/openso/ProofLoop/scripts/demo.py\", line 21, in run\n    assert (result.returncode == 0) == success, (args, result)\n           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\nAssertionError: (('task', 'add', 'input', 'Reject empty input', '--criterion', 'Empty and whitespace-only values are rejected', '--check', 'input', '--skill', 'testing'), CompletedProcess(args=[PosixPath('/home/raman/openso/ProofLoop/target/debug/proofloop'), 'task', 'add', 'input', 'Reject empty input', '--criterion', 'Empty and whitespace-only values are rejected', '--check', 'input', '--skill', 'testing'], returncode=1, stdout='', stderr='proofloop: TOML parse error at line 5, column 3\\n  |\\n5 | [[checks]]\\n  |   ^^^^^^\\nduplicate key\\n\\n'))\n\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\nfailures:\n    executable_learning_demo\n\ntest result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.21s\n\nerror: test failed, to rerun pass `--test workflows`\n",
            "status": "FAIL",
            "task": "release",
            "timestamp": 1796158384
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "build",
                "--release",
                "--locked"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Optimized executable",
              "file": null,
              "id": "release",
              "required": true,
              "timeout_secs": 360
            },
            "duration_ms": 1748,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "2a4b7f041e136272429fc94eaf1234a51fe566b9f5ec8cb71745d3025c201c1d",
            "output": "   Compiling proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `release` profile [optimized] target(s) in 1.73s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158386
          }
        ],
        "task": "release"
      },
      {
        "contract": "9dd82d29ae41a76075be972bb4e4aac3330777dc1bc945071eba8b3b60709791",
        "results": [
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "fmt",
                "--all",
                "--",
                "--check"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Rust formatting",
              "file": null,
              "id": "fmt",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 46,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "7b4a3305767c1f413a69b790015b1c8c034b21a911e63e84533bd004ccde2493",
            "output": "",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158922
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "check",
                "--workspace",
                "--all-targets"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Check all targets",
              "file": null,
              "id": "check",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 411,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "7b4a3305767c1f413a69b790015b1c8c034b21a911e63e84533bd004ccde2493",
            "output": "    Checking proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.39s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158923
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Fail on compiler lint warnings",
              "file": null,
              "id": "clippy",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 406,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "7b4a3305767c1f413a69b790015b1c8c034b21a911e63e84533bd004ccde2493",
            "output": "   Compiling proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.38s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158923
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "test",
                "--workspace"
              ],
              "capture_bytes": 16384,
              "cwd": ".",
              "description": "Unit, integration and acceptance tests",
              "file": null,
              "id": "test",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 2596,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "7b4a3305767c1f413a69b790015b1c8c034b21a911e63e84533bd004ccde2493",
            "output": "   Compiling proofloop v0.1.0 (/home/raman/openso/ProofLoop)\n\nrunning 2 tests\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.36s\n     Running unittests src/main.rs (target/debug/build/proofloop/526ee7d947b711fc/out/proofloop-526ee7d947b711fc)\ntest install::tests::rejects_mismatched_skill_identity ... ok\ntest install::tests::canonical_metadata ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\nrunning 14 tests\n     Running tests/workflows.rs (target/debug/build/proofloop/69bf60521d7717da/out/workflows-69bf60521d7717da)\ntest conflict_preflight ... ok\ntest toolbox_references_checked ... ok\ntest changed_task_contract_invalidates_proof ... ok\ntest locking_and_interrupted_write ... ok\ntest mixed_detection_is_inert ... ok\ntest router_and_metadata ... ok\ntest later_failure_supersedes_task_pass ... ok\ntest learning_is_scoped_and_requires_failure ... ok\ntest adapters_and_safe_uninstall ... ok\ntest traversal_symlink_and_corruption ... ok\ntest registry_and_freshness ... ok\ntest trust_limits_and_missing_tools ... ok\ntest executable_learning_demo ... ok\ntest process_group_timeout ... ok\n\ntest result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.22s\n\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158923
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "build",
                "--release",
                "--locked"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Optimized executable",
              "file": null,
              "id": "release",
              "required": true,
              "timeout_secs": 360
            },
            "duration_ms": 30,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "7b4a3305767c1f413a69b790015b1c8c034b21a911e63e84533bd004ccde2493",
            "output": "    Finished `release` profile [optimized] target(s) in 0.02s\n",
            "status": "STALE",
            "task": "release",
            "timestamp": 1796158926
          }
        ],
        "task": "release"
      },
      {
        "contract": "9dd82d29ae41a76075be972bb4e4aac3330777dc1bc945071eba8b3b60709791",
        "results": [
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "fmt",
                "--all",
                "--",
                "--check"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Rust formatting",
              "file": null,
              "id": "fmt",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 46,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "017e4dafc91e61bc0b3e674d48355a358753b3e234242abe0478d59b6818fd62",
            "output": "",
            "status": "PASS",
            "task": "release",
            "timestamp": 1796164055
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "check",
                "--workspace",
                "--all-targets"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Check all targets",
              "file": null,
              "id": "check",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 30,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "017e4dafc91e61bc0b3e674d48355a358753b3e234242abe0478d59b6818fd62",
            "output": "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s\n",
            "status": "PASS",
            "task": "release",
            "timestamp": 1796164055
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Fail on compiler lint warnings",
              "file": null,
              "id": "clippy",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 71,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "017e4dafc91e61bc0b3e674d48355a358753b3e234242abe0478d59b6818fd62",
            "output": "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.04s\n",
            "status": "PASS",
            "task": "release",
            "timestamp": 1796164055
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "test",
                "--workspace"
              ],
              "capture_bytes": 16384,
              "cwd": ".",
              "description": "Unit, integration and acceptance tests",
              "file": null,
              "id": "test",
              "required": true,
              "timeout_secs": 120
            },
            "duration_ms": 2266,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "017e4dafc91e61bc0b3e674d48355a358753b3e234242abe0478d59b6818fd62",
            "output": "\nrunning 2 tests\ntest install::tests::rejects_mismatched_skill_identity ... ok\ntest install::tests::canonical_metadata ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\nrunning 14 tests\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s\n     Running unittests src/main.rs (target/debug/build/proofloop/526ee7d947b711fc/out/proofloop-526ee7d947b711fc)\n     Running tests/workflows.rs (target/debug/build/proofloop/69bf60521d7717da/out/workflows-69bf60521d7717da)\ntest conflict_preflight ... ok\ntest toolbox_references_checked ... ok\ntest locking_and_interrupted_write ... ok\ntest mixed_detection_is_inert ... ok\ntest router_and_metadata ... ok\ntest traversal_symlink_and_corruption ... ok\ntest changed_task_contract_invalidates_proof ... ok\ntest learning_is_scoped_and_requires_failure ... ok\ntest later_failure_supersedes_task_pass ... ok\ntest adapters_and_safe_uninstall ... ok\ntest trust_limits_and_missing_tools ... ok\ntest registry_and_freshness ... ok\ntest executable_learning_demo ... ok\ntest process_group_timeout ... ok\n\ntest result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.21s\n\n",
            "status": "PASS",
            "task": "release",
            "timestamp": 1796164055
          },
          {
            "actual": "exit status: 0",
            "check": {
              "argv": [
                "cargo",
                "build",
                "--release",
                "--locked"
              ],
              "capture_bytes": 8192,
              "cwd": ".",
              "description": "Optimized executable",
              "file": null,
              "id": "release",
              "required": true,
              "timeout_secs": 360
            },
            "duration_ms": 30,
            "exit": 0,
            "expected": "exit code 0",
            "fingerprint": "017e4dafc91e61bc0b3e674d48355a358753b3e234242abe0478d59b6818fd62",
            "output": "    Finished `release` profile [optimized] target(s) in 0.02s\n",
            "status": "PASS",
            "task": "release",
            "timestamp": 1796164058
          }
        ],
        "task": "release"
      }
    ],
    "tasks": {
      "release": {
        "attempts": 1,
        "blocker": null,
        "checks": [],
        "created": 1796158306,
        "criteria": [
          "All five Cargo gates pass"
        ],
        "dependencies": [],
        "description": "",
        "evidence": 3,
        "priority": 10,
        "skills": [
          "release-engineering"
        ],
        "status": "VERIFIED",
        "title": "Validate the local Linux distribution",
        "updated": 1796164058
      }
    },
    "version": 1
  }
}
