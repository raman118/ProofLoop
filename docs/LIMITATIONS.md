# Limits of v0.1.0

- Linux is the tested and supported target. The runner uses Unix file modes, pipes and process groups. Windows needs a different cleanup implementation.
- Run from the intended root. Detection inspects root manifests. Nested monorepo packages and arbitrary custom skill imports require manual setup. Repositories containing symlinks in fingerprinted inputs currently cannot run proof.
- Full-tree hashing favors conservative evidence. Very large trees, dependencies, generated files and incidental documentation edits can make checks slower or stale. Root target/ is reserved for generated outputs. Keep inputs outside excluded directories.
- One process runs checks sequentially under the repository lock. Other ProofLoop invocations can retry after it exits. Output capture is a bounded prefix. Persisted run history increases JSON read and replacement costs.
- Verification describes the configured predicates. It cannot decide whether test coverage or subjective acceptance text is sufficient. Required project checks apply to every task.
- Local evidence and manifests assume trusted local writers. External dependencies, OS state, and programs resolved through PATH can change independently of the fingerprint.
- Only explicitly approved supplements are updated. Additional assistant adapters have generation tests. Model-driven completion rates, repeated mistakes and token savings remain unmeasured.
