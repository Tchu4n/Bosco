import { expect, test } from '@playwright/test';

test('recolher o menu dá o espaço à Semana, e a escolha continua depois de reabrir', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto('/exemplo.html?cena=semana-trocados');
  const menu = page.getByRole('navigation').filter({ has: page.getByRole('button', { name: 'Desfazer' }) });
  const largura = async () => (await page.getByRole('region', { name: /^Quarta, 13/ }).boundingBox())?.width ?? NaN;
  const antes = await largura();

  await page.getByRole('button', { name: 'Recolher o menu' }).click();
  const abrir = page.getByRole('button', { name: 'Abrir o menu' });
  await expect(abrir).toBeFocused(); // o mesmo botão: quem usa o teclado não perde o lugar
  await expect(menu).toHaveCSS('width', '72px');
  expect(await largura()).toBeGreaterThan(antes + 20); // 160 px divididos por sete dias
  await expect(page.locator('[aria-live="polite"][role="status"]')).toHaveCSS('left', '72px'); // o aviso centraliza no conteúdo

  // cada ícone no meio do item, e o item no meio do menu; o Desfazer sobre o Refazer
  const itens = menu.getByRole('link');
  await expect(itens).toHaveCount(7);
  for (const alvo of [...(await itens.all()), ...(await itens.locator('svg').all())]) {
    const c = await alvo.boundingBox();
    expect(c && c.x + c.width / 2).toBeCloseTo(36, 0);
  }
  const [desfazer, refazer] = [await menu.getByRole('button', { name: 'Desfazer' }).boundingBox(), await menu.getByRole('button', { name: 'Refazer' }).boundingBox()];
  expect(refazer?.x).toBe(desfazer?.x);
  expect(refazer?.y).toBeGreaterThan(desfazer?.y ?? NaN);

  // o nome some da tela, mas continua para o leitor de tela e no tooltip
  const calendario = page.getByRole('link', { name: 'Calendário' });
  await expect(page.getByText('Tudo por amor, nada por força.')).toHaveCount(0);
  await calendario.hover();
  await expect(page.getByRole('tooltip', { name: 'Calendário' })).toBeVisible();

  await page.reload();
  await expect(menu).toHaveCSS('width', '72px');
  await abrir.click();
  await expect(menu).toHaveCSS('width', '232px');
  await calendario.hover();
  await page.waitForTimeout(300); // o tempo de um tooltip indevido aparecer
  await expect(page.getByRole('tooltip')).toHaveCount(0);
});
