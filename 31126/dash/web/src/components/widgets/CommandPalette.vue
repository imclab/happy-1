<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from 'vue'
import { useRouter } from 'vue-router'
import { useDashStore } from '@/stores/dash'
import { useApi } from '@/composables/useApi'

const router = useRouter()
const store = useDashStore()
const api = useApi()

const open = ref(false)
const query = ref('')
const selectedIdx = ref(0)
const inputRef = ref<HTMLInputElement | null>(null)

interface PaletteItem {
  id: string
  type: 'nav' | 'process' | 'action' | 'daemon'
  label: string
  sub: string
  icon: string
  action: () => void
}

const navItems: PaletteItem[] = [
  { id: 'nav-processes', type: 'nav', label: 'Processes', sub: 'View process table', icon: 'i-solar-cpu-bold', action: () => router.push('/processes') },
  { id: 'nav-system', type: 'nav', label: 'System', sub: 'CPU, memory, disk, battery', icon: 'i-solar-monitor-bold', action: () => router.push('/system') },
  { id: 'nav-daemons', type: 'nav', label: 'Daemons', sub: 'Launch agents and daemons', icon: 'i-solar-server-bold', action: () => router.push('/daemons') },
  { id: 'nav-network', type: 'nav', label: 'Network', sub: 'Connections per process', icon: 'i-solar-global-bold', action: () => router.push('/network') },
  { id: 'nav-login', type: 'nav', label: 'Login Items', sub: 'Startup items', icon: 'i-solar-login-3-bold', action: () => router.push('/login-items') },
  { id: 'nav-actions', type: 'nav', label: 'Actions', sub: 'Quick system maintenance', icon: 'i-solar-bolt-bold', action: () => router.push('/actions') },
]

const actionItems: PaletteItem[] = [
  { id: 'act-zombies', type: 'action', label: 'Kill Zombie Processes', sub: 'Remove idle zero-memory processes', icon: 'i-solar-close-circle-bold', action: () => api.systemAction('kill-zombies') },
  { id: 'act-dns', type: 'action', label: 'Flush DNS Cache', sub: 'Clear system DNS resolver cache', icon: 'i-solar-refresh-bold', action: () => api.systemAction('clear-dns-cache') },
  { id: 'act-font', type: 'action', label: 'Clear Font Cache', sub: 'Remove cached font data', icon: 'i-solar-text-bold', action: () => api.systemAction('clear-font-cache') },
]

const results = computed<PaletteItem[]>(() => {
  const q = query.value.toLowerCase().trim()
  const items: PaletteItem[] = []

  // Navigation
  for (const nav of navItems) {
    if (!q || nav.label.toLowerCase().includes(q) || nav.sub.toLowerCase().includes(q)) {
      items.push(nav)
    }
  }

  // Actions
  for (const act of actionItems) {
    if (!q || act.label.toLowerCase().includes(q) || act.sub.toLowerCase().includes(q)) {
      items.push(act)
    }
  }

  // Processes (only when searching)
  if (q.length >= 2) {
    const matches = store.processes
      .filter(p => p.name.toLowerCase().includes(q) || String(p.pid).includes(q) || p.command.join(' ').toLowerCase().includes(q))
      .slice(0, 8)
    for (const p of matches) {
      items.push({
        id: `proc-${p.pid}`,
        type: 'process',
        label: `${p.name} (PID ${p.pid})`,
        sub: `CPU ${p.cpu_percent.toFixed(1)}% · MEM ${(p.memory_bytes / 1048576).toFixed(0)}M · ${p.user}`,
        icon: 'i-solar-cpu-bold',
        action: () => { router.push('/processes'); query.value = p.name },
      })
    }

    // Daemons
    const dMatches = store.daemons
      .filter(d => d.label.toLowerCase().includes(q))
      .slice(0, 5)
    for (const d of dMatches) {
      items.push({
        id: `daemon-${d.label}`,
        type: 'daemon',
        label: d.label,
        sub: `${d.source} · ${typeof d.state === 'string' ? d.state : 'Error'}`,
        icon: 'i-solar-server-bold',
        action: () => router.push('/daemons'),
      })
    }
  }

  return items
})

watch(query, () => { selectedIdx.value = 0 })

function execute(item: PaletteItem) {
  item.action()
  close()
}

function close() {
  open.value = false
  query.value = ''
  selectedIdx.value = 0
}

function onKeydown(e: KeyboardEvent) {
  // Cmd+K or Ctrl+K to open
  if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
    e.preventDefault()
    open.value = !open.value
    if (open.value) {
      nextTick(() => inputRef.value?.focus())
    }
    return
  }

  if (!open.value) return

  if (e.key === 'Escape') {
    close()
  } else if (e.key === 'ArrowDown') {
    e.preventDefault()
    selectedIdx.value = Math.min(selectedIdx.value + 1, results.value.length - 1)
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    selectedIdx.value = Math.max(selectedIdx.value - 1, 0)
  } else if (e.key === 'Enter') {
    e.preventDefault()
    const item = results.value[selectedIdx.value]
    if (item) execute(item)
  }
}

watch(open, (v) => {
  if (v) nextTick(() => inputRef.value?.focus())
})

onMounted(() => window.addEventListener('keydown', onKeydown))
onUnmounted(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <Teleport to="body">
    <!-- Backdrop -->
    <Transition name="fade">
      <div
        v-if="open"
        class="fixed inset-0 z-[60] bg-black/60 backdrop-blur-sm"
        @click="close"
      />
    </Transition>

    <!-- Palette -->
    <Transition name="scale">
      <div
        v-if="open"
        class="fixed top-[20%] left-1/2 -translate-x-1/2 z-[61] w-full max-w-lg bg-neutral-950/95 backdrop-blur-xl border border-neutral-800/60 rounded-xl shadow-2xl overflow-hidden"
      >
        <!-- Input -->
        <div class="flex items-center gap-3 px-4 py-3 border-b border-neutral-800/50">
          <div class="i-solar-magnifer-bold text-neutral-500" />
          <input
            ref="inputRef"
            v-model="query"
            type="text"
            placeholder="Search processes, daemons, views, actions..."
            class="flex-1 bg-transparent text-sm text-neutral-200 outline-none placeholder-neutral-600"
          />
          <kbd class="text-[10px] text-neutral-600 bg-white/5 px-1.5 py-0.5 rounded border border-neutral-800/50">ESC</kbd>
        </div>

        <!-- Results -->
        <div class="max-h-80 overflow-y-auto p-1.5">
          <div v-if="results.length === 0" class="px-4 py-8 text-center text-dim text-sm">
            No results found
          </div>

          <button
            v-for="(item, i) in results"
            :key="item.id"
            class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-left transition-colors"
            :class="i === selectedIdx ? 'bg-white/6 text-neutral-100' : 'text-neutral-400 hover:bg-white/3'"
            @click="execute(item)"
            @mouseenter="selectedIdx = i"
          >
            <div :class="item.icon" class="text-sm flex-shrink-0" :style="{ color: item.type === 'nav' ? '#818cf8' : item.type === 'action' ? '#f59e0b' : item.type === 'process' ? '#22d3ee' : '#a78bfa' }" />
            <div class="flex-1 min-w-0">
              <div class="text-xs truncate">{{ item.label }}</div>
              <div class="text-[10px] text-neutral-600 truncate">{{ item.sub }}</div>
            </div>
            <span
              class="text-[9px] px-1.5 py-0.5 rounded"
              :class="item.type === 'nav' ? 'badge-blue' : item.type === 'action' ? 'badge-yellow' : item.type === 'process' ? 'badge-green' : 'badge-purple'"
            >{{ item.type }}</span>
          </button>
        </div>

        <!-- Footer -->
        <div class="px-4 py-2 border-t border-neutral-800/50 flex items-center gap-4 text-[10px] text-neutral-600">
          <span><kbd class="bg-white/5 px-1 py-0.5 rounded border border-neutral-800/50">↑↓</kbd> navigate</span>
          <span><kbd class="bg-white/5 px-1 py-0.5 rounded border border-neutral-800/50">↵</kbd> select</span>
          <span><kbd class="bg-white/5 px-1 py-0.5 rounded border border-neutral-800/50">⌘K</kbd> toggle</span>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.fade-enter-active, .fade-leave-active { transition: opacity 0.15s ease; }
.fade-enter-from, .fade-leave-to { opacity: 0; }

.scale-enter-active, .scale-leave-active { transition: all 0.15s ease; }
.scale-enter-from, .scale-leave-to { opacity: 0; transform: translate(-50%, 0) scale(0.96); }
.scale-enter-to { transform: translate(-50%, 0) scale(1); }
</style>
