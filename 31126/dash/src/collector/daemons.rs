use crate::model::daemon::{DaemonInfo, DaemonSource, DaemonState};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn collect() -> Vec<DaemonInfo> {
    let home = dirs_path();
    let dirs: Vec<(PathBuf, DaemonSource)> = vec![
        ("/System/Library/LaunchDaemons".into(), DaemonSource::SystemDaemon),
        ("/Library/LaunchDaemons".into(), DaemonSource::LibraryDaemon),
        (home.join("Library/LaunchDaemons"), DaemonSource::UserDaemon),
        ("/System/Library/LaunchAgents".into(), DaemonSource::SystemAgent),
        ("/Library/LaunchAgents".into(), DaemonSource::LibraryAgent),
        (home.join("Library/LaunchAgents"), DaemonSource::UserAgent),
    ];

    let loaded = get_loaded_services();

    let mut results = Vec::new();
    for (dir, source) in &dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "plist") {
                    if let Some(info) = parse_plist(&path, source.clone(), &loaded) {
                        results.push(info);
                    }
                }
            }
        }
    }

    results.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    results
}

fn parse_plist(
    path: &Path,
    source: DaemonSource,
    loaded: &HashMap<String, (Option<u32>, Option<i32>)>,
) -> Option<DaemonInfo> {
    let val: plist::Dictionary = plist::from_file(path).ok()?;

    let label = val.get("Label")?.as_string()?.to_owned();
    let program = val.get("Program").and_then(|v| v.as_string()).map(|s| s.to_owned());
    let program_arguments = val.get("ProgramArguments").and_then(|v| {
        v.as_array().map(|arr| {
            arr.iter()
                .filter_map(|a| a.as_string().map(|s| s.to_owned()))
                .collect()
        })
    });
    let run_at_load = val
        .get("RunAtLoad")
        .and_then(|v| v.as_boolean())
        .unwrap_or(false);
    let plist_disabled = val
        .get("Disabled")
        .and_then(|v| v.as_boolean())
        .unwrap_or(false);

    let (running_pid, exit_status) = loaded.get(&label).cloned().unwrap_or((None, None));

    let is_loaded = loaded.contains_key(&label);
    let state = if running_pid.is_some() {
        DaemonState::Running
    } else if plist_disabled {
        DaemonState::Disabled
    } else if is_loaded {
        DaemonState::Loaded
    } else {
        DaemonState::NotLoaded
    };

    let sip_protected = source.is_system();

    Some(DaemonInfo {
        label,
        source,
        plist_path: path.to_owned(),
        program,
        program_arguments,
        run_at_load,
        disabled: plist_disabled,
        running_pid,
        exit_status,
        state,
        sip_protected,
    })
}

fn get_loaded_services() -> HashMap<String, (Option<u32>, Option<i32>)> {
    let mut map = HashMap::new();
    let output = std::process::Command::new("launchctl")
        .arg("list")
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines().skip(1) {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                let pid = parts[0].trim().parse::<u32>().ok();
                let status = parts[1].trim().parse::<i32>().ok();
                let label = parts[2].trim().to_owned();
                if !label.is_empty() {
                    map.insert(label, (pid, status));
                }
            }
        }
    }
    map
}

fn dirs_path() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}
