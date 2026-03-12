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
