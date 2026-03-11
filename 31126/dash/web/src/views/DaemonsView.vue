<script setup lang="ts">
import { ref, computed } from 'vue'
import { useDashStore } from '@/stores/dash'
import { useApi } from '@/composables/useApi'
import type { DaemonInfo } from '@/types'

const store = useDashStore()
const api = useApi()

const search = ref('')
const stateFilter = ref<string>('all')
const sourceFilter = ref<string>('all')
const expanded = ref<string | null>(null)

const filtered = computed(() => {
  let list = store.daemons
  const q = search.value.toLowerCase()
  if (q) {
    list = list.filter(d => d.label.toLowerCase().includes(q))
  }
  if (stateFilter.value !== 'all') {
    list = list.filter(d => {
      const state = typeof d.state === 'string' ? d.state : 'Error'
      return state === stateFilter.value
    })
  }
  if (sourceFilter.value !== 'all') {
    list = list.filter(d => d.source === sourceFilter.value)
  }
  return list
})

const stateCounts = computed(() => {
  const counts: Record<string, number> = { Running: 0, Loaded: 0, NotLoaded: 0, Disabled: 0 }
  for (const d of store.daemons) {
    const s = typeof d.state === 'string' ? d.state : 'Error'
    counts[s] = (counts[s] ?? 0) + 1
  }
  return counts
})

function stateLabel(d: DaemonInfo): string {
  if (typeof d.state === 'string') return d.state
  return 'Error'
}

function stateBadge(d: DaemonInfo): string {
  const s = stateLabel(d)
  switch (s) {
    case 'Running': return 'badge-green'
    case 'Loaded': return 'badge-blue'
    case 'Disabled': return 'badge-yellow'
    case 'NotLoaded': return 'badge-gray'
    default: return 'badge-red'
  }
}

// airi-style channel badges: orange=system, violet=library, lime=user
function sourceBadge(source: string): string {
  if (source.includes('System')) return 'badge-orange'
  if (source.includes('Library')) return 'badge-purple'
  if (source.includes('User')) return 'badge-lime'
  return 'badge-gray'
}

function sourceShort(source: string): string {
  return source.replace('Daemon', '').replace('Agent', 'Agt')
}

async function daemonAction(d: DaemonInfo, action: string) {
  try {
    await api.daemonAction(d.label, action, d.plist_path)
  } catch (e: any) {
    alert(`Failed: ${e.message}`)
  }
}
</script>

<template>
  <div>
    <!-- Filter panel (airi glass-filter style) -->
    <div class="glass-card mb-4 flex flex-wrap items-center gap-3">
      <div class="relative flex-1 min-w-48">
        <div class="absolute left-3 top-1/2 -translate-y-1/2 i-solar-magnifer-bold text-neutral-500" />
        <input
          v-model="search"
          type="text"
          placeholder="Filter daemons..."
          class="input-glass pl-9"
        />
      </div>

      <select
        v-model="stateFilter"
        class="bg-white/4 border border-neutral-800 rounded-lg px-3 py-2 text-xs text-neutral-300 outline-none focus:border-primary-500/40 transition"
      >
        <option value="all">All States</option>
        <option value="Running">Running ({{ stateCounts.Running }})</option>
        <option value="Loaded">Loaded ({{ stateCounts.Loaded }})</option>
        <option value="NotLoaded">Not Loaded ({{ stateCounts.NotLoaded }})</option>
        <option value="Disabled">Disabled ({{ stateCounts.Disabled }})</option>
      </select>

      <select
        v-model="sourceFilter"
        class="bg-white/4 border border-neutral-800 rounded-lg px-3 py-2 text-xs text-neutral-300 outline-none focus:border-primary-500/40 transition"
      >
        <option value="all">All Sources</option>
        <option value="SystemDaemon">System Daemon</option>
        <option value="LibraryDaemon">Library Daemon</option>
        <option value="UserDaemon">User Daemon</option>
        <option value="SystemAgent">System Agent</option>
        <option value="LibraryAgent">Library Agent</option>
        <option value="UserAgent">User Agent</option>
      </select>

      <span class="text-xs text-dim tabular-nums">{{ filtered.length }}<span class="text-neutral-600"> / {{ store.daemons.length }}</span></span>
    </div>

    <!-- Daemon list -->
    <div class="glass overflow-hidden">
      <div class="divide-y divide-neutral-800/50">
        <div
          v-for="d in filtered"
          :key="d.label"
          class="glass-hover"
        >
          <div
            class="px-4 py-2.5 flex items-center gap-3 cursor-pointer"
            @click="expanded = expanded === d.label ? null : d.label"
          >
            <div
              class="text-[10px] transition-transform duration-150 text-neutral-600"
              :class="expanded === d.label ? 'rotate-90' : ''"
            >&#9654;</div>
            <!-- airi-style source badge -->
            <span :class="sourceBadge(d.source)" class="text-[10px]">{{ sourceShort(d.source) }}</span>
            <span class="flex-1 text-sm text-neutral-200 font-mono text-xs truncate">{{ d.label }}</span>
            <span :class="stateBadge(d)" class="text-[10px]">{{ stateLabel(d) }}</span>
            <span v-if="d.running_pid" class="text-[10px] text-dim tabular-nums">PID {{ d.running_pid }}</span>
            <div v-if="d.sip_protected" class="i-solar-shield-check-bold text-neutral-600 text-xs" title="SIP protected" />
          </div>

          <!-- Expanded detail pane (airi data-pane style) -->
          <div v-if="expanded === d.label" class="mx-4 mb-3 rounded-lg bg-neutral-900/70 border border-neutral-800/80 p-3">
            <div class="grid grid-cols-[6rem_1fr] gap-y-1.5 text-xs">
              <span class="text-dim">Source</span>
              <span :class="sourceBadge(d.source)" class="text-[10px] w-fit">{{ d.source }}</span>

              <template v-if="d.program">
                <span class="text-dim">Program</span>
                <span class="text-neutral-300 font-mono truncate">{{ d.program }}</span>
              </template>

              <template v-if="d.program_arguments">
                <span class="text-dim">Arguments</span>
                <code class="code-block py-1 px-2 text-[10px]">{{ d.program_arguments.join(' ') }}</code>
              </template>

              <span class="text-dim">Run at load</span>
              <span :class="d.run_at_load ? 'text-emerald-400' : 'text-neutral-500'">{{ d.run_at_load }}</span>

              <span class="text-dim">Plist</span>
              <span class="text-neutral-500 font-mono truncate text-[10px]">{{ d.plist_path }}</span>

              <template v-if="d.exit_status !== null">
                <span class="text-dim">Exit status</span>
                <span class="tabular-nums" :class="d.exit_status === 0 ? 'text-neutral-400' : 'text-amber-400'">{{ d.exit_status }}</span>
              </template>
            </div>

            <div v-if="!d.sip_protected" class="flex gap-2 mt-3 pt-3 border-t border-neutral-800/50">
              <button
                v-if="stateLabel(d) !== 'Running'"
                class="btn-primary text-xs py-1"
                @click.stop="daemonAction(d, 'enable')"
              >Enable</button>
              <button
                v-if="stateLabel(d) === 'Running' || stateLabel(d) === 'Loaded'"
                class="btn-danger text-xs py-1"
                @click.stop="daemonAction(d, 'disable')"
              >Disable</button>
              <button
                class="btn-ghost text-xs py-1"
                @click.stop="daemonAction(d, 'kickstart')"
              >Restart</button>
            </div>
            <div v-else class="mt-2 rounded-md border border-neutral-800/50 bg-neutral-800/30 px-2 py-1.5 text-[10px] text-neutral-500">
              SIP protected — cannot modify this daemon
            </div>
          </div>
        </div>

        <div v-if="filtered.length === 0" class="px-4 py-12 text-center text-dim text-sm">
          No daemons match your filters.
        </div>
      </div>
    </div>
  </div>
</template>
