import { readFileSync } from 'node:fs';

import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// As páginas exemplo-*.html (mockIPC e dados falsos) só entram no build do modo `teste`
// (`pnpm build:teste`, usado pelo `pnpm visual`); o `pnpm build` do Tauri leva só o index.html.
const PAGINAS_DE_EXEMPLO = ['exemplo.html', 'exemplo-vazio.html', 'exemplo-modais.html', 'exemplo-hoje.html', 'exemplo-semana.html', 'exemplo-assistente.html', 'exemplo-configuracao.html', 'exemplo-dicas.html'];

// A CSP do app (src-tauri/tauri.conf.json) também vale no `vite preview`, que o teste visual abre.
// O Mantine põe <style> e style="--var" em tempo de execução: por isso o 'unsafe-inline' só em estilo.
const tauri = JSON.parse(readFileSync(new URL('./src-tauri/tauri.conf.json', import.meta.url), 'utf8')) as {
  app: { security: { csp: Record<string, string> } };
};
const csp = Object.entries(tauri.app.security.csp)
  .map(([diretiva, valor]) => `${diretiva} ${valor}`)
  .join('; ');

// Tauri espera a porta fixa do devUrl (src-tauri/tauri.conf.json).
export default defineConfig(({ mode }) => ({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  preview: { headers: { 'Content-Security-Policy': csp } },
  // exemplo.html: a tela Hoje com os dados do FigCraft, aberta pelo teste visual.
  build: { rolldownOptions: { input: mode === 'teste' ? ['index.html', ...PAGINAS_DE_EXEMPLO] : ['index.html'] } },
  test: { include: ['src/**/*.test.ts', 'src/**/*.test.tsx', 'scripts/**/*.test.ts'] },
}));
