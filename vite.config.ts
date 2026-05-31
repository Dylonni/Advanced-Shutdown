import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'

export default defineConfig({
  plugins: [
    vue(),
    tailwindcss(),
  ],
  // Empêche Vite de masquer les erreurs Rust dans le terminal
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    // On force l'IPv4 pour éviter les conflits de résolution DNS
    host: '127.0.0.1', 
    hmr: {
      protocol: 'ws',
      host: '127.0.0.1',
      port: 1420
    },
    // On dit à Vite de ne pas surveiller le dossier backend
    watch: {
      ignored: ['**/src-tauri/**']
    }
  }
})