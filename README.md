# ProofLoop

Your coding agent shouldn't make the same mistake twice.

ProofLoop gives an existing coding assistant a project memory, a library of engineering skills, and a way to prove its work. A task can reach `VERIFIED` through the CLI only after its required checks pass against fresh project contents.

A developer can return to a repository, ask what passed, inspect the commands and results, and find the regression procedure approved after a previous failure. Everything lives in ordinary local files. The CLI needs no model account, server or telemetry.

## Try it

From this checkout on Linux, install with stable Rust and Cargo. The demo also uses Python 3.

```sh
cargo install --path . --locked
python3 scripts/demo.py "$(command -v proofloop)"
```

The demo creates a temporary Python project, runs a failing input-validation assertion, and shows ProofLoop refusing completion. It repairs the validator, approves a lesson, reruns the test and recovers the verified task in a new process. The script prints the sample directory and leaves its records there.

## Use it in a project

```sh
proofloop init --agent codex
proofloop doctor
proofloop skills suggest "regression testing"
proofloop task add pagination "Paginate API results" --criterion "The final page has no next cursor"
proofloop task start pagination
proofloop verify --task pagination --dry-run
```

Review the displayed commands and their scripts. Run `proofloop verify --task pagination --approve DIGEST` with the displayed digest, then `proofloop task complete pagination`. For projects without detected checks, add your project's own test command first. The acceptance text remains available for manual review. Open a new assistant session in the repository and give it the task normally. [Getting started](docs/GETTING_STARTED.md) · [Configuration](docs/CONFIGURATION.md)

## How it works

```mermaid
flowchart LR
    Assistant --> Skills[Skill catalog]
    Assistant --> Tasks[Tasks and project memory]
    Tasks --> Checks[Reviewed proof checks]
    Toolbox --> Checks
    Checks --> Results[Local evidence]
    Results --> Tasks
    Results --> Proposal[Proposed improvement]
    Proposal -->|Human approval| Playbook[Project learning supplement]
    Playbook --> Assistant
```

- **Skills** cover implementation, audit, planning, debugging, testing, review, security, performance, documentation and release work. Keyword suggestions explain their matches. An assistant or developer can choose any skill directly. [Skill library](docs/SKILLS.md)
- **Proof** records each command, exit status, duration and source fingerprint. Optional output capture has a per-check byte limit. Changed inputs invalidate earlier proof. [Proof engine](docs/PROOF_ENGINE.md)
- **Learning** ties a proposed procedure to a failed check and a regression file. Approval adds it to a dedicated project supplement and records a changelog. [Learning](docs/LEARNING.md)
- **Integrations** generate local files for Codex, GitHub Copilot CLI, Claude Code, OpenCode and generic AGENTS.md readers. Codex and Copilot skill discovery have been exercised locally. [Integration evidence](docs/INTEGRATIONS.md)

## Trust and evidence

Reviewed commands run with your OS permissions. Inspect build scripts, hooks and dependencies as well as the command line. ProofLoop can enforce its CLI transitions. An assistant can ignore instructions, and anyone with write access can edit local records. [Security model](docs/SECURITY_MODEL.md) · [Known limits](docs/LIMITATIONS.md)

The benchmark includes startup, initialization, skill lookup, verification and task state on two repository sizes. Raw samples and a paired evaluation harness are included. Comparative effects on model performance are unmeasured. [Benchmarks](docs/BENCHMARKS.md)

## Development and attribution

Build with `cargo build --release --locked`. Run `cargo test --workspace` for the isolated integration suite. [Development](docs/DEVELOPMENT.md) · [Contributing](CONTRIBUTING.md) · [Architecture](docs/ARCHITECTURE.md)

Original ProofLoop code and playbooks use the MIT license. The engineering discipline draws on Multica's interpretation of Andrej Karpathy's observations. We reviewed upstream revision `2c606141936f1eeef17fa3043a72095b4765b9c2`. Its README and skill declare MIT. ProofLoop's playbooks were independently written. [License](LICENSE) · [Upstream project](https://github.com/multica-ai/andrej-karpathy-skills)
