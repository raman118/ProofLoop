---
name: implementation
description: Implement features against a task contract.
---

## PURPOSE
Implement features against a task contract.

## WHEN TO USE
When the task requires you to implement features against a task contract.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Start a ready task. Extend the existing entry point. Exercise a previous caller and the new behavior before completion.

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
