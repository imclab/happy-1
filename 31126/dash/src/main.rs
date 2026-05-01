mod agent_audit;
mod action;
mod cli;
mod collector;
mod config;
mod model;
mod platform;
mod server;
mod state;

use clap::Parser;
use tokio_util::sync::CancellationToken;

use crate::cli::{Cli, Command};
use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Cli::parse();
    let cfg = Config::load();

    match args.command {
        Some(Command::Serve { port }) => {
            let port = if port == 3141 { cfg.port } else { port };
            cmd_serve(port, cfg).await
        }
        Some(Command::Stats) => {
            cli::stats::run();
            Ok(())
        }
        Some(Command::Ps { sort, limit }) => {
            cli::ps::run(&sort, limit);
            Ok(())
        }
        Some(Command::Kill { pid, signal, group }) => cmd_kill(pid, &signal, group),
        Some(Command::Daemons { filter }) => {
            cmd_daemons(filter.as_deref());
            Ok(())
        }
        Some(Command::Net { limit }) => {
            cli::net::run(limit);
            Ok(())
        }
        Some(Command::Config { action }) => cmd_config(&action),
        Some(Command::Register) => {
            platform::macos::register_launch_agent(cfg.port)?;
            println!("Registered as LaunchAgent (start at login, port {})", cfg.port);
            println!("Plist: {}", platform::macos::launch_agent_path().display());
            Ok(())
        }
        Some(Command::Unregister) => {
            platform::macos::unregister_launch_agent()?;
            println!("LaunchAgent unregistered.");
            Ok(())
        }
        // Default: serve
        None => cmd_serve(cfg.port, cfg).await,
    }
}

async fn cmd_serve(port: u16, cfg: Config) -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "dash=info,tower_http=info".into()),
        )
        .init();

    // Apply nettop config to env (network collector checks this)
    if cfg.enable_nettop {
        std::env::set_var("DASH_NETTOP", "1");
    }

    let state = AppState::new();
    let cancel = CancellationToken::new();

    // Start background collectors with config-driven intervals
    collector::start_all(&state, &cancel, &cfg);

    // Run web server (blocks until shutdown)
    let result = server::run(state, port).await;

    cancel.cancel();
    result
}

fn cmd_kill(pid: u32, signal: &str, group: bool) -> anyhow::Result<()> {
    let sig = match signal.to_uppercase().as_str() {
        "TERM" | "SIGTERM" | "15" => nix::sys::signal::Signal::SIGTERM,
        "KILL" | "SIGKILL" | "9" => nix::sys::signal::Signal::SIGKILL,
        "STOP" | "SIGSTOP" | "19" => nix::sys::signal::Signal::SIGSTOP,
        "CONT" | "SIGCONT" | "18" => nix::sys::signal::Signal::SIGCONT,
        "HUP" | "SIGHUP" | "1" => nix::sys::signal::Signal::SIGHUP,
        other => anyhow::bail!("Unknown signal: {other}"),
    };

    let nix_pid = if group {
        nix::unistd::Pid::from_raw(-(pid as i32))
    } else {
        nix::unistd::Pid::from_raw(pid as i32)
    };

    nix::sys::signal::kill(nix_pid, sig)?;
    println!("Sent {} to PID {}{}", signal.to_uppercase(), pid, if group { " (group)" } else { "" });
    Ok(())
}

fn cmd_config(action: &str) -> anyhow::Result<()> {
    let mut cfg = Config::load();

    if action == "show" || action == "list" {
        println!("Config: {}", Config::path().display());
        println!("{}", serde_json::to_string_pretty(&cfg)?);
        return Ok(());
    }

    if action == "path" {
        println!("{}", Config::path().display());
        return Ok(());
    }

    if action == "reset" {
        cfg = Config::default();
        cfg.save()?;
        println!("Config reset to defaults.");
        return Ok(());
    }

    // "key=value" format
    if let Some((key, value)) = action.split_once('=') {
        cfg.set(key.trim(), value.trim())?;
        cfg.save()?;
        println!("{} = {}", key.trim(), value.trim());
        return Ok(());
    }

    // Just a key — print its value
    match cfg.get(action) {
        Ok(val) => {
            println!("{val}");
            Ok(())
        }
        Err(e) => {
            eprintln!("Usage: dash config <show|reset|path|key|key=value>");
            Err(e)
        }
    }
}

fn cmd_daemons(filter: Option<&str>) {
    let daemons = collector::daemons::collect();

    let filtered: Vec<_> = match filter {
        Some("running") => daemons.into_iter().filter(|d| d.state == model::daemon::DaemonState::Running).collect(),
        Some("loaded") => daemons.into_iter().filter(|d| d.state == model::daemon::DaemonState::Loaded || d.state == model::daemon::DaemonState::Running).collect(),
        Some("disabled") => daemons.into_iter().filter(|d| d.state == model::daemon::DaemonState::Disabled).collect(),
        Some("system") => daemons.into_iter().filter(|d| d.source.is_system()).collect(),
        Some("user") => daemons.into_iter().filter(|d| matches!(d.source, model::daemon::DaemonSource::UserDaemon | model::daemon::DaemonSource::UserAgent)).collect(),
        Some("library") => daemons.into_iter().filter(|d| matches!(d.source, model::daemon::DaemonSource::LibraryDaemon | model::daemon::DaemonSource::LibraryAgent)).collect(),
        _ => daemons,
    };

    println!(
        "{:<50}  {:<16}  {:<10}  {:>6}",
        "LABEL", "SOURCE", "STATE", "PID"
    );
    println!("{}", "-".repeat(88));

    for d in &filtered {
        let state_str = match &d.state {
            model::daemon::DaemonState::Running => "Running",
            model::daemon::DaemonState::Loaded => "Loaded",
            model::daemon::DaemonState::NotLoaded => "NotLoaded",
            model::daemon::DaemonState::Disabled => "Disabled",
            model::daemon::DaemonState::Error(e) => e.as_str(),
        };
        let pid_str = d.running_pid.map(|p| p.to_string()).unwrap_or_default();
        let label = if d.label.len() > 48 { &d.label[..48] } else { &d.label };

        println!(
            "{:<50}  {:<16}  {:<10}  {:>6}",
            label, d.source.label(), state_str, pid_str
        );
    }

    println!("\n{} daemons/agents", filtered.len());
}
