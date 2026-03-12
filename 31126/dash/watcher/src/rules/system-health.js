/**
 * Rule: System-wide health checks.
 * Warns when overall system load is too high.
 */
export function check(systemStats, thresholds = {}) {
  const loadMax = thresholds.loadAvg1m ?? (systemStats.cpuCores * 2)
  const memMax = thresholds.systemMemoryPct ?? 90
  const violations = []

  if (systemStats.loadAvg['1m'] > loadMax) {
    violations.push({
      rule: 'system-health',
      severity: systemStats.loadAvg['1m'] > loadMax * 1.5 ? 'critical' : 'warning',
      message: `System load avg (1m) at ${systemStats.loadAvg['1m'].toFixed(2)} (limit: ${loadMax.toFixed(1)})`,
    })
  }

  if (systemStats.memory.pct > memMax) {
    violations.push({
      rule: 'system-health',
      severity: systemStats.memory.pct > 95 ? 'critical' : 'warning',
      message: `System memory at ${systemStats.memory.pct.toFixed(1)}% (limit: ${memMax}%)`,
    })
  }

  return violations
}
