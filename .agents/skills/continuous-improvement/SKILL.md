---
name: continuous-improvement
description: Turn recurring failures into reviewed lessons.
---

## PURPOSE
Turn recurring failures into reviewed lessons.

## WHEN TO USE
When the task requires you to turn recurring failures into reviewed lessons.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Locate a recorded failing run. Identify which procedure missed it. Propose a specific extra check with a regression reference. Review the change before approval.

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
