import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 14, tarefa 5: o gráfico de evolução da página Simulados (rótulos e pontos vêm do exemplo).
const AREAS = ['Linguagens', 'Humanas', 'Natureza', 'Matemática'];
const grafico = (page: Page) => page.getByRole('region', { name: /^Acertos/ });
const ponto = (page: Page, nome: string) => grafico(page).getByRole('img', { name: nome, exact: true });
const dica = (page: Page) => grafico(page).locator('[data-dica]');
const rotulos = (page: Page) => grafico(page).locator('[data-rotulo]');
const caixaDe = async (alvo: Locator) => {
  const caixa = await alvo.boundingBox();
  if (!caixa) throw new Error('fora da tela');
  return caixa;
};

async function abrir(page: Page, consulta = 'simulados=grafico') {
  await page.clock.install({ time: new Date(2027, 0, 20, 9) });
  await page.goto(`/exemplo-hoje.html?${consulta}`);
  await page.getByRole('link', { name: 'Simulados', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Simulados' })).toBeFocused();
}

/** Os rótulos não se tocam, e cada um fica inteiro dentro do cartão. */
async function rotulosSeparados(page: Page, quantos: number) {
  await expect(rotulos(page)).toHaveCount(quantos);
  const cartao = await caixaDe(grafico(page));
  const caixas = await Promise.all((await rotulos(page).all()).map(caixaDe));
  caixas.sort((a, b) => a.y - b.y);
  caixas.slice(1).forEach((c, i) => expect(c.y).toBeGreaterThanOrEqual(caixas[i].y + caixas[i].height - 0.5));
  for (const c of caixas) {
    expect(c.x + c.width).toBeLessThanOrEqual(cartao.x + cartao.width);
    expect(c.y + c.height).toBeLessThanOrEqual(cartao.y + cartao.height);
  }
}

test('título, eixo de 0 a 100% e uma linha por série na cor da área', async ({ page }) => {
  await abrir(page);
  await expect(grafico(page).getByRole('heading', { level: 2 })).toHaveText('Acertos por área');
  await expect(grafico(page).locator('[data-eixo-y]')).toHaveText(['0%', '25%', '50%', '75%', '100%']);
  await expect(grafico(page).locator('[data-eixo-x]')).toHaveText(['ENEM 2011 Regular', 'ENEM 2011 PPL', 'ENEM 2012 Regular', 'ENEM 2012 PPL', 'ENEM 2012 Regular2ª vez']);
  await expect(grafico(page).locator('[data-serie]')).toHaveCount(4);
  const cores = await grafico(page)
    .locator('[data-serie]')
    .evaluateAll((s) => s.map((g) => (g.querySelector('[data-ponto] circle[data-marca]') as SVGElement).style.fill));
  expect(cores).toEqual(['var(--materia-lin)', 'var(--materia-hum)', 'var(--materia-nat)', 'var(--materia-mat)']);
  await expect(grafico(page).locator('[data-serie="1"] path[data-traco]')).toHaveAttribute('style', /--materia-lin/);
});

test('uma área só: o nome dela no título e no fim da linha', async ({ page }) => {
  await abrir(page, 'simulados=grafico-iguais');
  await page.getByRole('button', { name: 'Uma área', exact: true }).click();
  await expect(grafico(page).getByRole('heading', { level: 2 })).toHaveText('Acertos por área');
  await expect(rotulos(page)).toHaveText(['Matemática50%']);
});

test('12 provas: os nomes embaixo não se sobrepõem', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, 'simulados=grafico-largo');
  const nomes = grafico(page).locator('[data-eixo-x]');
  await expect(nomes).toHaveCount(12);
  const caixas = await Promise.all((await nomes.all()).map(caixaDe));
  caixas.slice(1).forEach((c, i) => expect(c.x).toBeGreaterThanOrEqual(caixas[i].x + caixas[i].width - 0.5));
});

test('uma prova some com o foco no gráfico: o aviso e as setas seguem o ponto focado', async ({ page }) => {
  const some = (id: number) =>
    page.evaluate((x) => {
      const w = window as unknown as { __iaApagaSimulado: (id: number) => void; __gravarFora: () => void };
      w.__iaApagaSimulado(x);
      w.__gravarFora();
    }, id);
  await abrir(page);
  const frase = 'ENEM 2012 Regular · Linguagens: 31 de 45 (68%)';
  await ponto(page, frase).focus();
  await some(101); // ENEM 2011 PPL, a anterior
  await expect(grafico(page).locator('[data-eixo-x]')).toHaveCount(4);
  await expect(ponto(page, frase)).toBeFocused();
  await expect(ponto(page, frase)).toHaveAttribute('tabindex', '0');
  await expect(dica(page)).toHaveText(frase);
  await page.keyboard.press('ArrowLeft');
  await expect(ponto(page, 'ENEM 2011 Regular · Linguagens: 25 de 45 (55%)')).toBeFocused();

  await some(100); // a do próprio ponto
  await expect(grafico(page).locator('[data-eixo-x]')).toHaveCount(3);
  await expect(dica(page)).toHaveCount(0);
  await expect(grafico(page).locator('[tabindex="0"]')).toHaveCount(1);
});

test('o aviso do ponto cabe no cartão, também com dez áreas no mesmo lugar', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, 'simulados=grafico-iguais');
  for (const [categoria, valor] of [
    ['Dez no alto', '20 de 20 (100%)'],
    ['Dez embaixo', '0 de 20 (0%)'],
    ['Dez em 10%', '2 de 20 (10%)'],
  ]) {
    await page.getByRole('button', { name: categoria, exact: true }).click();
    for (const prova of ['Prova A', 'Prova C']) {
      await ponto(page, `${prova} · Noções de direito: ${valor}`).hover();
      await expect(dica(page).locator('p')).toHaveCount(10);
      const [cartao, caixa] = [await caixaDe(grafico(page)), await caixaDe(dica(page))];
      expect(caixa.y).toBeGreaterThanOrEqual(cartao.y);
      expect(caixa.y + caixa.height).toBeLessThanOrEqual(cartao.y + cartao.height);
      expect(caixa.x).toBeGreaterThanOrEqual(cartao.x);
      expect(caixa.x + caixa.width).toBeLessThanOrEqual(cartao.x + cartao.width);
    }
  }
});

test('a prova que falta não leva a linha a zero; a série de um ponto é só o ponto', async ({ page }) => {
  await abrir(page);
  const vertices = (serie: number) =>
    grafico(page)
      .locator(`[data-serie="${serie}"] path[data-traco]`)
      .evaluate((p) => [...(p.getAttribute('d') ?? '').matchAll(/[ML]([\d.]+) ([\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])]));
  const linguagens = await vertices(1);
  const natureza = await vertices(3);
  expect(linguagens).toHaveLength(5);
  // falta a 3ª prova: liga a 2ª à 4ª, sem descer à base
  expect(natureza.map(([x]) => x)).toEqual([0, 1, 3, 4].map((i) => linguagens[i][0]));
  const base = await grafico(page).locator('[data-grade="0"]').getAttribute('y1');
  for (const [, y] of natureza) expect(y).toBeLessThan(Number(base) - 50);

  await expect(grafico(page).locator('[data-serie="2"] [data-ponto]')).toHaveCount(1);
  await expect(grafico(page).locator('[data-serie="2"] path')).toHaveCount(0);
});

test('na prova inteira: "Acertos", uma linha só, na cor de dado geral', async ({ page }) => {
  await abrir(page);
  await page.getByRole('button', { name: 'Treinamento ENEM', exact: true }).click();
  await expect(grafico(page).getByRole('heading', { level: 2 })).toHaveText('Acertos');
  await expect(grafico(page).locator('[data-serie]')).toHaveCount(1);
  await expect(rotulos(page)).toHaveText(['Acertos80%']);
  await expect(grafico(page).locator('[data-marca]').first()).toHaveAttribute('style', /--grafico-serie/);
  await expect(ponto(page, 'Lista 2 · Acertos: 8 de 15 (53%)')).toBeVisible();
});

test('sem série, o cartão não aparece', async ({ page }) => {
  await abrir(page, 'simulados=cheio');
  await expect(page.getByRole('table')).toBeVisible();
  await expect(grafico(page)).toHaveCount(0);
});

for (const [largura, altura] of [
  [1280, 720],
  [1440, 900],
]) {
  test(`${largura}×${altura}: nome e último valor no fim de cada linha, sem se sobrepor`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    await abrir(page);
    await expect(rotulos(page)).toHaveText(['Linguagens77%', 'Humanas64%', 'Natureza66%', 'Matemática66%']);
    await rotulosSeparados(page, 4);
    await abrir(page, 'simulados=grafico-largo');
    await rotulosSeparados(page, 10);
    for (const [categoria, quantos] of [
      ['Quatro no meio', 4],
      ['Dez no alto', 10],
      ['Dez embaixo', 10],
    ] as const) {
      await abrir(page, 'simulados=grafico-iguais');
      await page.getByRole('button', { name: categoria, exact: true }).click();
      await rotulosSeparados(page, quantos);
    }
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}

test('cada ponto diz a prova, a área e os acertos, no mouse e no teclado, também na 2ª vez', async ({ page }) => {
  await abrir(page);
  const frase = 'ENEM 2011 Regular · Matemática: 20 de 25 (80%)';
  await expect(dica(page)).toHaveCount(0);
  await ponto(page, frase).hover();
  await expect(dica(page)).toHaveText(frase);
  await page.mouse.move(0, 0);
  await expect(dica(page)).toHaveCount(0);

  await ponto(page, 'ENEM 2012 Regular · 2ª vez · Linguagens: 35 de 45 (77%)').focus();
  await expect(dica(page)).toHaveText('ENEM 2012 Regular · 2ª vez · Linguagens: 35 de 45 (77%)');
  await page.keyboard.press('Escape');
  await expect(dica(page)).toHaveCount(0);

  // o aviso do ponto fica dentro do cartão, também no primeiro e no último
  const cartao = await caixaDe(grafico(page));
  for (const alvo of [frase, 'ENEM 2012 Regular · 2ª vez · Linguagens: 35 de 45 (77%)']) {
    await ponto(page, alvo).hover();
    const caixa = await caixaDe(dica(page));
    expect(caixa.x).toBeGreaterThanOrEqual(cartao.x);
    expect(caixa.x + caixa.width).toBeLessThanOrEqual(cartao.x + cartao.width);
  }
});

test('no mouse, pontos um em cima do outro são ditos todos; no teclado, só o focado', async ({ page }) => {
  await abrir(page, 'simulados=grafico-iguais');
  await ponto(page, 'Prova A · Matemática: 10 de 20 (50%)').hover();
  await expect(dica(page).locator('p')).toHaveText(AREAS.map((a) => `Prova A · ${a}: 10 de 20 (50%)`));
  await page.mouse.move(0, 0);
  await ponto(page, 'Prova A · Humanas: 10 de 20 (50%)').focus();
  await expect(dica(page).locator('p')).toHaveText(['Prova A · Humanas: 10 de 20 (50%)']);
});

test('as setas andam na linha e entre linhas, e Tab entra e sai uma vez só', async ({ page }) => {
  await abrir(page);
  await expect(grafico(page).locator('[tabindex="0"]')).toHaveCount(1);
  const focado = () => page.evaluate(() => document.activeElement?.getAttribute('aria-label'));
  await page.getByRole('button', { name: 'ENEM 2012 Regular · 2ª vez', exact: true }).focus();
  for (let i = 0; i < 8 && !(await focado())?.includes('Linguagens:'); i++) await page.keyboard.press('Tab');
  expect(await focado()).toBe('ENEM 2011 Regular · Linguagens: 25 de 45 (55%)');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  expect(await focado()).toBe('ENEM 2012 Regular · Linguagens: 31 de 45 (68%)');
  await page.keyboard.press('ArrowDown'); // Humanas
  expect(await focado()).toBe('ENEM 2012 Regular · Humanas: 29 de 45 (64%)');
  await page.keyboard.press('ArrowRight'); // é o único ponto dela
  expect(await focado()).toBe('ENEM 2012 Regular · Humanas: 29 de 45 (64%)');
  await page.keyboard.press('ArrowDown'); // Natureza não fez essa prova: a mais perto
  expect(await focado()).toBe('ENEM 2011 PPL · Natureza: 22 de 45 (48%)');
  await page.keyboard.press('ArrowLeft');
  expect(await focado()).toBe('ENEM 2011 Regular · Natureza: 20 de 45 (44%)');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  expect(await focado()).toContain('Linguagens:');

  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Tab'); // sai do gráfico
  expect(await grafico(page).evaluate((g) => g.contains(document.activeElement))).toBe(false);
  await page.keyboard.press('Shift+Tab'); // volta ao mesmo ponto
  expect(await focado()).toBe('ENEM 2012 PPL · Linguagens: 30 de 45 (66%)');
});
