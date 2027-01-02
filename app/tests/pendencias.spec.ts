import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 12, tarefa 4: o sino, o painel e o aviso do que há para hoje, no app inteiro (exemplo-hoje.html)
// com os comandos trocados por um falso.
type Chamada = { cmd: string; args: Record<string, unknown> };
const chamadas = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((x) => x.cmd === c).map((x) => x.args), cmd);
const sino = (page: Page) => page.getByRole('button', { name: /^Notificações/ });
const painel = (page: Page) => page.getByRole('dialog', { name: /^Notificações/ });
// o cartão "Semana reorganizada" também é `status`; o aviso é o que o leitor de tela anuncia sozinho
const aviso = (page: Page) => page.locator('[role="status"][aria-live="polite"]');
const VENCIDO = 'Treinamento ENEM, lista 3';
const vencido = (page: Page) => painel(page).getByRole('checkbox', { name: new RegExp(`^${VENCIDO}`) });
const anki = (page: Page) => painel(page).getByRole('checkbox', { name: /^Fazer Anki/ });
const menu = (page: Page, item: string) => page.getByRole('link', { name: item, exact: true }).click();
const riscado = (caixa: Locator) => caixa.locator('xpath=ancestor::li').getByRole('paragraph').first();

/** O Hoje aberto às 9h de segunda, 11 de janeiro, com o aviso do dia já fechado. */
async function abrir(page: Page, consulta = 'lembretes=2') {
  await page.clock.install({ time: new Date(2027, 0, 11, 9) });
  await page.goto(`/exemplo-hoje.html?${consulta}`);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
}
const semAviso = async (page: Page) => {
  await page.clock.runFor(9000);
  await expect(aviso(page)).toBeEmpty();
};

/** Abre o painel e espera o foco inicial, que o Mantine dá duas vezes: numa máquina lenta, a segunda chega
 *  depois e tira o foco da caixa a que o teste já foi. */
async function abrirPainel(page: Page) {
  await page.evaluate(() => {
    const w = window as unknown as { __focos: number };
    const { focus } = HTMLElement.prototype;
    w.__focos = 0;
    HTMLElement.prototype.focus = function (opcoes) {
      if (this.matches('[data-autofocus]')) w.__focos++;
      focus.call(this, opcoes);
    };
  });
  await sino(page).click();
  await expect.poll(() => page.evaluate(() => (window as unknown as { __focos: number }).__focos)).toBeGreaterThanOrEqual(2);
  await expect(painel(page).getByRole('heading', { name: 'Notificações' })).toBeFocused();
}

/** Conclui na página Pendências, o lugar em que se marca fora do painel. */
const concluirNaPagina = async (page: Page, nome = VENCIDO) => {
  await menu(page, 'Pendências');
  await page.getByRole('checkbox', { name: new RegExp(`^${nome}`) }).click();
};
/** Marca pelo contexto, sem sair da tela: para o Calendário e a Configuração, em que ir à página (e voltar)
 *  fecharia o aviso, e o teste não diria nada. */
const marcarForaDoPainel = (page: Page, qual = 0) =>
  page.evaluate(async (i) => {
    type Fibra = { return: Fibra | null; memoizedProps: { value?: { marcar?: (l: unknown, errou: boolean) => Promise<boolean>; pendencias: { hoje: unknown[] } } } };
    const no = document.querySelector('main') as unknown as Record<string, Fibra>;
    let f: Fibra | null = no[Object.keys(no).find((k) => k.startsWith('__reactFiber$')) ?? ''];
    while (f && !f.memoizedProps?.value?.marcar) f = f.return;
    const valor = f?.memoizedProps.value;
    return valor?.marcar?.(valor.pendencias.hoje[i], false);
  }, qual);

test.describe('o painel do sino', () => {
  test('os vencidos e os de hoje, com o círculo; o concluído fica riscado até o painel fechar', async ({ page }) => {
    await abrir(page, 'lembretes=2&questoes=3');
    await expect(sino(page)).toHaveAccessibleName('Notificações: 2 lembretes e 3 questões para hoje');
    await expect(page.locator('[class*="contador"]')).toHaveText('3');
    await sino(page).click();
    await expect(painel(page).getByRole('checkbox')).toHaveCount(2);
    await expect(painel(page)).toContainText('Isolada · enviar terça · venceu sáb 9 · aberta há 2 dias');
    await expect(painel(page)).toContainText('Anki · vence hoje · todo dia');
    await expect(painel(page)).toContainText('3 questões para refazer');

    await vencido(page).click();
    await expect(vencido(page)).toBeChecked();
    await expect(riscado(vencido(page))).toHaveCSS('text-decoration-line', 'line-through');
    await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete e 3 questões para hoje');
    // a vez é a da linha, e não a data do relógio
    expect(await chamadas(page, 'marcar_lembrete')).toEqual([{ id: 1, vez: '2027-01-09', errou: false, agora: expect.stringMatching(/^2027-01-11T09:/) }]);
    // no painel não há aviso com Desfazer: o círculo desmarca
    await expect(aviso(page)).toBeEmpty();
    await page.clock.runFor(1000); // fora do clique duplo
    await vencido(page).click();
    await expect(vencido(page)).not.toBeChecked();
    expect(await chamadas(page, 'desmarcar_lembrete')).toMatchObject([{ id: 1, vez: '2027-01-09' }]);

    await page.clock.runFor(1000);
    await vencido(page).click();
    await expect(vencido(page)).toBeChecked();
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(painel(page)).toHaveCount(0);
    await sino(page).click();
    await expect(painel(page).getByRole('checkbox')).toHaveCount(1);
    await expect(vencido(page)).toHaveCount(0);
  });

  test('sem nada, "Nada para hoje"; no app, nenhum botão que ainda não abre nada', async ({ page }) => {
    await abrir(page, '');
    await expect(sino(page)).toHaveAccessibleName('Notificações: nada para hoje');
    await sino(page).click();
    await expect(painel(page)).toContainText('Nada para hoje');
    // a janela e a página já existem
    await expect(painel(page).getByRole('button')).toHaveText(['Lembrete', 'Pendências']);
  });

  test('sem plano, só "Nada para hoje"', async ({ page }) => {
    await page.goto('/exemplo-hoje.html?situacao=SemPlano');
    await sino(page).click();
    await expect(painel(page)).toHaveText('NotificaçõesNada para hoje');
  });

  test('as questões e os botões levam à página e à janela, e fecham o painel com o foco no sino', async ({ page }) => {
    for (const [nome, destino] of [['3 questões para refazer', 'pagina'], ['Pendências', 'pagina'], ['Lembrete', 'lembrete']]) {
      await page.goto('/exemplo.html?cena=sino');
      await painel(page).getByRole('button', { name: nome, exact: true }).click();
      expect(await page.evaluate(() => (window as unknown as { __sino: string }).__sino)).toBe(destino);
      await expect(painel(page)).toHaveCount(0);
      await expect(sino(page)).toBeFocused();
    }
  });

  test('Esc fecha e devolve o foco ao sino; o clique fora também, ou o deixa onde a pessoa clicou', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await sino(page).focus();
    await page.keyboard.press('Enter');
    await expect(painel(page).getByRole('heading', { name: 'Notificações' })).toBeFocused();
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(painel(page)).toHaveCount(0);
    await expect(sino(page)).toBeFocused();

    await sino(page).click();
    await expect(painel(page)).toBeVisible();
    await page.mouse.click(300, 700); // o fundo
    await page.clock.runFor(1000);
    await expect(painel(page)).toHaveCount(0);
    await expect(sino(page)).toBeFocused();

    await sino(page).click();
    await expect(painel(page)).toBeVisible();
    const porcentagem = page.getByRole('checkbox', { name: /^Porcentagem/ });
    await porcentagem.click();
    await page.clock.runFor(1000);
    await expect(painel(page)).toHaveCount(0);
    await expect(porcentagem).toBeFocused();
  });

  test('pelo teclado, o foco fica na linha concluída', async ({ page }) => {
    await abrir(page);
    await abrirPainel(page);
    await page.keyboard.press('Tab');
    await expect(vencido(page)).toBeFocused();
    await page.keyboard.press('Space');
    await expect(vencido(page)).toBeChecked();
    await expect(vencido(page)).toBeFocused();
    await page.keyboard.press('Space');
    await expect(vencido(page)).not.toBeChecked();
    await expect(vencido(page)).toBeFocused();
  });

  test('o clique duplo conclui uma vez só', async ({ page }) => {
    await abrir(page);
    await sino(page).click();
    await vencido(page).dblclick();
    await expect(vencido(page)).toBeChecked();
    expect(await chamadas(page, 'desmarcar_lembrete')).toEqual([]);
  });

  for (const [como, agir] of [
    ['o Espaço', (page: Page) => page.keyboard.press('Space')],
    ['o clique', (page: Page) => vencido(page).click()],
  ] as const)
    test(`${como} de novo, antes de a gravação acabar, não conta: a linha fica riscada, com o foco`, async ({ page }) => {
      await abrir(page, 'lembretes=2&lento');
      await abrirPainel(page);
      await vencido(page).focus();
      await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30)); // a gravação só acaba quando o teste andar o relógio
      await agir(page);
      await expect.poll(() => chamadas(page, 'marcar_lembrete')).toHaveLength(1);
      await agir(page);
      await page.clock.runFor(600);
      await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete para hoje');
      await expect(vencido(page)).toBeChecked();
      await expect(vencido(page)).toBeFocused();
      expect(await chamadas(page, 'marcar_lembrete')).toHaveLength(1);
      // e a trava solta: dali em diante o círculo desmarca
      await agir(page);
      await expect(vencido(page)).not.toBeChecked();
      expect(await chamadas(page, 'desmarcar_lembrete')).toHaveLength(1);
    });

  test('o que mudou noutro lugar é recusado com um aviso sem botão, e o foco vai para a linha seguinte', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await abrirPainel(page);
    await vencido(page).focus();
    await page.evaluate(() => (window as unknown as { __iaApagaLembrete: (id: number) => void }).__iaApagaLembrete(1));
    await page.keyboard.press('Space');
    await expect(aviso(page)).toHaveText('Este lembrete mudou. Confira de novo.');
    await expect(aviso(page).getByRole('button')).toHaveCount(0);
    await expect(vencido(page)).toHaveCount(0);
    await expect(anki(page)).toBeFocused();
  });

  test('sem linha seguinte, o foco vai para a anterior; sem nenhuma, para o título', async ({ page }) => {
    await abrir(page);
    await abrirPainel(page);
    const apagarForaETentar = async (caixa: Locator, id: number) => {
      await caixa.focus();
      await page.evaluate((n) => (window as unknown as { __iaApagaLembrete: (id: number) => void }).__iaApagaLembrete(n), id);
      await page.keyboard.press('Space');
      await expect(caixa).toHaveCount(0);
    };
    await apagarForaETentar(anki(page), 2);
    await expect(vencido(page)).toBeFocused();
    await apagarForaETentar(vencido(page), 1);
    await expect(painel(page).getByRole('heading', { name: 'Notificações' })).toBeFocused();
  });

  test('a lista longa rola por dentro, e em 1280×720 o painel cabe na janela', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto('/exemplo.html?cena=sino&muitas');
    const lista = painel(page).getByRole('list');
    expect(await lista.evaluate((e) => e.scrollHeight > e.clientHeight)).toBe(true);
    await expect(vencido(page)).toHaveAccessibleName(/venceu sáb 9/);
    await expect(painel(page).locator('li').first()).toHaveAttribute('data-estado', 'Venceu');
    const caixa = await painel(page).boundingBox();
    expect(caixa && caixa.y >= 0 && caixa.x >= 0 && caixa.x + caixa.width <= 1280 && caixa.y + caixa.height <= 720).toBe(true);
    await expect(painel(page).getByRole('button', { name: 'Lembrete', exact: true })).toBeInViewport({ ratio: 1 });
    await painel(page).getByRole('checkbox').last().focus();
    await expect(painel(page).getByRole('checkbox').last()).toBeInViewport({ ratio: 1 });
  });
});

test('o sino pulsa só com número, e não com a redução de movimento', async ({ page }) => {
  const animacao = () => sino(page).evaluate((e) => getComputedStyle(e.closest('[class*="sino"]') as Element, '::before').animationName);
  await page.goto('/exemplo-hoje.html?lembretes=2');
  await expect.poll(animacao).toMatch(/pulso/);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect.poll(animacao).toBe('none');
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto('/exemplo-hoje.html');
  await expect(sino(page)).toBeVisible();
  expect(await animacao()).toBe('none');
});

test.describe('o aviso do que há para hoje', () => {
  test('entra numa região que já estava na tela, vazia, para o leitor de tela anunciar', async ({ page }) => {
    await page.addInitScript(() => {
      const textos: string[] = [];
      (window as unknown as { __regiao: string[] }).__regiao = textos;
      new MutationObserver(() => {
        const texto = document.querySelector('[role="status"][aria-live="polite"]')?.textContent;
        if (typeof texto === 'string' && texto !== textos.at(-1)) textos.push(texto);
      }).observe(document, { childList: true, subtree: true, characterData: true });
    });
    await abrir(page);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
    expect(await page.evaluate(() => (window as unknown as { __regiao: string[] }).__regiao)).toEqual(['', '2 lembretes para hojeVer']);
  });

  test('aparece ao abrir, some em 8 segundos, não volta no mesmo dia, e volta quando o dia vira', async ({ page }) => {
    await abrir(page);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
    await expect(aviso(page).getByRole('button')).toHaveText(['Ver']);
    await page.clock.runFor(7000);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
    await page.clock.runFor(1500);
    await expect(aviso(page)).toBeEmpty();
    const lidas = (await chamadas(page, 'pendencias')).length;
    await page.clock.setSystemTime(new Date(2027, 0, 11, 9, 5)); // o minuto vira, e a tela relê
    await page.clock.runFor(1000);
    expect((await chamadas(page, 'pendencias')).length).toBeGreaterThan(lidas);
    await expect(aviso(page)).toBeEmpty();
    await page.clock.setSystemTime(new Date(2027, 0, 12, 0, 0, 5));
    await page.clock.runFor(1000);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
  });

  test('"Ver" abre o painel e tira o aviso; Esc devolve o foco ao sino', async ({ page }) => {
    await abrir(page);
    await aviso(page).getByRole('button', { name: 'Ver' }).click();
    await expect(painel(page)).toBeVisible();
    await expect(aviso(page)).toBeEmpty();
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(sino(page)).toBeFocused();
  });

  test('sem nada para hoje, não aparece, nem quando surge um lembrete no mesmo dia', async ({ page }) => {
    await abrir(page, '');
    await page.clock.runFor(2000);
    await expect(aviso(page)).toBeEmpty();
    await page.evaluate(() => (window as unknown as { __iaCriaLembrete: (dia: string) => void }).__iaCriaLembrete('2027-01-11'));
    await page.clock.runFor(1000);
    await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete para hoje');
    await expect(aviso(page)).toBeEmpty();
  });

  test('no Hoje, espera a janela "Ficou de ontem" fechar', async ({ page }) => {
    await abrir(page, 'lembretes=2&ficou');
    const janela = page.getByRole('dialog', { name: /Ficou de ontem/ });
    await expect(janela).toBeVisible();
    for (let s = 0; s < 10; s++) {
      await expect(page.getByText('2 lembretes para hoje')).toHaveCount(0);
      await page.clock.runFor(1000);
    }
    await janela.getByRole('button', { name: 'Aplicar' }).click();
    await page.clock.runFor(1000);
    await expect(janela).toBeHidden();
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
  });

  test('no Hoje, espera o aviso da marcação sair', async ({ page }) => {
    await abrir(page);
    await page.getByRole('checkbox', { name: /^Porcentagem/ }).click();
    await expect(aviso(page)).toContainText('Feita: Porcentagem');
    await page.clock.runFor(8500);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
  });

  test('com o dia virando no Calendário e o "Ficou de ontem" por responder, aparece no Calendário', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await menu(page, 'Calendário');
    await expect(page.getByRole('heading', { name: /^Semana/ }).first()).toBeVisible();
    await page.evaluate(() => (window as unknown as { __iaDesfaz: () => void }).__iaDesfaz()); // a pergunta volta a valer
    await page.clock.setSystemTime(new Date(2027, 0, 12, 0, 0, 5));
    await page.clock.runFor(1000);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
    await expect(page.getByRole('dialog')).toHaveCount(0);
  });

  const viraODia = async (page: Page) => {
    await page.clock.setSystemTime(new Date(2027, 0, 12, 0, 0, 5));
    await page.clock.runFor(1000);
    await expect.poll(async () => (await chamadas(page, 'pendencias')).at(-1)?.agora).toMatch(/^2027-01-12/);
  };
  const perguntaDeNovo = (page: Page) => page.evaluate(() => (window as unknown as { __iaDesfaz: () => void }).__iaDesfaz());

  test('no Hoje, o dia vira com o painel aberto: a janela "Ficou de ontem" o fecha, e o aviso vem depois dela', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await sino(page).click();
    await expect(painel(page)).toBeVisible();
    await perguntaDeNovo(page);
    await viraODia(page);
    const janela = page.getByRole('dialog', { name: /Ficou de ontem/ });
    await expect(janela).toBeVisible();
    await expect(painel(page)).toHaveCount(0);
    await expect(page.getByText('2 lembretes para hoje')).toHaveCount(0);
    await janela.getByRole('button', { name: 'Aplicar' }).click();
    await page.clock.runFor(1000);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
  });

  test('no Calendário, o dia vira com o painel aberto: ele continua, com a riscada, e o aviso não aparece', async ({ page }) => {
    await abrir(page, 'lembretes=3');
    await semAviso(page);
    await menu(page, 'Calendário');
    await sino(page).click();
    await vencido(page).click();
    await expect(vencido(page)).toBeChecked();
    await perguntaDeNovo(page);
    await viraODia(page);
    await expect(sino(page)).toHaveAccessibleName('Notificações: 2 lembretes para hoje');
    await expect(painel(page)).toBeVisible();
    await expect(vencido(page)).toBeChecked();
    await expect(aviso(page)).toBeEmpty();
    // o painel já mostrou o que o aviso diria
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(painel(page)).toHaveCount(0);
    await expect(aviso(page)).toBeEmpty();
  });
});

test.describe('o Desfazer de um aviso é sempre da última gravação (D17)', () => {
  const folga = async (page: Page) => {
    await page.getByRole('region', { name: 'Quinta, 14 de janeiro' }).getByRole('button', { name: /^Qui 14/ }).click();
    await page.getByRole('button', { name: 'Folga', exact: true }).click();
  };

  test('marcar pelo sino fecha o aviso da troca do dia, e o cartão "Semana reorganizada" continua', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await menu(page, 'Calendário');
    await folga(page);
    await expect(aviso(page).getByRole('button', { name: 'Desfazer' })).toBeVisible();
    await sino(page).click();
    await vencido(page).click();
    await expect(vencido(page)).toBeChecked();
    await expect(aviso(page)).toBeEmpty();
    await expect(page.getByText('Semana reorganizada')).toBeVisible();
    await page.clock.runFor(2000);
    await expect(page.getByText('Semana reorganizada')).toBeVisible();
  });

  test('fora do painel, concluir avisa com Desfazer; ele desfaz, e o cartão da Semana continua', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await menu(page, 'Calendário');
    await folga(page);
    await expect(page.getByText('Semana reorganizada')).toBeVisible();
    await concluirNaPagina(page);
    await expect(aviso(page)).toContainText(`Feita: ${VENCIDO}`);
    await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete para hoje');
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(sino(page)).toHaveAccessibleName('Notificações: 2 lembretes para hoje');
    await expect(aviso(page)).toBeEmpty();
    await menu(page, 'Calendário');
    await expect(page.getByText('Semana reorganizada')).toBeVisible();
  });

  test('com o aviso de um lembrete na tela, mudar o dia no Calendário o fecha', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await menu(page, 'Calendário');
    await marcarForaDoPainel(page);
    await expect(aviso(page)).toContainText(`Feita: ${VENCIDO}`);
    await folga(page);
    await expect(aviso(page)).toContainText('virou folga');
    await expect(aviso(page)).not.toContainText(VENCIDO);
    await page.clock.runFor(9000);
    await expect(aviso(page)).toBeEmpty(); // o do lembrete não volta depois
  });

  test('com o aviso de um lembrete na tela, marcar uma tarefa o troca', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await concluirNaPagina(page);
    await menu(page, 'Hoje');
    await expect(aviso(page)).toContainText(`Feita: ${VENCIDO}`);
    await page.getByRole('checkbox', { name: /^Porcentagem/ }).click();
    await expect(aviso(page)).toContainText('Feita: Porcentagem');
    await page.clock.runFor(9000);
    await expect(aviso(page)).toBeEmpty();
  });

  test('acrescentar um assunto pelo Hoje fecha o aviso da marcação', async ({ page }) => {
    await abrir(page, '');
    await page.getByRole('checkbox', { name: /^Porcentagem/ }).click();
    await expect(aviso(page)).toContainText('Feita: Porcentagem');
    await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
    await page.getByRole('button', { name: 'Colar lista' }).click();
    const lista = page.getByRole('dialog', { name: 'Colar lista' });
    await lista.getByRole('textbox').first().fill('Ondas');
    await lista.getByRole('button', { name: 'Importar 1 assunto' }).click();
    await expect(page.locator('[role="status"][aria-live="polite"]').filter({ hasText: 'Feita: Porcentagem' })).toHaveCount(0, { timeout: 2000 });
  });

  const naConfiguracao = async (page: Page, consulta = 'lembretes') => {
    await page.clock.install({ time: new Date(2027, 0, 11, 9) });
    await page.goto(`/exemplo-configuracao.html?${consulta}`);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
    await semAviso(page);
    await menu(page, 'Configuração');
    await expect(page.getByRole('button', { name: /^Cursos e filas ·/ })).toBeVisible();
  };

  test('com o aviso de um lembrete na tela, salvar na Configuração o fecha', async ({ page }) => {
    await naConfiguracao(page);
    await marcarForaDoPainel(page);
    await expect(aviso(page)).toContainText(`Feita: ${VENCIDO}`);
    await page.getByRole('button', { name: /^Mover / }).first().click();
    await page.getByRole('menuitem', { name: 'Para o fim' }).click();
    await expect(aviso(page)).toContainText('Fila de Química reordenada');
    await page.clock.runFor(9000);
    await expect(aviso(page)).toBeEmpty();
  });

  test('marcar pelo sino com a Configuração aberta mostra a linha nova no Histórico na hora, e fecha o aviso da fila', async ({ page }) => {
    await naConfiguracao(page);
    await page.getByRole('button', { name: /^Mover / }).first().click();
    await page.getByRole('menuitem', { name: 'Para o fim' }).click();
    await expect(aviso(page)).toContainText('Fila de Química reordenada');
    await sino(page).click();
    await vencido(page).click();
    await expect(page.getByText(new RegExp(`Concluiu.*${VENCIDO}`))).toBeVisible(); // sem o relógio andar
    await expect(aviso(page)).toBeEmpty();
  });

  test('na Configuração, concluir um lembrete e logo outro grava os dois, sem esperar a tela reler tudo', async ({ page }) => {
    await naConfiguracao(page, 'lembretes&lenta-releitura');
    await sino(page).click();
    await expect(painel(page)).toBeVisible();
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 40)); // a releitura da Configuração fica por acabar
    await vencido(page).click();
    await expect(vencido(page)).toBeChecked();
    await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete para hoje');
    await anki(page).click();
    await expect(sino(page)).toHaveAccessibleName('Notificações: nada para hoje');
    await expect(anki(page)).toBeChecked();
    await page.clock.runFor(2000);
    await expect(page.getByText(/Concluiu.*Fazer Anki/)).toBeVisible();
    await expect(page.getByText(new RegExp(`Concluiu.*${VENCIDO}`))).toBeVisible();
  });

  test('na Configuração, dois lembretes seguidos: o aviso é o do segundo, e o Desfazer dele também', async ({ page }) => {
    await naConfiguracao(page, 'lembretes&lenta-releitura');
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 40));
    await marcarForaDoPainel(page);
    await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete para hoje');
    await marcarForaDoPainel(page, 1);
    await expect(aviso(page)).toContainText('Feita: Fazer Anki');
    await page.clock.runFor(2000); // acabam as releituras das duas
    await expect(aviso(page)).toContainText('Feita: Fazer Anki');
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(sino(page)).toHaveAccessibleName('Notificações: 1 lembrete para hoje');
    await sino(page).click();
    await page.clock.runFor(1000); // o painel abre
    await expect(anki(page)).not.toBeChecked();
    await expect(vencido(page)).toHaveCount(0);
  });
});

// Plano 12, tarefa 5: as janelas Novo lembrete e Categorias, no mesmo provedor do app
// (exemplo-modais.html?lembretes), na quarta, 6 de janeiro.
// o painel do sino também é um `dialog`, mas não é modal
const janela = (page: Page) => page.locator('[role="dialog"][aria-modal="true"]');
// o `Select` do Mantine não é `textbox`
const campo = (page: Page, nome: string) => janela(page).getByRole('textbox', { name: nome, exact: true }).or(janela(page).getByRole('combobox', { name: nome, exact: true }));
const botao = (page: Page, nome: string) => janela(page).getByRole('button', { name: nome, exact: true });
const rotulos = (page: Page) => janela(page).locator('form label:visible, form [data-rotulo]:visible').allTextContents();
const escolher = async (page: Page, qual: string, opcao: string) => {
  await campo(page, qual).click();
  await page.getByRole('option', { name: opcao, exact: true }).click();
};
const salvas = (page: Page) => chamadas(page, 'salvar_lembrete');
const QUASE_MEIA_NOITE = new Date(2027, 0, 6, 23, 59, 30);
/** Os limites contam letras como o núcleo: o emoji é uma, e o que não cabe não entra. */
async function conferirLimite(page: Page, nome: string, limite: number) {
  const c = campo(page, nome);
  await c.fill('😀'.repeat(limite - 1));
  await expect(janela(page)).toContainText(`${limite - 1}/${limite}`);
  await c.press('End');
  await c.pressSequentially('ab');
  await expect(c).toHaveValue(`${'😀'.repeat(limite - 1)}a`);
  await c.press('Home');
  await c.pressSequentially('x');
  await expect(c).toHaveValue(`${'😀'.repeat(limite - 1)}a`);
  await c.fill('é'.repeat(limite + 10)); // colado além do limite, entra o que cabe
  await expect(c).toHaveValue('é'.repeat(limite));
}
const ia = (page: Page, nome: string, ...args: unknown[]) => page.evaluate(([n, a]) => (window as unknown as Record<string, (...x: unknown[]) => void>)[n as string](...(a as unknown[])), [nome, args] as const);

async function abrirJanela(page: Page, qual = 'Abrir Novo lembrete', consulta = '', hora = new Date(2027, 0, 6, 9)) {
  await page.clock.install({ time: hora });
  await page.goto(`/exemplo-modais.html?lembretes${consulta}`);
  await expect(page.getByRole('button', { name: 'Editar Isolada de humanas' })).toBeVisible();
  await page.getByRole('button', { name: qual, exact: true }).click();
  await expect(janela(page)).toBeVisible();
}

test.describe('a janela Novo lembrete', () => {
  test('abre em Lembrete, com os campos da spec na ordem e os valores de D20', async ({ page }) => {
    await abrirJanela(page);
    await expect(janela(page).getByRole('heading')).toHaveText('Novo lembrete');
    await expect(botao(page, 'Lembrete')).toHaveAttribute('aria-pressed', 'true');
    await expect(botao(page, 'Refazer questão')).toHaveAttribute('aria-pressed', 'false');
    expect(await rotulos(page)).toEqual(['O que precisa fazer?', 'Categoria', 'Matéria (opcional)', 'Prazo', 'Repetir', 'Depois do prazo, não vale mais', 'Link ou referência (opcional)']);
    await expect(campo(page, 'O que precisa fazer?')).toBeFocused();
    await expect(campo(page, 'Categoria')).toHaveValue('Aula');
    await expect(campo(page, 'Matéria (opcional)')).toHaveValue('Nenhuma');
    await expect(campo(page, 'Prazo')).toHaveValue('06 / 01 / 2027');
    await expect(janela(page)).toContainText('qua,');
    await expect(campo(page, 'Repetir')).toHaveValue('Não repete');
    await expect(janela(page).getByRole('switch', { name: 'Depois do prazo, não vale mais' })).not.toBeChecked();
    await expect(botao(page, 'Salvar lembrete')).toBeDisabled();
    await expect(janela(page)).not.toContainText(/Anexar|insiste/);
    await expect(botao(page, 'Categorias')).toHaveCount(0); // o botão é da página Pendências
  });

  test('em "Refazer questão" com a matéria preenchida, diz quando volta', async ({ page }) => {
    await abrirJanela(page, 'Anotar questão de Química');
    await expect(botao(page, 'Refazer questão')).toHaveAttribute('aria-pressed', 'true');
    expect(await rotulos(page)).toEqual(['Qual questão?', 'Matéria', 'Link ou referência (opcional)']);
    await expect(campo(page, 'Qual questão?')).toBeFocused();
    await expect(campo(page, 'Matéria')).toHaveValue('Química');
    await expect(janela(page)).toContainText('Volta na Revisão: sex 15 jan, Noite.');
    await campo(page, 'Qual questão?').fill('Questão 31');
    await campo(page, 'Link ou referência (opcional)').fill('PDF, página 9');
    await botao(page, 'Salvar questão').click();
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toEqual([{ mostrado: null, dados: { texto: 'Questão 31', referencia: 'PDF, página 9', materia: 2, tipo: 'Questao' }, agora: expect.stringMatching(/^2027-01-06T09:/) }]);
    await expect(aviso(page)).toContainText('Questão anotada');
    await expect(aviso(page).getByRole('button', { name: 'Desfazer' })).toBeVisible();
  });

  test('a matéria já apagada abre vazia, e a questão espera a escolha', async ({ page }) => {
    await abrirJanela(page, 'Anotar questão de matéria apagada');
    await expect(campo(page, 'Matéria')).toHaveValue('');
    await campo(page, 'Qual questão?').fill('Questão 31');
    await expect(botao(page, 'Salvar questão')).toBeDisabled();
    await escolher(page, 'Matéria', 'Física');
    await expect(botao(page, 'Salvar questão')).toBeEnabled();
  });

  test('sem bloco de Revisão à frente, a frase de D7', async ({ page }) => {
    await abrirJanela(page, 'Anotar questão de Química', '&sem-revisao');
    await expect(janela(page)).toContainText('Fica em Pendências: não há bloco de Revisão daqui até o fim do plano.');
  });

  test('Repetir diz as frases da data do Prazo e muda com ela; com repetição, "Repetir até"', async ({ page }) => {
    await abrirJanela(page);
    await campo(page, 'O que precisa fazer?').fill('Isolada de humanas');
    await campo(page, 'Prazo').fill('08012027');
    await campo(page, 'Repetir').click();
    await expect(page.getByRole('option')).toHaveText(['Não repete', 'Todo dia', 'Toda sexta', 'Todo dia 8 do mês']);
    await page.getByRole('option', { name: 'Toda sexta', exact: true }).click();
    await expect(janela(page).getByRole('switch')).toHaveCount(0);
    await campo(page, 'Prazo').fill('09012027');
    await expect(campo(page, 'Repetir')).toHaveValue('Todo sábado');
    await campo(page, 'Repetir até (opcional)').fill('31082027');
    await expect(janela(page)).toContainText('ter,');
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toMatchObject([{ mostrado: null, dados: { texto: 'Isolada de humanas', referencia: '', materia: null, tipo: { Tarefa: { categoria: 1, desde: '2027-01-09', repete: 'TodaSemana', ate: '2027-08-31' } } } }]);
    await expect(aviso(page)).toContainText('Lembrete salvo');
  });

  for (const ligada of [false, true])
    test(`sem repetição, a chave "não vale mais" ${ligada ? 'ligada grava o último dia no prazo' : 'desligada não grava último dia'}`, async ({ page }) => {
      await abrirJanela(page);
      await campo(page, 'O que precisa fazer?').fill('Lista 3');
      await escolher(page, 'Categoria', 'Anki');
      await escolher(page, 'Matéria (opcional)', 'Física');
      if (ligada) await janela(page).getByRole('switch').click();
      await botao(page, 'Salvar lembrete').click();
      expect(await salvas(page)).toMatchObject([{ dados: { materia: 1, tipo: { Tarefa: { categoria: 2, desde: '2027-01-06', repete: 'Nao', ate: ligada ? '2027-01-06' : null } } } }]);
    });

  test('o calendário preenche o Prazo, e Esc nele não fecha a janela', async ({ page }) => {
    await abrirJanela(page);
    const calendario = page.locator('[data-mantine-escape-popover]');
    await botao(page, 'Escolher no calendário').click();
    // o Esc só é do calendário com o foco já dentro dele, como quando a pessoa o vê
    await expect(calendario.locator(':focus')).toHaveCount(1);
    await page.keyboard.press('Escape');
    await expect(calendario).toHaveCount(0);
    await page.clock.runFor(500);
    await expect(janela(page)).toBeVisible();
    await botao(page, 'Escolher no calendário').click();
    await page.locator('[data-dia="2027-01-22"]').click();
    await expect(campo(page, 'Prazo')).toHaveValue('22 / 01 / 2027');
  });

  test('Salvar apagado enquanto falta campo ou a data não vale', async ({ page }) => {
    await abrirJanela(page);
    const salvar = botao(page, 'Salvar lembrete');
    await campo(page, 'O que precisa fazer?').fill('   ');
    await expect(salvar).toBeDisabled();
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await expect(salvar).toBeEnabled();
    await campo(page, 'Prazo').fill('31022027');
    await expect(janela(page)).toContainText('Essa data não existe.');
    await expect(salvar).toBeDisabled();
    await campo(page, 'O que precisa fazer?').press('Enter');
    expect(await salvas(page)).toEqual([]);
    await campo(page, 'Prazo').fill('');
    await expect(salvar).toBeDisabled();
    await campo(page, 'Prazo').fill('08012027');
    await expect(salvar).toBeEnabled();
    // o "Repetir até" é opcional, mas pela metade não vale
    await escolher(page, 'Repetir', 'Todo dia');
    await campo(page, 'Repetir até (opcional)').fill('31');
    await expect(salvar).toBeDisabled();
    await campo(page, 'Repetir até (opcional)').fill('');
    await expect(salvar).toBeEnabled();
  });

  test('o clique duplo grava uma vez, e gravando a janela não fecha', async ({ page }) => {
    await abrirJanela(page, 'Abrir Novo lembrete', '&lento-gravar');
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await page.clock.pauseAt(new Date(2027, 0, 6, 9, 0, 30));
    await botao(page, 'Salvar lembrete').dblclick();
    await expect(botao(page, 'Salvar lembrete')).toBeDisabled();
    await page.keyboard.press('Escape');
    await campo(page, 'O que precisa fazer?').press('Enter');
    await expect(janela(page)).toBeVisible();
    await page.clock.runFor(2000);
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toHaveLength(1);
  });

  test('Enter no texto salva', async ({ page }) => {
    await abrirJanela(page);
    await page.keyboard.type('Lista 3');
    await page.keyboard.press('Enter');
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toHaveLength(1);
  });

  test('os limites contam letras, como o núcleo', async ({ page }) => {
    await abrirJanela(page);
    await conferirLimite(page, 'O que precisa fazer?', 120);
    await conferirLimite(page, 'Link ou referência (opcional)', 200);
  });

  test('editar mostra o tipo sem deixar trocar e a vez atual; sem mudar nada, fecha sem aviso', async ({ page }) => {
    await abrirJanela(page, 'Editar Isolada de humanas');
    await expect(janela(page).getByRole('heading')).toHaveText('Editar lembrete');
    await expect(botao(page, 'Lembrete')).toBeDisabled();
    await expect(botao(page, 'Refazer questão')).toBeDisabled();
    await expect(botao(page, 'Lembrete')).toHaveAttribute('aria-pressed', 'true');
    await expect(campo(page, 'O que precisa fazer?')).toHaveValue('Isolada de humanas');
    await expect(campo(page, 'Categoria')).toHaveValue('Isolada');
    await expect(campo(page, 'Matéria (opcional)')).toHaveValue('Química');
    await expect(campo(page, 'Prazo')).toHaveValue('08 / 01 / 2027');
    await expect(campo(page, 'Repetir')).toHaveValue('Toda sexta');
    await expect(campo(page, 'Repetir até (opcional)')).toHaveValue('31 / 08 / 2027');
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toMatchObject([{ mostrado: { id: 1, vez: '2027-01-08', lembrete: { texto: 'Isolada de humanas' } } }]);
    await expect(aviso(page)).toBeEmpty();
  });

  test('editar a questão não mostra "Volta na Revisão"', async ({ page }) => {
    await abrirJanela(page, 'Editar Questão 12, razão e proporção');
    await expect(janela(page).getByRole('heading')).toHaveText('Editar questão');
    await expect(campo(page, 'Link ou referência (opcional)')).toHaveValue('PDF, página 4');
    await expect(janela(page)).not.toContainText('Volta na Revisão');
    await campo(page, 'Qual questão?').fill('Questão 13');
    await botao(page, 'Salvar questão').click();
    await expect(aviso(page)).toContainText('Questão salva');
  });

  test('a matéria apagada continua no lembrete que a tem', async ({ page }) => {
    await abrirJanela(page, 'Editar Simulado antigo');
    await expect(campo(page, 'Matéria (opcional)')).toHaveValue('Antiga');
    await expect(janela(page).getByRole('switch')).toBeChecked();
    await campo(page, 'O que precisa fazer?').fill('Simulado de 2019');
    await botao(page, 'Salvar lembrete').click();
    expect(await salvas(page)).toMatchObject([{ dados: { materia: 9, tipo: { Tarefa: { ate: '2027-01-20' } } } }]);
  });

  test('o lembrete mudou com a janela aberta: diz, segue o que a pessoa não mexeu e deixa salvar de novo', async ({ page }) => {
    await abrirJanela(page, 'Editar Isolada de humanas');
    await campo(page, 'Link ou referência (opcional)').fill('sala 2');
    await ia(page, '__iaMudaLembrete', 1, 'Isolada de exatas');
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page).getByRole('alert')).toHaveText('Este lembrete mudou. Confira de novo.');
    await expect(campo(page, 'O que precisa fazer?')).toHaveValue('Isolada de exatas');
    await expect(campo(page, 'Link ou referência (opcional)')).toHaveValue('sala 2');
    await expect(aviso(page)).toBeEmpty();
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page)).toHaveCount(0);
    expect((await salvas(page))[1]).toMatchObject({ mostrado: { lembrete: { texto: 'Isolada de exatas' } }, dados: { texto: 'Isolada de exatas', referencia: 'sala 2' } });
  });

  for (const [codigo, frase, no] of [
    ['prazo_ja_feito', 'Este lembrete já foi feito nessa data. Escolha outro prazo.', 'Prazo'],
    ['prazo_invalido', 'Confira as datas: o prazo vai de hoje a 31/12/2150, e o "Repetir até" não pode ser antes dele.', 'Prazo'],
    ['materia_inexistente', 'Essa matéria não existe mais.', 'Matéria (opcional)'],
    ['categoria_inexistente', 'Essa categoria não existe mais.', 'Categoria'],
    ['sqlite', 'Não deu para gravar. Tente de novo.', null],
  ] as const)
    test(`a recusa ${codigo} é dita uma vez, ${no ? `no campo ${no}` : 'no rodapé'}, e o digitado fica`, async ({ page }) => {
      await abrirJanela(page, 'Abrir Novo lembrete', `&recusa=${codigo}`);
      await campo(page, 'O que precisa fazer?').fill('Lista 3');
      await botao(page, 'Salvar lembrete').click();
      await expect(janela(page).getByRole('alert')).toHaveText(frase);
      await expect(janela(page).locator('[aria-invalid="true"]')).toHaveCount(no ? 1 : 0);
      if (no) {
        await expect(campo(page, no)).toHaveAttribute('aria-invalid', 'true');
        await expect(campo(page, no)).toHaveAccessibleDescription(frase);
      }
      await expect(campo(page, 'O que precisa fazer?')).toHaveValue('Lista 3');
      await expect(botao(page, 'Salvar lembrete')).toBeEnabled();
      await expect(aviso(page)).toBeEmpty();
    });

  test('o botão do calendário fica na linha do campo, também com a recusa embaixo dele', async ({ page }) => {
    await abrirJanela(page, 'Abrir Novo lembrete', '&recusa=prazo_invalido');
    const desvio = async () => {
      const meio = async (l: Locator) => l.boundingBox().then((c) => (c ? c.y + c.height / 2 : NaN));
      return Math.abs((await meio(campo(page, 'Prazo'))) - (await meio(botao(page, 'Escolher no calendário'))));
    };
    await expect.poll(desvio).toBeLessThan(4);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await botao(page, 'Salvar lembrete').click();
    await expect(campo(page, 'Prazo')).toHaveAttribute('aria-invalid', 'true');
    await expect.poll(desvio).toBeLessThan(4);
  });

  test('com o "Repetir até" antes do Prazo, a recusa fica nele', async ({ page }) => {
    await abrirJanela(page, 'Abrir Novo lembrete', '&recusa=prazo_invalido');
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await escolher(page, 'Repetir', 'Todo dia');
    await campo(page, 'Repetir até (opcional)').fill('05012027');
    await botao(page, 'Salvar lembrete').click();
    await expect(campo(page, 'Repetir até (opcional)')).toHaveAttribute('aria-invalid', 'true');
    await expect(janela(page).locator('[aria-invalid="true"]')).toHaveCount(1);
    await expect(janela(page).getByRole('alert')).toHaveText(/^Confira as datas/);
  });

  test('a matéria apagada com a janela aberta: diz o que houve e deixa escolher outra', async ({ page }) => {
    await abrirJanela(page, 'Anotar questão de Química');
    await campo(page, 'Qual questão?').fill('Questão 31');
    await ia(page, '__iaApagaMateria', 2);
    await botao(page, 'Salvar questão').click();
    await expect(janela(page).getByRole('alert')).toHaveText('Essa matéria não existe mais.');
    await expect(campo(page, 'Matéria')).toHaveAttribute('aria-invalid', 'true');
    await expect(campo(page, 'Matéria')).toHaveValue('');
    await expect(campo(page, 'Qual questão?')).toHaveValue('Questão 31');
    await expect(botao(page, 'Salvar questão')).toBeDisabled();
    await escolher(page, 'Matéria', 'Física');
    await botao(page, 'Salvar questão').click();
    await expect(janela(page)).toHaveCount(0);
  });

  test('a categoria que sumiu com a janela aberta: diz o que houve e deixa escolher outra', async ({ page }) => {
    await abrirJanela(page);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await escolher(page, 'Categoria', 'Anki');
    await ia(page, '__iaApagaCategoria', 2);
    await page.clock.runFor(1000);
    await expect(janela(page)).toContainText('Essa categoria não existe mais.');
    await expect(campo(page, 'Categoria')).toHaveValue('');
    await expect(botao(page, 'Salvar lembrete')).toBeDisabled();
    await escolher(page, 'Categoria', 'Aula');
    await expect(botao(page, 'Salvar lembrete')).toBeEnabled();
    await expect(campo(page, 'O que precisa fazer?')).toHaveValue('Lista 3');
  });

  for (const [mexida, mexer] of [
    ['Repetir', (page: Page) => escolher(page, 'Repetir', 'Toda quarta')],
    ['a chave', (page: Page) => janela(page).getByRole('switch').click()],
  ] as const)
    test(`criando, mexer em ${mexida} fixa o Prazo: a meia-noite não muda a escolha`, async ({ page }) => {
      await abrirJanela(page, 'Abrir Novo lembrete', '', QUASE_MEIA_NOITE);
      await campo(page, 'O que precisa fazer?').fill('Lista 3');
      await mexer(page);
      await page.clock.runFor(61_000);
      await expect(campo(page, 'Prazo')).toHaveValue('06 / 01 / 2027');
      if (mexida === 'Repetir') await expect(campo(page, 'Repetir')).toHaveValue('Toda quarta');
      await botao(page, 'Salvar lembrete').click();
      await expect(janela(page).getByRole('alert')).toHaveText(/^Confira as datas/);
    });

  test('editando, mexer em Repetir não fixa o Prazo: ele segue o lembrete lido', async ({ page }) => {
    await abrirJanela(page, 'Editar Isolada de humanas');
    await escolher(page, 'Repetir', 'Todo dia');
    await ia(page, '__iaMudaLembrete', 1, 'Isolada de exatas', '2027-01-15');
    await botao(page, 'Salvar lembrete').click();
    await expect(campo(page, 'Prazo')).toHaveValue('15 / 01 / 2027');
  });

  test('a recusa do prazo some quando o Prazo mostrado muda sozinho', async ({ page }) => {
    await abrirJanela(page, 'Abrir Novo lembrete', '&recusa=prazo_invalido', QUASE_MEIA_NOITE);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page).getByRole('alert')).toHaveCount(1);
    await page.clock.runFor(61_000);
    await expect(campo(page, 'Prazo')).toHaveValue('07 / 01 / 2027');
    await expect(janela(page).getByRole('alert')).toHaveCount(0);
  });

  test('salvar logo depois da meia-noite, antes da releitura: a recusa do prazo velho não aparece no Prazo novo', async ({ page }) => {
    await abrirJanela(page, 'Abrir Novo lembrete', '&recusa=prazo_invalido', QUASE_MEIA_NOITE);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await page.clock.pauseAt(new Date(2027, 0, 6, 23, 59, 59));
    await page.clock.setSystemTime(new Date(2027, 0, 7, 0, 0, 5)); // o dia virou e a tela ainda não releu
    await expect(campo(page, 'Prazo')).toHaveValue('06 / 01 / 2027');
    await botao(page, 'Salvar lembrete').click();
    // a gravação relê antes de devolver a recusa
    await expect(campo(page, 'Prazo')).toHaveValue('07 / 01 / 2027');
    await expect(botao(page, 'Salvar lembrete')).toBeEnabled();
    await expect(janela(page).getByRole('alert')).toHaveCount(0);
    await expect(janela(page).locator('[aria-invalid="true"]')).toHaveCount(0);
  });

  test('a série semanal mostra a vez, e não o começo dela', async ({ page }) => {
    await abrirJanela(page, 'Editar Redação da semana');
    await expect(campo(page, 'Prazo')).toHaveValue('08 / 01 / 2027');
    await expect(campo(page, 'Repetir')).toHaveValue('Toda sexta');
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toMatchObject([{ mostrado: { vez: '2027-01-08' }, dados: { tipo: { Tarefa: { desde: '2027-01-08' } } } }]);
    await expect(aviso(page)).toBeEmpty(); // o núcleo mantém a série: nada mudou
  });

  test('a série mensal diz o dia dela num mês curto', async ({ page }) => {
    await abrirJanela(page, 'Editar Revisar o resumo');
    await expect(campo(page, 'Prazo')).toHaveValue('28 / 02 / 2027');
    await expect(campo(page, 'Repetir')).toHaveValue('Todo dia 31 do mês');
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page)).toHaveCount(0);
    await expect(aviso(page)).toBeEmpty();
  });

  test('data pela metade e o mesmo dia no calendário: o campo volta a valer', async ({ page }) => {
    await abrirJanela(page);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await campo(page, 'Prazo').fill('3');
    await botao(page, 'Escolher no calendário').click();
    await page.locator('[data-dia="2027-01-06"]').click();
    await expect(campo(page, 'Prazo')).toHaveValue('06 / 01 / 2027');
    await expect(janela(page)).not.toContainText('Complete o dia');
    await expect(botao(page, 'Salvar lembrete')).toBeEnabled();
  });

  test('a data pela metade volta como estava depois de trocar de tipo ou passar por "Não repete"', async ({ page }) => {
    await abrirJanela(page);
    const salvar = botao(page, 'Salvar lembrete');
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await campo(page, 'Prazo').fill('3');
    await botao(page, 'Refazer questão').click();
    await botao(page, 'Lembrete').click();
    await expect(campo(page, 'Prazo')).toHaveValue('3');
    await expect(janela(page)).toContainText('Complete o dia, o mês e o ano.');
    await expect(salvar).toBeDisabled();
    await campo(page, 'Prazo').fill('08012027');
    await escolher(page, 'Repetir', 'Todo dia');
    await campo(page, 'Repetir até (opcional)').fill('31');
    await escolher(page, 'Repetir', 'Não repete');
    await expect(salvar).toBeEnabled(); // o campo escondido não segura
    await escolher(page, 'Repetir', 'Todo dia');
    await expect(campo(page, 'Repetir até (opcional)')).toHaveValue('31');
    await expect(janela(page)).toContainText('Complete o dia, o mês e o ano.');
    await expect(salvar).toBeDisabled();
  });

  test('o lembrete apagado por fora com a janela aberta: diz que foi apagado', async ({ page }) => {
    await abrirJanela(page, 'Editar Isolada de humanas');
    await campo(page, 'Link ou referência (opcional)').fill('sala 2');
    await ia(page, '__iaApagaLembrete', 1);
    await botao(page, 'Salvar lembrete').click();
    await expect(janela(page).getByRole('alert')).toHaveText('Este lembrete foi apagado.');
    await expect(campo(page, 'Link ou referência (opcional)')).toHaveValue('sala 2');
  });

  test('a categoria inicial que some não é trocada calada', async ({ page }) => {
    await abrirJanela(page);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await ia(page, '__iaApagaCategoria', 1);
    await page.clock.runFor(1000);
    await expect(janela(page)).toContainText('Essa categoria não existe mais.');
    await expect(campo(page, 'Categoria')).toHaveValue('');
    await expect(botao(page, 'Salvar lembrete')).toBeDisabled();
  });

  test('com as pendências chegando depois, a categoria inicial é a primeira, e fica', async ({ page }) => {
    await page.clock.install({ time: new Date(2027, 0, 6, 9) });
    await page.goto('/exemplo-modais.html?lembretes&lento-pendencias');
    await page.getByRole('button', { name: 'Abrir Novo lembrete' }).click();
    await expect(campo(page, 'Categoria')).toHaveValue('');
    await page.clock.runFor(2000);
    await expect(campo(page, 'Categoria')).toHaveValue('Aula');
    await ia(page, '__iaApagaCategoria', 1);
    await page.clock.runFor(3000);
    await expect(janela(page)).toContainText('Essa categoria não existe mais.');
    await expect(campo(page, 'Categoria')).toHaveValue('');
  });

  test('a falha ao reler as matérias depois de uma recusa não tira a escolhida', async ({ page }) => {
    await abrirJanela(page, 'Anotar questão de Química', '&recusa=sqlite');
    await campo(page, 'Qual questão?').fill('Questão 31');
    await expect(campo(page, 'Matéria')).toHaveValue('Química');
    const lidas = (await chamadas(page, 'configuracao')).length;
    await ia(page, '__iaFalhaMaterias');
    await botao(page, 'Salvar questão').click();
    await expect.poll(async () => (await chamadas(page, 'configuracao')).length).toBeGreaterThan(lidas);
    await page.clock.runFor(500);
    await expect(campo(page, 'Matéria')).toHaveValue('Química');
    await expect(botao(page, 'Salvar questão')).toBeEnabled();
  });

  test('com a janela aberta, o atalho de Desfazer não age', async ({ page }) => {
    await abrirJanela(page);
    // o foco fora da janela (um botão que desliga o joga no `body`): é a janela aberta que barra
    await page.evaluate(() => (document.activeElement as HTMLElement).blur());
    await page.keyboard.press('Control+z');
    await page.clock.runFor(1000);
    expect(await chamadas(page, 'desfazer')).toEqual([]);
    await page.keyboard.press('Escape');
    await expect(janela(page)).toHaveCount(0);
    await page.keyboard.press('Control+z');
    await expect.poll(() => chamadas(page, 'desfazer')).toHaveLength(1);
  });

  test('só pelo teclado: troca o tipo, salva, e Esc devolve o foco a quem abriu', async ({ page }) => {
    await abrirJanela(page);
    // a janela abre com o foco no texto; a tecla só vale depois disso
    await expect(campo(page, 'O que precisa fazer?')).toBeFocused();
    await page.keyboard.press('Shift+Tab');
    await expect(botao(page, 'Refazer questão')).toBeFocused();
    await page.keyboard.press('Space');
    await page.keyboard.press('Tab');
    await expect(campo(page, 'Qual questão?')).toBeFocused();
    await page.keyboard.type('Questão 7');
    await page.keyboard.press('Tab');
    await expect(campo(page, 'Matéria')).toBeFocused();
    await page.keyboard.press('Enter');
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
    await expect(campo(page, 'Matéria')).not.toHaveValue('');
    await page.keyboard.press('Tab');
    await page.keyboard.press('Tab');
    await expect(botao(page, 'Cancelar')).toBeFocused();
    await page.keyboard.press('Tab');
    await page.keyboard.press('Enter');
    await expect(janela(page)).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Abrir Novo lembrete' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(campo(page, 'O que precisa fazer?')).toHaveValue('');
    await page.keyboard.press('Escape');
    await page.clock.runFor(500);
    await expect(page.getByRole('button', { name: 'Abrir Novo lembrete' })).toBeFocused();
  });
});

test.describe('a janela Categorias', () => {
  const ICONES = ['Lápis', 'Livro', 'Setas em círculo', 'Caneta', 'Folha', 'Estrela', 'Sino', 'Bandeira'];
  const icones = (page: Page) => janela(page).getByRole('group', { name: 'Ícone' }).getByRole('button');
  const titulo = (page: Page) => janela(page).getByRole('heading');

  test('a lista, com o lápis de cada uma, e Nova categoria com os oito ícones', async ({ page }) => {
    await abrirJanela(page, 'Abrir Categorias');
    await expect(titulo(page)).toHaveText('Categorias');
    await expect(janela(page).getByRole('listitem')).toHaveText(['Aula', 'Anki', 'Isolada']);
    await expect(janela(page).getByRole('button', { name: /^Editar / })).toHaveCount(3);
    await botao(page, 'Nova categoria').click();
    await expect(titulo(page)).toHaveText('Nova categoria de lembrete');
    await expect(campo(page, 'Nome')).toBeFocused();
    expect(await icones(page).evaluateAll((es) => es.map((e) => e.getAttribute('aria-label')))).toEqual(ICONES);
    await expect(icones(page).and(page.locator('[aria-pressed="true"]'))).toHaveCount(1);
    await expect(janela(page)).toContainText('0/24');
    await expect(janela(page)).not.toContainText('vira um filtro');
    await expect(botao(page, 'Criar categoria')).toBeDisabled();
  });

  test('cria e muda, e volta para a lista', async ({ page }) => {
    await abrirJanela(page, 'Abrir Categorias');
    await botao(page, 'Nova categoria').click();
    await campo(page, 'Nome').fill('Redação');
    await botao(page, 'Caneta').click();
    await campo(page, 'Nome').press('Enter');
    await expect(titulo(page)).toHaveText('Categorias');
    await expect(janela(page).getByRole('listitem')).toHaveText(['Aula', 'Anki', 'Isolada', 'Redação']);
    await expect(botao(page, 'Nova categoria')).toBeFocused();

    await botao(page, 'Editar Anki').click();
    await expect(titulo(page)).toHaveText('Editar categoria');
    await expect(campo(page, 'Nome')).toHaveValue('Anki');
    await expect(botao(page, 'Setas em círculo')).toHaveAttribute('aria-pressed', 'true');
    await campo(page, 'Nome').fill('Cartões');
    await botao(page, 'Salvar').click();
    await expect(janela(page).getByRole('listitem')).toHaveText(['Aula', 'Cartões', 'Isolada', 'Redação']);
    expect(await chamadas(page, 'salvar_categoria')).toEqual([
      { id: null, categoria: { nome: 'Redação', icone: 'pen-nib' } },
      { id: 2, categoria: { nome: 'Cartões', icone: 'arrows-clockwise' } },
    ]);
  });

  test('nome repetido e "Questão" são recusados com o motivo, no campo', async ({ page }) => {
    await abrirJanela(page, 'Abrir Categorias');
    await botao(page, 'Nova categoria').click();
    await campo(page, 'Nome').fill('anki');
    await botao(page, 'Criar categoria').click();
    await expect(janela(page).getByRole('alert')).toHaveText('Já existe uma categoria com esse nome.');
    await expect(campo(page, 'Nome')).toHaveValue('anki');
    await expect(campo(page, 'Nome')).toBeFocused();
    await campo(page, 'Nome').fill('Questão');
    await expect(janela(page).getByRole('alert')).toHaveCount(0);
    await botao(page, 'Criar categoria').click();
    await expect(janela(page).getByRole('alert')).toHaveText('“Questão” já é um tipo de lembrete: escolha outro nome.');
  });

  test('o limite do nome conta letras, como o núcleo', async ({ page }) => {
    await abrirJanela(page, 'Abrir Categorias');
    await botao(page, 'Nova categoria').click();
    await conferirLimite(page, 'Nome', 24);
  });

  test('depois de editar, ou de cancelar, o foco volta ao lápis da categoria', async ({ page }) => {
    await abrirJanela(page, 'Abrir Categorias');
    await botao(page, 'Editar Anki').click();
    await campo(page, 'Nome').fill('Cartões');
    await botao(page, 'Salvar').click();
    await expect(botao(page, 'Editar Cartões')).toBeFocused();
    await botao(page, 'Editar Isolada').click();
    await botao(page, 'Cancelar').click();
    await expect(botao(page, 'Editar Isolada')).toBeFocused();
    await expect(botao(page, 'Voltar')).toHaveCount(0);
  });

  test('Esc fecha a janela e devolve o foco', async ({ page }) => {
    await abrirJanela(page, 'Abrir Categorias');
    await page.keyboard.press('Escape');
    await expect(janela(page)).toHaveCount(0);
    await page.clock.runFor(500);
    await expect(page.getByRole('button', { name: 'Abrir Categorias' })).toBeFocused();
  });
});

test.describe('em 1280×720, os botões aparecem sem rolar', () => {
  test.use({ viewport: { width: 1280, height: 720 } });
  const inteiros = async (page: Page, ...nomes: string[]) => {
    for (const nome of nomes) await expect(botao(page, nome)).toBeInViewport({ ratio: 1 });
  };

  test('o lembrete com repetição, a questão, a edição e a categoria', async ({ page }) => {
    await abrirJanela(page);
    await inteiros(page, 'Cancelar', 'Salvar lembrete');
    await escolher(page, 'Repetir', 'Todo dia');
    await inteiros(page, 'Cancelar', 'Salvar lembrete');
    await botao(page, 'Refazer questão').click();
    await inteiros(page, 'Cancelar', 'Salvar questão');
    await page.keyboard.press('Escape');
    await expect(janela(page)).toHaveCount(0);
    await page.clock.runFor(500);
    await page.getByRole('button', { name: 'Abrir Categorias' }).click();
    await inteiros(page, 'Nova categoria');
    await botao(page, 'Nova categoria').click();
    await inteiros(page, 'Cancelar', 'Criar categoria');
  });
});

test.describe('a janela no app (exemplo-hoje.html)', () => {
  const doSino = async (page: Page) => {
    await sino(page).click();
    await painel(page).getByRole('button', { name: 'Lembrete', exact: true }).click();
    await expect(janela(page).getByRole('heading')).toHaveText('Novo lembrete');
  };

  test('o "+ Lembrete" do sino abre a janela, e ao fechar o foco volta ao sino', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await doSino(page);
    await expect(painel(page).getByRole('heading', { name: 'Notificações' })).toHaveCount(0);
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(janela(page)).toHaveCount(0);
    await expect(sino(page)).toBeFocused();

    await doSino(page);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await botao(page, 'Salvar lembrete').click();
    await page.clock.runFor(1000);
    await expect(janela(page)).toHaveCount(0);
    await expect(sino(page)).toBeFocused();
    await expect(aviso(page)).toContainText('Lembrete salvo');
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(aviso(page)).toBeEmpty();
    expect(await chamadas(page, 'desfazer')).toHaveLength(1);
  });

  test('com "Ficou de ontem" por cima da janela, o Esc fecha só ele', async ({ page }) => {
    await page.clock.install({ time: new Date(2027, 0, 11, 23, 59, 30) });
    await page.goto('/exemplo-hoje.html?lembretes=2');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
    await semAviso(page);
    await doSino(page);
    await campo(page, 'O que precisa fazer?').fill('Lista 3');
    await page.evaluate(() => (window as unknown as { __iaDesfaz: () => void }).__iaDesfaz());
    await page.clock.runFor(60_000);
    const ficou = page.getByRole('dialog', { name: 'Ficou de ontem' });
    await expect(ficou.locator(':focus')).toHaveCount(1);
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(ficou).toHaveCount(0);
    await expect(campo(page, 'O que precisa fazer?')).toHaveValue('Lista 3');
    // e o foco volta para dentro da janela de baixo
    await expect(janela(page).locator(':focus')).toHaveCount(1);
  });

  test('abrir a janela fecha o aviso de antes, e o do dia espera ela fechar', async ({ page }) => {
    await abrir(page);
    await semAviso(page);
    await page.getByRole('checkbox', { name: /^Porcentagem/ }).click();
    await expect(aviso(page)).toContainText('Feita: Porcentagem');
    await doSino(page);
    await expect(aviso(page)).toBeEmpty();
    await page.clock.setSystemTime(new Date(2027, 0, 12, 0, 0, 5));
    await page.clock.runFor(10000);
    await expect(aviso(page)).toBeEmpty();
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(aviso(page)).toContainText('2 lembretes para hoje');
  });
});

// Plano 12, tarefa 6: a página Pendências, no app inteiro (exemplo-hoje.html?pendencias=…), na segunda,
// 11 de janeiro. As linhas são as de `paginaExemplo` (pendencias-exemplo.ts).
const titulo = (page: Page) => page.getByRole('heading', { level: 1, name: 'Pendências' });
const cartao = (page: Page, nome: string) => page.getByRole('region', { name: nome, exact: true });
/** A linha pelo texto dela. */
const li = (page: Page, nome: string) => page.locator('[data-linha]').filter({ has: page.getByText(nome, { exact: true }) });
const circulo = (page: Page, nome: string) => li(page, nome).getByRole('checkbox');
const opcoes = (page: Page, nome: string) => page.getByRole('button', { name: `Opções de ${nome}`, exact: true });
const errei = (page: Page, nome: string) => page.getByRole('button', { name: `Errei de novo: ${nome}`, exact: true });
const filtros = (page: Page) => page.getByRole('group', { name: 'Filtros' }).getByRole('button');
const filtro = (page: Page, nome: string) => page.getByRole('group', { name: 'Filtros' }).getByRole('button', { name: new RegExp(`^${nome} · `) });
const encerrados = (page: Page) => page.getByRole('button', { name: /^Encerrados/ });
const textos = (page: Page, nome: string) => cartao(page, nome).locator('[data-linha] [data-texto]').allTextContents();
const lembrete = (page: Page) => page.getByRole('button', { name: 'Lembrete', exact: true });

async function naPagina(page: Page, consulta = 'pendencias=cheio') {
  await abrir(page, consulta);
  await semAviso(page);
  await menu(page, 'Pendências');
  await expect(titulo(page)).toBeFocused();
}
const apagar = async (page: Page, nome: string) => {
  await opcoes(page, nome).click();
  await page.getByRole('menuitem', { name: 'Apagar' }).click();
};
const editar = async (page: Page, nome: string) => {
  await opcoes(page, nome).click();
  await page.getByRole('menuitem', { name: 'Editar' }).click();
  await expect(janela(page)).toBeVisible();
};

test.describe('a página Pendências', () => {
  test('o menu lateral a abre, com o foco no título, as pílulas e o "?"', async ({ page }) => {
    await naPagina(page);
    await expect(page.getByRole('link', { name: 'Pendências', exact: true })).toHaveAttribute('aria-current', 'page');
    for (const pilula of ['Semana 2 de 34', '10 pendências', '2 para hoje']) await expect(page.locator('main header').getByText(pilula, { exact: true })).toBeVisible();
    await expect(lembrete(page)).toHaveCount(1);
    await page.getByRole('button', { name: 'O que dá para fazer aqui' }).click();
    await expect(page.getByRole('dialog', { name: 'O que dá para fazer aqui' }).getByRole('listitem')).toHaveCount(5);
  });

  test('sem plano, o menu também a abre: o quadro leva a montar o plano, sem "?" e sem + Lembrete', async ({ page }) => {
    await page.goto('/exemplo-hoje.html?situacao=SemPlano');
    await menu(page, 'Pendências');
    await expect(titulo(page)).toBeFocused();
    await expect(page.locator('main header').getByText('Plano ainda não criado')).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Nada pendente' })).toBeVisible();
    await expect(lembrete(page)).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'O que dá para fazer aqui' })).toHaveCount(0);
    await page.getByRole('button', { name: 'Montar o plano' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Boas-vindas ao Bosco');
    await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
  });

  test('o Desfazer do menu e o do teclado agem nela', async ({ page }) => {
    await naPagina(page);
    await circulo(page, 'Fazer Anki').click();
    await expect(circulo(page, 'Fazer Anki')).toBeChecked();
    await page.keyboard.press('Control+z');
    await expect(circulo(page, 'Fazer Anki')).not.toBeChecked();
    await page.getByRole('button', { name: 'Refazer', exact: true }).click();
    await expect(circulo(page, 'Fazer Anki')).toBeChecked();
    await page.getByRole('button', { name: 'Desfazer', exact: true }).first().click();
    await expect(circulo(page, 'Fazer Anki')).not.toBeChecked();
  });

  test('os quatro cartões com as linhas na ordem do núcleo; o ícone, a pílula da matéria e Errei de novo', async ({ page }) => {
    await naPagina(page);
    await expect(page.getByRole('heading', { level: 2 })).toHaveText(['Para hoje', 'Questões para refazer', 'Esta semana', 'Com prazo longo']);
    expect(await textos(page, 'Para hoje')).toEqual(['Faltou aula: estequiometria 2', 'Fazer Anki', 'Redação da semana']);
    expect(await textos(page, 'Questões para refazer')).toEqual(['Questão 2 de cinética', 'Questão 12, razão e proporção', 'Questão 31', 'Questão 7, simulado ENEM 2009', 'Questão 40']);
    expect(await textos(page, 'Esta semana')).toEqual(['Revisar o baralho de Bio', 'Isolada de humanas']);
    await expect(li(page, 'Faltou aula: estequiometria 2')).toContainText('Aula · venceu sáb 9 · aberta há 9 dias');
    await expect(li(page, 'Faltou aula: estequiometria 2')).toContainText('Química');
    await expect(li(page, 'Isolada de humanas')).toContainText('Isolada · até sex 15 · toda sexta');
    // só a questão aberta tem o Errei de novo
    await expect(page.getByRole('button', { name: /^Errei de novo/ })).toHaveCount(4);
    // sem ícone, o texto fica no meio do botão
    const folgas = await errei(page, 'Questão 31').evaluate((b) => {
      const fora = b.getBoundingClientRect();
      const dentro = (b.querySelector('[class*="Button-label"]') as Element).getBoundingClientRect();
      return [dentro.left - fora.left, fora.right - dentro.right];
    });
    expect(Math.abs(folgas[0] - folgas[1])).toBeLessThan(1);
  });

  test('Encerrados é uma linha fechada com a contagem; aberta, sem círculo de concluir, com o menu', async ({ page }) => {
    await naPagina(page);
    await expect(encerrados(page)).toHaveText('Encerrados · 2');
    await expect(encerrados(page)).toHaveAttribute('aria-expanded', 'false');
    await expect(li(page, 'Aula de reforço')).toHaveCount(0);
    await encerrados(page).press('Enter');
    await expect(encerrados(page)).toHaveAttribute('aria-expanded', 'true');
    await expect(li(page, 'Aula de reforço')).toContainText('Aula · venceu ter 5 · toda terça');
    await expect(circulo(page, 'Aula de reforço')).toHaveCount(0);
    await expect(opcoes(page, 'Aula de reforço')).toBeVisible();
  });

  test('os filtros: Todas, Questão e as categorias com algo aberto ou feito hoje; valem também para Encerrados', async ({ page }) => {
    await naPagina(page);
    await expect(filtros(page)).toHaveText(['Todas · 10', 'Questão · 4', 'Aula · 1', 'Anki · 2', 'Isolada · 3', 'Redação · 0']);
    await expect(filtro(page, 'Todas')).toHaveAttribute('aria-pressed', 'true');
    await filtro(page, 'Isolada').click();
    await expect(filtro(page, 'Isolada')).toHaveAttribute('aria-pressed', 'true');
    await expect(filtro(page, 'Todas')).toHaveAttribute('aria-pressed', 'false');
    await expect(page.getByRole('heading', { level: 2 })).toHaveText(['Esta semana', 'Com prazo longo']);
    expect(await textos(page, 'Esta semana')).toEqual(['Isolada de humanas']);
    await expect(encerrados(page)).toHaveText('Encerrados · 1');
    await filtro(page, 'Questão').click();
    await expect(page.getByRole('heading', { level: 2 })).toHaveText(['Questões para refazer']);
    await expect(encerrados(page)).toHaveCount(0);
  });

  test('a categoria escolhida não some quando fica sem nada: continua com 0 até a pessoa sair dela', async ({ page }) => {
    await naPagina(page);
    await filtro(page, 'Aula').click();
    await encerrados(page).click();
    await apagar(page, 'Aula de reforço');
    await apagar(page, 'Faltou aula: estequiometria 2');
    await expect(page.locator('[data-linha]')).toHaveCount(0);
    await expect(filtro(page, 'Aula')).toHaveText('Aula · 0');
    await expect(filtro(page, 'Aula')).toHaveAttribute('aria-pressed', 'true');
    await filtro(page, 'Todas').click();
    await expect(filtro(page, 'Aula')).toHaveCount(0);
  });

  test('concluir risca a linha no lugar, com o foco nela e a vez que ela mostra; o círculo desmarca', async ({ page }) => {
    await naPagina(page);
    await circulo(page, 'Isolada de humanas').click();
    await expect(circulo(page, 'Isolada de humanas')).toBeChecked();
    await expect(circulo(page, 'Isolada de humanas')).toBeFocused();
    await expect(li(page, 'Isolada de humanas').locator('[data-texto]')).toHaveCSS('text-decoration-line', 'line-through');
    expect(await textos(page, 'Esta semana')).toEqual(['Revisar o baralho de Bio', 'Isolada de humanas']);
    // a vez é a da linha: nem hoje, nem o começo da série
    expect(await chamadas(page, 'marcar_lembrete')).toMatchObject([{ id: 7, vez: '2027-01-15', errou: false }]);
    await expect(aviso(page)).toContainText('Feita: Isolada de humanas');
    await expect(aviso(page).getByRole('button', { name: 'Desfazer' })).toBeVisible();
    await expect(filtro(page, 'Isolada')).toHaveText('Isolada · 2');
    await page.clock.runFor(1000); // fora do clique duplo
    await circulo(page, 'Isolada de humanas').click();
    await expect(circulo(page, 'Isolada de humanas')).not.toBeChecked();
    expect(await chamadas(page, 'desmarcar_lembrete')).toMatchObject([{ id: 7, vez: '2027-01-15' }]);
  });

  test('Errei de novo risca a questão, leva o foco ao círculo dela e avisa com Desfazer', async ({ page }) => {
    await naPagina(page);
    await errei(page, 'Questão 31').click();
    await expect(circulo(page, 'Questão 31')).toBeChecked();
    await expect(circulo(page, 'Questão 31')).toBeFocused();
    await expect(errei(page, 'Questão 31')).toHaveCount(0);
    expect(await chamadas(page, 'marcar_lembrete')).toMatchObject([{ id: 4, vez: '2027-01-11', errou: true }]);
    await expect(aviso(page)).toContainText('Volta na semana seguinte: Questão 31');
    await expect(filtro(page, 'Questão')).toHaveText('Questão · 3');
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(errei(page, 'Questão 31')).toBeVisible();
    // a já respondida hoje desmarca pelo círculo
    await circulo(page, 'Questão 2 de cinética').click();
    await expect(errei(page, 'Questão 2 de cinética')).toBeVisible();
  });

  test('Apagar avisa com Desfazer, e o foco vai para a linha seguinte', async ({ page }) => {
    await naPagina(page);
    await apagar(page, 'Faltou aula: estequiometria 2');
    await expect(li(page, 'Faltou aula: estequiometria 2')).toHaveCount(0);
    await expect(circulo(page, 'Fazer Anki')).toBeFocused();
    expect(await chamadas(page, 'apagar_lembrete')).toMatchObject([{ id: 1 }]);
    await expect(aviso(page)).toContainText('Apagada: Faltou aula: estequiometria 2');
    await page.clock.runFor(1000); // o menu sai, e o foco fica onde foi posto
    await expect(circulo(page, 'Fazer Anki')).toBeFocused();
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(li(page, 'Faltou aula: estequiometria 2')).toHaveCount(1);
  });

  test('sem linha seguinte, o foco vai para a anterior; sem nenhuma, para o título (só pelo teclado)', async ({ page }) => {
    await naPagina(page, 'pendencias=encerrados');
    await expect(page.getByRole('heading', { name: 'Nada pendente' })).toBeVisible();
    await encerrados(page).press('Enter');
    const apagarPeloTeclado = async (nome: string) => {
      await opcoes(page, nome).press('Enter');
      await expect(page.getByRole('menu')).toBeVisible();
      await page.clock.runFor(500);
      await page.keyboard.press('ArrowDown');
      await page.keyboard.press('ArrowDown');
      await expect(page.getByRole('menuitem', { name: 'Apagar' })).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(li(page, nome)).toHaveCount(0);
      await page.clock.runFor(500);
    };
    await apagarPeloTeclado('Aula de reforço');
    await expect(opcoes(page, 'Isolada de quinta')).toBeFocused();
    await apagarPeloTeclado('Isolada de quinta');
    await expect(titulo(page)).toBeFocused();
  });

  test('o que some noutro lugar, com o foco nele: o foco vai para a linha seguinte', async ({ page }) => {
    await naPagina(page);
    await circulo(page, 'Fazer Anki').focus();
    await page.evaluate(() => (window as unknown as { __iaApagaLembrete: (id: number) => void }).__iaApagaLembrete(2));
    await page.keyboard.press('Space');
    await expect(aviso(page)).toHaveText('Este lembrete mudou. Confira de novo.');
    await expect(li(page, 'Fazer Anki')).toHaveCount(0);
    await expect(circulo(page, 'Redação da semana')).toBeFocused();
  });

  test('Editar abre a janela da linha; cancelar devolve o foco ao menu dela', async ({ page }) => {
    await naPagina(page);
    await editar(page, 'Isolada de humanas');
    await expect(janela(page).getByRole('heading')).toHaveText('Editar lembrete');
    await expect(campo(page, 'O que precisa fazer?')).toHaveValue('Isolada de humanas');
    await expect(campo(page, 'Prazo')).toHaveValue('15 / 01 / 2027');
    await botao(page, 'Cancelar').click();
    await page.clock.runFor(1000);
    await expect(janela(page)).toHaveCount(0);
    await expect(opcoes(page, 'Isolada de humanas')).toBeFocused();
  });

  test('a linha editada que muda de cartão leva o foco junto', async ({ page }) => {
    await naPagina(page);
    await editar(page, 'Revisar o baralho de Bio');
    await campo(page, 'Prazo').fill('25012027');
    await botao(page, 'Salvar lembrete').click();
    await page.clock.runFor(1000);
    await expect(janela(page)).toHaveCount(0);
    expect(await textos(page, 'Com prazo longo')).toContain('Revisar o baralho de Bio');
    await expect(opcoes(page, 'Revisar o baralho de Bio')).toBeFocused();
  });

  test('a linha editada que vai para Encerrados, fechado, some: o foco vai para a seguinte', async ({ page }) => {
    await naPagina(page);
    await editar(page, 'Faltou aula: estequiometria 2');
    await janela(page).getByRole('switch', { name: 'Depois do prazo, não vale mais' }).click();
    await botao(page, 'Salvar lembrete').click();
    await page.clock.runFor(1000);
    await expect(janela(page)).toHaveCount(0);
    await expect(encerrados(page)).toHaveText('Encerrados · 3');
    await expect(circulo(page, 'Fazer Anki')).toBeFocused();
  });

  test('sem nada: "Nada pendente" com + Lembrete; o primeiro lembrete leva o foco ao título', async ({ page }) => {
    await naPagina(page, 'pendencias=vazio');
    await expect(page.getByRole('heading', { name: 'Nada pendente' })).toBeVisible();
    await expect(page.locator('main header').getByText('0 pendências', { exact: true })).toBeVisible();
    await expect(filtros(page)).toHaveText(['Todas · 0', 'Questão · 0']);
    const doQuadro = page.locator('section').filter({ hasText: 'Nada pendente' }).getByRole('button', { name: 'Lembrete' });
    await doQuadro.click();
    await expect(janela(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await page.clock.runFor(1000);
    await expect(doQuadro).toBeFocused();
    await doQuadro.click();
    await campo(page, 'O que precisa fazer?').fill('Primeira lista');
    await botao(page, 'Salvar lembrete').click();
    await page.clock.runFor(1000);
    await expect(janela(page)).toHaveCount(0);
    await expect(page.getByRole('heading', { name: 'Nada pendente' })).toHaveCount(0);
    expect(await textos(page, 'Para hoje')).toEqual(['Primeira lista']);
    await expect(titulo(page)).toBeFocused();
  });

  test('o + Lembrete do topo e o botão Categorias abrem as janelas e recebem o foco de volta', async ({ page }) => {
    await naPagina(page);
    for (const [quem, cabeca] of [[lembrete(page), 'Novo lembrete'], [page.getByRole('button', { name: 'Categorias', exact: true }), 'Categorias']] as const) {
      await quem.click();
      await expect(janela(page).getByRole('heading')).toHaveText(cabeca);
      await page.keyboard.press('Escape');
      await page.clock.runFor(1000);
      await expect(quem).toBeFocused();
    }
  });

  for (const nome of ['Pendências', '1 questão para hoje'] as const)
    test(`o painel do sino leva à página pelo botão ${nome === 'Pendências' ? nome : 'das questões'}, com o foco no título`, async ({ page }) => {
      await abrir(page, 'pendencias=cheio');
      await semAviso(page);
      await sino(page).click();
      await painel(page)
        .getByRole('button', { name: nome === 'Pendências' ? nome : '3 questões para refazer', exact: true })
        .click();
      await expect(titulo(page)).toBeFocused();
      await page.clock.runFor(1000);
      await expect(painel(page)).toHaveCount(0);
      await expect(titulo(page)).toBeFocused();
    });

  const meiaNoite = async (page: Page) => {
    await page.clock.setSystemTime(new Date(2027, 0, 12, 0, 0, 5));
    await page.clock.runFor(1000);
  };

  test('à meia-noite, a linha focada que muda de cartão continua com o foco', async ({ page }) => {
    await naPagina(page, 'pendencias=virada');
    await circulo(page, 'Revisar o baralho de Bio').focus();
    await meiaNoite(page);
    expect(await textos(page, 'Para hoje')).toEqual(['Faltou aula: estequiometria 2', 'Revisar o baralho de Bio']);
    await expect(circulo(page, 'Revisar o baralho de Bio')).toBeFocused();
  });

  test('à meia-noite, a riscada sai e a que era de amanhã vira "Para hoje"', async ({ page }) => {
    await naPagina(page, 'pendencias=virada');
    await circulo(page, 'Faltou aula: estequiometria 2').click();
    await expect(circulo(page, 'Faltou aula: estequiometria 2')).toBeChecked();
    await meiaNoite(page);
    await expect(li(page, 'Faltou aula: estequiometria 2')).toHaveCount(0);
    expect(await textos(page, 'Para hoje')).toEqual(['Revisar o baralho de Bio']);
    await expect(li(page, 'Revisar o baralho de Bio')).toContainText('Anki · vence hoje');
    expect(await textos(page, 'Esta semana')).toEqual(['Isolada de humanas']);
    await expect(page.locator('main header').getByText('1 para hoje', { exact: true })).toBeVisible();
  });

  for (const botaoDoPainel of ['3 questões para refazer', 'Pendências'])
    test(`com a página aberta e um filtro, "${botaoDoPainel}" do sino volta a Todas, com o foco no título`, async ({ page }) => {
      await naPagina(page);
      await filtro(page, 'Isolada').click();
      await sino(page).click();
      await painel(page).getByRole('button', { name: botaoDoPainel, exact: true }).click();
      await page.clock.runFor(1000);
      await expect(painel(page)).toHaveCount(0);
      await expect(filtro(page, 'Todas')).toHaveAttribute('aria-pressed', 'true');
      await expect(cartao(page, 'Questões para refazer')).toBeVisible();
      await expect(titulo(page)).toBeFocused();
    });

  test('a categoria escolhida que deixa de existir dá lugar a "Todas"', async ({ page }) => {
    await naPagina(page);
    await filtro(page, 'Isolada').click();
    await page.evaluate(() => (window as unknown as { __iaApagaCategoria: (id: number) => void }).__iaApagaCategoria(3));
    await page.clock.runFor(1000);
    await expect(filtro(page, 'Isolada')).toHaveCount(0);
    await expect(filtro(page, 'Todas')).toHaveAttribute('aria-pressed', 'true');
    await expect(page.getByRole('heading', { level: 2 })).toHaveText(['Para hoje', 'Questões para refazer', 'Esta semana']);
  });

  test('um clique fora das linhas esquece a que tinha o foco: a mudança de fora não a traz de volta', async ({ page }) => {
    await naPagina(page);
    await circulo(page, 'Fazer Anki').focus();
    await page.mouse.click(1200, 400); // à direita dos cartões, em nada
    await page.evaluate(() => (window as unknown as { __iaCriaLembrete: (dia: string) => void }).__iaCriaLembrete('2027-01-11'));
    await page.clock.runFor(1000);
    await expect(li(page, 'Lembrete da IA')).toHaveCount(1);
    expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true);
  });

  test('o Desfazer do aviso de um Errei de novo, pelo teclado, devolve o foco ao círculo da linha; o Ctrl+Z o mantém', async ({ page }) => {
    await naPagina(page);
    await errei(page, 'Questão 31').press('Enter');
    await expect(circulo(page, 'Questão 31')).toBeFocused();
    await aviso(page).getByRole('button', { name: 'Desfazer' }).press('Enter');
    await expect(errei(page, 'Questão 31')).toBeVisible();
    await expect(circulo(page, 'Questão 31')).toBeFocused();
    await page.clock.runFor(1000);
    await errei(page, 'Questão 31').press('Enter');
    await expect(circulo(page, 'Questão 31')).toBeFocused();
    await page.keyboard.press('Control+z');
    await expect(errei(page, 'Questão 31')).toBeVisible();
    await expect(circulo(page, 'Questão 31')).toBeFocused();
  });

  test('o Desfazer do aviso clicado com o mouse não esquece a linha: o foco volta ao círculo dela', async ({ page }) => {
    await naPagina(page);
    await errei(page, 'Questão 31').click();
    await expect(circulo(page, 'Questão 31')).toBeFocused();
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(errei(page, 'Questão 31')).toBeVisible();
    await expect(circulo(page, 'Questão 31')).toBeFocused();
  });

  test('sem plano, o Desfazer do menu e o Ctrl+Z também agem', async ({ page }) => {
    await page.goto('/exemplo-hoje.html?situacao=SemPlano');
    await menu(page, 'Pendências');
    await expect(titulo(page)).toBeFocused();
    await page.getByRole('button', { name: 'Desfazer', exact: true }).click();
    await expect.poll(() => chamadas(page, 'desfazer')).toHaveLength(1);
    await page.keyboard.press('Control+z');
    await expect.poll(() => chamadas(page, 'desfazer')).toHaveLength(2);
  });

  test('em 1280×720: muitos filtros passam para a linha de baixo, e o texto longo é cortado com os botões inteiros', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await naPagina(page, 'pendencias=muitas');
    const linhasDeFiltros = await filtros(page).evaluateAll((es) => new Set(es.map((e) => e.getBoundingClientRect().top)).size);
    expect(linhasDeFiltros).toBeGreaterThan(1);
    await expect(page.getByRole('button', { name: 'Categorias', exact: true })).toBeInViewport({ ratio: 1 });
    const longa = page.locator('[data-linha="3"]');
    const texto = longa.locator('[data-texto]');
    expect(await texto.evaluate((e) => e.scrollWidth > e.clientWidth)).toBe(true);
    await expect(texto).toHaveAttribute('title', /^Questão.{100,}$/);
    await longa.scrollIntoViewIfNeeded();
    for (const botaoDaLinha of await longa.getByRole('button').all()) await expect(botaoDaLinha).toBeInViewport({ ratio: 1 });
    await expect(longa.getByRole('checkbox')).toBeInViewport({ ratio: 1 });
    expect(await page.locator('main').evaluate((m) => Array.from(m.querySelectorAll('*')).every((e) => e.getBoundingClientRect().right <= window.innerWidth + 0.5 || e.closest('[data-texto], [title]') !== null))).toBe(true);
  });
});

// Plano 12, onda final: gravações em fila, a falha das matérias e o filtro sem nada.
test.describe('gravações seguidas nos lembretes', () => {
  const marcadas = async (page: Page) => (await chamadas(page, 'marcar_lembrete')).map((a) => a.id);
  /** A página Pendências com os dois lembretes, as gravações de meio segundo e o relógio parado. */
  async function paradaNaPagina(page: Page) {
    await abrir(page, 'lembretes=2&lento');
    await semAviso(page);
    await menu(page, 'Pendências');
    await expect(titulo(page)).toBeFocused();
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30));
  }

  test('no painel, a segunda linha espera a primeira, e fechar o painel no meio não a perde', async ({ page }) => {
    await abrir(page, 'lembretes=2&lento');
    await semAviso(page);
    await sino(page).click();
    await expect(painel(page)).toBeVisible();
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30));
    await vencido(page).click();
    await anki(page).click();
    await page.keyboard.press('Escape');
    await page.clock.runFor(3000);
    await expect(painel(page)).toHaveCount(0);
    expect(await marcadas(page)).toEqual([1, 2]);
    await expect(sino(page)).toHaveAccessibleName('Notificações: nada para hoje');
  });

  test('a primeira recusada não trava a segunda, e a recusa continua à vista', async ({ page }) => {
    await paradaNaPagina(page);
    await ia(page, '__iaApagaLembrete', 1);
    await circulo(page, VENCIDO).click();
    await circulo(page, 'Fazer Anki').click();
    await page.clock.runFor(3000);
    expect(await marcadas(page)).toEqual([1, 2]);
    await expect(circulo(page, 'Fazer Anki')).toBeChecked();
    await expect(aviso(page)).toHaveText('Este lembrete mudou. Confira de novo.');
  });

  test('dois toques na mesma linha continuam valendo um', async ({ page }) => {
    await paradaNaPagina(page);
    await circulo(page, VENCIDO).focus();
    await page.keyboard.press('Space');
    await page.keyboard.press('Space');
    await page.clock.runFor(3000);
    expect(await marcadas(page)).toEqual([1]);
    await expect(aviso(page)).toContainText(`Feita: ${VENCIDO}`);
  });

  test('o clique duplo no Desfazer do aviso desfaz um passo só', async ({ page }) => {
    await paradaNaPagina(page);
    await circulo(page, VENCIDO).click();
    await page.clock.runFor(600);
    await circulo(page, 'Fazer Anki').click();
    await page.clock.runFor(600);
    await aviso(page).getByRole('button', { name: 'Desfazer' }).dblclick();
    await page.clock.runFor(3000);
    expect(await chamadas(page, 'desfazer')).toHaveLength(1);
    await expect(circulo(page, VENCIDO)).toBeChecked();
    await expect(circulo(page, 'Fazer Anki')).not.toBeChecked();
  });

  test('no Hoje, com a questão na fila atrás da tarefa, o Desfazer da tarefa não aparece antes da vez', async ({ page }) => {
    await abrir(page, 'pendencias=revisao&lento');
    await semAviso(page);
    const questao = page.locator('[data-questoes]').getByRole('checkbox', { name: /^Questão 31, estequiometria/ });
    await expect(questao).toBeVisible();
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30));
    await page.getByRole('checkbox', { name: /^Porcentagem/ }).click();
    await questao.click();
    await page.clock.runFor(700); // a tarefa gravou, a questão ainda não
    await expect(aviso(page)).toBeEmpty();
    await page.clock.runFor(2000);
    await expect(aviso(page)).toContainText('Feita: Questão 31, estequiometria');
    expect(await marcadas(page)).toEqual([18]);
  });

  /** O Hoje com as questões na Noite, as gravações de meio segundo. */
  async function noHoje(page: Page) {
    await abrir(page, 'pendencias=revisao&lento');
    await semAviso(page);
    const questao = page.locator('[data-questoes]').getByRole('checkbox', { name: /^Questão 31, estequiometria/ });
    await expect(questao).toBeVisible();
    return { questao, tarefa: page.getByRole('checkbox', { name: /^Porcentagem/ }) };
  }

  test('ao marcar uma tarefa, o aviso de antes sai na hora: o Desfazer dele desfaria a tarefa', async ({ page }) => {
    const { questao, tarefa } = await noHoje(page);
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30));
    await questao.click();
    await page.clock.runFor(600);
    await expect(aviso(page)).toContainText('Feita: Questão 31');
    await tarefa.click();
    await page.clock.runFor(100); // a tarefa ainda não gravou
    await expect(aviso(page)).toBeEmpty();
    await page.clock.runFor(1000);
    await expect(aviso(page)).toContainText('Feita: Porcentagem');
  });

  for (const [vezes, marcadasDepois] of [[1, [true, false]], [2, [false, false]]] as const)
    test(`${vezes} Ctrl+Z com uma marcação na fila desfaz${vezes > 1 ? 'em' : ''} da última para trás, depois dela`, async ({ page }) => {
      await paradaNaPagina(page);
      await circulo(page, VENCIDO).click();
      await circulo(page, 'Fazer Anki').click();
      for (let i = 0; i < vezes; i++) await page.keyboard.press('Control+z');
      await page.clock.runFor(5000);
      expect(await marcadas(page)).toEqual([1, 2]);
      expect(await chamadas(page, 'desfazer')).toHaveLength(vezes);
      await expect(circulo(page, VENCIDO)).toBeChecked({ checked: marcadasDepois[0] });
      await expect(circulo(page, 'Fazer Anki')).toBeChecked({ checked: marcadasDepois[1] });
      await expect(aviso(page)).toBeEmpty(); // "Feita" do que já foi desfeito, não
    });

  test('a falha da tarefa continua à vista com um lembrete na fila atrás dela', async ({ page }) => {
    const { questao, tarefa } = await noHoje(page);
    await ia(page, '__iaConcluiTarefa', 2);
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30));
    await tarefa.click();
    await questao.click();
    await page.clock.runFor(3000);
    expect(await marcadas(page)).toEqual([18]);
    await expect(page.getByText('Não deu para marcar a tarefa: TarefaJaFeita')).toBeVisible();
  });

  test('Salvar com uma tarefa ainda gravando espera a vez, e a janela não fecha no meio', async ({ page }) => {
    await abrir(page, 'pendencias=revisao&lento');
    await semAviso(page);
    const anotar = page.getByRole('button', { name: 'Anotar questão errada em Leitura livre', exact: true });
    await expect(anotar).toBeVisible();
    await page.clock.pauseAt(new Date(2027, 0, 11, 9, 0, 30));
    await page.getByRole('checkbox', { name: /^Porcentagem/ }).click();
    await anotar.click();
    await page.clock.runFor(300);
    await campo(page, 'Qual questão?').fill('Questão 31');
    await expect(campo(page, 'Matéria')).toHaveValue('Física');
    await botao(page, 'Salvar questão').click();
    await page.keyboard.press('Escape');
    await expect(janela(page)).toBeVisible();
    await page.clock.runFor(3000);
    await expect(janela(page)).toHaveCount(0);
    expect(await salvas(page)).toHaveLength(1);
    await expect(aviso(page)).toContainText('Questão anotada');
  });
});

test('sem conseguir ler as matérias, a janela diz e lê de novo em "Tentar de novo"', async ({ page }) => {
  await abrirJanela(page, 'Abrir Novo lembrete', '&sem-materias');
  await botao(page, 'Refazer questão').click();
  const frase = janela(page).getByRole('alert');
  await expect(frase).toHaveText('Não deu para ler as matérias. Tente de novo.');
  await botao(page, 'Tentar de novo').click();
  await expect(frase).toHaveText('Não deu para ler as matérias. Tente de novo.'); // falhou outra vez
  await ia(page, '__iaVoltaMaterias');
  await botao(page, 'Tentar de novo').click();
  await expect(frase).toHaveCount(0);
  await expect(botao(page, 'Tentar de novo')).toHaveCount(0);
  await expect(campo(page, 'Qual questão?')).toBeFocused(); // o botão sumiu: o foco não cai no vazio
  await escolher(page, 'Matéria', 'Química');
});

test.describe('o filtro sem nada', () => {
  test('diz "Nada pendente em <filtro>", sem botão, e some ao voltar a Todas', async ({ page }) => {
    await naPagina(page, 'lembretes=2');
    await filtro(page, 'Questão').click();
    const frase = page.getByText('Nada pendente em Questão', { exact: true });
    await expect(frase).toBeVisible();
    await expect(page.locator('main').getByRole('button', { name: 'Lembrete', exact: true })).toHaveCount(1); // só o do alto
    await filtro(page, 'Todas').click();
    await expect(frase).toHaveCount(0);
  });

  test('com Encerrados no filtro, não diz', async ({ page }) => {
    await naPagina(page);
    await filtro(page, 'Aula').click();
    await ia(page, '__iaApagaLembrete', 1);
    await page.clock.runFor(61_000);
    await expect(li(page, 'Faltou aula: estequiometria 2')).toHaveCount(0);
    await expect(page.getByRole('button', { name: /^Encerrados/ })).toBeVisible();
    await expect(page.getByText(/^Nada pendente em/)).toHaveCount(0);
  });
});
