import treeKill from 'tree-kill'

/**
 * Kill a process tree. Only used for critical violations when configured.
 */
export function handle(violation) {
  if (violation.severity !== 'critical' || !violation.pid) return false
  return new Promise((resolve) => {
    treeKill(violation.pid, 'SIGTERM', (err) => {
      if (err) {
        console.error(`[kill] Failed to kill PID ${violation.pid}: ${err.message}`)
        resolve(false)
      } else {
        console.error(`[kill] Terminated PID ${violation.pid} tree`)
        resolve(true)
      }
    })
  })
}
