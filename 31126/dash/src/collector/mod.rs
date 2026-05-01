pub mod daemons;
pub mod login_items;
pub mod network;
pub mod processes;
pub mod system;

use std::time::Duration;

use sysinfo::{Disks, Networks, ProcessesToUpdate, System};
use tokio_util::sync::CancellationToken;

use crate::config::Config;
use crate::state::{AppState, WsMessage};

/// Start all background collectors with config-driven intervals.
pub fn start_all(state: &AppState, cancel: &CancellationToken, cfg: &Config) {
    let process_interval = Duration::from_secs(cfg.process_interval_secs);
    let system_interval = Duration::from_secs(cfg.system_interval_secs);
    let daemon_interval = Duration::from_secs(cfg.daemon_interval_secs);
    let login_interval = Duration::from_secs(cfg.login_item_interval_secs);
    let network_interval = Duration::from_secs(cfg.network_interval_secs);

    tokio::spawn(run_process_collector(state.clone(), cancel.clone(), process_interval));
    tokio::spawn(run_system_collector(state.clone(), cancel.clone(), system_interval));
    tokio::spawn(run_daemon_collector(state.clone(), cancel.clone(), daemon_interval));
    tokio::spawn(run_login_item_collector(state.clone(), cancel.clone(), login_interval));
    tokio::spawn(run_network_collector(state.clone(), cancel.clone(), network_interval));
}

/// Check if any WebSocket clients are subscribed.
fn has_listeners(state: &AppState) -> bool {
    state.broadcast_tx.receiver_count() > 0
}

async fn run_process_collector(state: AppState, cancel: CancellationToken, interval_dur: Duration) {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    tokio::time::sleep(Duration::from_millis(500)).await;

    let mut interval = tokio::time::interval(interval_dur);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        let mut s = std::mem::take(&mut sys);
        let result = tokio::task::spawn_blocking(move || {
            let procs = processes::collect(&mut s);
            (s, procs)
        })
        .await;

        if let Ok((returned_sys, procs)) = result {
            sys = returned_sys;
            let should_broadcast = has_listeners(&state);
            state.inner.write().await.processes = procs.clone();
            if should_broadcast {
                let _ = state.broadcast_tx.send(WsMessage::Processes(procs));
            }
        }
    }
}

async fn run_system_collector(state: AppState, cancel: CancellationToken, interval_dur: Duration) {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    tokio::time::sleep(Duration::from_millis(500)).await;

    let mut disks = Disks::new();
    let mut networks = Networks::new();
    let mut prev_net: Vec<(String, u64, u64)> = Vec::new();

    let mut cpu_history = std::collections::VecDeque::with_capacity(120);
    let mut prev_battery: Option<crate::model::system_stats::BatteryStats> = None;
    let mut interval = tokio::time::interval(interval_dur);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut tick_count: u32 = 0;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        tick_count = tick_count.wrapping_add(1);
        // Only refresh disks every 15 ticks (~30s at 2s interval) — disk I/O is expensive
        let refresh_disks = tick_count % 15 == 0;
        let (stats, new_net) = system::collect(&mut sys, &mut disks, &mut networks, &prev_net, refresh_disks, &prev_battery);
        prev_net = new_net;
        prev_battery = stats.battery.clone();

        cpu_history.push_back(stats.cpu.global_usage);
        if cpu_history.len() > 120 {
            cpu_history.pop_front();
        }

        let mut final_stats = stats;
        final_stats.cpu.history = cpu_history.clone();

        let should_broadcast = has_listeners(&state);
        {
            let mut data = state.inner.write().await;
            data.system = final_stats.clone();
        }

        if should_broadcast {
            let _ = state.broadcast_tx.send(WsMessage::System(Box::new(final_stats)));
        }
    }
}

async fn run_daemon_collector(state: AppState, cancel: CancellationToken, interval_dur: Duration) {
    if let Ok(d) = tokio::task::spawn_blocking(daemons::collect).await {
        state.inner.write().await.daemons = d.clone();
        let _ = state.broadcast_tx.send(WsMessage::Daemons(d));
    }

    let mut interval = tokio::time::interval(interval_dur);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        if let Ok(d) = tokio::task::spawn_blocking(daemons::collect).await {
            let should_broadcast = has_listeners(&state);
            state.inner.write().await.daemons = d.clone();
            if should_broadcast {
                let _ = state.broadcast_tx.send(WsMessage::Daemons(d));
            }
        }
    }
}

async fn run_login_item_collector(state: AppState, cancel: CancellationToken, interval_dur: Duration) {
    if let Ok(items) = tokio::task::spawn_blocking(login_items::collect).await {
        state.inner.write().await.login_items = items.clone();
        let _ = state.broadcast_tx.send(WsMessage::LoginItems(items));
    }

    let mut interval = tokio::time::interval(interval_dur);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        if let Ok(items) = tokio::task::spawn_blocking(login_items::collect).await {
            let should_broadcast = has_listeners(&state);
            state.inner.write().await.login_items = items.clone();
            if should_broadcast {
                let _ = state.broadcast_tx.send(WsMessage::LoginItems(items));
            }
        }
    }
}

async fn run_network_collector(state: AppState, cancel: CancellationToken, interval_dur: Duration) {
    // Delay network collection startup to reduce initial burst
    tokio::time::sleep(Duration::from_secs(3)).await;

    let mut interval = tokio::time::interval(interval_dur);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        if let Ok(traffic) = tokio::task::spawn_blocking(network::collect).await {
            let should_broadcast = has_listeners(&state);
            state.inner.write().await.network = traffic.clone();
            if should_broadcast {
                let _ = state.broadcast_tx.send(WsMessage::Network(traffic));
            }
        }
    }
}
