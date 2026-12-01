---
name: documentation
description: Document and validate a public workflow.
---

## PURPOSE
Document and validate a public workflow.

## WHEN TO USE
When the task requires you to document and validate a public workflow.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Run the example in a fresh directory. Compare flags, output and exit status to the text. Document prerequisites.

## RULES
Preserve unrelated work and record unresolved assumptions.

## TOOLBOX
Inspect .proofloop/config.toml for available checks.

## PROOF
Link the relevant run and identify criteria requiring human review.

## FAILURE RECOVERY
Record the failing input and resume from the last verified state.

## CHANGELOG
0.1.0 initial procedure.
