import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 4, tarefa 10: a Semana do banco, com os comandos trocados por um falso (exemplo-semana.html).
type Chamada = { cmd: string; args: Record<string, unknown> };
const mudancas = (page: Page) => page.evaluate(() => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((c) => c.cmd === 'mudar_semana').map((c) => c.args.mudanca));
const dia = (page: Page, nome: string) => page.getByRole('region', { name: nome });
const alca = (page: Page, nome: string) => page.getByRole('button', { name: `Trocar ${nome} com…` });
const janela = (page: Page) => page.getByRole('dialog', { name: 'Aplicar a troca' });
const toast = (page: Page) => page.locator('[aria-live="polite"][role="status"]').filter({ has: page.getByRole('button', { name: 'Desfazer' }) });

// a cena se passa em 11/01/2027: o ano das datas só aparece quando não é o de hoje
test.beforeEach(({ page }) => page.clock.setFixedTime(new Date(2027, 0, 11, 9)));

test('arrastar a alça de terça sobre quinta abre "Aplicar a troca" para os dois dias', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Quinta, 14 de janeiro'));
  await expect(janela(page)).toContainText('terça 12 ⇄ quinta 14');
  // os dois dias com o contorno grosso e o lápis, e só eles
  await expect(page.locator('section[data-editando]')).toHaveCount(2);
  await page.keyboard.press('Escape');
  await expect(janela(page)).toBeHidden();
  await expect(page.locator('section[data-editando]')).toHaveCount(0);
  await expect(alca(page, 'terça, 12 de janeiro')).toBeFocused();
  expect(await mudancas(page)).toEqual([]);
});

test('o dia inteiro se arrasta: pelo nome, por um cartão e pelo espaço vazio', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const terca = dia(page, 'Terça, 12 de janeiro');
  const caixa = await terca.boundingBox();
  const alvos = [
    (alvo: Locator) => terca.getByRole('button', { name: /^Ter 12/ }).dragTo(alvo),
    (alvo: Locator) => terca.locator('[data-cartao]').first().dragTo(alvo),
    (alvo: Locator) => terca.dragTo(alvo, { sourcePosition: { x: 60, y: (caixa?.height ?? 0) - 12 } }),
  ];
  for (const arrastar of alvos) {
    await arrastar(dia(page, 'Quinta, 14 de janeiro'));
    await expect(janela(page)).toContainText('terça 12 ⇄ quinta 14');
    await page.keyboard.press('Escape');
    await expect(janela(page)).toBeHidden();
  }
  // o clique continua abrindo o menu do dia, e hoje não se arrasta
  await terca.getByRole('button', { name: /^Ter 12/ }).click();
  await expect(page.getByRole('button', { name: 'Folga' })).toBeVisible();
  await expect(page.getByRole('dialog').locator(':focus')).toBeVisible(); // o Esc só vale com o foco no menu
  await page.keyboard.press('Escape');
  await expect(dia(page, 'Segunda, 11 de janeiro')).not.toHaveAttribute('draggable', 'true');
});

test('soltar sobre hoje, ou sobre o próprio dia, não faz nada', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Segunda, 11 de janeiro'));
  await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Terça, 12 de janeiro'));
  await expect(janela(page)).toBeHidden();
});

test('um arrasto forjado, com o tipo do dia e um valor desconhecido, é recusado e não abre a janela', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const soltar = (alvo: Locator) =>
    alvo.evaluate((el) => {
      const dataTransfer = new DataTransfer();
      dataTransfer.setData('application/x-bosco-dia', 'x"]');
      dataTransfer.setData('text/uri-list', 'https://example.com/');
      const e = new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer });
      el.dispatchEvent(e);
      return e.defaultPrevented;
    });
  // na coluna e fora dela: recusado, senão o WebView abriria o link
  expect(await soltar(dia(page, 'Quinta, 14 de janeiro'))).toBe(true);
  await expect(janela(page)).toBeHidden();
  expect(await soltar(page.locator('body'))).toBe(true);
  await page.keyboard.press('Escape');
  await expect(dia(page, 'Quinta, 14 de janeiro')).toBeVisible();
});

test('a troca pelo teclado: Enter na alça, escolher quinta, Aplicar; o toast desfaz', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await expect(page.getByRole('button', { name: /^Trocar segunda/ })).toHaveCount(0); // hoje
  await alca(page, 'terça, 12 de janeiro').focus();
  await page.keyboard.press('Enter');
  const itens = page.getByRole('menuitem');
  await expect(itens).toHaveText(['Quarta, 13 de janeiro', 'Quinta, 14 de janeiro', 'Sexta, 15 de janeiro', 'Sábado, 16 de janeiro', 'Domingo, 17 de janeiro']);
  await expect(page.locator('[role="menu"] [data-autofocus]')).toBeFocused(); // o foco entrou no menu
  // Esc fecha e devolve o foco à alça
  await page.keyboard.press('Escape');
  await expect(itens).toHaveCount(0);
  await expect(alca(page, 'terça, 12 de janeiro')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('[role="menu"] [data-autofocus]')).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await expect(itens.nth(1)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(janela(page)).toContainText('terça 12 ⇄ quinta 14');
  await expect(janela(page)).toContainText('Terça 12 e quinta 14 trocam de lugar.');
  await expect(janela(page)).toContainText('Toda terça troca com a quinta, até 27 jun.');
  await expect(janela(page)).toContainText('Toda terça troca com a quinta, até 7 nov.');
  await janela(page).getByRole('radio', { name: 'Daqui pra frente' }).check();
  await janela(page).getByRole('button', { name: 'Aplicar' }).click();
  await expect(janela(page)).toBeHidden();
  await expect(alca(page, 'terça, 12 de janeiro')).toBeFocused();
  expect(await mudancas(page)).toEqual([{ Troca: { troca: { Dias: { a: '2027-01-12', b: '2027-01-14' } }, alcance: 'DaquiPraFrente' } }]);
  await expect(dia(page, 'Terça, 12 de janeiro')).toContainText('Fermentação');
  await expect(toast(page)).toContainText('Terça e quinta trocaram de lugar');
  await toast(page).getByRole('button', { name: 'Desfazer' }).click();
  await expect(toast(page)).toHaveCount(0);
  await expect(page.getByText('Semana reorganizada')).toHaveCount(0);
  await expect(dia(page, 'Terça, 12 de janeiro')).toContainText('Mudanças de fase');
});

test('o tipo do dia: Esc fecha e devolve o foco; escolher grava sem janela, com o cartão e o toast', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const sexta = page.getByRole('button', { name: 'Sex 15: sexta, 15 de janeiro, dia normal' });
  await sexta.click();
  const menu = page.getByRole('dialog', { name: 'Sexta, 15 de janeiro' });
  await expect(menu.getByRole('button', { name: 'Dia normal', pressed: true })).toBeVisible();
  await expect(menu.locator(':focus')).toBeVisible(); // o Esc só vale com o foco no menu
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  await expect(sexta).toBeFocused();
  await page.keyboard.press('Enter');
  await menu.getByRole('button', { name: 'Folga' }).dblclick();
  await expect(menu).toBeHidden();
  await expect(janela(page)).toBeHidden();
  await expect(page.getByText('Sexta virou folga na semana 2: Química foi adiada 1 semana.')).toBeVisible();
  await expect(toast(page)).toContainText('Sexta virou folga');
  await expect(page.getByRole('button', { name: 'Sex 15: sexta, 15 de janeiro, folga' })).toBeFocused();
  expect(await mudancas(page)).toEqual([{ TipoDoDia: { dia: '2027-01-15', tipo: 'Folga' } }]);
});

test('a recusa do tipo do dia aparece, e nada muda', async ({ page }) => {
  await page.goto('/exemplo-semana.html?recusa=dia_passado');
  await page.getByRole('button', { name: /^Sex 15/ }).click();
  await page.getByRole('button', { name: 'Folga' }).click();
  await expect(page.getByRole('alert')).toContainText('Esse dia já passou: o passado não muda.');
  await expect(toast(page)).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^Sex 15.*dia normal$/ })).toBeVisible();
});

test('lida em dezembro de 2026, a janela da troca diz o ano das datas de 2027', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 24, 9));
  await page.goto('/exemplo-semana.html');
  await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Quinta, 14 de janeiro'));
  await expect(janela(page)).toContainText('Toda terça troca com a quinta, até 27 jun 2027.');
});

test('os menus do dia, da troca e da célula nunca ficam abertos juntos', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const abertos = page.locator('[role="dialog"], [role="menu"]');
  await page.getByRole('button', { name: /^Ter 12/ }).click();
  await expect(page.getByRole('dialog', { name: 'Terça, 12 de janeiro' })).toBeVisible();
  await alca(page, 'quarta, 13 de janeiro').click();
  await expect(page.getByRole('menu')).toBeVisible();
  await expect(abertos).toHaveCount(1);
  await page.getByRole('button', { name: 'Manhã: Matemática, Porcentagem' }).click();
  await expect(page.getByRole('dialog')).toContainText('Terça · Manhã');
  await expect(page.getByRole('dialog')).toHaveCSS('width', '300px'); // o Popover sem `width` se estica até caber tudo numa linha
  await expect(abertos).toHaveCount(1);
});

test('em 1280 × 720 o menu da célula cabe inteiro na janela, em qualquer bloco', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto('/exemplo-semana.html');
  const celulas = dia(page, 'Terça, 12 de janeiro').locator('[data-celula][aria-label*=": "]');
  await expect(celulas).toHaveCount(3);
  for (const celula of await celulas.all()) {
    await celula.click();
    await expect(page.getByRole('dialog')).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole('button', { name: /^Livre/ })).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole('dialog').locator(':focus')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog')).toHaveCount(0);
  }
});

test('em 1280 × 720 a Semana cabe na largura, e nenhum cartão sai da sua coluna', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto('/exemplo.html?cena=semana');
  await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  const caixa = async (l: Locator) => (await l.boundingBox()) ?? { x: NaN, width: NaN };
  const colunas = page.locator('section[aria-label*=" de janeiro"]');
  await expect(colunas).toHaveCount(7);
  for (const coluna of await colunas.all()) {
    const c = await caixa(coluna);
    // o nome do dia fica numa linha só
    expect(await coluna.getByRole('button').first().evaluate((b) => b.scrollHeight <= b.clientHeight)).toBe(true);
    for (const dentro of await coluna.locator('[data-cartao], [data-simulado], [data-tracejado], [data-celula]').all()) {
      const d = await caixa(dentro);
      expect(d.x).toBeGreaterThanOrEqual(c.x);
      expect(d.x + d.width).toBeLessThanOrEqual(c.x + c.width);
    }
  }
});

test('trocar de semana pelas setas: os dias não somem, deslizam para o lado da seta, e o foco fica nela', async ({ page }) => {
  await page.goto('/exemplo-semana.html?semanas');
  const dias = page.locator('[data-dias]');
  await expect(dias.locator('section')).toHaveCount(7);
  await expect(dias).not.toHaveAttribute('data-sentido'); // ao abrir, nada desliza
  await page.evaluate(() => {
    const w = window as unknown as { __menos: number; __deslizes: number };
    w.__menos = 99;
    w.__deslizes = 0;
    document.addEventListener('animationstart', (e) => (e.target as Element).matches('[data-dias]') && w.__deslizes++);
    new MutationObserver(() => (w.__menos = Math.min(w.__menos, document.querySelectorAll('[data-dias] section').length))).observe(document.body, { childList: true, subtree: true });
  });
  for (const [seta, sentido, numero, deslizes] of [['Semana seguinte', 'depois', 3, 1], ['Semana seguinte', 'depois', 4, 2], ['Semana anterior', 'antes', 3, 3]] as const) {
    await page.getByRole('button', { name: seta }).click();
    await expect(page.getByRole('heading', { level: 1, name: `Semana ${numero}` })).toBeVisible();
    await expect(dias).toHaveAttribute('data-sentido', sentido);
    await expect.poll(() => page.evaluate(() => (window as unknown as { __deslizes: number }).__deslizes)).toBe(deslizes); // recomeça a cada seta
    await expect(page.getByRole('button', { name: seta })).toBeFocused();
  }
  expect(await page.evaluate(() => (window as unknown as { __menos: number }).__menos)).toBe(7);
  // no começo do deslize, os dias 16 px para a direita ainda cabem: a página não ganha barra de rolagem
  const sobra = await page.evaluate(async () => {
    document.querySelector<HTMLElement>('[aria-label="Semana seguinte"]')?.click();
    const comeco = performance.now();
    let deslize: Animation | undefined;
    while (!deslize && performance.now() - comeco < 3000) {
      await new Promise(requestAnimationFrame);
      deslize = document.querySelector('[data-dias][data-sentido="depois"]')?.getAnimations()[0];
    }
    if (!deslize) return NaN;
    deslize.pause();
    deslize.currentTime = 0;
    const area = document.querySelector('.mantine-ScrollArea-viewport') as Element;
    return area.scrollWidth - area.clientWidth;
  });
  expect(sobra).toBe(0);
});

test('com movimento reduzido, a semana troca na hora', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/exemplo-semana.html?semanas');
  await page.getByRole('button', { name: 'Semana seguinte' }).click();
  await expect(page.locator('[data-dias][data-sentido="depois"]')).toHaveCSS('animation-name', 'none');
});
