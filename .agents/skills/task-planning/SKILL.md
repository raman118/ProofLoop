---
name: task-planning
description: Plan dependent tasks and acceptance checks.
---

## PURPOSE
Plan dependent tasks and acceptance checks.

## WHEN TO USE
When the task requires you to plan dependent tasks and acceptance checks.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Split work at an independently testable behavior. List predecessor IDs. Give every automated criterion a named check and identify manual review.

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
