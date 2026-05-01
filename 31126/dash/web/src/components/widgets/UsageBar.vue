<script setup lang="ts">
const props = withDefaults(defineProps<{
  value: number
  max?: number
  label?: string
  valueLabel?: string
  size?: 'sm' | 'md' | 'lg'
  thresholds?: { warn: number; danger: number }
}>(), {
  max: 100,
  size: 'md',
  thresholds: () => ({ warn: 50, danger: 80 }),
})

const pct = $computed(() => props.max > 0 ? Math.min((props.value / props.max) * 100, 100) : 0)

const barColor = $computed(() => {
  if (pct > props.thresholds.danger) return 'bg-red-500/70'
  if (pct > props.thresholds.warn) return 'bg-amber-500/60'
  return 'bg-primary-500/50'
})

const textColor = $computed(() => {
  if (pct > props.thresholds.danger) return 'text-red-400'
  if (pct > props.thresholds.warn) return 'text-amber-400'
  return 'text-neutral-400'
})

const heightClass = $computed(() => {
  if (props.size === 'sm') return 'h-1'
  if (props.size === 'lg') return 'h-3'
  return 'h-2'
})
</script>

<template>
  <div class="flex items-center gap-2">
    <span v-if="label" class="text-xs text-dim w-12 flex-shrink-0">{{ label }}</span>
    <div class="flex-1 bg-white/4 rounded-full overflow-hidden" :class="heightClass">
      <div
        class="h-full rounded-full transition-all duration-500"
        :class="barColor"
        :style="{ width: `${pct}%` }"
      />
    </div>
    <span v-if="valueLabel" class="text-xs tabular-nums flex-shrink-0" :class="textColor">
      {{ valueLabel }}
    </span>
  </div>
</template>
