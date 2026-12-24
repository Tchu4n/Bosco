import { expect, test, type Page } from '@playwright/test';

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
  await expect(page.getByText('Tudo por amor, nada por força.')).toBeHidden();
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

// A animação é congelada no quadro de 100 ms (metade dos 200): medir pelo relógio oscila.
const clicarECongelar = (page: Page, ms: number) =>
  page.evaluate(async (ms) => {
    document.querySelector<HTMLElement>('[aria-label$="o menu"]')?.click();
    await new Promise(requestAnimationFrame);
    for (const animacao of document.getAnimations()) {
      animacao.pause();
      animacao.currentTime = ms;
    }
  }, ms);

const medidas = (page: Page) =>
  page.evaluate(() => {
    const css = (seletor: string) => getComputedStyle(document.querySelector(seletor) as Element);
    const nome = Array.from(document.querySelectorAll('nav a span')).find((e) => e.textContent === 'Calendário') as Element;
    return {
      menu: (document.querySelector('nav')?.closest('[class*="menu"]') as Element).getBoundingClientRect().right,
      conteudo: parseFloat(css('main').paddingLeft),
      aviso: parseFloat(css('[aria-live="polite"][role="status"]').left),
      nome: parseFloat(getComputedStyle(nome.closest('[class*="itemCorpo"]') as Element).opacity),
    };
  });

const rodape = (page: Page) =>
  page.evaluate(() => {
    const caixa = (nome: string) => (document.querySelector(`[aria-label="${nome}"]`) as Element).getBoundingClientRect();
    return { desfazerY: caixa('Desfazer').y, refazerX: caixa('Refazer').x };
  });

/** Abre a cena e espera o Mantine liberar as transições (ele as desliga logo que monta). */
async function abrirCena(page: Page) {
  await page.goto('/exemplo.html?cena=semana-trocados');
  await expect(page.getByRole('button', { name: 'Recolher o menu' })).toBeVisible();
  await expect(page.locator('[data-resizing]')).toHaveCount(0);
}

test('no meio da animação menu, conteúdo, aviso e nomes andam juntos, e clicar de novo inverte sem pular', async ({ page }) => {
  await abrirCena(page);
  const aberto = await rodape(page);

  await clicarECongelar(page, 100);
  const meio = await medidas(page);
  expect(meio.menu).toBeGreaterThan(72);
  expect(meio.menu).toBeLessThan(232);
  expect(meio.conteudo).toBeCloseTo(meio.menu, 0);
  expect(meio.aviso).toBeCloseTo(meio.menu, 0);
  expect(meio.nome).toBeGreaterThan(0);
  expect(meio.nome).toBeLessThan(1);
  // o rodapé também anda: o Desfazer sobe 42 e o Refazer vem 43 para a esquerda, sem pular no primeiro quadro
  const meioDoRodape = await rodape(page);
  expect(meioDoRodape.desfazerY).toBeLessThan(aberto.desfazerY);
  expect(meioDoRodape.desfazerY).toBeGreaterThan(aberto.desfazerY - 42);
  expect(meioDoRodape.refazerX).toBeLessThan(aberto.refazerX);
  expect(meioDoRodape.refazerX).toBeGreaterThan(aberto.refazerX - 43);

  await clicarECongelar(page, 0);
  const volta = await medidas(page);
  expect(volta.menu).toBeCloseTo(meio.menu, 0);
  expect(volta.conteudo).toBeCloseTo(meio.conteudo, 0);
  expect(volta.aviso).toBeCloseTo(meio.aviso, 0);
  const voltaDoRodape = await rodape(page);
  expect(voltaDoRodape.desfazerY).toBeCloseTo(meioDoRodape.desfazerY, 0);
  expect(voltaDoRodape.refazerX).toBeCloseTo(meioDoRodape.refazerX, 0);
});

test('com movimento reduzido, a largura final vem no primeiro quadro', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await abrirCena(page);
  await clicarECongelar(page, 0);
  expect(await medidas(page)).toEqual({ menu: 72, conteudo: 72, aviso: 72, nome: 0 });
});

test('abrir o app com o menu já recolhido não anima', async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem('bosco.menu-recolhido', 'true');
    const animadas: string[] = [];
    Object.assign(window, { animadas });
    addEventListener('transitionrun', (e) => animadas.push(e.propertyName), true);
  });
  await page.goto('/exemplo.html?cena=semana-trocados');
  await expect(page.getByRole('button', { name: 'Abrir o menu' })).toBeVisible();
  await page.waitForTimeout(400); // o dobro da animação
  const animadas = () => page.evaluate(() => (window as unknown as { animadas: string[] }).animadas);
  expect(await animadas()).toEqual([]);
  // o detector escuta: abrindo agora, a largura anima
  await page.getByRole('button', { name: 'Abrir o menu' }).click();
  await expect.poll(animadas).toContain('width');
});

// Clica no item e congela a marca no instante pedido: a distância dela até o item marcado, em px.
const irE = (page: Page, item: string, ms: number) =>
  page.evaluate(
    async ([item, ms]) => {
      Array.from(document.querySelectorAll<HTMLElement>('nav a')).find((a) => a.textContent === item)?.click();
      await new Promise(requestAnimationFrame);
      for (const animacao of document.getAnimations()) {
        animacao.pause();
        animacao.currentTime = ms as number;
      }
      const topo = (seletor: string) => (document.querySelector(seletor) as Element).getBoundingClientRect().top;
      return topo('[data-marca]') - topo('nav a[aria-current="page"]');
    },
    [item, ms] as const,
  );

test('ao trocar de página, a marca do menu desliza do item de antes até o novo, também no meio do caminho', async ({ page }) => {
  await page.goto('/exemplo.html?cena=paginas');
  await expect(page.locator('[data-marca]')).toHaveCount(1);
  expect(await page.evaluate(() => document.getAnimations().length)).toBe(0); // ao abrir o app, nada desliza
  // cada item tem 42 de altura e 4 de vão: do Hoje à Configuração são seis
  expect(await irE(page, 'Configuração', 0)).toBeCloseTo(-6 * 46, 0);
  // parada no meio, outro clique: sai de onde está, sem pular
  await page.evaluate(() => document.getAnimations().forEach((a) => (a.currentTime = 100)));
  const meio = await page.locator('[data-marca]').boundingBox();
  await irE(page, 'Hoje', 0);
  expect((await page.locator('[data-marca]').boundingBox())?.y).toBeCloseTo(meio?.y ?? NaN, 0);
  // no fim, exatamente em cima do item
  await page.evaluate(() => document.getAnimations().forEach((a) => a.finish()));
  expect(await page.locator('[data-marca]').boundingBox()).toEqual(await page.getByRole('link', { name: 'Hoje' }).boundingBox());
});

test('com movimento reduzido, a marca do menu troca de lugar na hora', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/exemplo.html?cena=paginas');
  expect(await irE(page, 'Calendário', 0)).toBe(0);
  await expect(page.getByRole('link', { name: 'Calendário' })).toHaveAttribute('aria-current', 'page');
});

test('a sombra da marca muda no mesmo tempo que o item: parado, sob o mouse e pressionado', async ({ page }) => {
  await page.goto('/exemplo.html?cena=paginas');
  const tempo = (seletor: string) => page.locator(seletor).evaluate((e) => getComputedStyle(e).transitionDuration.split(',')[0]);
  const iguais = async (esperado: string) => expect([await tempo('nav a[aria-current="page"]'), await tempo('[data-marca]')]).toEqual([esperado, esperado]);
  await iguais('0.16s');
  await page.getByRole('link', { name: 'Hoje' }).hover();
  await iguais('0.12s');
  await page.mouse.down();
  await iguais('0.08s');
});
