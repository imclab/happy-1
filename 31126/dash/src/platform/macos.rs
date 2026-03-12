use std::process::Command;

/// Check if System Integrity Protection is enabled.
#[allow(dead_code)]
pub fn sip_enabled() -> bool {
    Command::new("csrutil")
        .arg("status")
        .output()
        .map(|o| {
            let stdout = String::from_utf8_lossy(&o.stdout);
            stdout.contains("enabled")
        })
        .unwrap_or(true)
}

/// Flush DNS cache (requires sudo).
#[allow(dead_code)]
pub fn flush_dns() -> anyhow::Result<String> {
    let output = Command::new("sudo")
        .args(["dscacheutil", "-flushcache"])
        .output()?;

    if output.status.success() {
        Ok("DNS cache flushed successfully.".into())
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to flush DNS: {err}")
    }
}

/// Purge inactive memory (requires sudo).
#[allow(dead_code)]
pub fn purge_memory() -> anyhow::Result<String> {
    let output = Command::new("sudo").arg("purge").output()?;

    if output.status.success() {
        Ok("Inactive memory purged.".into())
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to purge: {err}")
    }
}

/// Get current user's UID.
pub fn current_uid() -> u32 {
    unsafe { nix::libc::getuid() }
}

const LAUNCH_AGENT_LABEL: &str = "com.dash.monitor";

/// Path to the LaunchAgent plist.
pub fn launch_agent_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    std::path::PathBuf::from(home)
        .join("Library/LaunchAgents")
        .join(format!("{LAUNCH_AGENT_LABEL}.plist"))
}

/// Register dash as a LaunchAgent (start at login).
pub fn register_launch_agent(port: u16) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let plist_path = launch_agent_path();

    let plist_content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LAUNCH_AGENT_LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
        <string>serve</string>
        <string>--port</string>
        <string>{port}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
    <key>StandardOutPath</key>
    <string>/tmp/dash.stdout.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/dash.stderr.log</string>
    <key>ProcessType</key>
    <string>Background</string>
    <key>LowPriorityBackgroundIO</key>
    <true/>
    <key>Nice</key>
    <integer>10</integer>
</dict>
</plist>
"#,
        exe = exe.display()
    );

    if let Some(parent) = plist_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&plist_path, plist_content)?;

    // Load the agent
    let output = Command::new("launchctl")
        .args(["load", "-w"])
        .arg(&plist_path)
        .output()?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("launchctl load failed: {err}");
    }

    Ok(())
}

/// Unregister dash LaunchAgent.
pub fn unregister_launch_agent() -> anyhow::Result<()> {
    let plist_path = launch_agent_path();

    if plist_path.exists() {
        // Unload first
        let _ = Command::new("launchctl")
            .args(["unload"])
            .arg(&plist_path)
            .output();

        std::fs::remove_file(&plist_path)?;
    }

    Ok(())
}

/// Check if the LaunchAgent is registered.
#[allow(dead_code)]
pub fn is_launch_agent_registered() -> bool {
    launch_agent_path().exists()
}
