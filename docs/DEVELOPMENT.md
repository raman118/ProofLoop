# Development and release

1. Read AGENTS.md and the relevant repository skill. Run the CLI from this checkout with `cargo run -- resume`.
2. Run `cargo fmt --all`, then `cargo test --workspace`. Tests use temporary project roots and Python 3 for the black-box learning example.
3. Build the release executable, inspect `target/release/proofloop verify --task release --dry-run` and execute the reviewed digest. Inspect results before completing the release task.
4. Run `cargo package --list` and `cargo package --locked`. In a dirty development checkout add `--allow-dirty`. Install with `cargo install --path . --locked --root /tmp/proofloop-install`. Run the demo against the installed executable.
5. Run `python3 benchmarks/cli.py` to collect measurements. Re-run the dependency audit for each release. See the archived checksums and the report under .proofloop/results.

The bootstrap architecture, decisions and progress are in .proofloop. The canonical skill files also serve as inputs to build.rs, which embeds their bytes for relocatable installations.
