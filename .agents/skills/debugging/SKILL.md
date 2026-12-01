---
name: debugging
description: Diagnose failures and isolate a reproducible bug.
---

## PURPOSE
Diagnose failures and isolate a reproducible bug.

## WHEN TO USE
When the task requires you to diagnose failures and isolate a reproducible bug.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Save the failing check ID. Reduce inputs until one boundary explains the failure. Change one candidate cause and rerun the original check.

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
