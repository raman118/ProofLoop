---
name: code-review
description: Review changed behavior and compatibility.
---

## PURPOSE
Review changed behavior and compatibility.

## WHEN TO USE
When the task requires you to review changed behavior and compatibility.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Trace the diff through callers. Check failure paths and existing persisted data. Cite each finding with a reproducing input.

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
