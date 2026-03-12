import psTree from 'ps-tree'

/**
 * Get all child processes of a given PID.
 * Returns array of { PID, PPID, COMM } objects.
 */
export function children(pid) {
  return new Promise((resolve, reject) => {
    psTree(pid, (err, kids) => {
      if (err) return reject(err)
      resolve(kids)
    })
  })
}

/**
 * Find orphaned/zombie children that shouldn't still be running.
 * Checks if any children of `parentPid` are still alive after the parent exited.
 */
export async function findZombies(parentPid) {
  try {
    const kids = await children(parentPid)
    return kids.filter(k => parseInt(k.PID, 10) !== parentPid)
  } catch {
    return []
  }
}
