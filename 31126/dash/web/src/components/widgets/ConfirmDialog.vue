<script setup lang="ts">
defineProps<{
  open: boolean
  title: string
  message: string
  confirmLabel?: string
  danger?: boolean
}>()

const emit = defineEmits<{
  confirm: []
  cancel: []
}>()
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div v-if="open" class="fixed inset-0 z-50 flex items-center justify-center">
        <div class="absolute inset-0 bg-black/60" @click="emit('cancel')" />
        <div class="glass relative z-10 p-6 max-w-sm w-full mx-4 shadow-2xl">
          <h3 class="text-heading text-lg mb-2">{{ title }}</h3>
          <p class="text-neutral-400 text-sm">{{ message }}</p>
          <slot name="extra" />
          <div class="flex justify-end gap-3 mt-5">
            <button
              class="px-4 py-1.5 text-sm rounded-lg bg-neutral-800 text-neutral-300 hover:bg-neutral-700 transition"
              @click="emit('cancel')"
            >
              Cancel
            </button>
            <button
              class="px-4 py-1.5 text-sm rounded-lg transition font-medium"
              :class="danger
                ? 'bg-red-600 text-white hover:bg-red-500'
                : 'bg-primary-600 text-white hover:bg-primary-500'"
              @click="emit('confirm')"
            >
              {{ confirmLabel ?? 'Confirm' }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
