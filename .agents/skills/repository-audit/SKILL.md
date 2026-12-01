---
name: repository-audit
description: Inspect repository tools and existing conventions.
---

## PURPOSE
Inspect repository tools and existing conventions.

## WHEN TO USE
When the task requires you to inspect repository tools and existing conventions.

## INPUTS
Task criteria, affected files and prior check results.

## PLAYBOOK
Read manifests and repository instructions. Inventory dirty paths. Trace the public entry point to its nearest existing test.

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
