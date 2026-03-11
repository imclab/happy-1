use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

use crate::model::daemon::DaemonInfo;
use crate::model::login_item::LoginItem;
use crate::model::network::ProcessTraffic;
use crate::model::process::ProcessInfo;
use crate::model::system_stats::SystemStats;

/// Inner mutable data written by collectors, read by API/WebSocket handlers.
#[derive(Debug, Clone, Default)]
pub struct InnerState {
    pub processes: Vec<ProcessInfo>,
    pub system: SystemStats,
    pub daemons: Vec<DaemonInfo>,
    pub login_items: Vec<LoginItem>,
    pub network: Vec<ProcessTraffic>,
}

/// Shared application state — cloneable handle for collectors and handlers.
#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<RwLock<InnerState>>,
    pub broadcast_tx: broadcast::Sender<WsMessage>,
}

impl AppState {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(64);
        Self {
            inner: Arc::new(RwLock::new(InnerState::default())),
            broadcast_tx,
        }
    }
}

/// Messages broadcast to all WebSocket clients.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    Processes(Vec<ProcessInfo>),
    System(Box<SystemStats>),
    Daemons(Vec<DaemonInfo>),
    LoginItems(Vec<LoginItem>),
    Network(Vec<ProcessTraffic>),
}
