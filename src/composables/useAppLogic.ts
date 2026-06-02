import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'

export function useAppLogic() {
  const time = ref<number>(0)
  const unit = ref<string>('Min')
  const statusMessage = ref<string>('')
  const activeMode = ref<string>('manual')
  const isTimerActive = ref<boolean>(false)
  const downloadFolder = ref<string>('')
  const isDownloadActive = ref<boolean>(false)
  const isDownloadReceiving = ref<boolean>(false)

  const formatUnitDisplay = (baseUnit: string, amount: number) => {
    const isPlural = amount >= 2
    if (baseUnit === 'Min') return isPlural ? 'Minutes' : 'Minute'
    if (baseUnit === 'Heures') return isPlural ? 'Heures' : 'Heure'
    return isPlural ? 'Jours' : 'Jour'
  }

  const buttonText = computed(() => {
    if (time.value > 0) return `Éteindre dans ${time.value} ${formatUnitDisplay(unit.value, time.value)}`
    return "Éteindre maintenant"
  })

  const formatPath = (path: string) => {
    if (!path) return '';
    const parts = path.split(/[\\/]/).filter(Boolean);
    if (parts.length <= 4) return path;
    return `${parts[0]}/${parts[1]}/.../${parts[parts.length-2]}/${parts[parts.length-1]}`;
  }

  const formatShutdownTime = (seconds: number) => {
    const target = new Date(Date.now() + seconds * 1000)
    return `Extinction prévue à ${target.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })}.`
  }

  // Événements Tauri
  listen<string>('download_status', (event) => {
    isDownloadReceiving.value = true
    statusMessage.value = event.payload
  })

  listen('download_finished', () => {
    isDownloadActive.value = false
    isDownloadReceiving.value = false
    statusMessage.value = "Téléchargements terminés. Extinction dans 5 minutes !"
  })

  // Actions
async function executeAction(action: string) {
    let seconds = 0
    if (action === 'shutdown') {
      if (unit.value === 'Jours') seconds = time.value * 86400
      else if (unit.value === 'Heures') seconds = time.value * 3600
      else seconds = time.value * 60
    }
    if (action === 'shutdown_now') { action = 'shutdown'; seconds = 0; }

    try {
      await invoke('system_action', { action, timeSeconds: seconds })
      if (action === 'shutdown') {
        isTimerActive.value = seconds > 0
        statusMessage.value = seconds > 0 ? formatShutdownTime(seconds) : "Extinction en cours..."
      } else if (action === 'cancel') {
        isTimerActive.value = false
        statusMessage.value = "L'arrêt planifié a été annulé."
      } else {
        statusMessage.value = ""
      }
    } catch (e) { 
      statusMessage.value = `Erreur: ${e}`; 
    }
  }

  async function startDownloadMonitoring() {
    const selected = await open({ directory: true, title: 'Dossier à surveiller' })
    if (selected && typeof selected === 'string') {
      downloadFolder.value = selected
      isDownloadActive.value = true
      statusMessage.value = `Surveillance: ${formatPath(selected)}`
      await invoke('start_download_monitoring', { path: selected })
    }
  }

  async function stopDownloadMonitoring() {
    await invoke('stop_download_monitoring')
    isDownloadActive.value = false
    statusMessage.value = "Surveillance annulée."
  }

  return {
    time, unit, statusMessage, activeMode, isTimerActive,
    downloadFolder, isDownloadActive, isDownloadReceiving,
    buttonText, formatUnitDisplay, executeAction,
    startDownloadMonitoring, stopDownloadMonitoring
  }
}