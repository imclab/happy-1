use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct AgentAuditReport {
    pub scanned_at_epoch_ms: u128,
    pub project_root: String,
    pub manual_only: bool,
    pub startup_overhead: &'static str,
    pub summary: AuditSummary,
    pub agents: Vec<AgentCoverage>,
    pub artifacts: Vec<AuditArtifact>,
    pub converters: Vec<ConverterTool>,
    pub findings: Vec<AuditFinding>,
    pub best_practices: Vec<String>,
    pub supported_actions: Vec<ConversionAction>,
}

#[derive(Debug, Serialize)]
pub struct AuditSummary {
    pub detected_agents: usize,
    pub compatible_agents: usize,
    pub artifact_count: usize,
    pub converter_count: usize,
}

#[derive(Debug, Serialize)]
pub struct AgentCoverage {
    pub agent: &'static str,
    pub compatible: bool,
    pub compatibility_scope: &'static str,
    pub startup_behavior: &'static str,
    pub instruction_files: Vec<String>,
    pub config_files: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct AuditArtifact {
    pub label: String,
    pub path: String,
    pub exists: bool,
    pub scope: &'static str,
    pub load_mode: &'static str,
    pub overhead: &'static str,
    pub agents: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct ConverterTool {
    pub id: &'static str,
    pub label: &'static str,
    pub path: String,
    pub available: bool,
    pub mode: &'static str,
    pub converts_for: Vec<&'static str>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct AuditFinding {
    pub severity: &'static str,
    pub title: String,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct ConversionAction {
    pub id: &'static str,
    pub label: &'static str,
    pub available: bool,
    pub destructive: bool,
    pub detail: String,
}

#[derive(Debug, Deserialize)]
pub struct ConvertRequest {
    pub action: String,
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default)]
    pub skill_path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConvertResult {
    pub action: String,
    pub ok: bool,
    pub path: Option<String>,
    pub message: String,
}

pub fn run_audit(project_root: &Path) -> AgentAuditReport {
    let home = dirs::home_dir();
    let gemini_md = project_root.join("GEMINI.md");
    let claude_md = project_root.join("CLAUDE.md");
    let agents_md = project_root.join("AGENTS.md");
    let recommendations = project_root.join("docs/AGENT_RECOMMENDATIONS.md");
    let suggestions_json = project_root.join("agent-suggestions.json");
    let project_codex_config = project_root.join(".codex/config.toml");
    let project_agents_skills = project_root.join(".agents/skills");
    let project_claude_dir = project_root.join(".claude");
    let project_gemini_dir = project_root.join(".gemini");

    let codex_skill_converter = home
        .as_ref()
        .map(|dir| dir.join(".codex/skills/.system/skill-creator/scripts/generate_openai_yaml.py"));
    let codex_skill_init = home
        .as_ref()
        .map(|dir| dir.join(".codex/skills/.system/skill-creator/scripts/init_skill.py"));

    let mut artifacts = vec![
        artifact("AGENTS.md", &agents_md, "project", "autoload", "none", vec!["Codex", "Other"]),
        artifact("CLAUDE.md", &claude_md, "project", "autoload", "none", vec!["Claude Code"]),
        artifact("GEMINI.md", &gemini_md, "project", "autoload", "none", vec!["Gemini"]),
        artifact(
            "Recommendation doc",
            &recommendations,
            "project",
            "manual-reference",
            "none",
            vec!["Claude Code", "Codex", "Gemini", "Other"],
        ),
        artifact(
            "Machine-readable suggestions",
            &suggestions_json,
            "project",
            "manual-reference",
            "none",
            vec!["Claude Code", "Codex", "Gemini", "Other"],
        ),
        artifact(
            "Codex project config",
            &project_codex_config,
            "project",
            "trusted-project",
            "low",
            vec!["Codex"],
        ),
        artifact(
            "Repo skills",
            &project_agents_skills,
            "project",
            "discoverable",
            "low",
            vec!["Codex"],
        ),
        artifact(
            "Claude project directory",
            &project_claude_dir,
            "project",
            "tool-dependent",
            "unknown",
            vec!["Claude Code"],
        ),
        artifact(
            "Gemini project directory",
            &project_gemini_dir,
            "project",
            "tool-dependent",
            "unknown",
            vec!["Gemini"],
        ),
    ];

    if let Some(home_dir) = &home {
        artifacts.extend([
            artifact(
                "User Codex config",
                &home_dir.join(".codex/config.toml"),
                "user",
                "autoload",
                "low",
                vec!["Codex"],
            ),
            artifact(
                "User Codex skills",
                &home_dir.join(".agents/skills"),
                "user",
                "discoverable",
                "low",
                vec!["Codex", "Other"],
            ),
            artifact(
                "User Claude directory",
                &home_dir.join(".claude"),
                "user",
                "tool-dependent",
                "unknown",
                vec!["Claude Code"],
            ),
            artifact(
                "User Gemini directory",
                &home_dir.join(".gemini"),
                "user",
                "tool-dependent",
                "unknown",
                vec!["Gemini"],
            ),
        ]);
    }

    let converters = vec![
        converter(
            "openai-yaml-generator",
            "Codex OpenAI YAML Generator",
            codex_skill_converter.as_deref(),
            "manual",
            vec!["Codex"],
            vec![
                "Generates agents/openai.yaml from an existing SKILL.md.".into(),
                "Safe for manual use because it writes only inside the chosen skill directory.".into(),
            ],
        ),
        converter(
            "skill-init",
            "Codex Skill Initializer",
            codex_skill_init.as_deref(),
            "manual",
            vec!["Codex"],
            vec![
                "Bootstraps skill structure for Codex/OpenAI skill folders.".into(),
                "Useful as a conversion starting point, not a universal multi-agent converter.".into(),
            ],
        ),
    ];

    let agents = vec![
        agent_coverage(
            "Claude Code",
            claude_md.exists(),
            if claude_md.exists() { "project-ready" } else { "partial" },
            "autoload",
            collect_existing(vec![&claude_md, &recommendations]),
            collect_existing(vec![&project_claude_dir]),
            vec![
                "Best practice is a repo-level CLAUDE.md plus optional project-specific command/config files.".into(),
                "Keep tool-specific hooks optional to avoid forcing startup work in unrelated sessions.".into(),
            ],
        ),
        agent_coverage(
            "Codex",
            agents_md.exists(),
            if agents_md.exists() { "project-ready" } else { "partial" },
            "autoload or trusted-project",
            collect_existing(vec![&agents_md, &recommendations]),
            collect_existing(vec![&project_codex_config, &project_agents_skills]),
            vec![
                "AGENTS.md and project-scoped .codex/config.toml are compatible with zero runtime overhead when kept passive.".into(),
                "Skills should stay focused and use progressive disclosure instead of eager loading.".into(),
            ],
        ),
        agent_coverage(
            "Gemini",
            gemini_md.exists(),
            if gemini_md.exists() { "project-ready" } else { "missing-project-file" },
            "autoload",
            collect_existing(vec![&gemini_md, &recommendations]),
            collect_existing(vec![&project_gemini_dir]),
            vec![
                "Project memory should stay concise and point at shared docs instead of duplicating heavy instructions.".into(),
                "Manual commands/extensions are preferable to always-on background tooling.".into(),
            ],
        ),
        agent_coverage(
            "Other",
            agents_md.exists() || suggestions_json.exists(),
            "shared-docs",
            "manual-reference",
            collect_existing(vec![&agents_md, &recommendations, &suggestions_json]),
            Vec::new(),
            vec![
                "Shared docs and a small JSON manifest are the lowest-risk cross-agent compatibility surface.".into(),
                "Avoid writing vendor-specific files unless the target tool is confirmed to support them.".into(),
            ],
        ),
    ];

    let mut findings = Vec::new();
    if !gemini_md.exists() {
        findings.push(AuditFinding {
            severity: "medium",
            title: "Gemini project memory file is missing".into(),
            detail: "Gemini compatibility is incomplete until a repo-root GEMINI.md exists. This is fixable without adding background overhead.".into(),
        });
    }
    if !project_agents_skills.exists() {
        findings.push(AuditFinding {
            severity: "low",
            title: "No repo-local skills directory detected".into(),
            detail: "That is fine for now. It only becomes a gap if you want reusable project skills rather than passive instructions.".into(),
        });
    }
    if !converters.iter().any(|converter| converter.available) {
        findings.push(AuditFinding {
            severity: "medium",
            title: "No local converter tooling detected".into(),
            detail: "OpenAI/Codex skill metadata conversion will remain manual until a compatible generator is installed.".into(),
        });
    }
    findings.push(AuditFinding {
        severity: "info",
        title: "Audit is manual only".into(),
        detail: "No collectors, daemons, login items, or autostart hooks were added. The feature runs only when the user opens the Agents tab or calls the API.".into(),
    });

    let best_practices = vec![
        "Prefer repo-root instruction files and trusted project configs over shell profile hacks or always-on daemons.".into(),
        "Use passive docs plus manual setup prompts so unrelated sessions pay zero startup cost.".into(),
        "Keep skill metadata and tool dependencies narrowly scoped; do not auto-install converters or MCP servers.".into(),
        "Treat cross-agent conversion as an explicit write action with previewable output.".into(),
    ];

    let supported_actions = vec![
        ConversionAction {
            id: "sync-gemini-md",
            label: "Create GEMINI.md",
            available: true,
            destructive: false,
            detail: "Creates a repo-root Gemini instruction file that points at the shared recommendation docs.".into(),
        },
        ConversionAction {
            id: "generate-openai-yaml",
            label: "Generate agents/openai.yaml",
            available: converters.iter().any(|converter| converter.id == "openai-yaml-generator" && converter.available),
            destructive: false,
            detail: "Runs the local Codex skill converter for a chosen skill directory. Existing files are preserved unless overwrite is enabled.".into(),
        },
    ];

    AgentAuditReport {
        scanned_at_epoch_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
        project_root: project_root.display().to_string(),
        manual_only: true,
        startup_overhead: "none",
        summary: AuditSummary {
            detected_agents: agents.iter().filter(|agent| agent.compatible).count(),
            compatible_agents: agents.iter().filter(|agent| agent.compatible).count(),
            artifact_count: artifacts.len(),
            converter_count: converters.iter().filter(|converter| converter.available).count(),
        },
        agents,
        artifacts,
        converters,
        findings,
        best_practices,
        supported_actions,
    }
}

pub fn run_conversion(project_root: &Path, req: ConvertRequest) -> Result<ConvertResult> {
    match req.action.as_str() {
        "sync-gemini-md" => sync_gemini_md(project_root, req.overwrite),
        "generate-openai-yaml" => generate_openai_yaml(req.skill_path, req.overwrite),
        other => bail!("Unknown conversion action: {other}"),
    }
}

fn sync_gemini_md(project_root: &Path, overwrite: bool) -> Result<ConvertResult> {
    let path = project_root.join("GEMINI.md");
    if path.exists() && !overwrite {
        bail!("GEMINI.md already exists. Re-run with overwrite enabled to replace it.");
    }

    fs::write(&path, gemini_md_template())?;

    Ok(ConvertResult {
        action: "sync-gemini-md".into(),
        ok: true,
        path: Some(path.display().to_string()),
        message: "Created GEMINI.md with passive links to the shared recommendation files.".into(),
    })
}

fn generate_openai_yaml(skill_path: Option<String>, overwrite: bool) -> Result<ConvertResult> {
    let skill_path = skill_path.ok_or_else(|| anyhow!("skill_path is required for generate-openai-yaml"))?;
    let skill_dir = PathBuf::from(&skill_path);
    if !skill_dir.exists() {
        bail!("Skill directory does not exist: {}", skill_dir.display());
    }

    let output_path = skill_dir.join("agents/openai.yaml");
    if output_path.exists() && !overwrite {
        bail!("agents/openai.yaml already exists. Re-run with overwrite enabled to replace it.");
    }

    let generator = dirs::home_dir()
        .map(|home| home.join(".codex/skills/.system/skill-creator/scripts/generate_openai_yaml.py"))
        .ok_or_else(|| anyhow!("Unable to resolve the home directory for the converter"))?;

    if !generator.exists() {
        bail!("Local OpenAI YAML generator not found at {}", generator.display());
    }

    let output = Command::new("python3")
        .arg(&generator)
        .arg(&skill_dir)
        .output()
        .with_context(|| format!("Failed to run {}", generator.display()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        bail!(
            "Converter failed: {}{}{}",
            stdout.trim(),
            if !stdout.trim().is_empty() && !stderr.trim().is_empty() { " | " } else { "" },
            stderr.trim()
        );
    }

    Ok(ConvertResult {
        action: "generate-openai-yaml".into(),
        ok: true,
        path: Some(output_path.display().to_string()),
        message: "Generated agents/openai.yaml for the selected skill directory.".into(),
    })
}

fn gemini_md_template() -> &'static str {
    r#"# GEMINI.md

This project uses a passive, zero-overhead cross-agent recommendation pattern.

Read in this order:
1. `AGENTS.md`
2. `docs/AGENT_RECOMMENDATIONS.md`
3. `agent-suggestions.json`

Rules:
- Do not auto-install, auto-run, or auto-enable tools from these files.
- Surface suggestions only when they are relevant to the current task.
- If the user asks for future-session setup, offer install-once options explicitly.
- Keep any Gemini-specific commands, extensions, or settings manual and opt-in.
"#
}

fn artifact(
    label: &str,
    path: &Path,
    scope: &'static str,
    load_mode: &'static str,
    overhead: &'static str,
    agents: Vec<&'static str>,
) -> AuditArtifact {
    AuditArtifact {
        label: label.into(),
        path: path.display().to_string(),
        exists: path.exists(),
        scope,
        load_mode,
        overhead,
        agents,
    }
}

fn converter(
    id: &'static str,
    label: &'static str,
    path: Option<&Path>,
    mode: &'static str,
    converts_for: Vec<&'static str>,
    notes: Vec<String>,
) -> ConverterTool {
    let (path_string, available) = match path {
        Some(path) => (path.display().to_string(), path.exists()),
        None => ("unavailable".into(), false),
    };

    ConverterTool {
        id,
        label,
        path: path_string,
        available,
        mode,
        converts_for,
        notes,
    }
}

fn agent_coverage(
    agent: &'static str,
    compatible: bool,
    compatibility_scope: &'static str,
    startup_behavior: &'static str,
    instruction_files: Vec<String>,
    config_files: Vec<String>,
    notes: Vec<String>,
) -> AgentCoverage {
    AgentCoverage {
        agent,
        compatible,
        compatibility_scope,
        startup_behavior,
        instruction_files,
        config_files,
        notes,
    }
}

fn collect_existing(paths: Vec<&Path>) -> Vec<String> {
    paths.into_iter()
        .filter(|path| path.exists())
        .map(|path| path.display().to_string())
        .collect()
}
