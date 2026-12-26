import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

// GitHub Pages sirve la web en /<repositorio>/. En local vale lo mismo.
export default defineConfig({
  base: process.env.BASE ?? '/diskspace/',
  plugins: [react()],
  build: { target: 'es2022' },
  test: { include: ['pruebas/*.test.ts'] },
})
