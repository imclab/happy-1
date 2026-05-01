# CLAUDE.md

Use this file as the Claude Code entrypoint for optional tooling guidance in this repo.

## Read Order

1. `AGENTS.md`
2. `docs/AGENT_RECOMMENDATIONS.md`
3. `agent-suggestions.json` if a structured list is useful

## Rule

- Present suggestions to the user as optional choices.
- Do not add startup overhead by auto-running installers, scans, or background setup.
- Only recommend future-session installs when the current task would clearly benefit from them.
