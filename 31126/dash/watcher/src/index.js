import { snapshot as pidSnapshot } from './monitors/cpu-memory.js'
import { snapshot as sysSnapshot, cpuPercent } from './monitors/system.js'
import * as resourceLimits from './rules/resource-limits.js'
import * as noZombies from './rules/no-zombies.js'
import * as systemHealth from './rules/system-health.js'
import * as logAction from './actions/log.js'

/**
 * @dash/watcher — Lightweight development process watcher.
 *
 * Monitors target PIDs for CPU/memory spikes, zombie processes,
 * and system-wide health. Fires configurable actions on violations.
 */
export class Watcher {
  #interval = null
  #prevSystem = null
  #config
  #running = false

  constructor(config = {}) {
    this.#config = {
      pids: config.pids ?? [],
      intervalMs: config.intervalMs ?? 3000,
      thresholds: {
        cpuPercent: 80,
        memoryMB: 2048,
        loadAvg1m: undefined, // auto = cores * 2
        systemMemoryPct: 90,
        ...config.thresholds,
      },
      actions: config.actions ?? [logAction],
      rules: {
        resourceLimits: true,
        noZombies: true,
        systemHealth: true,
        ...config.rules,
      },
      knownChildren: new Set(config.knownChildren ?? []),
      autoKill: config.autoKill ?? false,
    }
  }

  /** Add PIDs to watch. */
  watch(...pids) {
    for (const pid of pids) {
      if (!this.#config.pids.includes(pid)) {
        this.#config.pids.push(pid)
      }
    }
    return this
  }

  /** Remove PIDs from watch list. */
  unwatch(...pids) {
    this.#config.pids = this.#config.pids.filter(p => !pids.includes(p))
    return this
  }

  /** Start the watch loop. */
  start() {
    if (this.#running) return this
    this.#running = true
    this.#prevSystem = sysSnapshot()

    this.#interval = setInterval(() => this.#tick(), this.#config.intervalMs)
    // Run first tick immediately
    this.#tick()
    return this
  }

  /** Stop the watch loop. */
  stop() {
    if (this.#interval) {
      clearInterval(this.#interval)
      this.#interval = null
    }
    this.#running = false
    return this
  }

  /** Run a single check cycle (public for one-shot usage). */
  async check() {
    return this.#tick()
  }

  get isRunning() {
    return this.#running
  }

  async #tick() {
    const violations = []

    // 1. Per-PID resource monitoring
    if (this.#config.rules.resourceLimits && this.#config.pids.length > 0) {
      const stats = await pidSnapshot(this.#config.pids)
      violations.push(...resourceLimits.check(stats, this.#config.thresholds))
    }

    // 2. Zombie detection
    if (this.#config.rules.noZombies && this.#config.pids.length > 0) {
      const zombies = await noZombies.check(this.#config.pids, this.#config.knownChildren)
      violations.push(...zombies)
    }

    // 3. System-wide health
    if (this.#config.rules.systemHealth) {
      const curr = sysSnapshot()
      if (this.#prevSystem) {
        curr.cpuPercent = cpuPercent(this.#prevSystem, curr)
      }
      const sysViolations = systemHealth.check(curr, {
        loadAvg1m: this.#config.thresholds.loadAvg1m,
        systemMemoryPct: this.#config.thresholds.systemMemoryPct,
      })
      violations.push(...sysViolations)
      this.#prevSystem = curr
    }

    // 4. Fire actions for each violation
    for (const v of violations) {
      for (const action of this.#config.actions) {
        try {
          await action.handle(v)
        } catch {
          // Action handler failed — swallow to avoid crashing the watcher
        }
      }
    }

    return violations
  }
}

export default Watcher
