import { children } from '../monitors/process-tree.js'

/**
 * Rule: Detect zombie/orphaned child processes.
 * Checks each watched PID for unexpected children.
 */
export async function check(watchedPids, knownChildren = new Set()) {
  const violations = []

  for (const pid of watchedPids) {
    try {
      const kids = await children(pid)
      for (const kid of kids) {
        const kidPid = parseInt(kid.PID, 10)
        if (!knownChildren.has(kidPid)) {
          violations.push({
            rule: 'no-zombies',
            pid: kidPid,
            parentPid: pid,
            severity: 'warning',
            message: `Unexpected child process: PID ${kidPid} (${kid.COMM}) under PID ${pid}`,
          })
        }
      }
    } catch {
      // Parent PID may have exited — not a violation
    }
  }

  return violations
}
