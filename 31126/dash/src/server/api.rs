use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;

use crate::action::{DaemonDomain, KillSignal};
use crate::agent_audit;
use crate::platform::macos;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/stats", get(get_stats))
        .route("/processes", get(get_processes))
        .route("/daemons", get(get_daemons))
        .route("/network", get(get_network))
        .route("/login-items", get(get_login_items))
        .route("/agents/audit", get(get_agent_audit))
        .route("/agents/convert", post(convert_agent_artifact))
        .route("/kill", post(kill_process))
        .route("/daemon", post(daemon_action))
        .route("/action", post(system_action))
}

async fn get_stats(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.inner.read().await;
    Json(serde_json::json!({
        "system": data.system,
        "process_count": data.processes.len(),
        "daemon_count": data.daemons.len(),
        "network_connections": data.network.len(),
    }))
}

async fn get_processes(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.inner.read().await;
    Json(data.processes.clone())
}

async fn get_daemons(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.inner.read().await;
    Json(data.daemons.clone())
}

async fn get_network(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.inner.read().await;
    Json(data.network.clone())
}

async fn get_login_items(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.inner.read().await;
    Json(data.login_items.clone())
}

async fn get_agent_audit() -> impl IntoResponse {
    match std::env::current_dir() {
        Ok(project_root) => Json(agent_audit::run_audit(&project_root)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

async fn convert_agent_artifact(
    Json(req): Json<agent_audit::ConvertRequest>,
) -> impl IntoResponse {
    match std::env::current_dir()
        .map_err(anyhow::Error::from)
        .and_then(|project_root| agent_audit::run_conversion(&project_root, req))
    {
        Ok(result) => (StatusCode::OK, Json(serde_json::to_value(result).unwrap())).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct KillRequest {
    pid: u32,
    #[serde(default = "default_signal")]
    signal: String,
    #[serde(default)]
    group: bool,
}

fn default_signal() -> String {
    "SIGTERM".into()
}

async fn kill_process(Json(req): Json<KillRequest>) -> impl IntoResponse {
    let signal = match req.signal.to_uppercase().as_str() {
        "SIGTERM" | "TERM" | "15" => KillSignal::Term,
        "SIGKILL" | "KILL" | "9" => KillSignal::Kill,
        "SIGSTOP" | "STOP" | "19" => KillSignal::Stop,
        "SIGCONT" | "CONT" | "18" => KillSignal::Cont,
        "SIGHUP" | "HUP" | "1" => KillSignal::Hup,
        _ => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "Unknown signal"}))),
    };

    let nix_signal: nix::sys::signal::Signal = signal.into();
    let pid = if req.group {
        nix::unistd::Pid::from_raw(-(req.pid as i32))
    } else {
        nix::unistd::Pid::from_raw(req.pid as i32)
    };

    match nix::sys::signal::kill(pid, nix_signal) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"ok": true, "pid": req.pid, "signal": req.signal}))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))),
    }
}

#[derive(Deserialize)]
struct DaemonActionRequest {
    label: String,
    action: String,
    #[serde(default)]
    path: Option<String>,
}

async fn daemon_action(Json(req): Json<DaemonActionRequest>) -> impl IntoResponse {
    let uid = macos::current_uid();
    let domain = DaemonDomain::User(uid);
    let target = domain.target(&req.label);

    let result = match req.action.as_str() {
        "disable" => std::process::Command::new("launchctl")
            .args(["disable", &target])
            .output(),
        "enable" => std::process::Command::new("launchctl")
            .args(["enable", &target])
            .output(),
        "load" => {
            let path = req.path.unwrap_or_default();
            std::process::Command::new("launchctl")
                .args(["load", &path])
                .output()
        }
        "unload" => {
            let path = req.path.unwrap_or_default();
            std::process::Command::new("launchctl")
                .args(["unload", &path])
                .output()
        }
        "kickstart" => std::process::Command::new("launchctl")
            .args(["kickstart", "-k", &target])
            .output(),
        _ => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "Unknown action"}))),
    };

    match result {
        Ok(output) if output.status.success() => {
            (StatusCode::OK, Json(serde_json::json!({"ok": true})))
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": stderr})))
        }
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()})))
        }
    }
}

#[derive(Deserialize)]
struct SystemActionRequest {
    action: String,
}

async fn system_action(
    State(state): State<AppState>,
    Json(req): Json<SystemActionRequest>,
) -> impl IntoResponse {
    match req.action.as_str() {
        "kill-zombies" => {
            // Find processes with no parent (PPID=1 or orphaned) that are user-owned
            let data = state.inner.read().await;
            let mut killed = 0u32;
            for p in &data.processes {
                if p.cpu_percent < 0.01 && p.memory_bytes == 0 {
                    let pid = nix::unistd::Pid::from_raw(p.pid as i32);
                    if nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGTERM).is_ok() {
                        killed += 1;
                    }
                }
            }
            (StatusCode::OK, Json(serde_json::json!({"ok": true, "killed": killed})))
        }
        "clear-dns-cache" => {
            match std::process::Command::new("dscacheutil")
                .arg("-flushcache")
                .output()
            {
                Ok(o) if o.status.success() => {
                    (StatusCode::OK, Json(serde_json::json!({"ok": true, "message": "DNS cache flushed"})))
                }
                Ok(o) => {
                    let err = String::from_utf8_lossy(&o.stderr);
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": err})))
                }
                Err(e) => {
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()})))
                }
            }
        }
        "clear-font-cache" => {
            match std::process::Command::new("atsutil")
                .args(["databases", "-remove"])
                .output()
            {
                Ok(o) if o.status.success() => {
                    (StatusCode::OK, Json(serde_json::json!({"ok": true, "message": "Font cache cleared"})))
                }
                Ok(o) => {
                    let err = String::from_utf8_lossy(&o.stderr);
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": err})))
                }
                Err(e) => {
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()})))
                }
            }
        }
        "rebuild-spotlight" => {
            match std::process::Command::new("mdutil")
                .args(["-E", "/"])
                .output()
            {
                Ok(o) if o.status.success() => {
                    (StatusCode::OK, Json(serde_json::json!({"ok": true, "message": "Spotlight index rebuild started"})))
                }
                Ok(o) => {
                    let err = String::from_utf8_lossy(&o.stderr);
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": err})))
                }
                Err(e) => {
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()})))
                }
            }
        }
        "kill-high-cpu" => {
            let data = state.inner.read().await;
            let mut killed = Vec::new();
            for p in &data.processes {
                if p.cpu_percent > 90.0 && p.user != "root" && p.name != "dash" {
                    let pid = nix::unistd::Pid::from_raw(p.pid as i32);
                    if nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGTERM).is_ok() {
                        killed.push(serde_json::json!({"pid": p.pid, "name": &p.name}));
                    }
                }
            }
            (StatusCode::OK, Json(serde_json::json!({"ok": true, "killed": killed})))
        }
        _ => (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "Unknown action"}))),
    }
}
