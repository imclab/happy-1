<script setup lang="ts">
import { ref, computed } from 'vue'
import { useDashStore } from '@/stores/dash'

const store = useDashStore()
const search = ref('')
const expanded = ref<number | null>(null)

const totalIn = computed(() => store.network.reduce((s, t) => s + t.bytes_in, 0))
const totalOut = computed(() => store.network.reduce((s, t) => s + t.bytes_out, 0))

const filtered = computed(() => {
  let list = store.network
  const q = search.value.toLowerCase()
  if (q) {
    list = list.filter(t => t.name.toLowerCase().includes(q) || String(t.pid).includes(q))
  }
  return list
})

function formatBytes(b: number): string {
  if (b >= 1073741824) return `${(b / 1073741824).toFixed(1)} GB`
  if (b >= 1048576) return `${(b / 1048576).toFixed(1)} MB`
  if (b >= 1024) return `${(b / 1024).toFixed(1)} KB`
  return `${b} B`
}

function trafficPct(bytes: number): number {
  const max = Math.max(...store.network.map(t => t.bytes_in + t.bytes_out), 1)
  return ((bytes) / max) * 100
}
</script>

<template>
  <div>
    <!-- Search + traffic summary (airi filter panel style) -->
    <div class="glass-card mb-4 flex items-center gap-4">
      <div class="relative flex-1">
        <div class="absolute left-3 top-1/2 -translate-y-1/2 i-solar-magnifer-bold text-neutral-500" />
        <input
          v-model="search"
          type="text"
          placeholder="Filter by name or PID..."
          class="input-glass pl-9"
        />
      </div>
      <div class="flex items-center gap-3 text-xs tabular-nums">
        <!-- airi-style direction badges: pink=incoming, blue=outgoing -->
        <span class="badge-pink text-[10px]">&#8595; {{ formatBytes(totalIn) }}</span>
        <span class="badge-blue text-[10px]">&#8593; {{ formatBytes(totalOut) }}</span>
        <span class="text-dim">{{ filtered.length }} apps</span>
      </div>
    </div>

    <!-- Network list -->
    <div class="glass overflow-hidden divide-y divide-neutral-800/50">
      <div
        v-for="t in filtered"
        :key="t.pid"
        class="glass-hover"
      >
        <div
          class="px-4 py-3 flex items-center gap-4 cursor-pointer"
          @click="expanded = expanded === t.pid ? null : t.pid"
        >
          <div
            class="text-[10px] transition-transform duration-150 text-neutral-600"
            :class="expanded === t.pid ? 'rotate-90' : ''"
          >&#9654;</div>
          <div class="flex-1 min-w-0">
            <div class="text-sm text-neutral-200 truncate">{{ t.name }}</div>
            <div class="text-[10px] text-dim tabular-nums">PID {{ t.pid }}</div>
          </div>

          <!-- Traffic proportion bar -->
          <div class="w-32 hidden md:block">
            <div class="w-full h-1.5 bg-white/5 rounded-full overflow-hidden flex gap-px">
              <div
                class="h-full bg-pink-500/50 rounded-l-full transition-all duration-500"
                :style="{ width: `${trafficPct(t.bytes_in)}%` }"
              />
              <div
                class="h-full bg-blue-500/50 rounded-r-full transition-all duration-500"
                :style="{ width: `${trafficPct(t.bytes_out)}%` }"
              />
            </div>
          </div>

          <div class="flex items-center gap-3 text-xs tabular-nums">
            <span class="badge-pink text-[10px]">&#8595; {{ formatBytes(t.bytes_in) }}</span>
            <span class="badge-blue text-[10px]">&#8593; {{ formatBytes(t.bytes_out) }}</span>
            <span class="badge-gray text-[10px]">{{ t.connections.length }} conn</span>
          </div>
        </div>

        <!-- Expanded connection details -->
        <div v-if="expanded === t.pid && t.connections.length > 0" class="mx-4 mb-3 rounded-lg bg-neutral-900/70 border border-neutral-800/80 p-3">
          <table class="w-full text-xs">
            <thead>
              <tr class="table-header text-[10px]">
                <th class="py-1 text-left">Proto</th>
                <th class="py-1 text-left">Local</th>
                <th class="py-1 text-left">Remote</th>
                <th class="py-1 text-left">State</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(c, i) in t.connections" :key="i" class="text-neutral-400 border-t border-neutral-800/30">
                <td class="py-1 pr-3 text-dim">{{ c.protocol }}</td>
                <td class="py-1 pr-3 font-mono text-neutral-400">{{ c.local_addr }}:{{ c.local_port }}</td>
                <td class="py-1 pr-3 font-mono text-neutral-200">{{ c.remote_addr }}:{{ c.remote_port }}</td>
                <td class="py-1">
                  <span
                    :class="c.state === 'ESTABLISHED' ? 'badge-green' : c.state === 'LISTEN' ? 'badge-blue' : c.state === 'CLOSE_WAIT' ? 'badge-yellow' : 'badge-gray'"
                    class="text-[10px]"
                  >
                    {{ c.state || '-' }}
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <div v-if="filtered.length === 0" class="px-4 py-12 text-center text-dim text-sm">
        No network activity detected.
      </div>
    </div>
  </div>
</template>
