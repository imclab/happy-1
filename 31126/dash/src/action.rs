use std::path::PathBuf;

/// All actions that can be dispatched from the UI to background workers.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Action {
    KillProcess {
        pid: u32,
        signal: KillSignal,
    },
    KillProcessGroup {
        pgid: u32,
        signal: KillSignal,
    },
    DisableDaemon {
        label: String,
        domain: DaemonDomain,
    },
    EnableDaemon {
        label: String,
        domain: DaemonDomain,
    },
    LoadDaemon {
        path: PathBuf,
    },
    UnloadDaemon {
        label: String,
        domain: DaemonDomain,
    },
    RefreshDaemons,
    RefreshLoginItems,
    SetProcessNice {
        pid: u32,
        nice: i32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KillSignal {
    Term,
    Kill,
    Stop,
    Cont,
    Hup,
}

impl KillSignal {
    pub fn label(self) -> &'static str {
        match self {
            Self::Term => "SIGTERM (graceful)",
            Self::Kill => "SIGKILL (force)",
            Self::Stop => "SIGSTOP (pause)",
            Self::Cont => "SIGCONT (resume)",
            Self::Hup => "SIGHUP (reload)",
        }
    }

    pub fn all() -> &'static [KillSignal] {
        &[
            Self::Term,
            Self::Kill,
            Self::Stop,
            Self::Cont,
            Self::Hup,
        ]
    }
}

impl From<KillSignal> for nix::sys::signal::Signal {
    fn from(s: KillSignal) -> Self {
        match s {
            KillSignal::Term => nix::sys::signal::Signal::SIGTERM,
            KillSignal::Kill => nix::sys::signal::Signal::SIGKILL,
            KillSignal::Stop => nix::sys::signal::Signal::SIGSTOP,
            KillSignal::Cont => nix::sys::signal::Signal::SIGCONT,
            KillSignal::Hup => nix::sys::signal::Signal::SIGHUP,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DaemonDomain {
    System,
    User(u32),
}

impl DaemonDomain {
    pub fn target(&self, label: &str) -> String {
        match self {
            Self::System => format!("system/{label}"),
            Self::User(uid) => format!("gui/{uid}/{label}"),
        }
    }
}
