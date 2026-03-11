use crate::model::network::{NetworkConnection, ProcessTraffic};
use std::collections::{HashMap, HashSet};

pub fn collect() -> Vec<ProcessTraffic> {
    let connections = parse_lsof();
    // nettop requires Network Extension entitlement on modern macOS and can
    // trigger repeated permission dialogs.  Skip it by default — lsof already
    // provides connection-level data.  Set DASH_NETTOP=1 to opt in.
    let traffic_bytes = if std::env::var("DASH_NETTOP").is_ok() {
        parse_nettop()
    } else {
        std::collections::HashMap::new()
    };

    // Group connections by PID
    let mut by_pid: HashMap<u32, (String, Vec<NetworkConnection>)> = HashMap::new();
    for (pid, name, conn) in connections {
        let entry = by_pid.entry(pid).or_insert_with(|| (name, Vec::new()));
        entry.1.push(conn);
    }

    let mut results: Vec<ProcessTraffic> = Vec::new();
    let mut seen_pids: HashSet<u32> = HashSet::new();

    for (pid, (name, conns)) in &by_pid {
        seen_pids.insert(*pid);
        let (bytes_in, bytes_out) = traffic_bytes.get(pid).copied().unwrap_or((0, 0));
        results.push(ProcessTraffic {
            pid: *pid,
            name: name.clone(),
            bytes_in,
            bytes_out,
            connections: conns.clone(),
        });
    }

    // Add processes from nettop not in lsof
    for (pid, (bytes_in, bytes_out)) in &traffic_bytes {
        if !seen_pids.contains(pid) {
            results.push(ProcessTraffic {
                pid: *pid,
                name: format!("PID {pid}"),
                bytes_in: *bytes_in,
                bytes_out: *bytes_out,
                connections: Vec::new(),
            });
        }
    }

    results.sort_by(|a, b| (b.bytes_in + b.bytes_out).cmp(&(a.bytes_in + a.bytes_out)));
    results
}

fn parse_lsof() -> Vec<(u32, String, NetworkConnection)> {
    let output = std::process::Command::new("lsof")
        .args(["-i", "-P", "-n", "-F", "pcnTPt"])
        .output();

    let mut results = Vec::new();
    let Ok(output) = output else { return results };
    let stdout = String::from_utf8_lossy(&output.stdout);

    let mut current_pid: u32 = 0;
    let mut current_name = String::new();
    let mut protocol = String::new();
    let mut conn_name = String::new();
    let mut conn_state = String::new();

    for line in stdout.lines() {
        if line.is_empty() {
            continue;
        }
        let (tag, value) = (line.as_bytes()[0] as char, &line[1..]);
        match tag {
            'p' => {
                // Finalize previous connection if pending
                if !conn_name.is_empty() && current_pid > 0 {
                    if let Some(conn) = parse_connection(&conn_name, &protocol, &conn_state) {
                        results.push((current_pid, current_name.clone(), conn));
                    }
                }
                current_pid = value.parse().unwrap_or(0);
                conn_name.clear();
                conn_state.clear();
            }
            'c' => current_name = value.to_owned(),
            'P' => protocol = value.to_owned(),
            'n' => {
                // Finalize previous connection if pending
                if !conn_name.is_empty() && current_pid > 0 {
                    if let Some(conn) = parse_connection(&conn_name, &protocol, &conn_state) {
                        results.push((current_pid, current_name.clone(), conn));
                    }
                }
                conn_name = value.to_owned();
                conn_state.clear();
            }
            'T' => {
                if let Some(st) = value.strip_prefix("ST=") {
                    conn_state = st.to_owned();
                }
            }
            _ => {}
        }
    }

    // Last entry
    if !conn_name.is_empty() && current_pid > 0 {
        if let Some(conn) = parse_connection(&conn_name, &protocol, &conn_state) {
            results.push((current_pid, current_name, conn));
        }
    }

    results
}

fn parse_connection(name: &str, protocol: &str, state: &str) -> Option<NetworkConnection> {
    let (local_part, remote_part) = if let Some((l, r)) = name.split_once("->") {
        (l, Some(r))
    } else {
        (name, None)
    };

    let (local_addr, local_port) = split_addr_port(local_part)?;
    let (remote_addr, remote_port) = if let Some(r) = remote_part {
        split_addr_port(r).unwrap_or(("*".to_owned(), 0))
    } else {
        ("*".to_owned(), 0)
    };

    Some(NetworkConnection {
        protocol: protocol.to_owned(),
        local_addr,
        local_port,
        remote_addr,
        remote_port,
        state: state.to_owned(),
        hostname: None,
    })
}

fn split_addr_port(s: &str) -> Option<(String, u16)> {
    if let Some(pos) = s.rfind(':') {
        let addr = s[..pos].to_owned();
        let port = s[pos + 1..].parse().unwrap_or(0);
        Some((addr, port))
    } else {
        None
    }
}

fn parse_nettop() -> HashMap<u32, (u64, u64)> {
    let mut map = HashMap::new();

    let output = std::process::Command::new("nettop")
        .args(["-x", "-P", "-L", "1", "-J", "bytes_in,bytes_out", "-t", "external"])
        .output();

    let Ok(output) = output else { return map };
    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines().skip(1) {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 3 {
            let name_pid = parts[0].trim();
            if let Some(pid) = extract_pid_from_nettop(name_pid) {
                let bytes_in: u64 = parts[1].trim().parse().unwrap_or(0);
                let bytes_out: u64 = parts[2].trim().parse().unwrap_or(0);
                if bytes_in > 0 || bytes_out > 0 {
                    let entry = map.entry(pid).or_insert((0, 0));
                    entry.0 += bytes_in;
                    entry.1 += bytes_out;
                }
            }
        }
    }

    map
}

fn extract_pid_from_nettop(s: &str) -> Option<u32> {
    s.rsplit('.').next()?.parse().ok()
}
