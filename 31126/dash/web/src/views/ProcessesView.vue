<script setup lang="ts">
import { ref, computed } from 'vue'
import { useDashStore } from '@/stores/dash'
import { useApi } from '@/composables/useApi'
import ConfirmDialog from '@/components/widgets/ConfirmDialog.vue'
import type { ProcessInfo } from '@/types'

const store = useDashStore()
const api = useApi()

const search = ref('')
const sortKey = ref<'cpu_percent' | 'memory_bytes' | 'pid' | 'name'>('cpu_percent')
const sortDesc = ref(true)
const killTarget = ref<ProcessInfo | null>(null)
const killSignal = ref('TERM')
const expanded = ref<number | null>(null)

const filtered = computed(() => {
  let list = store.processes
  const q = search.value.toLowerCase()
  if (q) {
    list = list.filter(
      p => p.name.toLowerCase().includes(q) || p.command.join(' ').toLowerCase().includes(q) || String(p.pid).includes(q)
    )
  }
  const key = sortKey.value
  const dir = sortDesc.value ? -1 : 1
  return [...list].sort((a, b) => {
    if (key === 'name') return dir * a.name.localeCompare(b.name)
    const av = a[key] as number
    const bv = b[key] as number
    return dir * (av - bv)
  })
})

function toggleSort(key: typeof sortKey.value) {
  if (sortKey.value === key) {
    sortDesc.value = !sortDesc.value
  } else {
    sortKey.value = key
    sortDesc.value = true
  }
}

function sortIndicator(key: string) {
  if (sortKey.value !== key) return ''
  return sortDesc.value ? '\u25BE' : '\u25B4'
}

function formatBytes(b: number): string {
  if (b >= 1073741824) return `${(b / 1073741824).toFixed(1)}G`
  if (b >= 1048576) return `${(b / 1048576).toFixed(0)}M`
  if (b >= 1024) return `${(b / 1024).toFixed(0)}K`
  return `${b}B`
}

function cpuBarWidth(pct: number): string {
  return `${Math.min(pct, 100)}%`
}

function formatUptime(startEpoch: number): string {
  if (!startEpoch) return '-'
  const now = Math.floor(Date.now() / 1000)
  const secs = now - startEpoch
  if (secs < 60) return `${secs}s`
  if (secs < 3600) return `${Math.floor(secs / 60)}m`
  if (secs < 86400) return `${Math.floor(secs / 3600)}h ${Math.floor((secs % 3600) / 60)}m`
  return `${Math.floor(secs / 86400)}d ${Math.floor((secs % 86400) / 3600)}h`
}

async function confirmKill() {
  if (!killTarget.value) return
  try {
    await api.killProcess(killTarget.value.pid, killSignal.value)
  } catch (e: any) {
    alert(`Failed: ${e.message}`)
  }
  killTarget.value = null
}
</script>

<template>
  <div>
    <!-- Search bar -->
    <div class="glass-card mb-4 flex items-center gap-4">
      <div class="relative flex-1">
        <div class="absolute left-3 top-1/2 -translate-y-1/2 i-solar-magnifer-bold text-neutral-500" />
        <input
          v-model="search"
          type="text"
          placeholder="Filter by name, command, or PID..."
          class="input-glass pl-9"
        />
      </div>
      <div class="flex items-center gap-3 text-xs text-dim tabular-nums">
        <span>{{ filtered.length }}<span class="text-neutral-600"> / {{ store.processes.length }}</span></span>
      </div>
    </div>

    <!-- Process table -->
    <div class="glass overflow-hidden">
      <div class="overflow-x-auto">
        <table class="w-full text-sm">
          <thead>
            <tr class="table-header border-b border-neutral-800">
              <th class="px-4 py-2.5 text-right cursor-pointer select-none hover:text-neutral-300 transition-colors" @click="toggleSort('pid')">
                PID <span class="text-primary-400">{{ sortIndicator('pid') }}</span>
              </th>
              <th class="px-4 py-2.5 text-left cursor-pointer select-none hover:text-neutral-300 transition-colors" @click="toggleSort('name')">
                Name <span class="text-primary-400">{{ sortIndicator('name') }}</span>
              </th>
              <th class="px-4 py-2.5 text-left">User</th>
              <th class="px-4 py-2.5 text-right cursor-pointer select-none hover:text-neutral-300 transition-colors w-44" @click="toggleSort('cpu_percent')">
                CPU <span class="text-primary-400">{{ sortIndicator('cpu_percent') }}</span>
              </th>
              <th class="px-4 py-2.5 text-right cursor-pointer select-none hover:text-neutral-300 transition-colors" @click="toggleSort('memory_bytes')">
                Memory <span class="text-primary-400">{{ sortIndicator('memory_bytes') }}</span>
              </th>
              <th class="px-4 py-2.5 w-10" />
            </tr>
          </thead>
          <tbody>
            <template v-for="p in filtered" :key="p.pid">
              <tr
                class="table-row group cursor-pointer"
                :class="expanded === p.pid ? 'bg-white/3' : ''"
                @click="expanded = expanded === p.pid ? null : p.pid"
              >
                <td class="table-cell text-right text-neutral-500 text-xs">{{ p.pid }}</td>
                <td class="table-cell text-neutral-200 font-mono text-xs truncate max-w-xs" :title="p.command.join(' ')">
                  <div class="flex items-center gap-1.5">
                    <span
                      class="text-[10px] transition-transform duration-150 text-neutral-600"
                      :class="expanded === p.pid ? 'rotate-90' : ''"
                    >&#9654;</span>
                    {{ p.name }}
                  </div>
                </td>
                <td class="table-cell text-neutral-500 text-xs">{{ p.user }}</td>
                <td class="table-cell text-right">
                  <div class="flex items-center justify-end gap-2">
                    <div class="w-16 h-1 bg-white/4 rounded-full overflow-hidden">
                      <div
                        class="h-full rounded-full transition-all duration-500"
                        :class="p.cpu_percent > 50 ? 'bg-red-500/80' : p.cpu_percent > 10 ? 'bg-amber-500/60' : 'bg-primary-500/40'"
                        :style="{ width: cpuBarWidth(p.cpu_percent) }"
                      />
                    </div>
                    <span
                      class="w-10 text-right tabular-nums text-xs"
                      :class="p.cpu_percent > 50 ? 'text-red-400' : p.cpu_percent > 10 ? 'text-amber-400' : 'text-neutral-400'"
                    >{{ p.cpu_percent.toFixed(1) }}</span>
                  </div>
                </td>
                <td class="table-cell text-right">
                  <span class="tabular-nums text-xs text-neutral-300">{{ formatBytes(p.memory_bytes) }}</span>
                  <span class="text-neutral-600 text-xs ml-1">{{ p.memory_percent.toFixed(1) }}%</span>
                </td>
                <td class="table-cell text-center" @click.stop>
                  <button
                    class="opacity-0 group-hover:opacity-100 text-neutral-500 hover:text-red-400 transition-all p-1"
                    title="Kill process"
                    @click="killTarget = p; killSignal = 'TERM'"
                  >
                    <div class="i-solar-close-circle-bold text-sm" />
                  </button>
                </td>
              </tr>

              <!-- Expanded detail row -->
              <tr v-if="expanded === p.pid">
                <td colspan="6" class="px-0 py-0">
                  <div class="mx-4 mb-3 mt-1 rounded-lg bg-neutral-900/70 border border-neutral-800/80 p-4">
                    <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-xs">
                      <div>
                        <span class="text-neutral-600 block mb-0.5">PID</span>
                        <span class="text-neutral-200 tabular-nums">{{ p.pid }}</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">Parent PID</span>
                        <span class="text-neutral-200 tabular-nums">{{ p.ppid ?? '-' }}</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">User</span>
                        <span class="text-neutral-200">{{ p.user }}</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">Status</span>
                        <span
                          :class="p.status === 'Run' ? 'badge-green' : p.status === 'Sleep' ? 'badge-blue' : p.status === 'Stop' ? 'badge-yellow' : 'badge-gray'"
                          class="text-[10px]"
                        >{{ p.status }}</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">CPU</span>
                        <span class="tabular-nums" :class="p.cpu_percent > 50 ? 'text-red-400' : 'text-neutral-200'">{{ p.cpu_percent.toFixed(2) }}%</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">Memory</span>
                        <span class="text-neutral-200 tabular-nums">{{ formatBytes(p.memory_bytes) }} ({{ p.memory_percent.toFixed(2) }}%)</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">Running</span>
                        <span class="text-neutral-200 tabular-nums">{{ formatUptime(p.start_time) }}</span>
                      </div>
                      <div>
                        <span class="text-neutral-600 block mb-0.5">Started</span>
                        <span class="text-neutral-200 tabular-nums text-[10px]">{{ p.start_time ? new Date(p.start_time * 1000).toLocaleString() : '-' }}</span>
                      </div>
                    </div>
                    <div v-if="p.command.length > 0" class="mt-3 pt-3 border-t border-neutral-800/50">
                      <span class="text-neutral-600 text-xs block mb-1">Command</span>
                      <code class="text-[10px] text-neutral-300 font-mono break-all leading-relaxed">{{ p.command.join(' ') }}</code>
                    </div>
                    <div class="mt-3 pt-3 border-t border-neutral-800/50 flex gap-2">
                      <button
                        class="btn-ghost text-xs"
                        @click.stop="killTarget = p; killSignal = 'TERM'"
                      >
                        <span class="i-solar-close-circle-bold text-red-400 mr-1" />
                        Kill
                      </button>
                      <button
                        class="btn-ghost text-xs"
                        @click.stop="killTarget = p; killSignal = 'STOP'"
                      >
                        <span class="i-solar-pause-circle-bold text-amber-400 mr-1" />
                        Pause
                      </button>
                      <button
                        class="btn-ghost text-xs"
                        @click.stop="killTarget = p; killSignal = 'CONT'"
                      >
                        <span class="i-solar-play-circle-bold text-emerald-400 mr-1" />
                        Resume
                      </button>
                    </div>
                  </div>
                </td>
              </tr>
            </template>
          </tbody>
        </table>
      </div>
    </div>

    <ConfirmDialog
      :open="!!killTarget"
      title="Kill Process"
      :message="`Send ${killSignal} to ${killTarget?.name} (PID ${killTarget?.pid})?`"
      confirm-label="Send Signal"
      danger
      @confirm="confirmKill"
      @cancel="killTarget = null"
    >
      <template #extra>
        <select
          v-model="killSignal"
          class="mt-3 w-full bg-white/4 border border-neutral-800 rounded-lg px-3 py-1.5 text-sm text-neutral-300 outline-none"
        >
          <option value="TERM">SIGTERM (graceful)</option>
          <option value="KILL">SIGKILL (force)</option>
          <option value="HUP">SIGHUP (reload)</option>
          <option value="STOP">SIGSTOP (pause)</option>
          <option value="CONT">SIGCONT (resume)</option>
        </select>
      </template>
    </ConfirmDialog>
  </div>
</template>
