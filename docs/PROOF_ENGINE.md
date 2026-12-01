# Proof lifecycle

1. `task start ID` checks that every predecessor is currently verified and checkpoints the attempt.
2. `verify --task ID --dry-run` shows definitions and a SHA-256 approval digest of the interpreted config and selected checks. Pin the reviewed digest in trusted CI configuration. Computing a digest from a pull request and automatically approving it defeats review.
3. Verification clears previous task evidence before launching children. Required task checks include every mandatory project check plus the task's own check IDs. A project-wide run also executes optional checks.
4. Each result records check, command arguments or artifact, working directory, task ID, expected and observed outcome, Unix timestamp, elapsed milliseconds, exit code, bounded output and repository fingerprint. A launch failure and a nonzero exit both yield FAIL. Timeouts yield TIMEOUT.
5. Completion requires a nonempty complete passing set for that task and the current task contract. Failures produce exit 1. Reports and status recalculate freshness. A task with outdated proof appears IMPLEMENTED_UNVERIFIED. Handwritten criteria are marked for manual review by task show.

Fingerprinting hashes relative paths, modes and bytes of regular files, including untracked files and configuration, before and after a run. Source changes during checks invalidate passing results. The root .git, target, .proofloop/state and .proofloop/results trees are excluded. File existence is checked again at completion. Excluded inputs, external tools, clocks and network responses are outside the freshness model. Keep proof inputs in the fingerprinted tree. Symlinks there currently prevent fingerprinting.

Durations include launch and process polling. Run numbers are zero-based indices in the state registry. JSON results are available with verify --json. Report preserves the original evidence on disk even when it displays a stale effective status.
