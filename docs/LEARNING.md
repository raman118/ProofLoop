# Improving the project playbook

Run `proofloop report` after a failure. Identify the failing run index and check ID, diagnose the cause, and add a reproducing regression file. Use `proofloop learn propose --help` for the structured fields. A failure alone gives the CLI no authority to change instructions.

Review the failure, procedure, proposed text, diff and regression path in `proofloop learn list`. Approve a specific proposal with `proofloop learn approve ID`. The CLI appends its text to a deterministic rendering of approved lessons in .proofloop/learning.md. It stores approval and application together, including a dated changelog. Existing edits to the supplement block replacement. The approval command has no destination-path argument. The reviewer is responsible for checking that the proposed text is appropriate and accurately reflects the cited regression.

The executable example walks through every field. The release repository's own toml-append lesson came from running the example against an initializer that emitted an incompatible empty array. Replaying the documented customization now exercises the corrected behavior.
