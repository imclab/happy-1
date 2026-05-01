use sysinfo::{Disks, Networks, System};

use crate::collector::system;

pub fn run() {
    let mut sys = System::new_all();
    let mut disks = Disks::new_with_refreshed_list();
    let mut networks = Networks::new_with_refreshed_list();

    let (stats, _) = system::collect(&mut sys, &mut disks, &mut networks, &[], true, &None);

    println!("  {} — {}", stats.hostname, stats.os_version);
    println!();

    let uptime_h = stats.uptime_secs / 3600;
    let uptime_m = (stats.uptime_secs % 3600) / 60;
    println!("  Uptime:       {}h {}m", uptime_h, uptime_m);
    println!(
        "  Load avg:     {:.2}  {:.2}  {:.2}",
        stats.load_average[0], stats.load_average[1], stats.load_average[2]
    );
    println!();

    println!("  CPU:          {:.1}% ({} cores)", stats.cpu.global_usage, stats.cpu.core_count_physical);
    println!();

    let mem_used_gb = stats.memory.used as f64 / 1_073_741_824.0;
    let mem_total_gb = stats.memory.total as f64 / 1_073_741_824.0;
    let mem_pct = if stats.memory.total > 0 {
        (stats.memory.used as f64 / stats.memory.total as f64) * 100.0
    } else {
        0.0
    };
    println!("  Memory:       {:.1} / {:.1} GB ({:.0}%)", mem_used_gb, mem_total_gb, mem_pct);

    if stats.memory.swap_total > 0 {
        let swap_used_gb = stats.memory.swap_used as f64 / 1_073_741_824.0;
        let swap_total_gb = stats.memory.swap_total as f64 / 1_073_741_824.0;
        println!("  Swap:         {:.1} / {:.1} GB", swap_used_gb, swap_total_gb);
    }
    println!();

    for disk in &stats.disks {
        let total_gb = disk.total as f64 / 1_073_741_824.0;
        let used_gb = disk.used as f64 / 1_073_741_824.0;
        let pct = if disk.total > 0 {
            (disk.used as f64 / disk.total as f64) * 100.0
        } else {
            0.0
        };
        println!(
            "  Disk {:8} {:.1} / {:.1} GB ({:.0}%)  [{}]",
            disk.mount_point, used_gb, total_gb, pct, disk.fs_type
        );
    }

    if let Some(bat) = &stats.battery {
        println!();
        let status = if bat.charging { "Charging" } else { "Discharging" };
        println!("  Battery:      {}% ({}) [{}]", bat.percent, status, bat.power_source);
        println!("  Health:       {} ({} cycles)", bat.health, bat.cycle_count);
        if let Some(temp) = bat.temperature_c {
            println!("  Temperature:  {:.1}°C", temp);
        }
        if let Some(mins) = bat.time_remaining_mins {
            if mins > 0 {
                println!("  Remaining:    {}h {}m", mins / 60, mins % 60);
            }
        }
    }
}
