import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// Tauri espera a porta fixa do devUrl (src-tauri/tauri.conf.json).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  test: { include: ['src/**/*.test.ts', 'scripts/**/*.test.ts'] },
});
