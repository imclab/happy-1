use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize)]
pub struct DaemonInfo {
    pub label: String,
    pub source: DaemonSource,
    pub plist_path: PathBuf,
    pub program: Option<String>,
    pub program_arguments: Option<Vec<String>>,
    pub run_at_load: bool,
    pub disabled: bool,
    pub running_pid: Option<u32>,
    pub exit_status: Option<i32>,
    pub state: DaemonState,
    pub sip_protected: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub enum DaemonSource {
    SystemDaemon,
    LibraryDaemon,
    UserDaemon,
    SystemAgent,
    LibraryAgent,
    UserAgent,
}

impl DaemonSource {
    pub fn label(&self) -> &str {
        match self {
            Self::SystemDaemon => "System Daemon",
            Self::LibraryDaemon => "Library Daemon",
            Self::UserDaemon => "User Daemon",
            Self::SystemAgent => "System Agent",
            Self::LibraryAgent => "Library Agent",
            Self::UserAgent => "User Agent",
        }
    }

    pub fn is_system(&self) -> bool {
        matches!(self, Self::SystemDaemon | Self::SystemAgent)
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DaemonState {
    Running,
    Loaded,
    NotLoaded,
    Disabled,
    Error(String),
}
