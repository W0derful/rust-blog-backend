import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// Dev server proxies the Rust API and Swagger UI so the app can simply use
// same-origin relative URLs in both development and production.
export default defineConfig({
  plugins: [vue()],
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    proxy: {
      '/api': { target: 'http://127.0.0.1:3000', changeOrigin: true },
      '/swagger-ui': { target: 'http://127.0.0.1:3000', changeOrigin: true },
      '/api-docs': { target: 'http://127.0.0.1:3000', changeOrigin: true },
    },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: false,
  },
})
