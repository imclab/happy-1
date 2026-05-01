<script setup lang="ts">
import { computed } from 'vue'
import { useDashStore } from '@/stores/dash'

const store = useDashStore()

const cpuPct = computed(() => store.system?.cpu.global_usage ?? 0)
const memPct = computed(() => {
  const m = store.system?.memory
  if (!m || m.total === 0) return 0
  return (m.used / m.total) * 100
})
const uptime = computed(() => {
  const s = store.system?.uptime_secs ?? 0
  const d = Math.floor(s / 86400)
  const h = Math.floor((s % 86400) / 3600)
  if (d > 0) return `${d}d ${h}h`
  const m = Math.floor((s % 3600) / 60)
  return `${h}h ${m}m`
})
const hostname = computed(() => store.system?.hostname ?? '...')

function formatBytes(b: number): string {
  if (b >= 1073741824) return `${(b / 1073741824).toFixed(1)} GB`
  if (b >= 1048576) return `${(b / 1048576).toFixed(0)} MB`
  if (b >= 1024) return `${(b / 1024).toFixed(0)} KB`
  return `${b} B`
}

const memUsed = computed(() => formatBytes(store.system?.memory.used ?? 0))
const memTotal = computed(() => formatBytes(store.system?.memory.total ?? 0))
const battery = computed(() => store.system?.battery ?? null)
</script>

<template>
  <header class="relative bg-neutral-900/80 backdrop-blur-xl border-b border-neutral-800 px-5 py-3 flex items-center gap-6 shadow-xl">
    <div class="absolute top-0 left-0 right-0 h-px bg-gradient-to-r from-transparent via-primary-500/30 to-transparent" />

    <div class="flex items-center gap-2.5">
      <div class="w-7 h-7 rounded-lg bg-primary-500/15 ring-1 ring-primary-500/25 flex items-center justify-center">
        <div class="i-solar-bolt-bold text-primary-400 text-sm" />
      </div>
      <span class="text-heading text-lg tracking-tight">dash</span>
    </div>

    <div class="flex-1 flex items-center gap-4 text-sm">
      <span class="text-dim font-mono text-xs">{{ hostname }}</span>
      <div class="w-px h-4 bg-white/8" />
      <span class="text-dim text-xs">up {{ uptime }}</span>
    </div>

    <div class="flex items-center gap-6 text-sm">
      <div class="flex items-center gap-2.5">
        <span class="text-dim text-xs w-7">CPU</span>
        <div class="w-28 h-1.5 bg-white/6 rounded-full overflow-hidden">
          <div
            class="h-full rounded-full transition-all duration-500 ease-out"
            :class="cpuPct > 80 ? 'bg-red-500' : cpuPct > 50 ? 'bg-amber-500' : 'bg-primary-400'"
            :style="{ width: `${Math.min(cpuPct, 100)}%` }"
          />
        </div>
        <span
          class="w-10 text-right tabular-nums text-xs font-medium"
          :class="cpuPct > 80 ? 'text-red-400' : cpuPct > 50 ? 'text-amber-400' : 'text-neutral-300'"
        >
          {{ cpuPct.toFixed(0) }}%
        </span>
      </div>

      <div class="flex items-center gap-2.5">
        <span class="text-dim text-xs w-7">MEM</span>
        <div class="w-28 h-1.5 bg-white/6 rounded-full overflow-hidden">
          <div
            class="h-full rounded-full transition-all duration-500 ease-out"
            :class="memPct > 85 ? 'bg-red-500' : memPct > 60 ? 'bg-amber-500' : 'bg-emerald-400'"
            :style="{ width: `${Math.min(memPct, 100)}%` }"
          />
        </div>
        <span class="w-28 text-right tabular-nums text-neutral-300 text-xs">
          {{ memUsed }} / {{ memTotal }}
        </span>
      </div>

      <div v-if="battery" class="flex items-center gap-2.5">
        <span class="text-dim text-xs">
          <span v-if="battery.charging" class="i-solar-bolt-bold text-emerald-400" />
          <span v-else class="i-solar-battery-charge-bold text-neutral-500" />
        </span>
        <div class="w-14 h-1.5 bg-white/6 rounded-full overflow-hidden">
          <div
            class="h-full rounded-full transition-all duration-500 ease-out"
            :class="battery.percent <= 20 ? 'bg-red-500' : battery.percent <= 50 ? 'bg-amber-500' : 'bg-emerald-400'"
            :style="{ width: `${battery.percent}%` }"
          />
        </div>
        <span
          class="w-8 text-right tabular-nums text-xs"
          :class="battery.percent <= 20 ? 'text-red-400' : 'text-neutral-300'"
        >{{ battery.percent }}%</span>
      </div>
    </div>
  </header>
</template>
