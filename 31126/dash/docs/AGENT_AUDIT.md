# Agent Audit

This project includes a manual agent audit surface in the UI and API:

- `GET /api/agents/audit`
- `POST /api/agents/convert`

Design rules:

- Manual only. No background scans, collectors, or startup hooks.
- Read-only by default. Conversion is explicit and user-triggered.
- Prefer shared docs for cross-agent compatibility over tool-specific mutation.
- Keep converters narrow and local. Do not auto-install or auto-enable them.

Current conversions:

- `sync-gemini-md`
  - Creates a repo-root `GEMINI.md` that points at the shared recommendation docs.
- `generate-openai-yaml`
  - Uses the local Codex skill creator script at:
    - `~/.codex/skills/.system/skill-creator/scripts/generate_openai_yaml.py`
  - Generates `agents/openai.yaml` for an existing skill directory.

Why this shape:

- Codex/OpenAI official docs describe skills as progressive-disclosure units with optional `agents/openai.yaml` metadata.
- Codex project-scoped config loads only for trusted projects, which avoids forcing extra work in unrelated sessions.
- Claude Code official docs emphasize project memory, slash commands, hooks, and MCP as explicit project/user configuration surfaces rather than hidden system mutation.
- Gemini CLI docs describe project memory and project-level commands/extensions as explicit repo content, not something that should be silently installed across tools.

Practical result:

- Shared recommendations stay available to future Claude Code, Codex, Gemini, and other agent sessions.
- The audit can inspect likely conflicts, unused tool surfaces, and available converters without adding default runtime cost.
- Conversions remain safe and reversible because they are repo-local or skill-local writes only.

Primary sources reviewed:

- OpenAI Codex skills:
  - `https://developers.openai.com/codex/skills/`
- OpenAI Codex configuration reference:
  - `https://developers.openai.com/codex/config-reference/`
- Anthropic Claude Code overview:
  - `https://docs.anthropic.com/en/docs/claude-code/overview`
- Anthropic Claude Code settings:
  - `https://docs.anthropic.com/en/docs/claude-code/settings`
- Anthropic Claude Code slash commands:
  - `https://docs.anthropic.com/en/docs/claude-code/slash-commands`
- Anthropic Claude Code hooks:
  - `https://docs.anthropic.com/en/docs/claude-code/hooks`
- Anthropic Claude Code MCP:
  - `https://docs.anthropic.com/en/docs/claude-code/mcp`
- Gemini CLI repository:
  - `https://github.com/google-gemini/gemini-cli`
- Gemini CLI memory docs:
  - `https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/configuration.md`
- Gemini CLI custom commands:
  - `https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/commands.md`
- Gemini CLI extensions:
  - `https://github.com/google-gemini/gemini-cli/blob/main/docs/extension.md`
