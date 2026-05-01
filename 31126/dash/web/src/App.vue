<script setup lang="ts">
import { useMetricsStream } from '@/composables/useMetricsStream'
import AppHeader from '@/components/layout/AppHeader.vue'
import TabBar from '@/components/layout/TabBar.vue'
import StatusFooter from '@/components/layout/StatusFooter.vue'
import PerformanceOverlay from '@/components/widgets/PerformanceOverlay.vue'
import CommandPalette from '@/components/widgets/CommandPalette.vue'

const { connected } = useMetricsStream()
</script>

<template>
  <div class="min-h-screen flex flex-col bg-[#0a0a0f] noise-overlay">
    <AppHeader />
    <TabBar />
    <main class="flex-1 overflow-auto p-5">
      <router-view />
    </main>
    <StatusFooter :connected="connected" />
    <PerformanceOverlay />
    <CommandPalette />
  </div>
</template>
