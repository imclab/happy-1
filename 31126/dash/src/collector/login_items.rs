use crate::model::login_item::{LoginItem, LoginItemType};
use std::path::PathBuf;

pub fn collect() -> Vec<LoginItem> {
    let mut items = Vec::new();

    // User LaunchAgents (~/Library/LaunchAgents)
    let home = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"));

    let user_agents = home.join("Library/LaunchAgents");
    match std::fs::read_dir(&user_agents) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "plist") {
                    match parse_login_agent(&path) {
                        Some(item) => items.push(item),
                        None => tracing::warn!("failed to parse LaunchAgent: {}", path.display()),
                    }
                }
            }
            tracing::debug!("found {} user LaunchAgents", items.len());
        }
        Err(e) => tracing::warn!("cannot read {}: {}", user_agents.display(), e),
    }

    // SMAppService / Background Task Management items via `sfltool dumpbtm`
    // DISABLED: sfltool requires admin privileges and triggers repeated macOS
    // permission dialogs every 60s. The LaunchAgent plist scan above provides
    // sufficient login-item coverage without the auth prompt.
    tracing::debug!("sfltool dumpbtm collection disabled (causes permission prompts)");

    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

fn parse_login_agent(path: &std::path::Path) -> Option<LoginItem> {
    let val: plist::Dictionary = plist::from_file(path).ok()?;

    // Use Label key if present, otherwise derive from filename
    let label = val
        .get("Label")
        .and_then(|v| v.as_string())
        .map(|s| s.to_owned())
        .or_else(|| {
            path.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
        })?;

    let disabled = val
        .get("Disabled")
        .and_then(|v| v.as_boolean())
        .unwrap_or(false);

    Some(LoginItem {
        name: label,
        item_type: LoginItemType::LaunchAgent,
        enabled: !disabled,
        path: Some(path.to_owned()),
    })
}

#[allow(dead_code)]
fn parse_btm_output(output: &str, items: &mut Vec<LoginItem>) {
    // sfltool dumpbtm output format (actual macOS output):
    //   #N:
    //                Name: SomeApp
    //                Type: legacy daemon (0x10010)
    //         Disposition: [enabled, allowed, visible, notified] (0xb)
    //                 URL: file:///path/to/file.plist
    //     Executable Path: /path/to/binary

    let mut current_name: Option<String> = None;
    let mut current_type = LoginItemType::Application;
    let mut current_enabled = true;
    let mut current_path: Option<PathBuf> = None;

    for line in output.lines() {
        let trimmed = line.trim();

        // New item marker: "#N:" (e.g. "#1:", "#2:")
        if trimmed.starts_with('#') && trimmed.ends_with(':') && trimmed.len() <= 6 {
            // Flush previous
            if let Some(name) = current_name.take() {
                if name != "(null)" {
                    items.push(LoginItem {
                        name,
                        item_type: current_type.clone(),
                        enabled: current_enabled,
                        path: current_path.take(),
                    });
                }
            }
            current_type = LoginItemType::Application;
            current_enabled = true;
            current_path = None;
            continue;
        }

        if let Some(val) = trimmed.strip_prefix("Name:") {
            let name = val.trim();
            if !name.is_empty() {
                current_name = Some(name.to_owned());
            }
        } else if let Some(val) = trimmed.strip_prefix("Type:") {
            let val = val.trim().to_lowercase();
            if val.contains("agent") || val.contains("daemon") {
                current_type = LoginItemType::LaunchAgent;
            } else if val.contains("login item") || val.contains("app") {
                current_type = LoginItemType::Application;
            } else {
                current_type = LoginItemType::BackgroundTask;
            }
        } else if let Some(val) = trimmed.strip_prefix("Disposition:") {
            // Format: [enabled, allowed, visible, notified] (0xb)
            let val = val.trim().to_lowercase();
            current_enabled = val.contains("enabled");
        } else if let Some(val) = trimmed.strip_prefix("URL:") {
            let url = val.trim();
            if url != "(null)" {
                // Strip file:// prefix
                let path = url.strip_prefix("file://").unwrap_or(url);
                if !path.is_empty() {
                    current_path = Some(PathBuf::from(path));
                }
            }
        } else if let Some(val) = trimmed.strip_prefix("Executable Path:") {
            // Use executable path as fallback if URL wasn't set
            if current_path.is_none() {
                let p = val.trim();
                if !p.is_empty() {
                    current_path = Some(PathBuf::from(p));
                }
            }
        }
    }

    // Flush last
    if let Some(name) = current_name {
        if name != "(null)" {
            items.push(LoginItem {
                name,
                item_type: current_type,
                enabled: current_enabled,
                path: current_path,
            });
        }
    }
}
