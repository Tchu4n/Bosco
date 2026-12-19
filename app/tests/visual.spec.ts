import { expect, test } from '@playwright/test';

// Spike 4: a tela Hoje buildada pelo Vite, no Chromium do Playwright em 1440 × 900, contra o
// PNG do FigCraft. Critério do plano: menos de 2% dos pixels diferentes.
test('Hoje fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('Hoje.png', { maxDiffPixelRatio: 0.02 });
});

// Plano 2, tarefa 7: o Hoje sem plano, sem e com assistente começado.
for (const [nome, consulta] of [
  ['vazio.png', ''],
  ['vazio-rascunho.png', '?rascunho'],
] as const) {
  test(`Hoje ${nome === 'vazio.png' ? 'vazio' : 'vazio, configuração pela metade'} fica fiel ao FigCraft`, async ({ page }) => {
    await page.goto(`/exemplo-vazio.html${consulta}`);
    await page.evaluate(() => document.fonts.ready);
    await expect(page).toHaveScreenshot(nome, { maxDiffPixelRatio: 0.02 });
  });
}

// Plano 2, tarefa 8 (D8): o assistente no passo "3 Matérias", a tela mais cheia.
test('Assistente — 3 Matérias fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo-assistente.html?passo=3&nome=Fulana');
  await expect(page.getByText('6 matérias', { exact: true })).toBeVisible(); // a prévia chega por comando
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('assistente-materias.png', { maxDiffPixelRatio: 0.02 });
});
