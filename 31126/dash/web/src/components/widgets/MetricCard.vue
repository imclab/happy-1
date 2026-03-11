<script setup lang="ts">
defineProps<{
  label: string
  value: string
  sub?: string
}>()
</script>

<template>
  <div class="glass-card group hover:border-white/10 transition-colors duration-200">
    <div class="text-[10px] text-dim uppercase tracking-widest mb-1.5">{{ label }}</div>
    <div class="text-2xl font-semibold text-neutral-100 tabular-nums leading-none">{{ value }}</div>
    <div v-if="sub" class="text-xs text-dim mt-1">{{ sub }}</div>
    <slot />
  </div>
</template>
