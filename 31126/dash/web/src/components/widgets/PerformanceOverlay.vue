<script setup lang="ts">
import { ref, onMounted, onUnmounted, computed } from 'vue'
import { useDashStore } from '@/stores/dash'

const store = useDashStore()
const visible = ref(false)
const collapsed = ref(false)

// FPS tracking
const fps = ref(0)
const fpsHistory = ref<number[]>([])
const frameTimesMs = ref<number[]>([])
let lastFrameTime = 0
let frameCount = 0
let lastFpsUpdate = 0
let rafId = 0

// WS message rate
const msgRate = ref(0)
let msgCount = 0
let lastMsgUpdate = 0

// Memory (JS heap if available)
const heapUsed = ref(0)
const heapTotal = ref(0)

function measureFrame(now: number) {
  frameCount++
  if (lastFrameTime > 0) {
    frameTimesMs.value.push(now - lastFrameTime)
    if (frameTimesMs.value.length > 60) frameTimesMs.value.shift()
  }
  lastFrameTime = now

  if (now - lastFpsUpdate >= 1000) {
    fps.value = frameCount
    fpsHistory.value.push(frameCount)
    if (fpsHistory.value.length > 60) fpsHistory.value.shift()
    frameCount = 0
    lastFpsUpdate = now

    // Update memory
    const perf = (performance as any)
    if (perf.memory) {
      heapUsed.value = perf.memory.usedJSHeapSize
      heapTotal.value = perf.memory.jsHeapSizeLimit
    }

    // WS message rate
    msgRate.value = msgCount
    msgCount = 0
    lastMsgUpdate = now
  }

  rafId = requestAnimationFrame(measureFrame)
}

// Intercept store updates to count messages
const originalHandler = store.handleMessage
const wrappedHandler = (msg: any) => {
  msgCount++
  originalHandler(msg)
}

const avgFps = computed(() => {
  const h = fpsHistory.value
  if (h.length === 0) return 0
  return Math.round(h.reduce((a, b) => a + b, 0) / h.length)
})

const p95FrameTime = computed(() => {
  const sorted = [...frameTimesMs.value].sort((a, b) => a - b)
  if (sorted.length === 0) return 0
  const idx = Math.floor(sorted.length * 0.95)
  return sorted[idx]?.toFixed(1) ?? 0
})

const fpsColor = computed(() => {
  if (fps.value >= 55) return 'text-emerald-400'
  if (fps.value >= 30) return 'text-amber-400'
  return 'text-red-400'
})

function formatBytes(b: number): string {
  if (b >= 1073741824) return `${(b / 1073741824).toFixed(1)}G`
  if (b >= 1048576) return `${(b / 1048576).toFixed(0)}M`
  return `${(b / 1024).toFixed(0)}K`
}

// Mini histogram SVG
function histogramPath(data: number[], maxVal: number): string {
  if (data.length < 2) return ''
  const w = 120
  const h = 20
  const step = w / (data.length - 1)
  return data.map((v, i) => {
    const x = i * step
    const y = h - (Math.min(v, maxVal) / maxVal) * h
    return `${i === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`
  }).join(' ')
}

// Toggle with Shift+P
function onKeydown(e: KeyboardEvent) {
  if (e.shiftKey && e.key === 'P') {
    visible.value = !visible.value
  }
}

onMounted(() => {
  rafId = requestAnimationFrame(measureFrame)
  lastFpsUpdate = performance.now()
  lastMsgUpdate = performance.now()
  store.handleMessage = wrappedHandler as any
  window.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  cancelAnimationFrame(rafId)
  store.handleMessage = originalHandler
  window.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <Teleport to="body">
    <!-- Toggle button (always visible) -->
    <button
      class="fixed bottom-12 left-3 z-50 w-7 h-7 rounded-md bg-neutral-900/80 backdrop-blur-sm border border-neutral-800/50 flex items-center justify-center text-neutral-500 hover:text-primary-400 hover:border-primary-500/30 transition-all"
      title="Performance Overlay (Shift+P)"
      @click="visible = !visible"
    >
      <div class="i-solar-chart-2-bold-duotone text-xs" />
    </button>

    <!-- Overlay panel -->
    <Transition name="slide-up">
      <div
        v-if="visible"
        class="fixed bottom-12 left-12 z-50 bg-neutral-950/90 backdrop-blur-xl border border-neutral-800/60 rounded-xl shadow-2xl overflow-hidden"
        :class="collapsed ? 'w-44' : 'w-64'"
      >
        <!-- Header -->
        <div
          class="px-3 py-1.5 flex items-center gap-2 border-b border-neutral-800/50 cursor-pointer select-none"
          @click="collapsed = !collapsed"
        >
          <div class="i-solar-chart-2-bold-duotone text-primary-400 text-xs" />
          <span class="text-[10px] text-neutral-400 font-medium tracking-wider uppercase">Performance</span>
          <div class="flex-1" />
          <span class="text-[10px] text-neutral-600">{{ collapsed ? '▸' : '▾' }}</span>
        </div>

        <!-- Content -->
        <div v-if="!collapsed" class="p-3 space-y-2.5">
          <!-- FPS -->
          <div>
            <div class="flex items-center justify-between mb-1">
              <span class="text-[10px] text-neutral-500">FPS</span>
              <span class="text-xs tabular-nums font-medium" :class="fpsColor">{{ fps }}</span>
            </div>
            <svg width="120" height="20" class="w-full">
              <path
                :d="histogramPath(fpsHistory, 70)"
                fill="none"
                stroke="currentColor"
                stroke-width="1"
                class="text-primary-500/60"
              />
            </svg>
            <div class="flex justify-between text-[9px] text-neutral-600 mt-0.5">
              <span>avg {{ avgFps }}</span>
              <span>p95 {{ p95FrameTime }}ms</span>
            </div>
          </div>

          <!-- WS Rate -->
          <div class="flex items-center justify-between">
            <span class="text-[10px] text-neutral-500">WS msg/s</span>
            <span class="text-xs tabular-nums text-neutral-300">{{ msgRate }}</span>
          </div>

          <!-- JS Heap -->
          <div v-if="heapTotal > 0">
            <div class="flex items-center justify-between mb-1">
              <span class="text-[10px] text-neutral-500">JS Heap</span>
              <span class="text-[10px] tabular-nums text-neutral-400">{{ formatBytes(heapUsed) }} / {{ formatBytes(heapTotal) }}</span>
            </div>
            <div class="w-full h-1 bg-white/5 rounded-full overflow-hidden">
              <div
                class="h-full bg-violet-500/50 rounded-full transition-all duration-300"
                :style="{ width: `${(heapUsed / heapTotal) * 100}%` }"
              />
            </div>
          </div>

          <!-- System (from backend) -->
          <div v-if="store.system" class="pt-1 border-t border-neutral-800/40 space-y-1">
            <div class="flex items-center justify-between">
              <span class="text-[10px] text-neutral-500">Server CPU</span>
              <span
                class="text-[10px] tabular-nums"
                :class="store.system.cpu.global_usage > 80 ? 'text-red-400' : 'text-neutral-400'"
              >{{ store.system.cpu.global_usage.toFixed(0) }}%</span>
            </div>
            <div class="flex items-center justify-between">
              <span class="text-[10px] text-neutral-500">Memory</span>
              <span class="text-[10px] tabular-nums text-neutral-400">
                {{ formatBytes(store.system.memory.used) }} / {{ formatBytes(store.system.memory.total) }}
              </span>
            </div>
            <div class="flex items-center justify-between">
              <span class="text-[10px] text-neutral-500">Load</span>
              <span class="text-[10px] tabular-nums text-neutral-400">
                {{ store.system.load_average[0].toFixed(1) }}
              </span>
            </div>
          </div>
        </div>

        <!-- Collapsed summary -->
        <div v-else class="px-3 py-1.5 flex items-center gap-3">
          <span class="text-xs tabular-nums" :class="fpsColor">{{ fps }}fps</span>
          <span class="text-[10px] tabular-nums text-neutral-500">{{ msgRate }}msg/s</span>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.slide-up-enter-active,
.slide-up-leave-active {
  transition: all 0.2s ease;
}
.slide-up-enter-from,
.slide-up-leave-to {
  opacity: 0;
  transform: translateY(8px);
}
</style>
