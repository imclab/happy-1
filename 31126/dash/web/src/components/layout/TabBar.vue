<script setup lang="ts">
import { useRoute } from 'vue-router'
import { useDashStore } from '@/stores/dash'
import { computed } from 'vue'

const route = useRoute()
const store = useDashStore()

const tabs = [
  { path: '/processes', label: 'Processes', icon: 'i-solar-cpu-bolt-bold' },
  { path: '/system', label: 'System', icon: 'i-solar-monitor-bold' },
  { path: '/daemons', label: 'Daemons', icon: 'i-solar-settings-bold' },
  { path: '/network', label: 'Network', icon: 'i-solar-global-bold' },
  { path: '/login-items', label: 'Login Items', icon: 'i-solar-login-3-bold' },
  { path: '/actions', label: 'Actions', icon: 'i-solar-bolt-bold' },
  { path: '/agents', label: 'Agents', icon: 'i-solar-robot-2-bold' },
]

const processCount = computed(() => store.processes.length)
const daemonCount = computed(() => store.daemons.length)
const networkCount = computed(() => store.network.length)

function badgeFor(path: string): string | undefined {
  switch (path) {
    case '/processes': return processCount.value > 0 ? `${processCount.value}` : undefined
    case '/daemons': return daemonCount.value > 0 ? `${daemonCount.value}` : undefined
    case '/network': return networkCount.value > 0 ? `${networkCount.value}` : undefined
    default: return undefined
  }
}
</script>

<template>
  <nav class="bg-neutral-950/60 border-b border-neutral-800/80 px-4 flex gap-0.5">
    <router-link
      v-for="tab in tabs"
      :key="tab.path"
      :to="tab.path"
      class="relative px-4 py-2.5 flex items-center gap-2 text-sm transition-colors duration-150"
      :class="route.path === tab.path
        ? 'text-primary-300'
        : 'text-neutral-500 hover:text-neutral-300'"
    >
      <div :class="tab.icon" class="text-[15px]" />
      <span>{{ tab.label }}</span>
      <span
        v-if="badgeFor(tab.path)"
        class="ml-0.5 px-1.5 py-0 rounded-full text-[10px] tabular-nums"
        :class="route.path === tab.path
          ? 'bg-primary-500/15 text-primary-400'
          : 'bg-white/5 text-neutral-500'"
      >
        {{ badgeFor(tab.path) }}
      </span>
      <div
        v-if="route.path === tab.path"
        class="absolute bottom-0 left-2 right-2 h-0.5 bg-primary-400 rounded-full"
      />
    </router-link>
  </nav>
</template>
