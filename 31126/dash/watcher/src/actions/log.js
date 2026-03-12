const COLORS = {
  critical: '\x1b[31m', // red
  warning: '\x1b[33m',  // yellow
  info: '\x1b[36m',     // cyan
  reset: '\x1b[0m',
}

export function handle(violation) {
  const color = COLORS[violation.severity] ?? COLORS.info
  const ts = new Date().toISOString().slice(11, 19)
  const pid = violation.pid ? ` [PID ${violation.pid}]` : ''
  console.error(`${color}[${ts}] ${violation.severity.toUpperCase()}${pid} ${violation.message}${COLORS.reset}`)
}
