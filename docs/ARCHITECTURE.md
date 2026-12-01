# Architecture

Each invocation acquires an advisory lock on the project directory. The synchronous Rust process loads validated TOML and JSON, performs one operation and exits. There is no background process.

| Responsibility | Representation | Normal entry point |
| --- | --- | --- |
| Brain | Markdown project index, JSON tasks and history | resume |
| Skill router | Compile-time canonical catalog, installed playbooks | skills suggest / show |
| Toolbox | TOML references to existing resources and check IDs | toolbox |
| Harness | Dependency graph, task attempts and evidence index | task start / complete |
| Proof | Direct subprocesses and file checks | verify |
| Learning | Failure reference, regression path and approved supplement | learn propose / approve |

The registry, runs and proposals share one JSON transaction file. Replacing that file commits evidence and task state together. The manifest tracks integration ownership separately. Approval writes the supplement first and accepts its identical rendered text on retry. Initialization checks all adapter file conflicts before installing and can replay after interruption.

Version-control skills, project guidance, configuration and reviewed procedures. Local state holds historical output and defaults to ignored. Back up the whole .proofloop directory privately to transfer exact task state to another checkout. Git alone will carry only files you choose to track.
