<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { 
  Settings, ChevronDown, Power, RotateCcw, Moon, 
  Timer, DownloadCloud, Bug, XCircle, X, Minus 
} from 'lucide-vue-next'

// État de l'application
const time = ref<number>(0)
const unit = ref<string>('Min')
const statusMessage = ref<string>('')
const showDropdown = ref<boolean>(false)
const activeMode = ref<string>('manual')
const isTimerActive = ref<boolean>(false)
const currentYear = new Date().getFullYear()

// Contrôle de la fenêtre Tauri
const appWindow = getCurrentWindow()
const minimizeWindow = () => appWindow.minimize()
const closeWindow = () => appWindow.close()

// Texte dynamique du bouton
const buttonText = computed(() => {
  if (time.value > 0) {
    return `Éteindre dans ${time.value} ${unit.value}`
  }
  return "Éteindre maintenant"
})

// Exécution des commandes système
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
    const result = await invoke('system_action', { action: action, timeSeconds: seconds })
    statusMessage.value = result as string
    showDropdown.value = false
    
    if (action === 'shutdown') {
      isTimerActive.value = seconds > 0;
    } else if (action === 'cancel') {
      isTimerActive.value = false;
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
      class="h-10 flex-shrink-0 bg-slate-950/80 flex items-center justify-between select-none z-50 border-b border-slate-800 cursor-move"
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

    <div class="absolute right-[-150px] top-1/2 -translate-y-1/2 w-[480px] h-[480px] rounded-full bg-slate-800/30 border border-slate-700/50 flex items-center justify-start pl-16 pointer-events-none z-0">
      <Transition name="icon-swap">
        <Timer 
          v-if="activeMode === 'manual'" 
          :class="[
            'absolute w-[18rem] h-[18rem] transition-all duration-700', 
            isTimerActive 
              ? 'text-emerald-500/70 drop-shadow-[0_0_20px_rgba(16,185,129,0.3)] scale-105' 
              : 'text-slate-700/60 scale-100'
          ]" 
          stroke-width="1" 
        />
        <DownloadCloud 
          v-else 
          class="absolute w-[18rem] h-[18rem] text-slate-700/60" 
          stroke-width="1" 
        />
      </Transition>
    </div>

    <header class="w-full flex justify-between items-center p-6 relative z-20">
      <div class="flex bg-slate-950/50 rounded-xl border border-slate-700/80 p-1.5 backdrop-blur-sm">
        <button 
          @click="activeMode = 'manual'"
          class="cursor-pointer px-5 py-2 rounded-lg text-base font-medium transition-all"
          :class="activeMode === 'manual' ? 'bg-slate-700 text-white shadow-md' : 'text-slate-400 hover:text-slate-200'"
        >
          Minuteur
        </button>
        <button 
          @click="activeMode = 'download'"
          class="cursor-pointer px-5 py-2 rounded-lg text-base font-medium transition-all"
          :class="activeMode === 'download' ? 'bg-slate-700 text-white shadow-md' : 'text-slate-400 hover:text-slate-200'"
        >
          Téléchargement
        </button>
      </div>

      <div class="relative">
        <button 
          @click="showDropdown = !showDropdown"
          class="cursor-pointer flex items-center gap-2 text-slate-300 hover:text-white transition-colors bg-slate-800/80 backdrop-blur-sm px-5 py-2.5 rounded-lg border border-slate-700 shadow-sm text-base"
        >
          <Settings class="w-4 h-4" />
          <span>Actions rapides</span>
          <ChevronDown class="w-4 h-4 transition-transform duration-200" :class="{'rotate-180': showDropdown}" />
        </button>

        <div v-if="showDropdown" class="absolute right-0 mt-2 w-52 bg-slate-800 border border-slate-600 rounded-lg shadow-xl overflow-hidden">
          <button @click="executeAction('shutdown_now')" class="cursor-pointer w-full flex items-center gap-3 px-4 py-3 text-left text-base text-red-400 hover:bg-slate-700 transition-colors">
            <Power class="w-4 h-4" /> Éteindre
          </button>
          <button @click="executeAction('restart')" class="cursor-pointer w-full flex items-center gap-3 px-4 py-3 text-left text-base hover:bg-slate-700 transition-colors">
            <RotateCcw class="w-4 h-4" /> Redémarrer
          </button>
          <button @click="executeAction('hibernate')" class="cursor-pointer w-full flex items-center gap-3 px-4 py-3 text-left text-base hover:bg-slate-700 transition-colors">
            <Moon class="w-4 h-4" /> Hiberner
          </button>
        </div>
      </div>
    </header>

    <main class="flex-1 flex flex-col items-start justify-center pl-10 md:pl-16 z-10 w-full max-w-[65%]">
      
      <div v-if="activeMode === 'manual'" class="flex flex-col items-start gap-6 w-full">
        <h2 class="text-3xl font-light text-slate-200 tracking-wide">Programmer l'arrêt</h2>
        
        <div class="flex items-center gap-4 w-full">
          <input 
            type="number" 
            v-model="time" 
            min="0"
            :disabled="isTimerActive"
            class="cursor-text w-24 bg-slate-900/50 border border-slate-600 rounded-lg px-4 py-3 text-2xl text-center outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          />
          
          <div class="flex bg-slate-900/50 rounded-lg border border-slate-600 p-1.5" :class="{'opacity-50 pointer-events-none': isTimerActive}">
            <button 
              v-for="u in ['Min', 'Heures', 'Jours']" :key="u"
              @click="unit = u"
              class="cursor-pointer px-4 py-2 rounded-md text-sm uppercase tracking-wider font-semibold transition-colors"
              :class="unit === u ? 'bg-blue-600 text-white shadow-sm' : 'text-slate-400 hover:text-slate-200'"
            >
              {{ u }}
            </button>
          </div>
        </div>

        <button 
          v-if="!isTimerActive"
          @click="executeAction('shutdown')"
          class="cursor-pointer mt-3 bg-slate-100 text-slate-900 hover:bg-white px-8 py-4 rounded-xl font-semibold text-lg shadow-lg hover:shadow-xl transition-all active:scale-95 flex items-center gap-2"
        >
          <Power class="w-5 h-5" />
          {{ buttonText }}
        </button>

        <button 
          v-else
          @click="executeAction('cancel')"
          class="cursor-pointer mt-3 bg-red-500/10 text-red-400 hover:bg-red-500/20 border border-red-500/50 px-8 py-4 rounded-xl font-semibold text-lg shadow-lg transition-all active:scale-95 flex items-center gap-2"
        >
          <XCircle class="w-5 h-5" />
          Annuler l'arrêt en cours
        </button>

        <p v-if="statusMessage" class="text-emerald-400 mt-2 text-sm font-mono">{{ statusMessage }}</p>
      </div>

      <div v-else class="flex flex-col items-start gap-5 text-slate-400">
        <h2 class="text-3xl font-light text-slate-200 tracking-wide">Mode Téléchargement</h2>
        <p class="text-base leading-relaxed max-w-sm">
          L'ordinateur s'éteindra automatiquement à la fin de vos téléchargements en cours.
        </p>
        <button class="cursor-pointer mt-3 bg-slate-800 border border-slate-600 text-slate-300 hover:bg-slate-700 px-6 py-3 rounded-xl text-base transition-colors flex items-center gap-2">
          <DownloadCloud class="w-5 h-5" />
          Configurer le dossier
        </button>
      </div>
    </main>

    <footer class="w-full p-5 flex justify-between items-center text-xs text-slate-500 z-20 font-mono">
      <div>DYLAN AUMIS &copy; {{ currentYear }}</div>
      <div class="flex items-center gap-4">
        <button class="cursor-pointer hover:text-slate-300 transition-colors" title="Signaler un bug">
          <Bug class="w-4 h-4 text-red-500/70 hover:text-red-400" />
        </button>
        <span>V2.0.0</span>
        <span class="px-2 py-1 bg-slate-800 rounded text-slate-400">WINx64</span>
      </div>
    </footer>

  </div>
</template>

<style>
/* Animations des icônes d'arrière-plan */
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