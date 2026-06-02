<script setup lang="ts">
import { ref } from 'vue'
import { Zap, Moon, RotateCcw, Power } from 'lucide-vue-next'

const emit = defineEmits(['action'])
const showDropdown = ref(false)

function triggerAction(type: string) {
  emit('action', type)
  showDropdown.value = false
}
</script>

<template>
  <div class="relative w-12 h-12 flex items-center justify-center">
    
    <Transition name="actions-slide">
      <div v-if="showDropdown" class="absolute right-14 top-[-2px] flex items-center gap-2 bg-slate-800/80 backdrop-blur-sm p-1.5 rounded-full border border-slate-700 shadow-sm whitespace-nowrap z-20">
        
        <button @click="triggerAction('hibernate')" class="cursor-pointer group relative w-10 h-10 rounded-full flex items-center justify-center hover:bg-slate-700 text-slate-300 hover:text-white transition-all">
          <Moon class="w-4 h-4" />
          <span class="absolute -bottom-10 px-2.5 py-1.5 bg-slate-800 text-slate-200 text-xs font-medium rounded shadow-lg opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap border border-slate-600 pointer-events-none">Hiberner</span>
        </button>
        
        <button @click="triggerAction('restart')" class="cursor-pointer group relative w-10 h-10 rounded-full flex items-center justify-center hover:bg-slate-700 text-slate-300 hover:text-white transition-all">
          <RotateCcw class="w-4 h-4" />
          <span class="absolute -bottom-10 px-2.5 py-1.5 bg-slate-800 text-slate-200 text-xs font-medium rounded shadow-lg opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap border border-slate-600 pointer-events-none">Redémarrer</span>
        </button>
        
        <button @click="triggerAction('shutdown_now')" class="cursor-pointer group relative w-10 h-10 rounded-full flex items-center justify-center bg-red-500/10 text-red-400 hover:bg-red-500 hover:text-white transition-all border border-red-500/50 hover:border-red-500 hover:shadow-[0_0_15px_rgba(239,68,68,0.3)]">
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
</template>

<style scoped>
/* L'animation est maintenant rangée proprement dans son composant */
.actions-slide-enter-active,
.actions-slide-leave-active {
  transition: all 0.4s cubic-bezier(0.34, 1.56, 0.64, 1);
}
.actions-slide-enter-from,
.actions-slide-leave-to {
  opacity: 0;
  transform: translateX(20px) scale(0.95);
}
</style>