<script setup lang="ts">
import { computed, ref } from 'vue'
import { useApi } from '@/composables/useApi'
import type { AgentAuditReport } from '@/types'

const api = useApi()

const audit = ref<AgentAuditReport | null>(null)
const loading = ref(false)
const error = ref<string | null>(null)
const actionMessage = ref<{ ok: boolean; message: string } | null>(null)
const overwrite = ref(false)
const skillPath = ref('')
const runningAction = ref<string | null>(null)

const availableActions = computed(() => audit.value?.supported_actions ?? [])

async function runAudit() {
  loading.value = true
  error.value = null
  try {
    audit.value = await api.getAgentAudit()
  } catch (e: any) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

async function runAction(action: string) {
  runningAction.value = action
  actionMessage.value = null
  try {
    const result = await api.convertAgentArtifact(action, {
      overwrite: overwrite.value,
      skill_path: skillPath.value.trim() || undefined,
    })
    actionMessage.value = { ok: true, message: result.message }
    if (action === 'sync-gemini-md') {
      await runAudit()
    }
  } catch (e: any) {
    actionMessage.value = { ok: false, message: e.message }
  } finally {
    runningAction.value = null
  }
}
</script>

<template>
  <div class="space-y-4">
    <div class="glass-card">
      <div class="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
        <div class="max-w-2xl">
          <h2 class="text-sm font-medium text-neutral-100">Manual Agent Audit</h2>
          <p class="mt-1 text-sm text-neutral-400">
            Deep-scan project and user agent files only when you request it. No background collector,
            no startup overhead, and no automatic mutation of other agent setups.
          </p>
        </div>
        <button
          class="px-3 py-2 rounded-lg bg-primary-500/15 text-primary-300 text-sm hover:bg-primary-500/20 transition-colors disabled:opacity-50"
          :disabled="loading"
          @click="runAudit"
        >
          {{ loading ? 'Running Audit...' : 'Run Audit' }}
        </button>
      </div>
    </div>

    <div
      v-if="actionMessage"
      class="glass-card text-sm"
      :class="actionMessage.ok ? 'border-emerald-500/30 text-emerald-300' : 'border-red-500/30 text-red-300'"
    >
      {{ actionMessage.message }}
    </div>

    <div v-if="error" class="glass-card border-red-500/30 text-sm text-red-300">
      {{ error }}
    </div>

    <template v-if="audit">
      <div class="grid grid-cols-2 gap-3 md:grid-cols-4">
        <div class="glass-card">
          <div class="text-[11px] uppercase tracking-wider text-neutral-500">Startup Overhead</div>
          <div class="mt-2 text-lg text-neutral-100">{{ audit.startup_overhead }}</div>
        </div>
        <div class="glass-card">
          <div class="text-[11px] uppercase tracking-wider text-neutral-500">Compatible Agents</div>
          <div class="mt-2 text-lg text-neutral-100">{{ audit.summary.compatible_agents }}</div>
        </div>
        <div class="glass-card">
          <div class="text-[11px] uppercase tracking-wider text-neutral-500">Artifacts</div>
          <div class="mt-2 text-lg text-neutral-100">{{ audit.summary.artifact_count }}</div>
        </div>
        <div class="glass-card">
          <div class="text-[11px] uppercase tracking-wider text-neutral-500">Converters</div>
          <div class="mt-2 text-lg text-neutral-100">{{ audit.summary.converter_count }}</div>
        </div>
      </div>

      <div class="glass-card">
        <div class="flex items-center justify-between gap-3">
          <div>
            <h3 class="text-sm font-medium text-neutral-100">Manual Conversion</h3>
            <p class="mt-1 text-sm text-neutral-400">
              Actions stay explicit. Nothing runs unless you click it.
            </p>
          </div>
          <label class="flex items-center gap-2 text-xs text-neutral-400">
            <input v-model="overwrite" type="checkbox" class="rounded border-neutral-700 bg-neutral-900" />
            Overwrite existing files
          </label>
        </div>

        <div class="mt-4 grid gap-3 md:grid-cols-[minmax(0,1fr)_auto]">
          <input
            v-model="skillPath"
            type="text"
            placeholder="Optional skill path for agents/openai.yaml generation"
            class="w-full rounded-lg border border-neutral-800 bg-neutral-950/60 px-3 py-2 text-sm text-neutral-200 outline-none placeholder:text-neutral-600"
          />
          <div class="flex flex-wrap gap-2">
            <button
              v-for="item in availableActions"
              :key="item.id"
              class="px-3 py-2 rounded-lg text-sm transition-colors"
              :class="item.available
                ? 'bg-white/6 text-neutral-200 hover:bg-white/10'
                : 'bg-white/4 text-neutral-600 cursor-not-allowed'"
              :disabled="!item.available || runningAction !== null"
              @click="runAction(item.id)"
            >
              {{ runningAction === item.id ? 'Running...' : item.label }}
            </button>
          </div>
        </div>
      </div>

      <div class="grid gap-3 lg:grid-cols-2">
        <div class="glass-card">
          <h3 class="text-sm font-medium text-neutral-100">Compatibility</h3>
          <div class="mt-3 space-y-3">
            <div v-for="agent in audit.agents" :key="agent.agent" class="rounded-xl border border-white/6 bg-white/3 p-3">
              <div class="flex items-center justify-between gap-3">
                <div class="text-sm text-neutral-100">{{ agent.agent }}</div>
                <span
                  class="rounded-full px-2 py-0.5 text-[11px]"
                  :class="agent.compatible ? 'bg-emerald-500/15 text-emerald-300' : 'bg-amber-500/15 text-amber-300'"
                >
                  {{ agent.compatible ? 'Ready' : 'Needs Setup' }}
                </span>
              </div>
              <p class="mt-1 text-xs text-neutral-500">
                {{ agent.compatibility_scope }} • {{ agent.startup_behavior }}
              </p>
              <div class="mt-2 text-xs text-neutral-400">
                Files: {{ agent.instruction_files.length ? agent.instruction_files.join(', ') : 'none detected' }}
              </div>
            </div>
          </div>
        </div>

        <div class="glass-card">
          <h3 class="text-sm font-medium text-neutral-100">Converters</h3>
          <div class="mt-3 space-y-3">
            <div v-for="converter in audit.converters" :key="converter.id" class="rounded-xl border border-white/6 bg-white/3 p-3">
              <div class="flex items-center justify-between gap-3">
                <div class="text-sm text-neutral-100">{{ converter.label }}</div>
                <span
                  class="rounded-full px-2 py-0.5 text-[11px]"
                  :class="converter.available ? 'bg-emerald-500/15 text-emerald-300' : 'bg-neutral-800 text-neutral-500'"
                >
                  {{ converter.available ? 'Available' : 'Missing' }}
                </span>
              </div>
              <div class="mt-2 text-xs text-neutral-400">{{ converter.path }}</div>
              <div class="mt-2 text-xs text-neutral-500">
                {{ converter.notes.join(' ') }}
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="grid gap-3 lg:grid-cols-2">
        <div class="glass-card">
          <h3 class="text-sm font-medium text-neutral-100">Findings</h3>
          <div class="mt-3 space-y-2">
            <div v-for="finding in audit.findings" :key="`${finding.severity}:${finding.title}`" class="rounded-xl border border-white/6 bg-white/3 p-3">
              <div class="text-sm text-neutral-100">{{ finding.title }}</div>
              <div class="mt-1 text-xs uppercase tracking-wider text-neutral-500">{{ finding.severity }}</div>
              <p class="mt-2 text-sm text-neutral-400">{{ finding.detail }}</p>
            </div>
          </div>
        </div>

        <div class="glass-card">
          <h3 class="text-sm font-medium text-neutral-100">Best Practices</h3>
          <div class="mt-3 space-y-2">
            <div v-for="practice in audit.best_practices" :key="practice" class="rounded-xl border border-white/6 bg-white/3 p-3 text-sm text-neutral-400">
              {{ practice }}
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
