import { cpus, totalmem, freemem, loadavg } from 'node:os'

/**
 * Lightweight system stats using only Node.js built-ins (zero external deps).
 */
export function snapshot() {
  const cores = cpus()
  const total = totalmem()
  const free = freemem()
  const load = loadavg()

  // Calculate aggregate CPU usage from all cores
  let totalIdle = 0, totalTick = 0
  for (const core of cores) {
    const { user, nice, sys, idle, irq } = core.times
    totalTick += user + nice + sys + idle + irq
    totalIdle += idle
  }

  return {
    cpuCores: cores.length,
    loadAvg: { '1m': load[0], '5m': load[1], '15m': load[2] },
    memory: {
      total,
      free,
      used: total - free,
      pct: ((total - free) / total) * 100,
    },
    cpuTicks: { idle: totalIdle, total: totalTick },
  }
}

/**
 * Calculate CPU % between two tick snapshots.
 */
export function cpuPercent(prev, curr) {
  const idleDelta = curr.cpuTicks.idle - prev.cpuTicks.idle
  const totalDelta = curr.cpuTicks.total - prev.cpuTicks.total
  if (totalDelta === 0) return 0
  return ((1 - idleDelta / totalDelta) * 100)
}
