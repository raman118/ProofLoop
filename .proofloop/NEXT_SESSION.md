# Continue here

Build with cargo build --release --locked. From the repository root run target/release/proofloop resume, then doctor. Inspect .proofloop/results/RELEASE.md for the tested installation, benchmarks, security review and limitations. The task registry retains the two early failing runs and the approved toml-append lesson.

After a source change run verify --task release --dry-run, review the five Cargo commands and execute with the displayed approval. Complete the task only after fresh passing proof. Inspect scripts/distribute.py to regenerate local archives. Remote CI, additional platforms, model-driven assistant comparisons and publication are separate future work.
