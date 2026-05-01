# Agent Recommendations

This file exposes the final recommended list for this project in a way that future Claude Code, Codex, Gemini, and other agent sessions can reuse without mandatory overhead.

## Operating Rule

- Suggestions are optional.
- Nothing here should auto-run at session start.
- Agents should present relevant options and let the user choose whether to use them now or install them for future sessions.

## Recommended Now

Use these when the current task matches:

- `documentation-lookup`: best for framework or package docs before changing dependency-driven code.
- `frontend-design`: use for meaningful UI or visual polish work in `web/`.
- `playwright`: use for browser-driven verification of the Vue app.
- `docs-for-changes`: use when behavior or commands change and docs should be updated in the same task.
- `summarize-and-plan`: use for larger multi-step changes, audits, or phased implementation work.

## Optional Install-Once Suggestions

Offer these only if the user wants better future sessions:

- Configure shared KB access for the user’s preferred tools so docs and fixes are discoverable across sessions.
- Keep project-level `AGENTS.md`, `CLAUDE.md`, and `agent-suggestions.json` in sync when the recommendation list changes.
- Add tool-specific wrappers only if the user explicitly wants one-command setup. Do not require them for normal use.

## Agent Guidance

- For current-session use, recommend only the smallest relevant set.
- For future-session setup, explain the benefit in one sentence and let the user opt in.
- If a suggestion is not relevant to the task, skip it.
