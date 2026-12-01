---
name: verification
description: Verify artifacts and inspect stale proof.
---

## PURPOSE
Verify artifacts and inspect stale proof.

## WHEN TO USE
When the task requires you to verify artifacts and inspect stale proof.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Inspect verify --dry-run and compare each command to the acceptance criteria. Execute checks after review. Inspect fresh results before task complete.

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
