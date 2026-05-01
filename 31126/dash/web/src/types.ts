export interface ProcessInfo {
  pid: number
  ppid: number | null
  name: string
  command: string[]
  user: string
  cpu_percent: number
  memory_bytes: number
  memory_percent: number
  status: string
  start_time: number
  disk_read_bytes: number
  disk_write_bytes: number
}

export interface SystemStats {
  hostname: string
  os_version: string
  uptime_secs: number
  load_average: [number, number, number]
  cpu: CpuStats
  memory: MemoryStats
  disks: DiskStats[]
  battery: BatteryStats | null
}

export interface BatteryStats {
  percent: number
  charging: boolean
  power_source: string
  cycle_count: number
  health: string
  time_remaining_mins: number | null
  temperature_c: number | null
  amperage_ma: number | null
  voltage_mv: number | null
  max_capacity_pct: number | null
}

export interface CpuStats {
  global_usage: number
  per_core: number[]
  history: number[]
  core_count_physical: number
}

export interface MemoryStats {
  total: number
  used: number
  free: number
  available: number
  swap_total: number
  swap_used: number
}

export interface DiskStats {
  name: string
  mount_point: string
  total: number
  used: number
  available: number
  fs_type: string
}

export interface DaemonInfo {
  label: string
  source: string
  plist_path: string
  program: string | null
  program_arguments: string[] | null
  run_at_load: boolean
  disabled: boolean
  running_pid: number | null
  exit_status: number | null
  state: string | DaemonState
  sip_protected: boolean
}

export type DaemonState = 'Running' | 'Loaded' | 'NotLoaded' | 'Disabled' | { Error: string }

export interface ProcessTraffic {
  pid: number
  name: string
  bytes_in: number
  bytes_out: number
  connections: NetworkConnection[]
}

export interface NetworkConnection {
  protocol: string
  local_addr: string
  local_port: number
  remote_addr: string
  remote_port: number
  state: string
  hostname: string | null
}

export interface LoginItem {
  name: string
  item_type: string
  enabled: boolean
  path: string | null
}

export interface WsMessage {
  type: 'Processes' | 'System' | 'Daemons' | 'LoginItems' | 'Network'
  data: any
}

export interface AgentAuditSummary {
  detected_agents: number
  compatible_agents: number
  artifact_count: number
  converter_count: number
}

export interface AgentCoverage {
  agent: string
  compatible: boolean
  compatibility_scope: string
  startup_behavior: string
  instruction_files: string[]
  config_files: string[]
  notes: string[]
}

export interface AuditArtifact {
  label: string
  path: string
  exists: boolean
  scope: string
  load_mode: string
  overhead: string
  agents: string[]
}

export interface ConverterTool {
  id: string
  label: string
  path: string
  available: boolean
  mode: string
  converts_for: string[]
  notes: string[]
}

export interface AuditFinding {
  severity: string
  title: string
  detail: string
}

export interface ConversionAction {
  id: string
  label: string
  available: boolean
  destructive: boolean
  detail: string
}

export interface AgentAuditReport {
  scanned_at_epoch_ms: number
  project_root: string
  manual_only: boolean
  startup_overhead: string
  summary: AgentAuditSummary
  agents: AgentCoverage[]
  artifacts: AuditArtifact[]
  converters: ConverterTool[]
  findings: AuditFinding[]
  best_practices: string[]
  supported_actions: ConversionAction[]
}
