import pidusage from 'pidusage'
import { totalmem, freemem } from 'node:os'

/**
 * Monitor CPU and memory usage for one or more PIDs.
 * Returns { [pid]: { cpu, memory, ppid, elapsed } }
 */
export async function snapshot(pids) {
  if (!pids || pids.length === 0) return {}
  try {
    return await pidusage(pids)
  } catch {
    return {}
  }
}

/**
 * Get system-wide memory from Node.js os module (zero deps).
 */
export function systemMemory() {
  const total = totalmem()
  const free = freemem()
  return { total, free, used: total - free, pct: ((total - free) / total) * 100 }
}
