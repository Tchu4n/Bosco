import { expect, test } from '@playwright/test';

// Spike 4: a tela Hoje buildada pelo Vite, no Chromium do Playwright em 1440 × 900, contra o
// PNG do FigCraft. Critério do plano: menos de 2% dos pixels diferentes.
test('Hoje fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('Hoje.png', { maxDiffPixelRatio: 0.02 });
});

// O menu recolhido: 72 de largura, só os ícones, e o Desfazer sobre o Refazer.
test('Hoje — menu recolhido fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html');
  await page.getByRole('button', { name: 'Recolher o menu' }).click();
  await page.mouse.move(700, 180); // longe do botão e dos cartões: sem o hover
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('hoje-recolhido.png', { maxDiffPixelRatio: 0.02 });
});

// Plano 3, tarefa 7: às 14:05 a manhã não terminou. A faixa de Revisão sugerida e o sino vêm de
// outras fatias, mas o exemplo os desenha como a imagem; sem `mask`, porque o Playwright só
// mascara a captura e a referência (cópia do design) não tem como ser mascarada igual.
test('Hoje — 14:05, manhã não terminou fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html?cena=1405');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('hoje-1405.png', { maxDiffPixelRatio: 0.02 });
});

// Plano 3, tarefa 8: a janela "Ficou de ontem" com uma tarefa. A caixa "Não perguntar de novo" da
// tela não existe nesta fatia (D4): a página de teste põe um espaço no lugar dela. Sem `mask`, pela
// mesma razão do teste das 14:05.
test('Hoje — ficou de ontem fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html?cena=ficou');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('hoje-ficou-de-ontem.png', { maxDiffPixelRatio: 0.02 });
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

// Plano 4, tarefa 7: a Semana sem plano.
test('Semana — vazio fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html?cena=semana-vazio');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('semana-vazio.png', { maxDiffPixelRatio: 0.02 });
});

// Plano 4, tarefa 9: "Aplicar a troca" aberta para a terça à tarde, com o lápis no cartão. Sem `mask` (D10).
test('Semana — editar, aplicar mudança fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html?cena=semana-editar');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('semana-editar.png', { maxDiffPixelRatio: 0.02 });
});

// Plano 4, tarefa 10: a Semana com o menu do dia aberto no sábado, e a terça e a quinta trocadas, com o toast. Sem `mask` (D10).
for (const [nome, cena, png] of [
  ['Semana', 'semana', 'semana.png'],
  ['Semana — dois dias trocados', 'semana-trocados', 'semana-trocados.png'],
] as const) {
  test(`${nome} fica fiel ao FigCraft`, async ({ page }) => {
    await page.goto(`/exemplo.html?cena=${cena}`);
    await page.evaluate(() => document.fonts.ready);
    await expect(page).toHaveScreenshot(png, { maxDiffPixelRatio: 0.02 });
  });
}

// Plano 5: a Configuração inteira, com a fila de Química e as quatro linhas do Histórico. Sem `mask` (D10).
test('Configuração — filas e histórico fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html?cena=configuracao');
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('configuracao.png', { maxDiffPixelRatio: 0.02 });
});
