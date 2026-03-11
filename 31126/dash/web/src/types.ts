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
