use crate::collector::network;

pub fn run(limit: Option<usize>) {
    let traffic = network::collect();
    let count = limit.unwrap_or(traffic.len()).min(traffic.len());

    println!(
        "{:>7}  {:>12}  {:>12}  {:>5}  {:<20}",
        "PID", "IN", "OUT", "CONNS", "NAME"
    );
    println!("{}", "-".repeat(64));

    for pt in traffic.iter().take(count) {
        println!(
            "{:>7}  {:>12}  {:>12}  {:>5}  {:<20}",
            pt.pid,
            format_bytes(pt.bytes_in),
            format_bytes(pt.bytes_out),
            pt.connections.len(),
            pt.name,
        );

        for conn in &pt.connections {
            let remote = if conn.remote_addr == "*" {
                format!("*:{}", conn.remote_port)
            } else {
                format!("{}:{}", conn.remote_addr, conn.remote_port)
            };
            let state = if conn.state.is_empty() {
                ""
            } else {
                &conn.state
            };
            println!(
                "           {} {}:{} -> {} {}",
                conn.protocol, conn.local_addr, conn.local_port, remote, state
            );
        }
    }

    println!("\n{} processes with network activity ({} shown)", traffic.len(), count);
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}
