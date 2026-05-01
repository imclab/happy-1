# GEMINI.md

This project uses a passive, zero-overhead cross-agent recommendation pattern.

Read in this order:
1. `AGENTS.md`
2. `docs/AGENT_RECOMMENDATIONS.md`
3. `agent-suggestions.json`

Rules:
- Do not auto-install, auto-run, or auto-enable tools from these files.
- Surface suggestions only when they are relevant to the current task.
- If the user asks for future-session setup, offer install-once options explicitly.
- Keep Gemini-specific commands, extensions, and settings manual and opt-in.
