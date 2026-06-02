<script setup lang="ts">
import { Minus, X } from 'lucide-vue-next'
import { getCurrentWindow } from '@tauri-apps/api/window'

const appWindow = getCurrentWindow()
const minimizeWindow = () => appWindow.minimize()
const closeWindow = () => appWindow.close()
</script>

<template>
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
</template>