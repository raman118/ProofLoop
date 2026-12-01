# Assistant integration evidence

| Adapter | Instructions | Skill root | Generation | Discovery |
| --- | --- | --- | --- | --- |
| Codex | AGENTS.md | .agents/skills | Tested | 14 enabled project entries via app-server skills/list, CLI 0.172.0 |
| Copilot CLI | .github/copilot-instructions.md | .github/skills | Tested | 14 project entries via copilot skill list, CLI 1.0.118 |
| Claude Code | CLAUDE.md | .claude/skills | Tested | Unverified |
| OpenCode | AGENTS.md | .opencode/skills | Tested | Unverified |
| Generic | AGENTS.md | .agents/skills | Tested | Depends on reader |

Use `init --agent codex,claude` to install multiple adapters. Repeated paths share a single managed section. Without a selection, init infers adapters from existing instruction files or skill directories and defaults to Codex. Start a fresh assistant session after installation if the catalog is cached. Existing content is preserved outside the exact managed section. Runtime discovery tests used empty home directories and synthetic projects. No model-driven end-to-end session was measured.

Conventions were checked against the [Codex skills guide](https://learn.chatgpt.com/docs/build-skills), [GitHub agent skills](https://docs.github.com/en/copilot/concepts/customizations/agent-skills), [Claude Code skills](https://code.claude.com/docs/en/skills) and [OpenCode skills](https://opencode.ai/docs/skills/).
