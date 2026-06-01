<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open } from '@tauri-apps/plugin-dialog'
import { 
  Power, RotateCcw, Moon, DownloadCloud, 
  Bug, XCircle, X, Minus, Info, FolderOpen, Zap
} from 'lucide-vue-next'

// État de l'application
const time = ref<number>(0)
const unit = ref<string>('Min')
const statusMessage = ref<string>('')
const showDropdown = ref<boolean>(false)
const activeMode = ref<string>('manual')
const isTimerActive = ref<boolean>(false)
const currentYear = new Date().getFullYear()

// États spécifiques au mode téléchargement
const downloadFolder = ref<string>('')
const isDownloadActive = ref<boolean>(false)
const isDownloadReceiving = ref<boolean>(false)

// Contrôle de la fenêtre Tauri
const appWindow = getCurrentWindow()
const minimizeWindow = () => appWindow.minimize()
const closeWindow = () => appWindow.close()

// Texte dynamique du bouton minuteur
const buttonText = computed(() => {
  if (time.value > 0) {
    return `Éteindre dans ${time.value} ${unit.value}`
  }
  return "Éteindre maintenant"
})

// Formater la date d'extinction
const formatShutdownTime = (seconds: number) => {
  const target = new Date(Date.now() + seconds * 1000)
  const now = new Date()
  
  const isToday = target.getDate() === now.getDate() && 
                  target.getMonth() === now.getMonth() && 
                  target.getFullYear() === now.getFullYear()

  const timeStr = target.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })

  if (isToday) {
    return `Extinction prévue aujourd'hui à ${timeStr}.`
  } else {
    const dateStr = target.toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' })
    return `Extinction prévue le ${dateStr} à ${timeStr}.`
  }
}

// Formater le chemin du dossier s'il est trop long
const formatPath = (path: string) => {
  if (!path) return '';
  const separator = path.includes('\\') ? '\\' : '/';
  const parts = path.split(separator).filter(Boolean);
  
  if (parts.length <= 4) return path;

  let root = parts[0];
  if (path.startsWith('/')) root = '/' + parts[0];

  return `${root}${separator}${parts[1]}${separator}...${separator}${parts[parts.length - 2]}${separator}${parts[parts.length - 1]}`;
}

// ----------------------------------------------------
// ÉCOUTEURS D'ÉVÉNEMENTS RUST
// ----------------------------------------------------

listen<string>('download_status', (event) => {
  isDownloadReceiving.value = true
  statusMessage.value = event.payload
})

listen('download_finished', () => {
  isDownloadActive.value = false
  isDownloadReceiving.value = false
  downloadFolder.value = ''
  statusMessage.value = "Téléchargements terminés. Extinction dans 5 minutes !"
})

// ----------------------------------------------------
// FLUX TÉLÉCHARGEMENT
// ----------------------------------------------------
async function selectAndStartMonitoring() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Sélectionner le dossier à surveiller'
    })
    
    if (selected && typeof selected === 'string') {
      downloadFolder.value = selected
      isDownloadActive.value = true 
      isDownloadReceiving.value = false
      statusMessage.value = `Surveillance active : ${formatPath(selected)}`

      await invoke('start_download_monitoring', { path: selected })
    }
  } catch (error) {
    statusMessage.value = `Erreur de sélection : ${error}`
  }
}

async function cancelDownloadMonitoring() {
  try {
    await invoke('stop_download_monitoring')
    isDownloadActive.value = false
    isDownloadReceiving.value = false
    downloadFolder.value = '' 
    statusMessage.value = "Surveillance annulée."
  } catch (error) {
    statusMessage.value = `Erreur d'annulation : ${error}`
  }
}

// ----------------------------------------------------
// EXÉCUTION DU MODE MANUEL
// ----------------------------------------------------
async function executeAction(action: string) {
  let seconds = 0
  
  if (action === 'shutdown_now') {
    action = 'shutdown'
    seconds = 0
  } 
  else if (action === 'shutdown') {
    if (unit.value === 'Jours') seconds = time.value * 86400
    else if (unit.value === 'Heures') seconds = time.value * 3600
    else if (unit.value === 'Min') seconds = time.value * 60
  }

  try {
    await invoke('system_action', { action: action, timeSeconds: seconds })
    showDropdown.value = false // Referme le menu d'actions rapides au clic
    
    if (action === 'shutdown') {
      isTimerActive.value = seconds > 0
      statusMessage.value = seconds > 0 ? formatShutdownTime(seconds) : "Extinction en cours..."
    } else if (action === 'cancel') {
      isTimerActive.value = false
      statusMessage.value = "L'arrêt planifié a été annulé."
    } else {
      statusMessage.value = ""
    }
  } catch (error) {
    statusMessage.value = `Erreur : ${error}`
  }
}
</script>

<template>
  <div class="h-screen w-full flex flex-col relative font-sans overflow-hidden bg-slate-900 rounded-xl border border-slate-700/60 shadow-2xl">
    
    <div 
      data-tauri-drag-region 
      class="h-10 flex-shrink-0 bg-slate-950/80 flex items-center justify-between select-none z-50 border-b border-slate-800"
    >
      <div class="flex items-center pl-4 w-full h-full pointer-events-none">
        <span class="text-slate-400 text-xs font-semibold tracking-[0.2em] uppercase">Advanced Shutdown</span>
      </div>

      <div class="flex h-full">
        <button 
          @click="minimizeWindow" 
          class="cursor-pointer h-full px-4 text-slate-400 hover:text-white hover:bg-slate-800 transition-colors flex items-center justify-center"
        >
          <Minus class="w-4 h-4 pointer-events-none" />
        </button>
        <button 
          @click="closeWindow" 
          class="cursor-pointer h-full px-4 text-slate-400 hover:text-white hover:bg-red-500 transition-colors flex items-center justify-center rounded-tr-xl"
        >
          <X class="w-4 h-4 pointer-events-none" />
        </button>
      </div>
    </div>

    <div 
      class="absolute right-[-200px] top-[calc(50%+20px)] -translate-y-1/2 w-[600px] h-[600px] pr-32 rounded-full flex items-center justify-center pointer-events-none z-0 transition-all duration-700"
      :class="[
        (activeMode === 'manual' && isTimerActive) || (activeMode === 'download' && isDownloadReceiving)
          ? 'bg-emerald-500/[0.05] border-emerald-500/20 shadow-[inset_0_0_50px_rgba(52,211,153,0.02)]' 
          : 'bg-slate-800/20 border-slate-700/40'
      ]"
    >
      <Transition name="icon-swap">
        
        <svg
          v-if="activeMode === 'manual'"
          xmlns="http://www.w3.org/2000/svg"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1"
          stroke-linecap="round"
          stroke-linejoin="round"
          :class="[
            'absolute w-[20rem] h-[20rem] transition-all duration-700',
            isTimerActive 
              ? 'text-emerald-400/40 drop-shadow-[0_0_40px_rgba(16,185,129,0.15)] scale-105' 
              : 'text-slate-700/40 scale-100'
          ]"
        >
          <circle cx="12" cy="12" r="10" />
          
          <line 
            x1="12" y1="12" x2="15.5" y2="8.5" 
            class="clock-hand"
            :class="{ 'spin-once': isTimerActive }"
          />
        </svg>

        <DownloadCloud 
          v-else 
          :class="[
            'absolute w-[20rem] h-[20rem] transition-all duration-1000',
            !isDownloadActive ? 'text-slate-700/40 scale-100' :
            isDownloadReceiving 
              ? 'text-emerald-400/40 drop-shadow-[0_0_40px_rgba(52,211,153,0.15)] scale-105 animate-cloud-pulse'
              : 'text-amber-400/40 drop-shadow-[0_0_40px_rgba(251,191,36,0.15)] scale-105'
          ]"
          stroke-width="1" 
        />
      </Transition>
    </div>

    <header class="w-full flex justify-between items-center p-6 relative z-20">
      <div class="relative flex bg-slate-950/50 rounded-xl border border-slate-700/80 p-1.5 backdrop-blur-sm w-72">
        <div class="absolute top-1.5 bottom-1.5 left-1.5 w-[calc(50%-6px)] bg-slate-700 rounded-lg transition-transform duration-300 ease-out shadow-sm"
             :class="activeMode === 'manual' ? 'translate-x-0' : 'translate-x-full ml-1.5'">
        </div>
        
        <button 
          @click="activeMode = 'manual'; statusMessage = ''"
          :disabled="isDownloadActive"
          class="relative z-10 flex-1 py-1.5 text-sm font-medium transition-all duration-300 disabled:opacity-30 disabled:cursor-not-allowed"
          :class="[
            activeMode === 'manual' ? 'text-white' : 'text-slate-400 hover:text-slate-200',
            !isDownloadActive ? 'cursor-pointer' : ''
          ]"
        >
          Minuteur
        </button>

        <button 
          @click="activeMode = 'download'; statusMessage = isDownloadActive ? `Surveillance active : ${formatPath(downloadFolder)}` : ''"
          :disabled="isTimerActive"
          class="relative z-10 flex-1 py-1.5 text-sm font-medium transition-all duration-300 disabled:opacity-30 disabled:cursor-not-allowed"
          :class="[
            activeMode === 'download' ? 'text-white' : 'text-slate-400 hover:text-slate-200',
            !isTimerActive ? 'cursor-pointer' : ''
          ]"
        >
          Téléchargement
        </button>
      </div>

      <div class="relative w-12 h-12 flex items-center justify-center">
        
        <Transition name="actions-slide">
          <div v-if="showDropdown" class="absolute right-14 top-[-2px] flex items-center gap-2 bg-slate-800/80 backdrop-blur-sm p-1.5 rounded-full border border-slate-700 shadow-sm whitespace-nowrap">
            
            <button @click="executeAction('hibernate')" class="cursor-pointer group relative w-10 h-10 rounded-full flex items-center justify-center hover:bg-slate-700 text-slate-300 hover:text-white transition-all">
              <Moon class="w-4 h-4" />
              <span class="absolute -bottom-10 px-2.5 py-1.5 bg-slate-800 text-slate-200 text-xs font-medium rounded shadow-lg opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap border border-slate-600 pointer-events-none">Hiberner</span>
            </button>
            
            <button @click="executeAction('restart')" class="cursor-pointer group relative w-10 h-10 rounded-full flex items-center justify-center hover:bg-slate-700 text-slate-300 hover:text-white transition-all">
              <RotateCcw class="w-4 h-4" />
              <span class="absolute -bottom-10 px-2.5 py-1.5 bg-slate-800 text-slate-200 text-xs font-medium rounded shadow-lg opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap border border-slate-600 pointer-events-none">Redémarrer</span>
            </button>
            
            <button @click="executeAction('shutdown_now')" class="cursor-pointer group relative w-10 h-10 rounded-full flex items-center justify-center bg-red-500/10 text-red-400 hover:bg-red-500 hover:text-white transition-all border border-red-500/50 hover:border-red-500 hover:shadow-[0_0_15px_rgba(239,68,68,0.3)]">
              <Power class="w-4 h-4" />
              <span class="absolute -bottom-10 px-2.5 py-1.5 bg-red-950 text-red-200 text-xs font-medium rounded shadow-lg opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap border border-red-800 pointer-events-none">Éteindre maintenant</span>
            </button>
            
          </div>
        </Transition>

        <button 
          @click="showDropdown = !showDropdown"
          class="cursor-pointer absolute inset-0 w-full h-full rounded-full flex items-center justify-center bg-slate-800/80 backdrop-blur-sm border shadow-sm transition-all duration-300 z-10"
          :class="showDropdown ? 'border-amber-400/50 bg-amber-400/10 text-amber-400 rotate-[15deg]' : 'border-slate-700 text-slate-300 hover:text-white hover:bg-slate-700'"
        >
          <Zap class="w-5 h-5 transition-transform" />
        </button>

      </div>
    </header>

    <main class="flex-1 flex flex-col items-start justify-center pl-8 md:pl-10 z-10 w-full max-w-[70%]">
      <Transition name="fade" mode="out-in">
        
        <div v-if="activeMode === 'manual'" class="flex flex-col items-start gap-6 w-full">
          <h2 class="text-3xl font-light text-slate-200 tracking-wide">Programmer l'arrêt du PC</h2>
          
          <div class="flex items-center gap-3 w-full">
            <input 
              type="number" 
              v-model="time" 
              min="0"
              :disabled="isTimerActive"
              class="cursor-text h-14 w-24 bg-slate-900/80 border border-slate-600 rounded-lg px-4 text-2xl text-center outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-all disabled:opacity-50 disabled:cursor-not-allowed shadow-inner"
            />
            
            <div class="relative flex bg-slate-900/50 rounded-lg border border-slate-600 p-1 h-14 w-72" :class="{'opacity-50 pointer-events-none': isTimerActive}">
              <div class="absolute top-1 bottom-1 left-1 w-[calc(33.333%-2.66px)] bg-blue-600 rounded-md transition-transform duration-300 ease-out shadow-sm"
                   :class="{
                     'translate-x-0': unit === 'Min',
                     'translate-x-full': unit === 'Heures',
                     'translate-x-[200%]': unit === 'Jours'
                   }">
              </div>
              
              <button 
                v-for="u in ['Min', 'Heures', 'Jours']" :key="u"
                @click="unit = u"
                class="cursor-pointer relative z-10 flex-1 flex items-center justify-center text-xs uppercase tracking-wider font-semibold transition-colors duration-300"
                :class="unit === u ? 'text-white' : 'text-slate-400 hover:text-slate-200'"
              >
                {{ u }}
              </button>
            </div>
          </div>

          <div class="h-[48px] relative mt-2 w-[300px]">
            <Transition name="button-fade">
              <button 
                v-if="!isTimerActive"
                @click="executeAction('shutdown')"
                class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-slate-800/80 border border-slate-600 text-slate-200 hover:bg-slate-700 hover:text-white hover:border-slate-500 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95"
              >
                <Power class="w-4 h-4" />
                <span>{{ buttonText }}</span>
              </button>

              <button 
                v-else
                @click="executeAction('cancel')"
                class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-red-500/10 text-red-400 hover:bg-red-500/20 border border-red-500/50 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95"
              >
                <XCircle class="w-4 h-4" />
                <span>Annuler l'arrêt en cours</span>
              </button>
            </Transition>
          </div>

          <div class="h-8 mt-2 flex items-center">
            <Transition name="fade">
              <p v-if="statusMessage" 
                 class="flex items-center gap-2 text-base font-medium tracking-wide transition-colors duration-300 w-full"
                 :class="{
                   'text-emerald-400/70': isTimerActive && !statusMessage.startsWith('Erreur'),
                   'text-blue-400/80': !isTimerActive && !statusMessage.startsWith('Erreur'),
                   'text-red-400/70': statusMessage.startsWith('Erreur')
                 }"
              >
                <Info class="w-5 h-5 flex-shrink-0" v-if="!statusMessage.startsWith('Erreur')" />
                <span class="truncate">{{ statusMessage }}</span>
              </p>
            </Transition>
          </div>
        </div>

        <div v-else class="flex flex-col items-start gap-5 text-slate-400 w-full">
          <h2 class="text-3xl font-light text-slate-200 tracking-wide">Mode Téléchargement</h2>
          <p class="text-base leading-relaxed max-w-sm">
            L'ordinateur s'éteindra automatiquement à la fin des téléchargements en cours. Utile si vous souhaitez vous absenter un moment.
          </p>
          
          <div class="h-[48px] relative mt-1 w-[300px]">
            <Transition name="button-fade">
              
              <button 
                v-if="!isDownloadActive"
                @click="selectAndStartMonitoring"
                class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-slate-800/80 border border-slate-600 text-slate-200 hover:bg-slate-700 hover:text-white hover:border-slate-500 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95"
              >
                <FolderOpen class="w-4 h-4" />
                <span>Choisir le dossier à surveiller</span>
              </button>

              <button 
                v-else
                @click="cancelDownloadMonitoring"
                class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-red-500/10 text-red-400 hover:bg-red-500/20 border border-red-500/50 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95"
              >
                <XCircle class="w-4 h-4" />
                <span>Annuler la surveillance</span>
              </button>
              
            </Transition>
          </div>

          <div class="h-8 mt-1 flex items-center w-full">
            <Transition name="fade">
              <p v-if="statusMessage" 
                 class="flex items-center gap-2 text-base font-medium tracking-wide transition-colors duration-500 w-full"
                 :class="{
                   'text-emerald-400/90': isDownloadReceiving && !statusMessage.startsWith('Erreur'),
                   'text-amber-400/80': isDownloadActive && !isDownloadReceiving && !statusMessage.startsWith('Erreur'),
                   'text-blue-400/80': !isDownloadActive && !statusMessage.startsWith('Erreur'),
                   'text-red-400/70': statusMessage.startsWith('Erreur')
                 }"
              >
                <Info class="w-5 h-5 flex-shrink-0" v-if="!statusMessage.startsWith('Erreur')" />
                <span class="truncate">{{ statusMessage }}</span>
              </p>
            </Transition>
          </div>
        </div>

      </Transition>
    </main>

    <footer class="w-full p-6 flex justify-between items-center text-sm text-slate-500 z-20 font-mono">
      <div>DYLAN AUMIS &copy; {{ currentYear }}</div>
      <div class="flex items-center gap-4">
        <button class="cursor-pointer hover:text-slate-300 transition-colors" title="Signaler un bug">
          <Bug class="w-4 h-4 text-red-500/70 hover:text-red-400" />
        </button>
        <span>V2.0.0</span>
        <span class="px-2.5 py-1 bg-slate-800 rounded-md text-slate-400">WINx64</span>
      </div>
    </footer>

  </div>
</template>

<style>
/* NOUVELLE ANIMATION : Actions Rapides */
.actions-slide-enter-active,
.actions-slide-leave-active {
  transition: all 0.4s cubic-bezier(0.34, 1.56, 0.64, 1);
}
.actions-slide-enter-from,
.actions-slide-leave-to {
  opacity: 0;
  transform: translateX(20px) scale(0.95);
}

/* Animations de l'horloge et des nuages */
.clock-hand {
  transform-origin: 12px 12px; 
}
.spin-once {
  animation: spin-hand-once 0.8s cubic-bezier(0.34, 1.56, 0.64, 1) forwards;
}
@keyframes spin-hand-once {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

@keyframes cloud-bounce {
  0%, 100% { transform: translateY(0); }
  50% { transform: translateY(-10px); }
}
.animate-cloud-pulse {
  animation: cloud-bounce 3s ease-in-out infinite;
}

/* Transitions globales */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease, transform 0.3s ease;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateY(5px);
}

.button-fade-enter-active,
.button-fade-leave-active {
  transition: opacity 0.25s ease, transform 0.25s ease;
}
.button-fade-enter-from {
  opacity: 0;
  transform: scale(0.98);
}
.button-fade-leave-to {
  opacity: 0;
  transform: scale(1.02);
}

.icon-swap-enter-active,
.icon-swap-leave-active {
  transition: all 0.7s cubic-bezier(0.76, 0, 0.24, 1);
}
.icon-swap-enter-from {
  opacity: 0;
  transform: translateY(100px) rotate(45deg);
}
.icon-swap-leave-to {
  opacity: 0;
  transform: translateY(-100px) rotate(-45deg);
}
</style>