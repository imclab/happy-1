use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;

use crate::action::{DaemonDomain, KillSignal};
use crate::platform::macos;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/stats", get(get_stats))
        .route("/processes", get(get_processes))
        .route("/daemons", get(get_daemons))
        .route("/network", get(get_network))
        .route("/login-items", get(get_login_items))
        .route("/kill", post(kill_process))
        .route("/daemon", post(daemon_action))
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
