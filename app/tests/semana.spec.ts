import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 4, tarefa 10: a Semana do banco, com os comandos trocados por um falso (exemplo-semana.html).
type Chamada = { cmd: string; args: Record<string, unknown> };
const mudancas = (page: Page) => page.evaluate(() => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((c) => c.cmd === 'mudar_semana').map((c) => c.args.mudanca));
const dia = (page: Page, nome: string) => page.getByRole('region', { name: nome });
const alca = (page: Page, nome: string) => page.getByRole('button', { name: `Trocar ${nome} com…` });
const janela = (page: Page) => page.getByRole('dialog', { name: 'Aplicar a troca' });
const toast = (page: Page) => page.locator('[aria-live="polite"][role="status"]').filter({ has: page.getByRole('button', { name: 'Desfazer' }) });
// o nome do dia também tem `data-celula` (recebe o foco quando "Estudar neste dia" fecha), e não é célula
const CELULA = '[data-celula]:not([data-celula$=":tipo"])';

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
  await expect(page.getByRole('button', { name: 'Folga', exact: true })).toBeVisible();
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
  await page.getByRole('button', { name: 'Folga', exact: true }).click();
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
  const celulas = dia(page, 'Terça, 12 de janeiro').locator(`${CELULA}[aria-label*=": "]`);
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
    for (const dentro of await coluna.locator(`[data-cartao], [data-simulado], [data-tracejado], ${CELULA}`).all()) {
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

// Plano 8, tarefa 4: "Estudar neste dia", no domingo livre.
const domingo = (page: Page) => page.getByRole('button', { name: 'Dom 17: domingo, 17 de janeiro, dia livre' });
const estudar = (page: Page) => page.getByRole('dialog', { name: 'Estudar no domingo, 17 de janeiro' });
const seletor = (page: Page, bloco: string) => estudar(page).getByRole('combobox', { name: bloco });
const chamadas = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((x) => x.cmd === c).map((x) => x.args.escolhas), cmd);

async function abrirPeloTeclado(page: Page) {
  await domingo(page).focus();
  await page.keyboard.press('Enter');
  const item = page.getByRole('button', { name: 'Estudar neste dia…' });
  await expect(page.getByRole('dialog').locator(':focus')).toBeVisible();
  while (!(await item.evaluate((el) => el === document.activeElement))) await page.keyboard.press('Tab');
  await page.keyboard.press('Enter');
  await expect(seletor(page, 'Noite')).toBeVisible();
}

test('estudar num dia livre pelo teclado: abrir pelo menu, escolher, aplicar; o foco volta ao nome do dia', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await abrirPeloTeclado(page);
  await expect(estudar(page).getByRole('button', { name: 'Aplicar' })).toBeDisabled();

  await seletor(page, 'Manhã').focus();
  await expect(page.getByRole('option')).toHaveCount(0); // o foco sozinho não abre a lista
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('option')).toHaveCount(13); // 10 de Física (D4) e 3 de Matemática
  await expect(page.getByRole('group', { name: 'Física · termina 18 nov, depois da reta final' })).toBeVisible();
  // só o grupo atrasado é vermelho
  const cor = (nome: string) => page.getByRole('group', { name: nome }).locator('> div').first().evaluate((el) => getComputedStyle(el).color);
  const alerta = await page.evaluate(() => {
    const e = document.body.appendChild(document.createElement('i'));
    e.style.color = 'var(--alerta-cor)';
    const c = getComputedStyle(e).color;
    e.remove();
    return c;
  });
  expect(await cor('Física · termina 18 nov, depois da reta final')).toBe(alerta);
  expect(await cor('Matemática')).not.toBe(alerta);
  // o Esc fecha a lista, e não a janela
  await page.keyboard.press('Escape');
  await expect(page.getByRole('option')).toHaveCount(0);
  await expect(estudar(page)).toBeVisible();
  // a busca procura em todos
  await page.keyboard.type('ondulat');
  await expect(page.getByRole('option')).toHaveText([/^Ondulatória/]);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(seletor(page, 'Manhã')).toHaveValue('Física: Ondulatória');
  await expect(estudar(page)).toContainText('Física termina 5 dias antes (13 nov)');

  // esvaziar pelo teclado, e o foco fica no seletor
  await page.keyboard.press('Tab');
  await expect(estudar(page).getByRole('button', { name: 'Esvaziar Manhã' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(seletor(page, 'Manhã')).toHaveValue('');
  await expect(seletor(page, 'Manhã')).toBeFocused();
  await expect(estudar(page).getByRole('button', { name: 'Aplicar' })).toBeDisabled();

  await page.keyboard.type('leis');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(seletor(page, 'Manhã')).toHaveValue(/^Física: Leis de Newton/);
  const aplicar = estudar(page).getByRole('button', { name: 'Aplicar' });
  await expect(aplicar).toBeEnabled();
  await aplicar.focus();
  await page.keyboard.press('Enter');
  await expect(estudar(page)).toBeHidden();
  await expect(domingo(page)).toBeFocused();
  expect(await chamadas(page, 'planejar_dia')).toEqual([[{ bloco: 0, assunto: 2001 }]]);
  await expect(page.getByText('Física termina 5 dias antes (13 nov).')).toBeVisible();
  await expect(toast(page)).toContainText('1 tarefa no domingo 17');
  await expect(dia(page, 'Domingo, 17 de janeiro')).not.toContainText('Livre');
  await toast(page).getByRole('button', { name: 'Desfazer' }).click();
  await expect(dia(page, 'Domingo, 17 de janeiro')).toContainText('Livre');
});

test('estudar num dia livre: Esc fecha sem gravar e devolve o foco ao nome do dia', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await abrirPeloTeclado(page);
  await page.keyboard.press('Escape');
  await expect(estudar(page)).toBeHidden();
  await expect(domingo(page)).toBeFocused();
  expect(await chamadas(page, 'planejar_dia')).toEqual([]);
});

test('com os blocos de hoje acabados, "Estudar neste dia…" fica apagado, alcançável pelo teclado e não abre', async ({ page }) => {
  await page.goto('/exemplo-semana.html?fim');
  await domingo(page).focus();
  await page.keyboard.press('Enter');
  const item = page.getByRole('button', { name: 'Estudar neste dia…' });
  await expect(page.getByRole('dialog').locator(':focus')).toBeVisible();
  while (!(await item.evaluate((el) => el === document.activeElement))) await page.keyboard.press('Tab');
  await expect(item).toBeDisabled(); // aria-disabled
  await expect(item).toHaveAccessibleDescription('Os blocos de hoje já acabaram.');
  await page.keyboard.press('Enter');
  await expect(estudar(page)).toHaveCount(0);
  expect(await chamadas(page, 'dia_livre')).toEqual([]);
});

test('com o "Ficou de ontem" sem resposta, a escolha fica na tela, o Aplicar apaga e o botão leva ao Hoje', async ({ page }) => {
  await page.goto('/exemplo-semana.html?ontem');
  await abrirPeloTeclado(page);
  await seletor(page, 'Tarde').focus();
  await page.keyboard.type('porcen');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(estudar(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(seletor(page, 'Tarde')).toHaveValue('Matemática: Porcentagem');
  await expect(estudar(page).getByRole('button', { name: 'Aplicar' })).toBeDisabled();
  await estudar(page).getByRole('button', { name: 'Ir para o Hoje' }).focus();
  await page.keyboard.press('Enter');
  await expect(estudar(page)).toHaveCount(0);
  expect(await page.evaluate(() => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((c) => c.cmd === 'navegar').map((c) => c.args.item))).toEqual(['Hoje']);
});

/** Escolhe no bloco, pelo teclado, o primeiro assunto que a busca achar. */
async function escolherPeloTeclado(page: Page, bloco: string, busca: string) {
  await seletor(page, bloco).focus();
  await seletor(page, bloco).selectText();
  await page.keyboard.type(busca);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
}

test('reescolher o assunto que já está no bloco devolve o rótulo ao campo na hora', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await abrirPeloTeclado(page);
  await escolherPeloTeclado(page, 'Tarde', 'porcen');
  await expect(seletor(page, 'Tarde')).toHaveValue('Matemática: Porcentagem');
  await escolherPeloTeclado(page, 'Tarde', 'porcen');
  await expect(seletor(page, 'Tarde')).toHaveValue('Matemática: Porcentagem');
  await expect(seletor(page, 'Tarde')).toBeFocused();
  // e com o mouse
  await seletor(page, 'Tarde').fill('porc');
  await page.getByRole('option').first().click();
  await expect(seletor(page, 'Tarde')).toHaveValue('Matemática: Porcentagem');
});

test('na opção realçada, a data tem a cor do nome', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await abrirPeloTeclado(page);
  await seletor(page, 'Manhã').focus();
  await page.keyboard.press('ArrowDown');
  const opcao = page.locator('[role="option"][data-combobox-selected]');
  await expect(opcao).toContainText('18 jan');
  const cor = (e: Element) => getComputedStyle(e).color;
  expect(await opcao.getByText('18 jan').evaluate(cor)).toBe(await opcao.evaluate(cor));
});

test('clicar no campo preenchido e digitar troca a busca, sem entrar no meio do nome', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await abrirPeloTeclado(page);
  await escolherPeloTeclado(page, 'Tarde', 'porcen');
  // o campo já está com o foco, como na janela que acabou de abrir: o clique só moveria o cursor
  await seletor(page, 'Tarde').click({ position: { x: 60, y: 12 } });
  // a seleção vem logo depois do clique (EstudarNoDia.tsx): digitar antes dela é mais rápido que uma pessoa
  await expect.poll(() => seletor(page, 'Tarde').evaluate((e: HTMLInputElement) => e.selectionStart === 0 && e.selectionEnd === e.value.length)).toBe(true);
  await page.keyboard.type('calorim');
  await expect(seletor(page, 'Tarde')).toHaveValue('calorim');
  await page.getByRole('option').first().click();
  await expect(seletor(page, 'Tarde')).toHaveValue('Física: Calorimetria');
});

test('a leitura que falha tira o efeito, e "Tentar de novo" lê outra vez', async ({ page }) => {
  await page.goto('/exemplo-semana.html?falha');
  await abrirPeloTeclado(page);
  await escolherPeloTeclado(page, 'Tarde', 'porcen');
  await expect(estudar(page).getByRole('alert')).toHaveText('Não deu para ler o dia. Tente de novo.');
  await expect(estudar(page)).not.toContainText('termina 3 dias antes');
  await expect(estudar(page).getByRole('button', { name: 'Aplicar' })).toBeDisabled();
  await estudar(page).getByRole('button', { name: 'Tentar de novo' }).focus();
  await page.keyboard.press('Enter');
  await expect(estudar(page).getByRole('alert')).toHaveCount(0);
  await expect(estudar(page)).toContainText('Matemática termina 3 dias antes');
  await expect(estudar(page).getByRole('button', { name: 'Aplicar' })).toBeEnabled();
  // o botão saiu da tela: o foco não se perde
  await expect(seletor(page, 'Manhã')).toBeFocused();
});

test('D5: a escolha que caiu sai do campo, com o motivo escrito', async ({ page }) => {
  await page.goto('/exemplo-semana.html?cai');
  await abrirPeloTeclado(page);
  await escolherPeloTeclado(page, 'Tarde', 'porcen');
  await escolherPeloTeclado(page, 'Noite', 'calorim');
  await expect(estudar(page).getByRole('alert')).toHaveText('Porcentagem saiu: agora está planejado para antes deste dia.');
  await expect(seletor(page, 'Tarde')).toHaveValue('');
  await expect(seletor(page, 'Noite')).toHaveValue('Física: Calorimetria');
});

test('o bloco travado mostra as tarefas dele, sem seletor', async ({ page }) => {
  await page.goto('/exemplo-semana.html?travado');
  await abrirPeloTeclado(page);
  await expect(estudar(page)).toContainText('Física: Gases ideais');
  await expect(estudar(page)).toContainText('Física: Termodinâmica');
  await expect(estudar(page).getByRole('combobox')).toHaveCount(2);
});

// Plano 11, tarefa 3: o "?" ao lado do título.
const interrogacao = (page: Page) => page.getByRole('button', { name: 'O que dá para fazer aqui', exact: true });

test('o "?" ao lado de "Semana N" abre o painel do Calendário, sem entrar no nome do título', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await expect(page.getByRole('heading', { level: 1, name: /^Semana \d+$/ })).toBeVisible();
  await interrogacao(page).click();
  await expect(page.getByRole('dialog', { name: 'O que dá para fazer aqui' })).toContainText('Trocar dois dias:');
});

test('o Calendário sem plano não tem "?"', async ({ page }) => {
  await page.goto('/exemplo.html?cena=semana-vazio');
  await expect(page.getByRole('heading', { level: 1, name: 'Semana' })).toBeVisible();
  await expect(interrogacao(page)).toHaveCount(0);
});

// Plano 11, tarefa 4: as palavras com explicação.
const palavra = (onde: Page | Locator, nome: string) => onde.getByRole('button', { name: nome, exact: true });
const explicacao = (page: Page, nome: string) => page.getByRole('dialog', { name: nome, exact: true });

test('no Calendário, "simulado" e "folga" abrem o texto de cada um, na frase abaixo do título', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const frase = page.getByText('Clique num dia para marcar');
  for (const [nome, inicio] of [
    ['simulado', 'Um dia reservado para uma prova de treino.'],
    ['folga', 'Um dia de descanso que você marca.'],
  ]) {
    await palavra(frase, nome).click();
    await expect(explicacao(page, nome)).toContainText(inicio);
    await page.keyboard.press('Escape');
    await expect(explicacao(page, nome)).toHaveCount(0);
    await expect(palavra(frase, nome)).toBeFocused();
  }
});

test('com as palavras sublinhadas, arrastar um dia continua trocando, e nenhuma caixa abre', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  await expect(palavra(page, 'folga')).toHaveCSS('text-decoration-style', 'dotted');
  await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Quinta, 14 de janeiro'));
  await expect(janela(page)).toContainText('terça 12 ⇄ quinta 14');
  await page.waitForTimeout(700); // mais que os 500 ms de abrir
  await expect(page.getByRole('dialog')).toHaveCount(1);
});

for (const [largura, altura] of [
  [1440, 900],
  [1280, 720],
]) {
  test(`em Aplicar a troca, "Até quando vale cada opção?" fica na linha dos botões, e o Esc fecha a caixa e mantém a opção (${largura} × ${altura})`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    // a janela sobe enquanto aparece, e o mouse miraria onde a palavra já não está
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await page.goto('/exemplo-semana.html');
    await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Quinta, 14 de janeiro'));
    const j = page.getByRole('dialog', { name: 'Aplicar a troca', exact: true });
    await expect(j.getByRole('radio')).toHaveCount(3);
    await expect(j.getByText('Os dias que já passaram não mudam.')).toHaveText('Os dias que já passaram não mudam. Dá para desfazer depois.');
    await expect(j.locator('button[class*="palavra"]')).toHaveCount(1);
    // o foco inicial continua no X, e nenhuma caixa abre sozinha
    await expect(j.getByRole('button', { name: 'Fechar' })).toBeFocused();
    await page.waitForTimeout(700);
    await expect(page.getByRole('dialog')).toHaveCount(1);
    const [cancelar, aplicar] = ['Cancelar', 'Aplicar'].map((nome) => j.getByRole('button', { name: nome, exact: true }));
    for (const b of [cancelar, aplicar]) await expect(b).toBeInViewport({ ratio: 1 });
    const medir = async (alvo: Locator) => (await alvo.boundingBox()) ?? { x: NaN, y: NaN, width: NaN, height: NaN };
    // à esquerda do Cancelar, numa linha só, centrada na altura dos botões
    const [w, b] = [await medir(palavra(j, 'Até quando vale cada opção?')), await medir(cancelar)];
    expect(w.x).toBeCloseTo((await medir(j.getByText('Os dias que já passaram não mudam.'))).x, 0);
    expect(w.x + w.width).toBeLessThan(b.x);
    expect(w.height).toBeLessThanOrEqual(18);
    expect(w.y + w.height / 2).toBeCloseTo(b.y + b.height / 2, 0);
    await palavra(j, 'Até quando vale cada opção?').focus();
    for (const b of [cancelar, aplicar]) {
      await page.keyboard.press('Tab');
      await expect(b).toBeFocused();
    }

    await j.getByRole('radio', { name: 'Daqui pra frente' }).check();
    const p = palavra(j, 'Até quando vale cada opção?');
    const c = explicacao(page, 'Até quando vale cada opção?');
    for (const abrir of [() => p.hover(), () => p.click()]) {
      await abrir();
      await expect(c).toContainText('Só esta semana: as próximas não mudam.');
      // aberta, a caixa só encosta na borda de baixo dos botões: hoje passa 0,5 px no Cancelar
      const r = await medir(c);
      for (const botao of [cancelar, aplicar]) {
        const q = await medir(botao);
        expect(r.x >= q.x + q.width || r.x + r.width <= q.x || r.y >= q.y + q.height - 1).toBe(true);
      }
      await page.keyboard.press('Escape');
      await expect(c).toHaveCount(0);
      await expect(j).toBeVisible();
      await expect(j.getByRole('radio', { name: 'Daqui pra frente' })).toBeChecked();
    }
    await expect(p).toBeFocused();
    expect(await mudancas(page)).toEqual([]);
  });
}

test('com o sublinhado desligado, a pergunta some de Aplicar a troca, e os botões ficam no lugar', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' }); // a janela sobe enquanto aparece
  const j = page.getByRole('dialog', { name: 'Aplicar a troca', exact: true });
  const abrir = async () => {
    await page.goto('/exemplo-semana.html');
    await alca(page, 'terça, 12 de janeiro').dragTo(dia(page, 'Quinta, 14 de janeiro'));
    await expect(j.getByRole('radio')).toHaveCount(3);
    await page.evaluate(() => document.fonts.ready);
    return Promise.all(['Cancelar', 'Aplicar'].map((nome) => j.getByRole('button', { name: nome, exact: true }).boundingBox()));
  };
  const ligado = await abrir();
  await expect(palavra(j, 'Até quando vale cada opção?')).toBeVisible();
  await page.evaluate(() => localStorage.setItem('bosco.sublinhar-palavras', 'false'));
  expect(await abrir()).toEqual(ligado);
  await expect(j.getByText('Até quando vale cada opção?')).toHaveCount(0); // nem como texto comum
});

for (const [largura, altura] of [
  [1440, 900],
  [1280, 720],
]) {
  test(`as caixas de "simulado" e "folga" abrem para cima e deixam os dias livres (${largura} × ${altura})`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await page.goto('/exemplo-semana.html');
    await expect(dia(page, 'Segunda, 11 de janeiro')).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    const medir = async (alvo: Locator) => (await alvo.boundingBox()) ?? { x: NaN, y: NaN, width: NaN, height: NaN };
    const meio = async (alvo: Locator) => {
      const r = await medir(alvo);
      return [r.x + r.width / 2, r.y + r.height / 2] as const;
    };
    const nomes = await page.getByRole('button', { name: /^(Ter|Qua|Qui|Sex|Sáb|Dom) \d+:/ }).all();
    const alcas = await page.getByRole('button', { name: /^Trocar .+ com…$/ }).all();
    expect([nomes.length, alcas.length]).toEqual([6, 6]);

    for (const nome of ['simulado', 'folga']) {
      const p = palavra(page, nome);
      const c = explicacao(page, nome);
      await page.mouse.move(...(await meio(p)), { steps: 5 });
      await expect(c).toBeVisible();
      const r = await medir(c);
      expect(r.y).toBeGreaterThanOrEqual(0);
      expect(r.y + r.height).toBeLessThanOrEqual((await medir(p)).y);
      for (const alvo of [...nomes, ...alcas]) {
        const q = await medir(alvo);
        expect(r.x >= q.x + q.width || r.x + r.width <= q.x || r.y >= q.y + q.height || r.y + r.height <= q.y).toBe(true);
      }
      // da palavra direto para o nome do dia de baixo dela, e o clique abre o menu dele
      const [x] = await meio(p);
      const centros = await Promise.all(nomes.map(meio));
      const [dx, dy] = centros.reduce((a, b) => (Math.abs(b[0] - x) < Math.abs(a[0] - x) ? b : a));
      await page.mouse.move(dx, dy, { steps: 10 });
      await page.mouse.click(dx, dy);
      await expect(page.getByRole('button', { name: 'Folga', exact: true })).toBeVisible(); // o menu do dia
      await expect(c).toHaveCount(0);
      await page.keyboard.press('Escape');
      await expect(page.getByRole('dialog')).toHaveCount(0);
    }

    // a caixa de dentro continua abrindo para baixo
    await palavra(page, 'folga').click();
    const fila = palavra(explicacao(page, 'folga'), 'fila');
    await fila.click();
    const r = await medir(fila);
    expect((await medir(explicacao(page, 'fila'))).y).toBeGreaterThanOrEqual(r.y + r.height);
  });
}

// Pedido do dono em 27/12: o que se clica na Semana se move como botão (DESIGN.md, "Botão de verdade").
// Parado, fica como no desenho: sem a sombra de adesivo.
const externas = (l: Locator) => l.evaluate((e) => getComputedStyle(e).boxShadow.split(/,(?![^(]*\))/).filter((s) => !s.includes('inset') && !/ 0px 0px 0px 0px/.test(s)).join());
const move = (l: Locator) => l.evaluate((e) => getComputedStyle(e).transform);

for (const [peca, achar] of [
  ['o nome do dia', (p: Page) => [dia(p, 'Terça, 12 de janeiro').getByRole('button', { name: /^Ter 12/ })]],
  ['a matéria do bloco', (p: Page) => [dia(p, 'Terça, 12 de janeiro').locator(`${CELULA}[role="button"]:has([data-cartao])`).first(), dia(p, 'Terça, 12 de janeiro').locator('[role="button"] [data-cartao]').first()]],
] as [string, (p: Page) => Locator[]][]) {
  test(`${peca} sobe no hover, afunda ao pressionar e volta`, async ({ page }) => {
    await page.goto('/exemplo-semana.html');
    const [alvo, desenho = alvo] = achar(page);
    expect(await move(alvo)).toBe('none');
    expect(await externas(desenho)).toBe('');
    await alvo.hover();
    await expect.poll(() => move(alvo)).toBe('matrix(1, 0, 0, 1, -1, -1)');
    await expect.poll(() => externas(desenho)).toContain('3px 3px 0px 0px');
    await page.mouse.down();
    await expect.poll(() => move(alvo)).toBe('matrix(1, 0, 0, 1, 2, 2)');
    await expect.poll(() => externas(desenho)).toBe('');
    await page.mouse.up();
    await expect(page.getByRole('dialog').locator(':focus')).toBeVisible(); // o Esc só vale com o foco no menu
    await page.keyboard.press('Escape');
    await page.mouse.move(0, 0);
    await expect.poll(() => move(alvo)).toBe('none');
    await expect.poll(() => externas(desenho)).toBe('');
  });
}

test('o bloco vazio também se move no hover', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const vazio = page.locator('[data-celula][data-vazio]').first();
  await vazio.hover();
  await expect.poll(() => move(vazio)).toBe('matrix(1, 0, 0, 1, -1, -1)');
});

test('com movimento reduzido, o dia e a matéria não se deslocam', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/exemplo-semana.html');
  for (const alvo of [dia(page, 'Terça, 12 de janeiro').getByRole('button', { name: /^Ter 12/ }), page.locator(`${CELULA}[role="button"]:has([data-cartao])`).first()]) {
    await alvo.hover();
    await expect.poll(() => externas(alvo.locator('[data-cartao]').or(alvo).last())).toContain('3px 3px 0px 0px');
    expect(await move(alvo)).toBe('none');
  }
});

test('depois de arrastar o dia por um cartão, nada fica afundado', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const celula = dia(page, 'Terça, 12 de janeiro').locator('[role="button"]:has([data-cartao])').first();
  await celula.locator('[data-cartao]').first().dragTo(dia(page, 'Quinta, 14 de janeiro'));
  await expect(janela(page)).toBeVisible();
  await page.keyboard.press('Escape');
  await page.mouse.move(0, 0);
  await expect.poll(() => move(celula)).toBe('none');
});
