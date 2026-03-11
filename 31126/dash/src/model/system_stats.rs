use serde::Serialize;
use std::collections::VecDeque;

const HISTORY_LEN: usize = 120;

#[derive(Clone, Debug, Serialize)]
pub struct SystemStats {
    pub hostname: String,
    pub os_version: String,
    pub uptime_secs: u64,
    pub load_average: [f64; 3],
    pub cpu: CpuStats,
    pub memory: MemoryStats,
    pub disks: Vec<DiskStats>,
}

impl Default for SystemStats {
    fn default() -> Self {
        Self {
            hostname: sysinfo::System::host_name().unwrap_or_else(|| "unknown".into()),
            os_version: sysinfo::System::long_os_version().unwrap_or_else(|| "macOS".into()),
            uptime_secs: sysinfo::System::uptime(),
            load_average: [0.0; 3],
            cpu: CpuStats::default(),
            memory: MemoryStats::default(),
            disks: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct CpuStats {
    pub global_usage: f32,
    pub per_core: Vec<f32>,
    pub history: VecDeque<f32>,
    pub core_count_physical: usize,
}

impl CpuStats {
    pub fn push_history(&mut self, val: f32) {
        if self.history.len() >= HISTORY_LEN {
            self.history.pop_front();
        }
        self.history.push_back(val);
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MemoryStats {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct DiskStats {
    pub name: String,
    pub mount_point: String,
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub fs_type: String,
}
