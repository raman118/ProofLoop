# Your first proof

Install from the checkout with `cargo install --path . --locked`. Run commands from the root you intend to manage. Here is a complete first check that needs no external test framework.

```sh
mkdir sample && cd sample
proofloop init --agent codex --noninteractive
cat >> .proofloop/config.toml <<'TOML'

[[checks]]
id = "artifact"
description = "Confirm the release notes exist"
file = "RELEASE.md"
TOML
proofloop task add notes "Write release notes" --criterion "RELEASE.md exists" --check artifact
proofloop task start notes
proofloop verify --task notes      # expected failure, missing artifact
printf '%s\n' '# Release notes' > RELEASE.md
proofloop verify --task notes
proofloop task complete notes
proofloop resume
```

File checks require no command approval. For a real command check and a reusable lesson, run the executable demo from the ProofLoop checkout. Use `proofloop report` to inspect complete local history. Use `proofloop uninstall --dry-run`, then `proofloop uninstall --yes` to remove managed integrations. User edits, project knowledge and check definitions survive.

Other projects use the ProofLoop name, including an npm runner that installs the same executable name. Use this checkout's target/release/proofloop or install into a dedicated Cargo prefix if you already have that runner. [Existing npm runner](https://github.com/regenrek/codex-proofloop)
