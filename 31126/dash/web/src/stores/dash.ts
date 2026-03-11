import { defineStore } from 'pinia'
import { ref } from 'vue'
import type {
  ProcessInfo,
  SystemStats,
  DaemonInfo,
  ProcessTraffic,
  LoginItem,
  WsMessage,
} from '@/types'

export const useDashStore = defineStore('dash', () => {
  const processes = ref<ProcessInfo[]>([])
  const system = ref<SystemStats | null>(null)
  const daemons = ref<DaemonInfo[]>([])
  const network = ref<ProcessTraffic[]>([])
  const loginItems = ref<LoginItem[]>([])
  const lastUpdate = ref<number>(0)

  function handleMessage(msg: WsMessage) {
    lastUpdate.value = Date.now()

    switch (msg.type) {
      case 'Processes':
        processes.value = msg.data
        break
      case 'System':
        system.value = msg.data
        break
      case 'Daemons':
        daemons.value = msg.data
        break
      case 'Network':
        network.value = msg.data
        break
      case 'LoginItems':
        loginItems.value = msg.data
        break
    }
  }

  return {
    processes,
    system,
    daemons,
    network,
    loginItems,
    lastUpdate,
    handleMessage,
  }
})
