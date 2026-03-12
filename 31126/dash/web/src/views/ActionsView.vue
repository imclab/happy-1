<script setup lang="ts">
import { ref, computed } from 'vue'
import { useApi } from '@/composables/useApi'
import { useDashStore } from '@/stores/dash'
import ConfirmDialog from '@/components/widgets/ConfirmDialog.vue'

const api = useApi()
const store = useDashStore()

interface QuickAction {
  id: string
  label: string
  description: string
  icon: string
  badge: string
  danger: boolean
}

const actions: QuickAction[] = [
  {
    id: 'kill-zombies',
    label: 'Kill Zombie Processes',
    description: 'Terminate processes using 0% CPU and 0 memory (defunct/zombie)',
    icon: 'i-solar-ghost-bold',
    badge: 'badge-red',
    danger: true,
  },
  {
    id: 'kill-high-cpu',
    label: 'Kill High-CPU Processes',
    description: 'Terminate user-owned processes using >90% CPU (excludes root and dash)',
    icon: 'i-solar-fire-bold',
    badge: 'badge-orange',
    danger: true,
  },
  {
    id: 'clear-dns-cache',
    label: 'Flush DNS Cache',
    description: 'Clear the local DNS resolver cache (dscacheutil -flushcache)',
    icon: 'i-solar-global-bold',
    badge: 'badge-blue',
    danger: false,
  },
  {
    id: 'clear-font-cache',
    label: 'Clear Font Cache',
    description: 'Remove font cache databases — fixes rendering issues (atsutil databases -remove)',
    icon: 'i-solar-text-bold',
    badge: 'badge-purple',
    danger: false,
  },
  {
    id: 'rebuild-spotlight',
    label: 'Rebuild Spotlight Index',
    description: 'Force Spotlight to re-index the root volume (mdutil -E /)',
    icon: 'i-solar-magnifer-bold',
    badge: 'badge-yellow',
    danger: false,
  },
]

const confirmTarget = ref<QuickAction | null>(null)
const lastResult = ref<{ ok: boolean; message: string } | null>(null)
const running = ref<string | null>(null)

const highCpuCount = computed(() =>
  store.processes.filter(p => p.cpu_percent > 90 && p.user !== 'root' && p.name !== 'dash').length
)

const zombieCount = computed(() =>
  store.processes.filter(p => p.cpu_percent < 0.01 && p.memory_bytes === 0).length
)

function badgeCount(id: string): string | undefined {
  if (id === 'kill-high-cpu' && highCpuCount.value > 0) return `${highCpuCount.value}`
  if (id === 'kill-zombies' && zombieCount.value > 0) return `${zombieCount.value}`
  return undefined
}

async function executeAction() {
  if (!confirmTarget.value) return
  const action = confirmTarget.value
  running.value = action.id
  confirmTarget.value = null

  try {
    const res: any = await api.systemAction(action.id)
    const msg = res.message || (res.killed !== undefined
      ? `${Array.isArray(res.killed) ? res.killed.length : res.killed} processes terminated`
      : 'Done')
    lastResult.value = { ok: true, message: msg }
  } catch (e: any) {
    lastResult.value = { ok: false, message: e.message }
  } finally {
    running.value = null
    setTimeout(() => { lastResult.value = null }, 5000)
  }
}
</script>

<template>
  <div>
    <!-- Result toast -->
    <Transition name="fade">
      <div
        v-if="lastResult"
        class="mb-4 glass-card flex items-center gap-3"
        :class="lastResult.ok ? 'border-emerald-500/30' : 'border-red-500/30'"
      >
        <div
          class="text-sm"
          :class="lastResult.ok ? 'i-solar-check-circle-bold text-emerald-400' : 'i-solar-danger-triangle-bold text-red-400'"
        />
        <span class="text-sm" :class="lastResult.ok ? 'text-emerald-300' : 'text-red-300'">
          {{ lastResult.message }}
        </span>
      </div>
    </Transition>

    <!-- Actions grid -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
      <div
        v-for="action in actions"
        :key="action.id"
        class="glass-card cursor-pointer glass-hover group"
        @click="confirmTarget = action"
      >
        <div class="flex items-start gap-3">
          <div
            class="w-9 h-9 rounded-lg bg-white/4 flex items-center justify-center shrink-0 group-hover:bg-white/8 transition-colors"
          >
            <div :class="action.icon" class="text-lg text-neutral-400 group-hover:text-neutral-200 transition-colors" />
          </div>
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-sm text-neutral-200 font-medium">{{ action.label }}</span>
              <span v-if="badgeCount(action.id)" :class="action.badge" class="text-[10px]">
                {{ badgeCount(action.id) }}
              </span>
              <div
                v-if="running === action.id"
                class="w-3 h-3 border-2 border-primary-400 border-t-transparent rounded-full animate-spin"
              />
            </div>
            <p class="text-xs text-neutral-500 mt-0.5">{{ action.description }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- System summary -->
    <div class="glass-card mt-4">
      <h3 class="text-xs text-neutral-500 uppercase tracking-wider mb-3">System Summary</h3>
      <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
        <div>
          <span class="text-dim text-xs">Processes</span>
          <p class="text-neutral-200 tabular-nums">{{ store.processes.length }}</p>
        </div>
        <div>
          <span class="text-dim text-xs">Daemons</span>
          <p class="text-neutral-200 tabular-nums">{{ store.daemons.length }}</p>
        </div>
        <div>
          <span class="text-dim text-xs">Network Connections</span>
          <p class="text-neutral-200 tabular-nums">{{ store.network.length }}</p>
        </div>
        <div>
          <span class="text-dim text-xs">Login Items</span>
          <p class="text-neutral-200 tabular-nums">{{ store.loginItems.length }}</p>
        </div>
      </div>
    </div>

    <ConfirmDialog
      :open="!!confirmTarget"
      :title="confirmTarget?.label ?? ''"
      :message="confirmTarget?.description ?? ''"
      confirm-label="Execute"
      :danger="confirmTarget?.danger ?? false"
      @confirm="executeAction"
      @cancel="confirmTarget = null"
    />
  </div>
</template>

<style scoped>
.fade-enter-active, .fade-leave-active {
  transition: opacity 0.3s ease;
}
.fade-enter-from, .fade-leave-to {
  opacity: 0;
}
</style>
