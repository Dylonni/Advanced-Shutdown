<script setup lang="ts">
import { Bug } from 'lucide-vue-next'
const currentYear = new Date().getFullYear()
</script>

<template>
  <footer class="w-full p-6 flex justify-between items-center text-sm text-slate-500 z-20 font-mono">
    <div>DYLAN AUMIS &copy; {{ currentYear }}</div>
    <div class="flex items-center gap-4">
      <button class="hover:text-red-400 transition-colors"><Bug class="w-4 h-4" /></button>
      <span>V2.0.0</span>
      <span class="px-2.5 py-1 bg-slate-800 rounded-md">WINx64</span>
    </div>
  </footer>
</template>