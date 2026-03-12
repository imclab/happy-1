#!/usr/bin/env node
import { Watcher } from './index.js'

const args = process.argv.slice(2)

function flag(name, fallback) {
  const i = args.indexOf(name)
  if (i === -1) return fallback
  return args[i + 1] ?? fallback
}

function flagBool(name) {
  return args.includes(name)
}

const pids = flag('--pid', '')
  .split(',')
  .map(s => parseInt(s.trim(), 10))
  .filter(n => !isNaN(n))

const intervalMs = parseInt(flag('--interval', '3000'), 10)
const cpuPercent = parseInt(flag('--cpu-limit', '80'), 10)
const memoryMB = parseInt(flag('--mem-limit', '2048'), 10)
const oneShot = flagBool('--once')

if (flagBool('--help') || flagBool('-h')) {
  console.log(`
dash-watcher — Lightweight development process watcher

Usage:
  dash-watcher [options]

Options:
  --pid <pids>       Comma-separated PIDs to watch (default: none, system-only)
  --interval <ms>    Check interval in milliseconds (default: 3000)
  --cpu-limit <pct>  CPU % threshold per process (default: 80)
  --mem-limit <mb>   Memory MB threshold per process (default: 2048)
  --once             Run a single check and exit
  -h, --help         Show this help

Examples:
  dash-watcher --pid 1234,5678 --interval 2000
  dash-watcher --once
  dash-watcher --cpu-limit 50 --mem-limit 1024
`)
  process.exit(0)
}

const watcher = new Watcher({
  pids,
  intervalMs,
  thresholds: { cpuPercent, memoryMB },
})

if (oneShot) {
  const violations = await watcher.check()
  if (violations.length === 0) {
    console.log('\x1b[32m✓ All clear\x1b[0m')
  }
  process.exit(violations.some(v => v.severity === 'critical') ? 1 : 0)
} else {
  console.log(`\x1b[36m[watcher]\x1b[0m Monitoring${pids.length ? ` PIDs: ${pids.join(', ')}` : ' system only'} every ${intervalMs}ms`)
  console.log(`\x1b[36m[watcher]\x1b[0m Limits: CPU ${cpuPercent}%, Memory ${memoryMB}MB`)
  console.log(`\x1b[36m[watcher]\x1b[0m Press Ctrl+C to stop\n`)

  watcher.start()

  process.on('SIGINT', () => {
    console.log('\n\x1b[36m[watcher]\x1b[0m Stopped')
    watcher.stop()
    process.exit(0)
  })
  process.on('SIGTERM', () => {
    watcher.stop()
    process.exit(0)
  })
}
