# AGENTS.md

This repo exposes optional agent recommendations for Claude Code, Codex, Gemini, and similar tools without adding any required startup work.

## Zero-Overhead Rule

- Do not auto-run setup, scans, installs, or migrations just because these files exist.
- Treat the recommendation files as passive suggestions for the user to accept or ignore.
- Read them only when the task benefits from tool selection, setup guidance, docs lookup, UI validation, or cross-session reuse.

## Recommendation Sources

- Human-readable list: `docs/AGENT_RECOMMENDATIONS.md`
- Machine-readable list: `agent-suggestions.json`
- Claude-specific entrypoint: `CLAUDE.md`

## Usage Model

- Current session: surface the relevant suggestions and let the user choose.
- Future sessions: offer the install-once suggestions if the user wants persistent setup.
- No suggestion in this repo is mandatory unless the user explicitly asks for it.

## Project Notes

- Stack: Rust backend, Vue 3 + Vite frontend, optional watcher tooling in `watcher/`
- Prefer minimal reversible changes.
- Verify with targeted checks that match the files changed.
