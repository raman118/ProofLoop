# Security model

**Trust the checkout before approving a command.** Cargo build scripts, Python imports and package-manager hooks can read or change everything available to the invoking account. A digest approves the parsed config and selected definitions. A script at an approved path can change while the definition stays the same. Review the source revision separately. Use an isolated OS account or CI runner for untrusted contributions.

| Boundary | Implementation | Residual exposure |
| --- | --- | --- |
| Launch | Direct argv, no implicit shell, null stdin, explicit approval on each invocation | A deliberately configured shell/interpreter can run arbitrary code |
| Environment | Cleared environment, absolute PATH directories, HOME, locale, temp and Rust toolchain selectors | A child can read the filesystem, including user credentials, and use the network |
| Output | Capture defaults to zero. Opt-in cap on combined stdout/stderr | Enabled capture stores literal bytes decoded as text. Inspect before sharing |
| Deadline | Monotonic timeout, owned Linux process group killed on exit or error | A process can detach, or survive a hard kill of the ProofLoop supervisor |
| Writes | Component checks reject symlinks, traversal and special files. Same-directory private temporary file, fsync, atomic replacement | An adversary concurrently replacing directories under the same account is outside the threat model |
| Concurrency | Advisory directory lock across the operation | Other programs can ignore the lock |
| Uninstall | Intersects manifest checksums with built-in known paths and exact content | Edited files and ambiguous sections require human review |
| Learning | Failure and regression references, explicit approval, one fixed supplement, preserved diff and changelog | A reviewer can approve an incorrect lesson |
| Evidence | Local checks and SHA-256 fingerprints | Anyone with write access to state can forge it. It is not a signed attestation |

ProofLoop does not contact external services, change global assistant settings or store transcripts. Configured commands and existing coding assistants have independent permissions and data policies. Review their settings separately.

The release review exercised symlink rejection, traversal, corrupt registries, edited files, lock contention, child cleanup and stale evidence. RustSec cargo-audit 0.23.0 scanned 61 lockfile entries against 1594 advisories at database revision 8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8 and reported zero vulnerabilities and warnings. Dependency metadata declared MIT-compatible distribution options, with additional Unicode notices where applicable. License texts are bundled in the local binary archive.
