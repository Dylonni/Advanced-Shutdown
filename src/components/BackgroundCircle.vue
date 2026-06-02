<script setup lang="ts">
import { DownloadCloud } from 'lucide-vue-next'

defineProps<{
  activeMode: string
  isTimerActive: boolean
  isDownloadActive: boolean
  isDownloadReceiving: boolean
}>()
</script>

<template>
  <div 
    class="absolute right-[-200px] top-[calc(50%+20px)] -translate-y-1/2 w-[600px] h-[600px] pr-32 rounded-full flex items-center justify-center pointer-events-none z-0 transition-all duration-700"
    :class="[
      (activeMode === 'manual' && isTimerActive) || (activeMode === 'download' && isDownloadReceiving)
        ? 'bg-emerald-500/[0.06] border-emerald-500/20 shadow-[inset_0_0_50px_rgba(52,211,153,0.02)]' 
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
</template>