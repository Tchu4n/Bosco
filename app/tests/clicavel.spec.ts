import { expect, test, type Page } from '@playwright/test';

// Pedido do dono em 27/12: tudo que se clica se move como botão (DESIGN.md, "Botão de verdade").
// Passa o mouse em cada peça clicável à vista e devolve as que não sobem. Ficam de fora: a palavra
// marcada (é texto), os campos de escrever, o que está desligado e os itens do menu que ainda não abrem nada.
const CLICAVEIS = 'button, a[href], [role="button"], [role="menuitem"], [role="option"], input[type="checkbox"], input[type="radio"]';
const SEM_TELA = ['Planejamento', 'Desempenho'];
const FORA = ':disabled, [aria-disabled="true"], [data-disabled], [class*="palavra"], [aria-readonly="true"], [readonly]';

async function parados(page: Page, dentro = 'body') {
  await page.addStyleTag({ content: '* { transition: none !important; animation: none !important; }' });
  const total = await page.evaluate(
    ([raiz, sim, nao]) => {
      let n = 0;
      for (const e of document.querySelectorAll(`:is(${raiz}) :is(${sim})`)) if (!e.matches(nao)) e.setAttribute('data-vez', String(n++));
      return n;
    },
    [dentro, CLICAVEIS, FORA],
  );
  const nomes: string[] = [];
  let vistos = 0;
  for (let i = 0; i < total; i++) {
    const ponto = await page.evaluate((vez) => {
      const e = document.querySelector(`[data-vez="${vez}"]`);
      if (!e) return null;
      e.scrollIntoView({ block: 'nearest' });
      const r = e.getBoundingClientRect();
      const [x, y] = [r.x + r.width / 2, r.y + r.height / 2];
      const topo = document.elementFromPoint(x, y);
      return topo && (e.contains(topo) || topo.closest('label')?.control === e) ? { x, y } : null;
    }, i);
    if (!ponto) continue;
    vistos++;
    await page.mouse.move(ponto.x, ponto.y);
    const parado = await page.evaluate((vez) => {
      const e = document.querySelector(`[data-vez="${vez}"]`);
      for (let p = e; p && p !== document.body; p = p.parentElement) if (getComputedStyle(p).transform === 'matrix(1, 0, 0, 1, -1, -1)') return null;
      return e && (e.getAttribute('aria-label') ?? e.textContent ?? '').slice(0, 40);
    }, i);
    if (parado !== null && !SEM_TELA.includes(parado)) nomes.push(parado || '(sem nome)');
  }
  expect(vistos).toBeGreaterThan(0);
  return nomes;
}

test.beforeEach(({ page }) => page.clock.setFixedTime(new Date(2027, 0, 11, 9)));

for (const pagina of [
  '/exemplo.html',
  '/exemplo.html?cena=semana',
  '/exemplo.html?cena=historico',
  '/exemplo.html?cena=ficou',
  '/exemplo.html?cena=semana-editar',
  '/exemplo-vazio.html',
  '/exemplo-semana.html',
  '/exemplo-assistente.html?passo=1&nome=Fulana',
  '/exemplo-assistente.html?passo=2&nome=Fulana',
  '/exemplo-assistente.html?passo=3&nome=Fulana',
  '/exemplo-assistente.html?passo=4&nome=Fulana',
  '/exemplo-assistente.html?passo=5&nome=Fulana',
  '/exemplo-hoje.html?bloco-simulado=Tarde,Noite',
  '/exemplo-hoje.html?situacao=SoSimulados',
]) {
  test(`tudo que se clica se move: ${pagina}`, async ({ page }) => {
    await page.goto(pagina);
    await expect(page.locator('button').first()).toBeVisible();
    // com uma janela aberta, só ela se clica
    const janela = (await page.getByRole('dialog').count()) > 0 ? '[role="dialog"]' : 'body';
    expect(await parados(page, janela)).toEqual([]);
  });
}

const configuracao = async (p: Page, secao?: string) => {
  await p.getByRole('link', { name: 'Configuração' }).click();
  await expect(p.getByRole('button', { name: /^Cursos e filas ·/ })).toBeVisible();
  if (secao) await p.getByRole('navigation', { name: 'Seções' }).getByRole('button', { name: secao }).click();
};
for (const secao of ['Cursos e filas', 'Matérias e cores', 'Grade semanal', 'Blocos e dias', 'Plano', 'Perfil', 'Revisão']) {
  test(`tudo que se clica se move: Configuração, ${secao}`, async ({ page }) => {
    await page.goto('/exemplo-configuracao.html');
    await configuracao(page, secao);
    await page.waitForTimeout(400); // a marca das seções e a rolagem param
    expect(await parados(page)).toEqual([]);
  });
}

const MENU = '[role="menu"], [role="dialog"], [role="listbox"]';
const simulados = async (p: Page) => {
  await p.getByRole('link', { name: 'Simulados', exact: true }).click();
  await expect(p.getByRole('heading', { level: 1, name: 'Simulados' })).toBeFocused();
};
const terca = (p: Page) => p.getByRole('region', { name: 'Terça, 12 de janeiro' });
for (const [nome, pagina, abrir] of [
  ['o menu do dia', '/exemplo-semana.html', (p) => terca(p).getByRole('button', { name: /^Ter 12/ }).click()],
  ['o menu da matéria', '/exemplo-semana.html', (p) => terca(p).locator('[role="button"]:has([data-cartao])').first().click()],
  ['o menu "Trocar com"', '/exemplo-semana.html', (p) => p.getByRole('button', { name: 'Trocar terça, 12 de janeiro com…' }).click()],
  ['o calendário do botão Mês', '/exemplo-hoje.html', (p) => p.getByRole('button', { name: 'Mês', exact: true }).click()],
  ['o painel do sino', '/exemplo.html?cena=sino', () => Promise.resolve()],
  ['a lista de matérias da fila', '/exemplo-configuracao.html', async (p) => { await configuracao(p); await p.getByRole('button', { name: /^Cursos e filas ·/ }).click(); }],
  ['o menu de mover o assunto', '/exemplo-configuracao.html', async (p) => { await configuracao(p); await p.getByRole('button', { name: /^Mover / }).first().click(); }],
  ['o menu da grade semanal', '/exemplo-configuracao.html', async (p) => { await configuracao(p, 'Grade semanal'); await p.getByRole('table').getByRole('button').first().click(); }],
  ['a janela da matéria', '/exemplo-configuracao.html', async (p) => { await configuracao(p, 'Matérias e cores'); await p.getByRole('button', { name: 'Editar Física' }).click(); }],
  ['a janela do assunto', '/exemplo-modais.html', (p) => p.locator('button').first().click()],
  ['a janela Novo lembrete', '/exemplo-modais.html?lembretes', (p) => p.getByRole('button', { name: 'Abrir Novo lembrete' }).click()],
  ['a janela Categorias', '/exemplo-modais.html?lembretes', (p) => p.getByRole('button', { name: 'Abrir Categorias' }).click()],
  ['a janela Nova categoria', '/exemplo-modais.html?lembretes', async (p) => { await p.getByRole('button', { name: 'Abrir Categorias' }).click(); await p.getByRole('button', { name: 'Nova categoria' }).click(); await p.getByRole('textbox', { name: 'Nome' }).fill('Redação'); }],
  ['a janela Registrar simulado, com as sugestões', '/exemplo-hoje.html?simulados=cheio', async (p) => { await simulados(p); await p.getByRole('button', { name: 'Registrar simulado' }).click(); await p.getByRole('combobox', { name: 'Prova' }).pressSequentially('ENEM'); }],
  ['a janela Registrar simulado', '/exemplo-hoje.html?simulados=cheio', async (p) => { await simulados(p); await p.getByRole('button', { name: 'Registrar simulado' }).click(); await p.getByRole('combobox', { name: 'Prova' }).fill('Prova'); }],
  ['a janela da categoria de simulado', '/exemplo-hoje.html?simulados=cheio', async (p) => { await simulados(p); await p.getByRole('button', { name: 'Editar a categoria ENEM' }).click(); }],
  ['as cores da área', '/exemplo-hoje.html?simulados=cheio', async (p) => { await simulados(p); await p.getByRole('button', { name: 'Editar a categoria ENEM' }).click(); await p.getByRole('button', { name: 'Cor de Natureza' }).click(); }],
] as [string, string, (p: Page) => Promise<void>][]) {
  test(`tudo que se clica se move: ${nome}`, async ({ page }) => {
    await page.goto(pagina);
    await abrir(page);
    await expect(page.locator(MENU).first()).toBeVisible();
    expect(await parados(page, MENU)).toEqual([]);
  });
}

const pendencias = async (p: Page) => {
  await p.getByRole('link', { name: 'Pendências', exact: true }).click();
  await expect(p.getByRole('heading', { level: 1, name: 'Pendências' })).toBeFocused();
};
for (const [nome, consulta, abrir] of [
  ['cheia, com Encerrados aberto', 'pendencias=cheio', (p) => p.getByRole('button', { name: /^Encerrados/ }).click()],
  ['com muitas categorias', 'pendencias=muitas', () => Promise.resolve()],
  ['vazia', 'pendencias=vazio', () => Promise.resolve()],
  ['sem plano', 'situacao=SemPlano', () => Promise.resolve()],
] as [string, string, (p: Page) => Promise<void>][]) {
  test(`tudo que se clica se move: Pendências, ${nome}`, async ({ page }) => {
    await page.goto(`/exemplo-hoje.html?${consulta}`);
    await pendencias(page);
    await abrir(page);
    expect(await parados(page)).toEqual([]);
  });
}
for (const [nome, abrir] of [
  ['o menu da linha', () => Promise.resolve()],
  ['a janela aberta pela linha', (p) => p.getByRole('menuitem', { name: 'Editar' }).click()],
] as [string, (p: Page) => Promise<void>][]) {
  test(`tudo que se clica se move: Pendências, ${nome}`, async ({ page }) => {
    await page.goto('/exemplo-hoje.html?pendencias=cheio');
    await pendencias(page);
    await page.getByRole('button', { name: 'Opções de Fazer Anki' }).click();
    await abrir(page);
    await expect(page.locator(MENU).first()).toBeVisible();
    expect(await parados(page, MENU)).toEqual([]);
  });
}

for (const [nome, consulta, abrir] of [
  ['cheia, com uma linha aberta', 'simulados=cheio', (p) => p.getByRole('button', { name: 'ENEM 2012 Regular', exact: true }).click()],
  ['as listas', 'simulados=cheio', (p) => p.getByRole('button', { name: 'Treinamento ENEM', exact: true }).click()],
  ['vazia', 'simulados=vazio', () => Promise.resolve()],
  ['sem categoria', 'x=1', () => Promise.resolve()],
] as [string, string, (p: Page) => Promise<void>][]) {
  test(`tudo que se clica se move: Simulados, ${nome}`, async ({ page }) => {
    await page.goto(`/exemplo-hoje.html?${consulta}`);
    await page.getByRole('link', { name: 'Simulados', exact: true }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Simulados' })).toBeFocused();
    await abrir(page);
    expect(await parados(page)).toEqual([]);
  });
}
test('tudo que se clica se move: Simulados, a linha, com o mouse fora do botão', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?simulados=cheio');
  await page.getByRole('link', { name: 'Simulados', exact: true }).click();
  await page.addStyleTag({ content: '* { transition: none !important; }' });
  const linha = page.getByRole('button', { name: 'ENEM 2012 Regular', exact: true });
  await linha.locator('xpath=ancestor::tr').getByRole('cell', { name: '31/45' }).hover();
  await expect(linha).toHaveCSS('transform', 'matrix(1, 0, 0, 1, -1, -1)');
});

test('tudo que se clica se move: Hoje, as questões do bloco de Revisão', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?pendencias=revisao');
  await page.getByRole('button', { name: '3 respondidas hoje' }).click();
  await expect(page.locator('[data-lista="respondidas"] > li')).toHaveCount(3);
  expect(await parados(page)).toEqual([]);
});
test('tudo que se clica se move: Hoje, as revisões de assuntos, abertas e respondidas', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?pendencias=mistoCheio');
  await page.getByRole('button', { name: '2 respondidas hoje, revisões' }).click();
  await expect(page.locator('[data-revisoes] li')).toHaveCount(2);
  expect(await parados(page)).toEqual([]);
  await page.goto('/exemplo-hoje.html?pendencias=assuntos');
  await expect(page.locator('[data-revisoes] li')).toHaveCount(2);
  expect(await parados(page)).toEqual([]);
});
test('o item do menu do dia sobe com sombra, afunda ao pressionar e, parado, fica sem contorno', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await terca(page).getByRole('button', { name: /^Ter 12/ }).click();
  const item = page.getByRole('button', { name: 'Folga', exact: true });
  const estilo = () => item.evaluate((e) => [getComputedStyle(e).transform, getComputedStyle(e).boxShadow.match(/-?[\d.]+px/g)?.join(' ')]);
  const parado = '0px 0px 0px 0px 0px 0px 0px 0px';
  await expect.poll(estilo).toEqual(['none', parado]);
  await item.hover();
  await expect.poll(estilo).toEqual(['matrix(1, 0, 0, 1, -1, -1)', '0px 0px 0px 1.5px 3px 3px 0px 0px']);
  await page.mouse.down();
  await expect.poll(estilo).toEqual(['matrix(1, 0, 0, 1, 2, 2)', '0px 0px 0px 1.5px 0px 0px 0px 0px']);
});

test('a opção se clica no cartão inteiro, até a beirada', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await page.getByRole('button', { name: 'Trocar terça, 12 de janeiro com…' }).dragTo(page.getByRole('region', { name: 'Quinta, 14 de janeiro' }));
  const cartao = page.locator('[class*="trocaOpcao"]:not([data-marcada])').first();
  const opcao = cartao.getByRole('radio');
  await expect(opcao).not.toBeChecked();
  const nome = await opcao.getAttribute('value');
  await cartao.click({ position: { x: 5, y: 30 } });
  await expect(page.getByRole('dialog').locator(`input[value="${nome}"]`)).toBeChecked();
});
