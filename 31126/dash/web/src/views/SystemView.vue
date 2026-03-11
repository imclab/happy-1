<script setup lang="ts">
import { computed } from 'vue'
import { useDashStore } from '@/stores/dash'
import MetricCard from '@/components/widgets/MetricCard.vue'
import Sparkline from '@/components/widgets/Sparkline.vue'

const store = useDashStore()

const sys = computed(() => store.system)
const cpuHistory = computed(() => sys.value?.cpu.history ?? [])

function formatBytes(b: number): string {
  if (b >= 1099511627776) return `${(b / 1099511627776).toFixed(1)} TB`
  if (b >= 1073741824) return `${(b / 1073741824).toFixed(1)} GB`
  if (b >= 1048576) return `${(b / 1048576).toFixed(0)} MB`
  return `${(b / 1024).toFixed(0)} KB`
}

function pct(used: number, total: number): number {
  return total > 0 ? (used / total) * 100 : 0
}
</script>

<template>
  <div v-if="sys" class="space-y-5">
    <!-- Overview cards -->
    <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
      <MetricCard label="CPU" :value="`${sys.cpu.global_usage.toFixed(0)}%`" :sub="`${sys.cpu.core_count_physical} cores`">
        <Sparkline :data="cpuHistory" :width="180" :height="28" class="mt-2" />
      </MetricCard>
      <MetricCard
        label="Memory"
        :value="formatBytes(sys.memory.used)"
        :sub="`of ${formatBytes(sys.memory.total)} (${pct(sys.memory.used, sys.memory.total).toFixed(0)}%)`"
      />
      <MetricCard
        label="Load Average"
        :value="sys.load_average[0].toFixed(2)"
        :sub="`${sys.load_average[1].toFixed(2)} / ${sys.load_average[2].toFixed(2)}`"
      />
      <MetricCard
        label="Uptime"
        :value="`${Math.floor(sys.uptime_secs / 86400)}d`"
        :sub="`${Math.floor((sys.uptime_secs % 86400) / 3600)}h ${Math.floor((sys.uptime_secs % 3600) / 60)}m`"
      />
    </div>

    <!-- Per-core CPU -->
    <div class="glass-card">
      <div class="flex items-center justify-between mb-3">
        <h3 class="text-heading text-sm">CPU Cores</h3>
        <span class="text-dim text-xs tabular-nums">{{ sys.cpu.global_usage.toFixed(1) }}% avg</span>
      </div>
      <div class="grid grid-cols-4 md:grid-cols-8 lg:grid-cols-16 gap-1.5">
        <div v-for="(usage, i) in sys.cpu.per_core" :key="i" class="text-center group">
          <div class="w-full h-14 bg-white/3 rounded-md relative overflow-hidden">
            <div
              class="absolute bottom-0 w-full transition-all duration-500 ease-out"
              :class="usage > 80 ? 'bg-red-500/70' : usage > 50 ? 'bg-amber-500/50' : 'bg-primary-500/40'"
              :style="{ height: `${Math.min(usage, 100)}%` }"
            />
            <span class="absolute inset-0 flex items-center justify-center text-[10px] tabular-nums text-white/60 opacity-0 group-hover:opacity-100 transition-opacity">
              {{ usage.toFixed(0) }}
            </span>
          </div>
          <span class="text-[10px] text-dim tabular-nums leading-relaxed">{{ i }}</span>
        </div>
      </div>
    </div>

    <!-- Memory breakdown -->
    <div class="glass-card">
      <h3 class="text-heading text-sm mb-3">Memory</h3>
      <div class="space-y-2.5">
        <div class="flex items-center gap-3">
          <span class="text-xs text-dim w-16">Used</span>
          <div class="flex-1 h-2 bg-white/4 rounded-full overflow-hidden">
            <div
              class="h-full bg-primary-400/70 rounded-full transition-all duration-500"
              :style="{ width: `${pct(sys.memory.used, sys.memory.total)}%` }"
            />
          </div>
          <span class="text-xs tabular-nums text-neutral-300 w-20 text-right">{{ formatBytes(sys.memory.used) }}</span>
        </div>
        <div class="flex items-center gap-3">
          <span class="text-xs text-dim w-16">Free</span>
          <div class="flex-1 h-2 bg-white/4 rounded-full overflow-hidden">
            <div
              class="h-full bg-emerald-400/50 rounded-full transition-all duration-500"
              :style="{ width: `${pct(sys.memory.free, sys.memory.total)}%` }"
            />
          </div>
          <span class="text-xs tabular-nums text-neutral-300 w-20 text-right">{{ formatBytes(sys.memory.free) }}</span>
        </div>
        <div v-if="sys.memory.swap_total > 0" class="flex items-center gap-3">
          <span class="text-xs text-dim w-16">Swap</span>
          <div class="flex-1 h-2 bg-white/4 rounded-full overflow-hidden">
            <div
              class="h-full bg-amber-400/50 rounded-full transition-all duration-500"
              :style="{ width: `${pct(sys.memory.swap_used, sys.memory.swap_total)}%` }"
            />
          </div>
          <span class="text-xs tabular-nums text-neutral-300 w-20 text-right">{{ formatBytes(sys.memory.swap_used) }}</span>
        </div>
      </div>
    </div>

    <!-- Disks -->
    <div class="glass-card">
      <h3 class="text-heading text-sm mb-3">Disks</h3>
      <div class="space-y-3">
        <div v-for="disk in sys.disks" :key="disk.mount_point" class="flex items-center gap-3">
          <span class="text-xs text-neutral-300 w-28 truncate font-mono" :title="disk.mount_point">{{ disk.mount_point }}</span>
          <div class="flex-1 h-2 bg-white/4 rounded-full overflow-hidden">
            <div
              class="h-full rounded-full transition-all duration-500"
              :class="pct(disk.used, disk.total) > 90 ? 'bg-red-500/70' : pct(disk.used, disk.total) > 75 ? 'bg-amber-500/60' : 'bg-primary-500/50'"
              :style="{ width: `${pct(disk.used, disk.total)}%` }"
            />
          </div>
          <span class="text-xs text-dim tabular-nums w-36 text-right">
            {{ formatBytes(disk.used) }} / {{ formatBytes(disk.total) }}
          </span>
          <span class="badge-gray text-[10px]">{{ disk.fs_type }}</span>
        </div>
      </div>
    </div>
  </div>

  <div v-else class="flex items-center justify-center h-64">
    <div class="flex items-center gap-2 text-dim">
      <div class="w-4 h-4 border-2 border-primary-500/30 border-t-primary-400 rounded-full animate-spin" />
      <span class="text-sm">Loading system stats...</span>
    </div>
  </div>
</template>
