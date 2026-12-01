---
name: security-review
description: Review trust decisions and filesystem boundaries.
---

## PURPOSE
Review trust decisions and filesystem boundaries.

## WHEN TO USE
When the task requires you to review trust decisions and filesystem boundaries.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Inventory inputs that select commands or paths. Check validation before writes. Verify rejected inputs preserve a sentinel file.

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
