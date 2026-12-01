---
name: performance-engineering
description: Benchmark latency and memory costs.
---

## PURPOSE
Benchmark latency and memory costs.

## WHEN TO USE
When the task requires you to benchmark latency and memory costs.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Choose representative input sizes. Record environment and repetitions. Time subprocess execution separately from orchestration.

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
