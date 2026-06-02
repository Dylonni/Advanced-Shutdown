<script setup lang="ts">
import { useAppLogic } from './composables/useAppLogic'
import TitleBar from './components/TitleBar.vue'
import QuickActions from './components/QuickActions.vue'
import BackgroundCircle from './components/BackgroundCircle.vue'
import ManualMode from './components/ManualMode.vue'
import DownloadMode from './components/DownloadMode.vue' // (À créer sur le même modèle que ManualMode)
import AppFooter from './components/AppFooter.vue'

const { 
  time, unit, statusMessage, activeMode, isTimerActive, 
  isDownloadActive, isDownloadReceiving, buttonText,
  formatUnitDisplay, executeAction, startDownloadMonitoring, stopDownloadMonitoring 
} = useAppLogic()
</script>

<template>
  <div class="h-screen w-full flex flex-col relative font-sans overflow-hidden bg-slate-900 rounded-xl border border-slate-700/60 shadow-2xl">
    <TitleBar />
    <BackgroundCircle :activeMode="activeMode" :isTimerActive="isTimerActive" :isDownloadActive="isDownloadActive" :isDownloadReceiving="isDownloadReceiving" />

    <header class="w-full flex justify-between items-center p-6 relative z-20">
      <div class="relative flex bg-slate-950/50 rounded-xl border border-slate-700/80 p-1.5 backdrop-blur-sm w-72">
        <div class="absolute top-1.5 bottom-1.5 left-1.5 w-[calc(50%-6px)] bg-slate-700 rounded-lg transition-transform duration-300 ease-out shadow-sm"
             :class="activeMode === 'manual' ? 'translate-x-0' : 'translate-x-full ml-1.5'"></div>
             
        <button @click="activeMode = 'manual'" :disabled="isDownloadActive" 
                class="cursor-pointer relative z-10 flex-1 py-1.5 text-sm font-medium transition-all duration-300 disabled:opacity-30 disabled:cursor-not-allowed" 
                :class="activeMode === 'manual' ? 'text-white' : 'text-slate-400 hover:text-slate-200'">Minuteur</button>
                
        <button @click="activeMode = 'download'" :disabled="isTimerActive" 
                class="cursor-pointer relative z-10 flex-1 py-1.5 text-sm font-medium transition-all duration-300 disabled:opacity-30 disabled:cursor-not-allowed" 
                :class="activeMode === 'download' ? 'text-white' : 'text-slate-400 hover:text-slate-200'">Téléchargement</button>
      </div>
      
      <QuickActions @action="executeAction" />
    </header>

    <main class="flex-1 flex flex-col items-start justify-center pl-10 z-10 w-full max-w-[70%]">
      <Transition name="fade" mode="out-in">
        <ManualMode v-if="activeMode === 'manual'" 
            v-model:time="time" v-model:unit="unit" :isTimerActive="isTimerActive" 
            :buttonText="buttonText" :statusMessage="statusMessage" :formatUnitDisplay="formatUnitDisplay" 
            @execute="executeAction" />
        
        <DownloadMode v-else 
            :isDownloadActive="isDownloadActive" :isDownloadReceiving="isDownloadReceiving" 
            :statusMessage="statusMessage" @start="startDownloadMonitoring" @stop="stopDownloadMonitoring" />
      </Transition>
    </main>

    <AppFooter />
  </div>
</template>

<style>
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

.fade-enter-active, .fade-leave-active { 
  transition: opacity 0.3s ease, transform 0.3s ease; 
}
.fade-enter-from, .fade-leave-to { 
  opacity: 0; 
  transform: translateY(5px); 
}

.button-fade-enter-active, .button-fade-leave-active { 
  transition: opacity 0.25s ease, transform 0.25s ease; 
}
.button-fade-enter-from { 
  opacity: 0; transform: scale(0.98); 
}
.button-fade-leave-to { 
  opacity: 0; transform: scale(1.02); 
}

.icon-swap-enter-active, .icon-swap-leave-active { 
  transition: all 0.7s cubic-bezier(0.76, 0, 0.24, 1); 
}
.icon-swap-enter-from { 
  opacity: 0; transform: translateY(100px) rotate(45deg); 
}
.icon-swap-leave-to { 
  opacity: 0; transform: translateY(-100px) rotate(-45deg); 
}
</style>