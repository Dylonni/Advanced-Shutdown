<script setup lang="ts">
import { FolderOpen, XCircle, Info } from 'lucide-vue-next'

defineProps<{
  isDownloadActive: boolean
  isDownloadReceiving: boolean
  statusMessage: string
}>()

const emit = defineEmits(['start', 'stop'])
</script>

<template>
  <div class="flex flex-col items-start gap-5 text-slate-400 w-full">
    <h2 class="text-3xl font-light text-slate-200 tracking-wide">Mode Téléchargement</h2>
    <p class="text-base leading-relaxed max-w-sm">
      L'ordinateur s'éteindra automatiquement à la fin des téléchargements en cours. Utile si vous souhaitez vous absenter un moment.
    </p>
    
    <div class="h-[48px] relative mt-1 w-[300px]">
      <Transition name="button-fade">
        
        <button 
          v-if="!isDownloadActive"
          @click="emit('start')"
          class="cursor-pointer absolute inset-0 w-full flex items-center justify-center gap-3 bg-slate-800/80 border border-slate-600 text-slate-200 hover:bg-slate-700 hover:text-white hover:border-slate-500 rounded-xl font-medium text-sm shadow-lg transition-all active:scale-95"
        >
          <FolderOpen class="w-4 h-4" />
          <span>Choisir le dossier à surveiller</span>
        </button>

        <button 
          v-else
          @click="emit('stop')"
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
</template>