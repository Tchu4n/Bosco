import { expect, test } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';

// Plano 5, tarefa 10: o cartão "Histórico de alterações" (exemplo.html?cena=historico).

// Só o que fica à direita de x = 975: o resto da tela é de outras partes. A referência é recortada
// da imagem do design no próprio navegador (sem dependência para ler PNG).
test('Histórico fica fiel ao FigCraft', async ({ page }) => {
  await page.goto('/exemplo.html?cena=historico');
  const png = readFileSync(new URL('../../docs/design/telas/Configuração — filas e histórico.png', import.meta.url)).toString('base64');
  const recorte = await page.evaluate(async (b64) => {
    const imagem = await createImageBitmap(new Blob([Uint8Array.from(atob(b64), (x) => x.charCodeAt(0))], { type: 'image/png' }));
    const tela = Object.assign(document.createElement('canvas'), { width: 465, height: 900 });
    tela.getContext('2d')?.drawImage(imagem, -975, 0);
    return tela.toDataURL('image/png').split(',')[1];
  }, png);
  writeFileSync(new URL('./.referencia/historico-recorte.png', import.meta.url), Buffer.from(recorte, 'base64'));
  await page.evaluate(() => document.fonts.ready);
  await expect(page).toHaveScreenshot('historico-recorte.png', { clip: { x: 975, y: 0, width: 465, height: 900 }, maxDiffPixelRatio: 0.02 });
});

test('Teclado: Desfazer, o motivo no foco, e o foco não se perde', async ({ page }) => {
  await page.goto('/exemplo.html?cena=historico&vivo');
  const cartao = page.getByRole('region', { name: 'Histórico de alterações' });
  const botoes = cartao.locator('li button');

  // a linha impedida fica no Tab, diz o motivo no foco e não faz nada
  await expect(botoes.nth(2)).toHaveAccessibleDescription('Este assunto mudou depois'); // com a dica fechada
  await botoes.nth(1).focus();
  await page.keyboard.press('Tab');
  await expect(botoes.nth(2)).toBeFocused();
  await expect(botoes.nth(2)).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByRole('tooltip')).toHaveText('Este assunto mudou depois');
  await page.keyboard.press('Enter');
  await expect(botoes).toHaveCount(4);

  // a linha desfeita sai: o foco vai para a que tomou o lugar dela
  await botoes.nth(0).focus();
  await page.keyboard.press('Enter');
  await expect(botoes).toHaveCount(3);
  await expect(botoes.nth(0)).toBeFocused();

  // "Mostrar mais" some quando não há mais: o foco vai para a primeira linha nova
  const mais = cartao.getByRole('button', { name: 'Mostrar mais' });
  await expect(mais).toHaveCSS('padding-left', '13px');
  await expect(mais).toHaveCSS('padding-right', '13px');
  await mais.focus();
  await page.keyboard.press('Enter');
  await expect(botoes).toHaveCount(4);
  await expect(botoes.nth(3)).toBeFocused();
});

// a linha desfeita sai e a de baixo sobe para o mesmo lugar: um gesto só não pode desfazer as duas
test('Clique duplo desfaz uma mudança só', async ({ page }) => {
  await page.goto('/exemplo.html?cena=historico&vivo');
  const botoes = page.getByRole('region', { name: 'Histórico de alterações' }).locator('li button');
  await botoes.nth(0).dblclick({ delay: 120 });
  await expect(botoes).toHaveCount(3);
});

test('Enter segurado desfaz uma mudança só', async ({ page }) => {
  await page.goto('/exemplo.html?cena=historico&vivo');
  const botoes = page.getByRole('region', { name: 'Histórico de alterações' }).locator('li button');
  await botoes.nth(0).focus();
  await page.keyboard.down('Enter');
  await expect(botoes).toHaveCount(3);
  await expect(botoes.nth(0)).toBeFocused();
  await page.keyboard.down('Enter'); // a tecla ainda está baixa: é a repetição (`repeat`)
  await page.keyboard.up('Enter');
  await expect(botoes).toHaveCount(3);
});

// o motivo oculto é `position: absolute`: sem a linha posicionada, ele escapa da rolagem e estica a tela
test('Cartão baixo: o motivo de uma linha abaixo da dobra não estica o cartão', async ({ page }) => {
  await page.goto('/exemplo.html?cena=historico&vivo');
  const cartao = page.getByRole('region', { name: 'Histórico de alterações' });
  await page.addStyleTag({ content: 'section[aria-labelledby] { height: 150px !important; }' });
  await expect(cartao.locator('li button').nth(2)).toHaveAccessibleDescription('Este assunto mudou depois');
  const sobra = await cartao.evaluate((e) => e.scrollHeight - e.clientHeight);
  expect(sobra).toBeLessThanOrEqual(0);
});

// Plano 11, tarefa 4.
test('o título do Histórico explica o que é, e o nome do cartão não muda', async ({ page }) => {
  await page.goto('/exemplo.html?cena=historico');
  const cartao = page.getByRole('region', { name: 'Histórico de alterações', exact: true });
  const p = cartao.getByRole('heading').getByRole('button', { name: 'Histórico de alterações', exact: true });
  await p.click();
  const c = page.getByRole('dialog', { name: 'Histórico de alterações', exact: true });
  await expect(c).toContainText('A lista de tudo o que mudou no plano.');
  await page.keyboard.press('Escape');
  await expect(c).toHaveCount(0);
  await expect(p).toBeFocused();
});
