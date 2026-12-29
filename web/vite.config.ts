import path from 'node:path'
import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

const proxy = { '/ws': { target: `ws://localhost:${process.env.SERVER_PORT ?? 3000}`, ws: true } }

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: { '@': path.resolve(import.meta.dirname, './src') } },
  server: { proxy },
  // Dipakai play.ps1: web dan WebSocket lewat satu alamat Cloudflare Tunnel.
  preview: { proxy, allowedHosts: ['.trycloudflare.com'] },
})
