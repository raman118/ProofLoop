---
name: proofloop-workflow
description: Select relevant skills and resume a project task.
---

## PURPOSE
Select relevant skills and resume a project task.

## WHEN TO USE
When the task requires you to select relevant skills and resume a project task.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Run proofloop resume. Select a skill with skills suggest or skills show. Start the task, implement its criteria, review and run verify --task ID, then task complete. Consult approved learning records when choosing tests.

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
