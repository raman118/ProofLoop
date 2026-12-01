---
name: testing
description: Design regression tests for boundary behavior.
---

## PURPOSE
Design regression tests for boundary behavior.

## WHEN TO USE
When the task requires you to design regression tests for boundary behavior.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Write the smallest assertion that fails before the fix. Cover a neighboring valid input. Run both cases via the public interface.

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
