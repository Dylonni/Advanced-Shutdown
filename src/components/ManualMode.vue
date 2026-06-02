<script setup lang="ts">
import { Power, XCircle, Info } from 'lucide-vue-next'
defineProps<{
  time: number, unit: string, isTimerActive: boolean, 
  buttonText: string, statusMessage: string,
  formatUnitDisplay: Function
}>()
const emit = defineEmits(['update:time', 'update:unit', 'execute'])
</script>

<template>
  <div class="flex flex-col items-start gap-6 w-full">
    <h2 class="text-3xl font-light text-slate-200 tracking-wide">Programmer l'arrêt du PC</h2>
    
    <div class="flex items-center gap-3 w-full">
      <input 
        type="number" :value="time" @input="e => emit('update:time', (e.target as HTMLInputElement).valueAsNumber)" 
        :disabled="isTimerActive" 
        class="cursor-text h-14 w-24 bg-slate-900/80 border border-slate-600 rounded-lg px-4 text-2xl text-center outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-all disabled:opacity-50 disabled:cursor-not-allowed shadow-inner" 
      />
      
      <div class="relative flex bg-slate-900/50 rounded-lg border border-slate-600 p-1 h-14 w-72" :class="{'opacity-50 pointer-events-none': isTimerActive}">
        <div class="absolute top-1 bottom-1 left-1 w-[calc(33.333%-2.66px)] bg-blue-600 rounded-md transition-transform duration-300 ease-out shadow-sm"
             :class="unit === 'Min' ? 'translate-x-0' : unit === 'Heures' ? 'translate-x-full' : 'translate-x-[200%]'"></div>
             
        <button v-for="u in ['Min', 'Heures', 'Jours']" :key="u" @click="emit('update:unit', u)" 
                class="cursor-pointer relative z-10 flex-1 flex items-center justify-center text-xs uppercase tracking-wider font-semibold transition-colors duration-300"
                :class="unit === u ? 'text-white' : 'text-slate-400 hover:text-slate-200'">
          {{ formatUnitDisplay(u, time) }}
        </button>
      </div>
    </div>

    <div class="h-[48px] relative mt-2 w-[300px]">
      <Transition name="button-fade">
        <button v-if="!isTimerActive" @click="emit('execute', 'shutdown')" class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-slate-800/80 border border-slate-600 text-slate-200 hover:bg-slate-700 hover:text-white hover:border-slate-500 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95">
          <Power class="w-4 h-4" /> <span>{{ buttonText }}</span>
        </button>
        <button v-else @click="emit('execute', 'cancel')" class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-red-500/10 text-red-400 hover:bg-red-500/20 border border-red-500/50 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95">
          <XCircle class="w-4 h-4" /> <span>Annuler l'arrêt en cours</span>
        </button>
      </Transition>
    </div>

    <div class="h-8 mt-2 flex items-center">
      <Transition name="fade">
        <p v-if="statusMessage" class="flex items-center gap-2 text-base font-medium tracking-wide transition-colors duration-300 w-full" :class="{'text-emerald-400/70': isTimerActive && !statusMessage.startsWith('Erreur'), 'text-blue-400/80': !isTimerActive && !statusMessage.startsWith('Erreur'), 'text-red-400/70': statusMessage.startsWith('Erreur')}">
          <Info class="w-5 h-5 flex-shrink-0" v-if="!statusMessage.startsWith('Erreur')" /> <span class="truncate">{{ statusMessage }}</span>
        </p>
      </Transition>
    </div>
  </div>
</template>