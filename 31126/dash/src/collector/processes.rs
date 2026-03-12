use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};

use crate::model::process::ProcessInfo;

/// Cached user list — refreshed once at startup, not every tick.
static USERS: std::sync::OnceLock<Users> = std::sync::OnceLock::new();

fn get_users() -> &'static Users {
    USERS.get_or_init(Users::new_with_refreshed_list)
}

pub fn collect(sys: &mut System) -> Vec<ProcessInfo> {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_user(UpdateKind::OnlyIfNotSet),
    );

    let total_mem = sys.total_memory();
    let users = get_users();

    sys.processes()
        .values()
        .map(|p| {
            let pid = p.pid().as_u32();
            let ppid = p.parent().map(|pp| pp.as_u32());
            let name = p.name().to_string_lossy().to_string();
            let command: Vec<String> = p.cmd().iter().map(|s| s.to_string_lossy().to_string()).collect();
            let user = p
                .user_id()
                .and_then(|uid| {
                    users
                        .iter()
                        .find(|u| u.id() == uid)
                        .map(|u| u.name().to_string())
                })
                .unwrap_or_else(|| "?".into());
            let cpu_percent = p.cpu_usage();
            let memory_bytes = p.memory();
            let memory_percent = if total_mem > 0 {
                (memory_bytes as f32 / total_mem as f32) * 100.0
            } else {
                0.0
            };
            let status = format!("{:?}", p.status());
            let start_time = p.start_time();

            ProcessInfo {
                pid,
                ppid,
                name,
                command,
                user,
                cpu_percent,
                memory_bytes,
                memory_percent,
                status,
                start_time,
                disk_read_bytes: 0,
                disk_write_bytes: 0,
            }
        })
        .collect()
}
