use std::process::Command;

use crate::model::system_stats::BatteryStats;

/// Collect battery info from ioreg (no sudo required).
pub fn collect_battery() -> Option<BatteryStats> {
    let output = Command::new("ioreg")
        .args(["-r", "-c", "AppleSmartBattery", "-d", "1"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    if text.is_empty() || !text.contains("AppleSmartBattery") {
        return None;
    }

    fn parse_int(text: &str, key: &str) -> Option<i64> {
        let pattern = format!("\"{}\"", key);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with(&pattern) {
                if let Some(val_str) = trimmed.split('=').nth(1) {
                    return val_str.trim().parse::<i64>().ok();
                }
            }
        }
        None
    }

    fn parse_yes_no(text: &str, key: &str) -> Option<bool> {
        let pattern = format!("\"{}\"", key);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with(&pattern) {
                if let Some(val_str) = trimmed.split('=').nth(1) {
                    return match val_str.trim() {
                        "Yes" => Some(true),
                        "No" => Some(false),
                        _ => None,
                    };
                }
            }
        }
        None
    }

    let percent = parse_int(&text, "CurrentCapacity").unwrap_or(0) as u8;
    let charging = parse_yes_no(&text, "IsCharging").unwrap_or(false);
    let external = parse_yes_no(&text, "ExternalConnected").unwrap_or(false);
    let cycle_count = parse_int(&text, "CycleCount").unwrap_or(0) as u32;
    let time_remaining = parse_int(&text, "TimeRemaining").map(|v| v as i32);
    let amperage = parse_int(&text, "Amperage").map(|v| v as i32);
    let voltage = parse_int(&text, "AppleRawBatteryVoltage").map(|v| v as u32);
    let max_capacity = parse_int(&text, "MaxCapacity").map(|v| v as u8);
    let temperature = parse_int(&text, "Temperature").map(|v| v as f32 / 100.0);

    let power_source = if external {
        "AC Power".to_string()
    } else {
        "Battery".to_string()
    };

    let health = if max_capacity.unwrap_or(100) >= 80 {
        "Normal".to_string()
    } else {
        "Service Recommended".to_string()
    };

    Some(BatteryStats {
        percent,
        charging,
        power_source,
        cycle_count,
        health,
        time_remaining_mins: time_remaining,
        temperature_c: temperature,
        amperage_ma: amperage,
        voltage_mv: voltage,
        max_capacity_pct: max_capacity,
    })
}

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
