use crate::model::system_stats::{CpuStats, DiskStats, MemoryStats, SystemStats};
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, Networks, System};

pub fn collect(
    sys: &mut System,
    disks: &mut Disks,
    networks: &mut Networks,
    _prev_net: &[(String, u64, u64)],
    refresh_disks: bool,
    prev_battery: &Option<crate::model::system_stats::BatteryStats>,
) -> (SystemStats, Vec<(String, u64, u64)>) {
    sys.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
    sys.refresh_memory_specifics(MemoryRefreshKind::everything());
    if refresh_disks {
        disks.refresh(true);
    }
    networks.refresh(true);

    let load = System::load_average();

    let new_net: Vec<(String, u64, u64)> = networks
        .iter()
        .map(|(name, data)| {
            (
                name.to_string(),
                data.total_received(),
                data.total_transmitted(),
            )
        })
        .collect();

    // Only refresh battery when refreshing disks (~every 30s) to avoid excess ioreg calls
    let battery = if refresh_disks {
        crate::platform::macos::collect_battery()
    } else {
        prev_battery.clone()
    };

    let stats = SystemStats {
        hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
        os_version: System::long_os_version().unwrap_or_else(|| "macOS".into()),
        uptime_secs: System::uptime(),
        load_average: [load.one, load.five, load.fifteen],
        cpu: CpuStats {
            global_usage: sys.global_cpu_usage(),
            per_core: sys.cpus().iter().map(|c| c.cpu_usage()).collect(),
            history: std::collections::VecDeque::new(), // Managed by caller
            core_count_physical: sys.physical_core_count().unwrap_or(0),
        },
        memory: MemoryStats {
            total: sys.total_memory(),
            used: sys.used_memory(),
            free: sys.free_memory(),
            available: sys.available_memory(),
            swap_total: sys.total_swap(),
            swap_used: sys.used_swap(),
        },
        disks: disks
            .iter()
            .map(|d| DiskStats {
                name: d.name().to_string_lossy().into_owned(),
                mount_point: d.mount_point().to_string_lossy().into_owned(),
                total: d.total_space(),
                used: d.total_space().saturating_sub(d.available_space()),
                available: d.available_space(),
                fs_type: d.file_system().to_string_lossy().into_owned(),
            })
            .collect(),
        battery,
    };

    (stats, new_net)
}
