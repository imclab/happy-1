use sysinfo::{ProcessesToUpdate, System};

use crate::collector::processes;

pub fn run(sort: &str, limit: Option<usize>) {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(500));

    let mut procs = processes::collect(&mut sys);

    match sort {
        "mem" => procs.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
        "pid" => procs.sort_by(|a, b| a.pid.cmp(&b.pid)),
        "name" => procs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        _ => procs.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal)),
    }

    let count = limit.unwrap_or(procs.len()).min(procs.len());

    println!(
        "{:>7}  {:>6}  {:>6}  {:>10}  {:<8}  {}",
        "PID", "CPU%", "MEM%", "RSS", "USER", "COMMAND"
    );
    println!("{}", "-".repeat(72));

    for proc in procs.iter().take(count) {
        let rss = format_bytes(proc.memory_bytes);
        let cmd = if proc.command.is_empty() {
            proc.name.clone()
        } else {
            proc.command.join(" ")
        };
        let cmd_display = if cmd.len() > 50 { &cmd[..50] } else { &cmd };

        println!(
            "{:>7}  {:>5.1}%  {:>5.1}%  {:>10}  {:<8}  {}",
            proc.pid, proc.cpu_percent, proc.memory_percent, rss, proc.user, cmd_display
        );
    }

    println!("\n{} processes ({} shown)", procs.len(), count);
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.1}G", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1_048_576 {
        format!("{:.0}M", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.0}K", bytes as f64 / 1024.0)
    } else {
        format!("{}B", bytes)
    }
}
