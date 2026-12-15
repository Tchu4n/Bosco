import { expect, test } from '@playwright/test';

// Spike 4: a tela Hoje buildada pelo Vite, no Chromium do Playwright em 1440 × 900, contra o
// PNG do FigCraft. Critério do plano: menos de 2% dos pixels diferentes.
test('Hoje fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('Hoje.png', { maxDiffPixelRatio: 0.02 });
});
