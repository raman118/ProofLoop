---
name: release-engineering
description: Package a release and validate installation.
---

## PURPOSE
Package a release and validate installation.

## WHEN TO USE
When the task requires you to package a release and validate installation.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Build with the lockfile. Inspect package contents. Install in a temporary prefix and run the published quick start with that binary.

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
