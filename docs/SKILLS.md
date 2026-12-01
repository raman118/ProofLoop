# Selecting engineering skills

Start with `proofloop skills list` and use `proofloop skills show debugging` to inspect a single playbook. Suggestions tokenize the query, discard short tokens and print each candidate whose name or description contains a remaining token. Multiple matches remain visible. With no matches the primary workflow is the fallback. The assistant can select a skill semantically from the listed descriptions.

Canonical skill files live under .agents/skills in the ProofLoop source tree and ship inside the executable. Adapters render that same content at installation. Built-in metadata uses a restricted frontmatter layout with name and description. Changelogs and proof procedures stay in the selected playbook. See the [Agent Skills specification](https://agentskills.io/specification).
