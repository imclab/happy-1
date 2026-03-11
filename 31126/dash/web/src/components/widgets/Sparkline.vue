<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(defineProps<{
  data: number[]
  width?: number
  height?: number
  color?: string
  maxVal?: number
}>(), {
  width: 200,
  height: 32,
  color: '#6366f1',
  maxVal: 100,
})

const path = computed(() => {
  const d = props.data
  if (d.length < 2) return ''
  const w = props.width
  const h = props.height
  const max = props.maxVal
  const step = w / (d.length - 1)

  let p = `M 0 ${h - (d[0] / max) * h}`
  for (let i = 1; i < d.length; i++) {
    const x = i * step
    const y = h - (d[i] / max) * h
    p += ` L ${x} ${y}`
  }
  return p
})

const areaPath = computed(() => {
  if (!path.value) return ''
  return `${path.value} L ${props.width} ${props.height} L 0 ${props.height} Z`
})
</script>

<template>
  <svg :width="width" :height="height" class="overflow-visible">
    <defs>
      <linearGradient id="sparkGrad" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" :stop-color="color" stop-opacity="0.3" />
        <stop offset="100%" :stop-color="color" stop-opacity="0" />
      </linearGradient>
    </defs>
    <path v-if="areaPath" :d="areaPath" fill="url(#sparkGrad)" />
    <path v-if="path" :d="path" fill="none" :stroke="color" stroke-width="1.5" />
  </svg>
</template>
