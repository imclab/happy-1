pub mod daemons;
pub mod login_items;
pub mod network;
pub mod processes;
pub mod system;

use std::time::Duration;

use sysinfo::{Disks, Networks, ProcessesToUpdate, System};
use tokio_util::sync::CancellationToken;

use crate::state::{AppState, WsMessage};

/// Start all background collectors.
pub fn start_all(state: &AppState, cancel: &CancellationToken) {
    tokio::spawn(run_process_collector(state.clone(), cancel.clone()));
    tokio::spawn(run_system_collector(state.clone(), cancel.clone()));
    tokio::spawn(run_daemon_collector(state.clone(), cancel.clone()));
    tokio::spawn(run_login_item_collector(state.clone(), cancel.clone()));
    tokio::spawn(run_network_collector(state.clone(), cancel.clone()));
}

async fn run_process_collector(state: AppState, cancel: CancellationToken) {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    tokio::time::sleep(Duration::from_millis(500)).await;

    let mut interval = tokio::time::interval(Duration::from_secs(2));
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
            state.inner.write().await.processes = procs.clone();
            let _ = state.broadcast_tx.send(WsMessage::Processes(procs));
        }
    }
}

async fn run_system_collector(state: AppState, cancel: CancellationToken) {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    tokio::time::sleep(Duration::from_millis(500)).await;

    let mut disks = Disks::new();
    let mut networks = Networks::new();
    let mut prev_net: Vec<(String, u64, u64)> = Vec::new();

    let mut cpu_history = std::collections::VecDeque::with_capacity(120);
    let mut interval = tokio::time::interval(Duration::from_secs(1));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        let (stats, new_net) = system::collect(&mut sys, &mut disks, &mut networks, &prev_net);
        prev_net = new_net;

        cpu_history.push_back(stats.cpu.global_usage);
        if cpu_history.len() > 120 {
            cpu_history.pop_front();
        }

        let mut final_stats = stats;
        final_stats.cpu.history = cpu_history.clone();

        {
            let mut data = state.inner.write().await;
            data.system = final_stats.clone();
        }

        let _ = state.broadcast_tx.send(WsMessage::System(Box::new(final_stats)));
    }
}

async fn run_daemon_collector(state: AppState, cancel: CancellationToken) {
    if let Ok(d) = tokio::task::spawn_blocking(daemons::collect).await {
        state.inner.write().await.daemons = d.clone();
        let _ = state.broadcast_tx.send(WsMessage::Daemons(d));
    }

    let mut interval = tokio::time::interval(Duration::from_secs(30));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        if let Ok(d) = tokio::task::spawn_blocking(daemons::collect).await {
            state.inner.write().await.daemons = d.clone();
            let _ = state.broadcast_tx.send(WsMessage::Daemons(d));
        }
    }
}

async fn run_login_item_collector(state: AppState, cancel: CancellationToken) {
    if let Ok(items) = tokio::task::spawn_blocking(login_items::collect).await {
        state.inner.write().await.login_items = items.clone();
        let _ = state.broadcast_tx.send(WsMessage::LoginItems(items));
    }

    let mut interval = tokio::time::interval(Duration::from_secs(60));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        if let Ok(items) = tokio::task::spawn_blocking(login_items::collect).await {
            state.inner.write().await.login_items = items.clone();
            let _ = state.broadcast_tx.send(WsMessage::LoginItems(items));
        }
    }
}

async fn run_network_collector(state: AppState, cancel: CancellationToken) {
    tokio::time::sleep(Duration::from_secs(2)).await;

    let mut interval = tokio::time::interval(Duration::from_secs(3));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            _ = interval.tick() => {}
        }

        if let Ok(traffic) = tokio::task::spawn_blocking(network::collect).await {
            state.inner.write().await.network = traffic.clone();
            let _ = state.broadcast_tx.send(WsMessage::Network(traffic));
        }
    }
}
