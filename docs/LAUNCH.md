# Launch draft

An agent fixes a bug. What survives the next session?

I built ProofLoop to give coding agents local memory, reusable skills and executable proof. The demo takes one failing test from a refused completion to a verified fix and a lesson the next session can read.

## Terminal demo narration

| Time | On screen | Narration |
| --- | --- | --- |
| 0–8s | init, detect, skills suggest | This is an ordinary Python project. The assistant gets local instructions and a testing playbook. |
| 8–20s | failing verify and refused completion | The validator accepts an empty string. The assertion fails. The task stays open. |
| 20–35s | fixed validator, stronger test and learn approve | We fix the bug and review an extra boundary-input check for future work. |
| 35–48s | passing verify, task complete, resume | A fresh process sees the verified task and the approved lesson. |
| 48–55s | show the saved learning.md | The next session can reuse the approved procedure. |

Run `python3 scripts/demo.py target/release/proofloop`. Pause recording at the indicated commands for narration. All verification output comes from the sample project.
