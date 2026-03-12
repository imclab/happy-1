pub mod net;
pub mod ps;
pub mod stats;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "dash", about = "A fast macOS system dashboard — browser + CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Start web dashboard server
    Serve {
        /// Port to listen on
        #[arg(short, long, default_value = "3141")]
        port: u16,
    },
    /// Print system stats snapshot
    Stats,
    /// Print process table
    Ps {
        /// Sort by: cpu, mem, pid, name
        #[arg(short, long, default_value = "cpu")]
        sort: String,
        /// Max rows to display
        #[arg(short = 'n', long)]
        limit: Option<usize>,
    },
    /// Kill a process
    Kill {
        /// Process ID
        pid: u32,
        /// Signal to send (TERM, KILL, STOP, CONT, HUP)
        #[arg(short, long, default_value = "TERM")]
        signal: String,
        /// Kill process group instead of single process
        #[arg(short, long)]
        group: bool,
    },
    /// List daemons and launch agents
    Daemons {
        /// Filter: running, loaded, disabled, system, user, library
        #[arg(short, long)]
        filter: Option<String>,
    },
    /// Show network connections per process
    Net {
        /// Max rows to display
        #[arg(short = 'n', long)]
        limit: Option<usize>,
    },
    /// View or set configuration (show, reset, path, key, key=value)
    Config {
        /// Action: show, reset, path, key, or key=value
        action: String,
    },
    /// Register as a LaunchAgent (start at login)
    Register,
    /// Unregister LaunchAgent (stop starting at login)
    Unregister,
}
