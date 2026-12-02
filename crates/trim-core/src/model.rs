// shared data model used by sampler, daemon and gui.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_kb: u64,
    pub available_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pressure {
    pub some_avg10: f64,
    pub full_avg10: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub usage_percent: f64,
    pub temp_c: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub app: String,
    pub rss_kb: u64,
    pub cpu_percent: f64,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberInfo {
    pub pid: u32,
    pub name: String,
    pub pss_kb: u64,
    pub cpu_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppGroup {
    pub name: String,
    pub group_id: String,
    pub pids: Vec<u32>,
    pub pss_kb: u64,
    pub approx: bool,
    pub focused: bool,
    pub color: String,
    pub pid_count: u32,
    pub cpu_percent: f64,
    pub members: Vec<MemberInfo>,
    pub cap_bytes: Option<u64>,
    pub frozen: bool,
    pub protected: bool,
    pub cpu_weight: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sample {
    pub ts_ms: i64,
    pub mem: MemoryInfo,
    pub pressure: Pressure,
    pub cpu: CpuInfo,
    pub processes: Vec<ProcessInfo>,
    pub app_groups: Vec<AppGroup>,
    pub sysmem_kb: u64,
    pub focused_pid: Option<u32>,
    pub core_temps: Vec<f64>,
    pub core_labels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub memory_cap_bytes: Option<u64>,
    pub frozen: bool,
}
// warm neutrals
