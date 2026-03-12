/**
 * Rule: Warn or act when a watched process exceeds CPU/memory thresholds.
 */
export function check(stats, thresholds = {}) {
  const cpuMax = thresholds.cpuPercent ?? 80
  const memMax = thresholds.memoryMB ?? 2048
  const violations = []

  for (const [pid, info] of Object.entries(stats)) {
    const memMB = info.memory / (1024 * 1024)
    if (info.cpu > cpuMax) {
      violations.push({
        rule: 'resource-limits',
        pid: Number(pid),
        severity: info.cpu > 95 ? 'critical' : 'warning',
        message: `PID ${pid} CPU at ${info.cpu.toFixed(1)}% (limit: ${cpuMax}%)`,
      })
    }
    if (memMB > memMax) {
      violations.push({
        rule: 'resource-limits',
        pid: Number(pid),
        severity: memMB > memMax * 1.5 ? 'critical' : 'warning',
        message: `PID ${pid} memory at ${memMB.toFixed(0)}MB (limit: ${memMax}MB)`,
      })
    }
  }

  return violations
}
