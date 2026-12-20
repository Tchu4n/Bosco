import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: 'tests',
  // A referência é uma cópia de docs/design/telas (feita no globalSetup): `--update-snapshots`
  // nunca reescreve a imagem do design.
  snapshotPathTemplate: '{testDir}/.referencia/{arg}{ext}',
  globalSetup: './tests/copiar-referencia.ts',
  use: {
    ...devices['Desktop Chrome'],
    viewport: { width: 1440, height: 900 },
    deviceScaleFactor: 1,
    baseURL: 'http://localhost:4173',
    // Sem hinting o Chromium do Linux posiciona o texto em subpixel, como a WebView2 (DirectWrite)
    // e o FigCraft; com hinting ele arredonda cada avanço e a linha encolhe até 2%.
    launchOptions: { args: ['--font-render-hinting=none'] },
  },
  webServer: { command: 'pnpm build:teste && pnpm preview --port 4173 --strictPort', url: 'http://localhost:4173', reuseExistingServer: false },
});
