const BASE = '/api'

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE}${path}`, {
    headers: { 'Content-Type': 'application/json' },
    ...options,
  })
  if (!res.ok) {
    const body = await res.json().catch(() => ({}))
    throw new Error(body.error || `HTTP ${res.status}`)
  }
  return res.json()
}

export function useApi() {
  return {
    async killProcess(pid: number, signal = 'TERM', group = false) {
      return request('/kill', {
        method: 'POST',
        body: JSON.stringify({ pid, signal, group }),
      })
    },

    async daemonAction(label: string, action: string, path?: string) {
      return request('/daemon', {
        method: 'POST',
        body: JSON.stringify({ label, action, path }),
      })
    },

    async getStats() {
      return request('/stats')
    },

    async systemAction(action: string) {
      return request('/action', {
        method: 'POST',
        body: JSON.stringify({ action }),
      })
    },
  }
}
