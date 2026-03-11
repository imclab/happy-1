<script setup lang="ts">
import { computed } from 'vue'
import { useDashStore } from '@/stores/dash'

const props = defineProps<{ connected: boolean }>()
const store = useDashStore()

const lastUpdateAgo = computed(() => {
  if (!store.lastUpdate) return 'never'
  const ago = Math.floor((Date.now() - store.lastUpdate) / 1000)
  if (ago < 2) return 'just now'
  return `${ago}s ago`
})

const loadAvg = computed(() => {
  const la = store.system?.load_average
  if (!la) return '...'
  return `${la[0].toFixed(2)} ${la[1].toFixed(2)} ${la[2].toFixed(2)}`
})
</script>

<template>
  <footer class="bg-neutral-950/60 border-t border-neutral-800/80 px-4 py-1.5 flex items-center gap-4 text-xs text-neutral-500">
    <div class="flex items-center gap-1.5">
      <div
        class="w-1.5 h-1.5 rounded-full"
        :class="props.connected ? 'bg-emerald-400 animate-pulse-dot' : 'bg-red-500'"
      />
      <span>{{ props.connected ? 'Live' : 'Disconnected' }}</span>
    </div>
    <div class="w-px h-3 bg-white/8" />
    <span class="tabular-nums">Load {{ loadAvg }}</span>
    <div class="flex-1" />
    <span>{{ lastUpdateAgo }}</span>
  </footer>
</template>
