<script setup lang="ts">
import { ref, computed } from 'vue'
import { useDashStore } from '@/stores/dash'

const store = useDashStore()
const search = ref('')

const filtered = computed(() => {
  let list = store.loginItems
  const q = search.value.toLowerCase()
  if (q) {
    list = list.filter(i => i.name.toLowerCase().includes(q))
  }
  return list
})

const enabledCount = computed(() => filtered.value.filter(i => i.enabled).length)
</script>

<template>
  <div>
    <div class="glass-card mb-4 flex items-center gap-4">
      <div class="relative flex-1">
        <div class="absolute left-3 top-1/2 -translate-y-1/2 i-solar-magnifer-bold text-neutral-500" />
        <input
          v-model="search"
          type="text"
          placeholder="Filter login items..."
          class="input-glass pl-9"
        />
      </div>
      <div class="flex items-center gap-3 text-xs text-dim tabular-nums">
        <span>{{ enabledCount }} enabled</span>
        <span class="text-neutral-600">{{ filtered.length }} total</span>
      </div>
    </div>

    <div class="glass overflow-hidden">
      <table class="w-full text-sm">
        <thead>
          <tr class="table-header border-b border-white/6">
            <th class="px-4 py-2.5 text-left">Name</th>
            <th class="px-4 py-2.5 text-left">Type</th>
            <th class="px-4 py-2.5 text-center">Status</th>
            <th class="px-4 py-2.5 text-left">Path</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="item in filtered"
            :key="item.name"
            class="table-row"
          >
            <td class="table-cell text-neutral-200 text-xs">{{ item.name }}</td>
            <td class="table-cell">
              <span class="badge-gray text-[10px]">{{ item.item_type }}</span>
            </td>
            <td class="table-cell text-center">
              <span :class="item.enabled ? 'badge-green' : 'badge-yellow'" class="text-[10px]">
                {{ item.enabled ? 'Enabled' : 'Disabled' }}
              </span>
            </td>
            <td class="table-cell text-[10px] text-dim font-mono truncate max-w-xs" :title="item.path ?? ''">
              {{ item.path ?? '-' }}
            </td>
          </tr>
        </tbody>
      </table>

      <div v-if="filtered.length === 0" class="px-4 py-12 text-center text-dim text-sm">
        No login items found.
      </div>
    </div>
  </div>
</template>
