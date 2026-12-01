# CLI measurements

Release binary on Linux-7.2.15-4-omarchy-x86_64-with-glibc2.44, Rust 1.100.0. Binary size 2,587,856 bytes. Five fresh temporary trees per size with 4 KiB per source fixture. Values below are medians. Each timing includes process startup. All samples are saved in [linux.json](../benchmarks/linux.json).

| Metric | 8 files | 2048 files |
| --- | ---: | ---: |
| startup_ms | 0.70 | 1.07 |
| peak_rss_kib | 15,444.00 | 15,700.00 |
| init_ms | 1.21 | 1.33 |
| instructions_bytes | 396.00 | 396.00 |
| catalog_ms | 0.83 | 0.92 |
| selection_ms | 0.78 | 0.78 |
| task_add_ms | 0.97 | 9.62 |
| inspection_ms | 0.71 | 0.92 |
| verification_ms | 6.33 | 23.04 |
| child_ms | 5.00 | 5.00 |
| overhead_ms | 1.33 | 18.04 |
| resume_ms | 0.89 | 8.91 |
| resume_bytes | 313.00 | 313.00 |

Run `python3 benchmarks/cli.py` after building the release binary. The runner measures wait4 child high-water RSS, which can include the Python parent's inherited memory before exec. Child duration includes process polling at millisecond resolution. Overhead subtracts that recorded duration from wall time. These are warm-host synthetic fixtures.

## Paired assistant evaluation

Results are **NOT YET MEASURED**. Generate the counterbalanced trial sheet with `python3 benchmarks/evaluate.py > trials.csv`. Use a clean clone and a new assistant session for each row. Keep baseline commit, model, effort, permissions, task text, external tests and budget fixed within each pair. Install ProofLoop in its treatment arm only.

Use three tasks with withheld acceptance tests. For empty-input validation include empty, whitespace and valid values. For pagination cover empty and final pages. For configuration migration exercise existing user values and a repeat migration. Give each arm the same later opportunity to repeat a boundary mistake. Save command-generated test output and transcript references privately. Record binary outcomes as 0 or 1, counts in their original units and missing token counts as blank. Mark claims unsupported by a passing external check explicitly.

Run `python3 benchmarks/evaluate.py trials.csv` to summarize completed pairs with mean differences and sample standard deviations. Report the model, budgets, per-task results, missing measurements and all failed trials alongside any aggregate.
