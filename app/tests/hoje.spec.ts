import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 2, tarefa 9: o Hoje do banco, com os comandos trocados por um falso (exemplo-hoje.html).
const chamadas = (page: Page) => page.evaluate(() => (window as unknown as { __chamadas: { cmd: string; args: Record<string, unknown> }[] }).__chamadas.map((c) => c.cmd));
const argumentos = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as { __chamadas: { cmd: string; args: Record<string, unknown> }[] }).__chamadas.find((x) => x.cmd === c)?.args ?? {}, cmd);
const caixa = (page: Page, nome: string) => page.getByRole('checkbox', { name: new RegExp(`^${nome}`) });
const menu = (page: Page, item: string) => page.getByRole('link', { name: item, exact: true }).click();

test('mostra todos os blocos do núcleo, a tarefa atual e a matéria sem assuntos', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  for (const nome of ['Manhã, agora', 'Tarde', 'Noite', 'Madrugada']) await expect(page.getByRole('region', { name: nome })).toBeVisible();
  await expect(page.locator('[data-estado="atual"]')).toContainText('Porcentagem');
  await expect(page.getByText('Física · sem assuntos ainda')).toBeVisible();
  await expect(caixa(page, 'Razão e proporção')).toBeChecked();
  // matéria de banco antigo, sem cor: a tarefa aparece mesmo assim
  await expect(caixa(page, 'Leitura livre')).toBeVisible();
});

test('marcar chama marcar_feita, avisa com Desfazer; Desfazer chama desfazer e a caixa volta', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await caixa(page, 'Porcentagem').check();
  await expect(caixa(page, 'Porcentagem')).toBeChecked();
  const aviso = page.getByRole('status');
  await expect(aviso).toHaveAttribute('aria-live', 'polite');
  await expect(aviso).toContainText('Feita: Porcentagem');
  await aviso.getByRole('button', { name: 'Desfazer' }).click();
  await expect(caixa(page, 'Porcentagem')).not.toBeChecked();
  await expect(aviso).toBeEmpty();
  const c = await chamadas(page);
  expect(c).toContain('marcar_feita');
  expect(c).toContain('desfazer');
});

test('desmarcar chama desmarcar_feita', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await caixa(page, 'Razão e proporção').uncheck();
  await expect(caixa(page, 'Razão e proporção')).not.toBeChecked();
  expect(await chamadas(page)).toContain('desmarcar_feita');
  await expect(page.getByRole('status')).toContainText('Desmarcada: Razão e proporção');
});

test('a atividade fixa marca pelo teclado, avisa com Desfazer e desmarca', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  const noite = page.getByRole('region', { name: 'Noite' });
  const treino = noite.getByRole('checkbox', { name: 'Treino, atividade fixa', exact: true });
  await expect(noite.locator('[data-estado]')).toHaveText('TreinoAtividade fixa2h00');
  await treino.focus();
  await page.keyboard.press('Space');
  await expect(treino).toBeChecked();
  await expect(treino).toBeFocused();
  const aviso = page.getByRole('status');
  await expect(aviso).toContainText('Feita: Treino');
  expect(await argumentos(page, 'marcar_atividade')).toMatchObject({ bloco: 2, dia: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/) });
  await aviso.getByRole('button', { name: 'Desfazer' }).click();
  await expect(treino).not.toBeChecked();
  await treino.check();
  await treino.uncheck();
  await expect(aviso).toContainText('Desmarcada: Treino');
  expect(await chamadas(page)).toContain('desmarcar_atividade');
});

test('clique duplo rápido na atividade marca uma vez só, sem erro', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?lento');
  await caixa(page, 'Treino').dblclick();
  await expect(page.getByRole('status')).toContainText('Feita: Treino');
  await page.waitForTimeout(800);
  expect((await chamadas(page)).filter((c) => c === 'marcar_atividade')).toHaveLength(1);
  await expect(page.getByText('Algo deu errado')).toHaveCount(0);
});

test('Ctrl+Z desfaz e Ctrl+Shift+Z refaz', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await caixa(page, 'Porcentagem').check();
  await page.keyboard.press('Control+z');
  await expect(caixa(page, 'Porcentagem')).not.toBeChecked();
  await page.keyboard.press('Control+Shift+z');
  await expect(caixa(page, 'Porcentagem')).toBeChecked();
  const c = await chamadas(page);
  expect(c).toContain('desfazer');
  expect(c).toContain('refazer');
});

test('Ctrl+Z dentro de um campo de texto não chama desfazer', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
  await page.getByRole('button', { name: 'Digitar' }).click();
  await page.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
  await page.keyboard.press('Control+z');
  expect(await chamadas(page)).not.toContain('desfazer');
});

test('Adicionar assuntos escolhe entre Digitar e Colar lista, com a matéria, e grava', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
  const escolha = page.getByRole('dialog', { name: 'Adicionar assuntos de Física' });
  await expect(escolha.getByRole('button', { name: 'Digitar' })).toBeVisible();
  await escolha.getByRole('button', { name: 'Colar lista' }).click();
  const lista = page.getByRole('dialog', { name: 'Colar lista' });
  await expect(lista).toBeVisible();
  await lista.getByRole('textbox').first().fill('Ondas\n\n  Óptica  ');
  await expect(lista.getByText('2 assuntos', { exact: true })).toBeVisible();
  await lista.getByRole('button', { name: 'Importar 2 assuntos' }).click();
  await expect(lista).toBeHidden();
  expect((await argumentos(page, 'mudar_fila')).mudanca).toEqual({ Importar: { materia: 7, texto: 'Ondas\n\n  Óptica  ', blocos: 1, lugar: 'Fim' } });
});

test('o assunto colado aparece no bloco na hora, sem esperar o minuto virar', async ({ page }) => {
  // o relógio parado: nem a virada do minuto nem o tempo real releem o dia; só a janela (`aoGravado` e o fechar)
  await page.clock.install({ time: new Date(2027, 0, 11, 9, 30, 10) });
  await page.goto('/exemplo-hoje.html');
  await expect(page.getByText('Física · sem assuntos ainda')).toBeVisible();
  await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
  await page.getByRole('button', { name: 'Colar lista' }).click();
  const lista = page.getByRole('dialog', { name: 'Colar lista' });
  await lista.getByRole('textbox').first().fill('Ondas');
  await lista.getByRole('button', { name: 'Importar 1 assunto' }).click();
  await expect(lista).toBeHidden();
  await expect(caixa(page, 'Ondas')).toBeVisible();
  await expect(page.getByText('Física · sem assuntos ainda')).toBeHidden();
});

test('o assunto digitado aparece no bloco na hora', async ({ page }) => {
  await page.clock.install({ time: new Date(2027, 0, 11, 9, 30, 10) });
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
  await page.getByRole('button', { name: 'Digitar' }).click();
  const modal = page.getByRole('dialog', { name: 'Novo assunto' });
  await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
  await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
  await expect(modal).toBeHidden();
  await expect(caixa(page, 'Ondas')).toBeVisible();
});

test('Adicionar assuntos > Digitar põe o assunto no fim da fila da matéria do bloco', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
  await page.getByRole('button', { name: 'Digitar' }).click();
  const modal = page.getByRole('dialog', { name: 'Novo assunto' });
  await expect(modal.getByRole('combobox', { name: 'Matéria' })).toHaveValue('Física');
  await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
  await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
  await expect(modal).toBeHidden();
  expect((await argumentos(page, 'mudar_fila')).mudanca).toMatchObject({ Criar: { dados: { materia: 7, nome: 'Ondas' }, lugar: 'Fim' } });
});

for (const [situacao, frase] of [
  ['DiaLivre', 'Hoje é dia livre'],
  ['AntesDoInicio', 'Seu plano começa segunda, 21 de dezembro.'],
  ['DepoisDoLimite', 'data limite'],
  ['SoSimulados', 'hoje é dia de simulados'],
] as const) {
  test(`${situacao}: uma frase e nenhum bloco`, async ({ page }) => {
    await page.goto(`/exemplo-hoje.html?situacao=${situacao}`);
    await expect(page.getByText(frase)).toBeVisible();
    await expect(page.locator('section')).toHaveCount(0);
  });
}

test('Dia de revisão: a frase, os blocos todos de Revisão e a lista no que está em andamento', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2027, 0, 11, 20));
  await page.goto('/exemplo-hoje.html?situacao=Revisao&pendencias=misto');
  await expect(page.getByText('Hoje é dia de revisão.', { exact: true })).toBeVisible();
  for (const nome of ['Manhã · Revisão', 'Tarde · Revisão', 'Noite · Revisão · agora']) await expect(page.getByText(nome, { exact: true })).toBeVisible();
  const lista = page.getByRole('group', { name: 'Para revisar' });
  const antes = await lista.getByRole('checkbox').count();
  expect(antes).toBeGreaterThan(1);
  await lista.getByRole('checkbox').first().focus();
  await page.keyboard.press('Space');
  await expect(lista.getByRole('button', { name: /respondida hoje/ })).toBeVisible();
});

test('Dia de revisão sem nada: diz que não há o que revisar', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?situacao=Revisao');
  await expect(page.getByText('Hoje é dia de revisão. Nada para revisar hoje.', { exact: true })).toBeVisible();
});

test('Dia de revisão: se o dia vira e a leitura das pendências falha, a lista vazia de ontem não diz que hoje não há nada', async ({ page }) => {
  await page.clock.install({ time: new Date(2027, 0, 11, 23, 59, 50) });
  await page.goto('/exemplo-hoje.html?situacao=Revisao');
  await expect(page.getByText('Hoje é dia de revisão. Nada para revisar hoje.', { exact: true })).toBeVisible();
  await page.evaluate(() => void ((window as unknown as { __lembretesFalham: boolean }).__lembretesFalham = true));
  await page.clock.runFor(15_000);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Terça, 12 de janeiro');
  await expect(page.getByText('Hoje é dia de revisão.', { exact: true })).toBeVisible();
});

test('depois da meia-noite o título e os blocos seguem o mesmo dia', async ({ page }) => {
  await page.clock.install({ time: new Date(2027, 0, 11, 23, 59, 50) });
  await page.goto('/exemplo-hoje.html');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
  await page.clock.runFor(15_000);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Terça, 12 de janeiro');
  const datas = await page.evaluate(() => (window as unknown as { __chamadas: { cmd: string; args: { agora?: string } }[] }).__chamadas.filter((c) => c.cmd === 'hoje').map((c) => c.args.agora?.slice(0, 10)));
  expect(datas.at(-1)).toBe('2027-01-12');
});

test('clique duplo rápido na caixa marca uma vez só, mantém o aviso e não mostra erro', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?lento');
  await caixa(page, 'Porcentagem').dblclick();
  const aviso = page.getByRole('status');
  await expect(aviso).toContainText('Feita: Porcentagem');
  await page.waitForTimeout(800);
  const marcadas = await page.evaluate(() => (window as unknown as { __chamadas: { cmd: string }[] }).__chamadas.filter((c) => c.cmd === 'marcar_feita').length);
  expect(marcadas).toBe(1);
  await expect(aviso.getByRole('button', { name: 'Desfazer' })).toBeVisible();
  await expect(page.getByText('Algo deu errado')).toHaveCount(0);
});

test('o aviso some quando outra conexão grava (a IA), para o Desfazer não desfazer o lote dela', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await caixa(page, 'Porcentagem').check();
  await expect(page.getByRole('status')).toContainText('Feita: Porcentagem');
  await page.evaluate(() => (window as unknown as { __gravarFora: () => void }).__gravarFora());
  await expect(page.getByRole('status')).toBeEmpty();
});

// Plano 3, revisão final: o toast do arrasto não passa por cima do "Ficou de ontem" (nem fica
// clicável atrás dele), e o que a resposta da janela resolveu não vira toast velho depois.
test('com o Ficou de ontem aberto o toast do arrasto espera; depois da resposta, o toast velho some', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?ficou');
  const janela = page.getByRole('dialog');
  await expect(janela).toContainText('Ficou de ontem');
  await expect(caixa(page, 'Porcentagem')).toBeVisible(); // o dia já foi lido, com o arrasto
  await expect(page.getByText('Manhã não terminou · Porcentagem foi para Tarde')).toHaveCount(0);
  await janela.getByRole('button', { name: 'Aplicar' }).click();
  await expect(janela).toBeHidden();
  await page.waitForTimeout(1500); // alguns ciclos de leitura
  await expect(page.getByText('Manhã não terminou · Porcentagem foi para Tarde')).toHaveCount(0);
  expect(await chamadas(page)).not.toContain('prender_no_bloco');
});

test('rolando o Ficou de ontem, as tarefas não aparecem por trás do título', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?ficou');
  const topo = page.getByRole('dialog').locator('header');
  await expect(topo).toHaveCSS('position', 'sticky');
  await expect(topo).not.toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
});

test('a falha do Ficou de ontem fica na tela, e o dia aparece mesmo assim', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?ficoufalha');
  await expect(caixa(page, 'Porcentagem')).toBeVisible();
  await expect(page.getByText('o banco não pôde ser lido')).toBeVisible();
  await page.waitForTimeout(1500); // a releitura seguinte não apaga
  await expect(page.getByText('o banco não pôde ser lido')).toBeVisible();
});

test('clique duplo em Adicionar assunto e em Importar grava uma vez só', async ({ page }) => {
  for (const [como, janela, campo, botao] of [
    ['Digitar', 'Novo assunto', 'Assunto', 'Adicionar assunto'],
    ['Colar lista', 'Colar lista', 'Lista de assuntos', 'Importar 1 assunto'],
  ]) {
    await page.goto('/exemplo-hoje.html');
    await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
    await page.getByRole('button', { name: como }).click();
    const modal = page.getByRole('dialog', { name: janela });
    await modal.getByRole('textbox', { name: campo }).fill('Ondas');
    await page.waitForTimeout(400);
    const alvo = await modal.getByRole('button', { name: botao }).boundingBox();
    if (!alvo) throw new Error('sem botão');
    await page.mouse.click(alvo.x + alvo.width / 2, alvo.y + alvo.height / 2);
    await page.waitForTimeout(50);
    await page.mouse.click(alvo.x + alvo.width / 2, alvo.y + alvo.height / 2);
    await expect(modal).toBeHidden();
    expect((await chamadas(page)).filter((c) => c === 'mudar_fila')).toHaveLength(1);
  }
});

test('a IA desfaz a resposta do "Ficou de ontem" com o app aberto: fechada a janela recusada, a pergunta volta', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await expect(page.getByText('Física · sem assuntos ainda')).toBeVisible();
  await page.evaluate(() => (window as unknown as { __iaDesfaz: () => void }).__iaDesfaz());
  await page.getByRole('button', { name: 'Adicionar assuntos' }).click();
  await page.getByRole('button', { name: 'Digitar' }).click();
  const modal = page.getByRole('dialog', { name: 'Novo assunto' });
  await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
  await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
  await expect(modal.getByText('Primeiro responda o que ficou de ontem.')).toBeVisible();
  await modal.getByRole('button', { name: 'Cancelar' }).click();
  await expect(page.getByRole('dialog')).toContainText('Ficou de ontem');
});

test('trocar de mês pelas setas: o calendário não some, os dias deslizam para o lado da seta e o foco fica nela', async ({ page }) => {
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Mês', exact: true }).click();
  const calendario = page.getByRole('dialog', { name: 'Mês' });
  const dias = calendario.locator('[data-dias]');
  await expect(dias).toBeVisible();
  await expect(dias).not.toHaveAttribute('data-sentido'); // ao abrir, nada desliza
  await calendario.evaluate((el) => {
    const w = window as unknown as { __menos: number };
    w.__menos = 99;
    new MutationObserver(() => (w.__menos = Math.min(w.__menos, el.querySelectorAll('[data-dia]').length))).observe(el, { childList: true, subtree: true });
  });
  for (const [seta, sentido] of [['Mês seguinte', 'depois'], ['Mês seguinte', 'depois'], ['Mês anterior', 'antes']]) {
    const antes = await dias.locator('[data-dia]').first().getAttribute('data-dia');
    await calendario.getByRole('button', { name: seta }).click();
    await expect(dias.locator('[data-dia]').first()).not.toHaveAttribute('data-dia', antes ?? '');
    await expect(dias).toHaveAttribute('data-sentido', sentido);
    await expect(calendario.getByRole('button', { name: seta })).toBeFocused();
  }
  expect(await page.evaluate(() => (window as unknown as { __menos: number }).__menos)).toBeGreaterThanOrEqual(28);
});

test('"Lembrar o último mês": marcado, o calendário reabre onde estava; desmarcado, volta ao mês de hoje', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2027, 0, 11, 9));
  await page.goto('/exemplo-hoje.html');
  const botao = page.getByRole('button', { name: 'Mês', exact: true });
  const calendario = page.getByRole('dialog', { name: 'Mês' });
  const titulo = (t: string) => expect(calendario.getByText(t, { exact: true })).toBeVisible();
  const caixinha = calendario.getByRole('checkbox', { name: 'Lembrar o último mês' });
  const avancar = async (ate: string) => {
    await calendario.getByRole('button', { name: 'Mês seguinte' }).click();
    await titulo(ate);
  };
  // desligado, como sempre foi
  await botao.click();
  await titulo('Janeiro 2027');
  await expect(caixinha).not.toBeChecked();
  await avancar('Fevereiro 2027');
  await page.keyboard.press('Escape');
  await botao.click();
  await titulo('Janeiro 2027');
  // ligado, guarda o mês em que está, também ao recarregar
  await avancar('Fevereiro 2027');
  await caixinha.click();
  await avancar('Março 2027');
  await page.keyboard.press('Escape');
  await botao.click();
  await titulo('Março 2027');
  await page.reload();
  await botao.click();
  await titulo('Março 2027');
  // desmarcar já volta ao mês de hoje
  await caixinha.click();
  await titulo('Janeiro 2027');
  await page.keyboard.press('Escape');
  await botao.click();
  await titulo('Janeiro 2027');
});

test('no "Ficou de ontem", a seta que se apaga no começo do plano guarda o foco: o Esc fecha só o calendário', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?ficou');
  const janela = page.getByRole('dialog', { name: 'Ficou de ontem' });
  await janela.getByRole('radio', { name: /dia/ }).first().check();
  await janela.getByRole('button', { name: 'Escolher no calendário' }).first().click();
  await page.getByRole('button', { name: 'Mês seguinte' }).press('Enter');
  const anterior = page.getByRole('button', { name: 'Mês anterior' });
  await expect(anterior).toBeEnabled();
  await anterior.press('Enter');
  await expect(anterior).toBeDisabled();
  await expect(anterior).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(anterior).toBeHidden();
  await expect(janela).toBeVisible();
  expect(await chamadas(page)).not.toContain('resolver_ficou_de_ontem');
});

test('no calendário do Mês, o dia sob o mouse se destaca, também o dourado e o hoje; o que não se escolhe, não', async ({ page }) => {
  const fundo = (d: ReturnType<Page['locator']>) => d.evaluate(async (e) => {
      await Promise.all(e.getAnimations().map((x) => x.finished)); // a cor no fim da transição
      return getComputedStyle(e).backgroundColor;
    });
  await page.clock.setFixedTime(new Date(2027, 0, 11, 9)); // no dia 1º não há dia passado no mês
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Mês', exact: true }).click();
  const calendario = page.getByRole('dialog', { name: 'Mês' });
  const livre = calendario.locator('[data-dia$="-03"]');
  const antes = await fundo(livre);
  await livre.hover();
  await expect.poll(() => fundo(livre)).not.toBe(antes);
  const destaque = await fundo(livre);
  for (const seletor of ['[data-dourado="true"]', '[data-hoje="true"]']) {
    await calendario.locator(seletor).first().hover();
    await expect.poll(() => fundo(calendario.locator(seletor).first())).toBe(destaque);
  }
  await expect.poll(() => fundo(livre)).toBe(antes);

  await page.goto('/exemplo-hoje.html?ficou');
  const janela = page.getByRole('dialog', { name: 'Ficou de ontem' });
  await janela.getByRole('radio', { name: /dia/ }).first().check();
  await janela.getByRole('button', { name: 'Escolher no calendário' }).first().click();
  const passado = page.locator('button[data-dia]:disabled').first();
  const doPassado = await fundo(passado);
  await passado.hover({ force: true });
  await page.waitForTimeout(200);
  expect(await fundo(passado)).toBe(doPassado);
});

test('com movimento reduzido, o dia sob o mouse muda de cor na hora', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/exemplo-hoje.html');
  await page.getByRole('button', { name: 'Mês', exact: true }).click();
  await expect(page.getByRole('dialog', { name: 'Mês' }).locator('button[data-dia$="-03"]')).toHaveCSS('transition-property', 'none');
});

// Plano 7, tarefa 6: de 2027 em diante a rotina do falso não tem a Tarde.
test('no "Ficou de ontem", trocar para um dia sem o bloco marcado o limpa, e Aplicar espera a escolha', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 21, 9));
  await page.goto('/exemplo-hoje.html?ficou');
  const janela = page.getByRole('dialog', { name: 'Ficou de ontem' });
  await janela.getByRole('radio', { name: /dia/ }).first().check();
  const bloco = (nome: string) => janela.getByRole('group', { name: 'Bloco' }).getByRole('button', { name: nome });
  const aplicar = janela.getByRole('button', { name: 'Aplicar' });
  await janela.getByRole('textbox', { name: 'Dia' }).fill('22/12/2026');
  await bloco('Tarde').click();
  await expect(aplicar).toBeEnabled();
  await janela.getByRole('textbox', { name: 'Dia' }).fill('04/01/2027');
  await expect(bloco('Tarde')).toHaveCount(0);
  await expect(janela.getByRole('group', { name: 'Bloco' }).getByRole('button', { pressed: true })).toHaveCount(0);
  await expect(aplicar).toBeDisabled();
  await expect(janela.getByRole('status').filter({ hasText: 'Escolha o bloco deste dia.' })).toBeVisible();
  await bloco('Noite').click();
  await expect(aplicar).toBeEnabled();
  await expect(janela.getByText('Escolha o bloco deste dia.')).toHaveCount(0);
});

test('no "Ficou de ontem", a data que não existe apaga o Aplicar até ser corrigida', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 21, 9));
  await page.goto('/exemplo-hoje.html?ficou');
  const janela = page.getByRole('dialog', { name: 'Ficou de ontem' });
  await janela.getByRole('radio', { name: /dia/ }).first().check();
  const dia = janela.getByRole('textbox', { name: 'Dia' });
  const aplicar = janela.getByRole('button', { name: 'Aplicar' });
  await dia.fill('22/12/2026');
  await janela.getByRole('group', { name: 'Bloco' }).getByRole('button', { name: 'Noite' }).click();
  await expect(aplicar).toBeEnabled();
  await dia.fill('31/02/2027');
  await expect(aplicar).toBeDisabled();
  await dia.fill('22/12/2026');
  await expect(aplicar).toBeEnabled();
});

test('no "Ficou de ontem", o aviso mostra o efeito que o núcleo calculou para a escolha', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?ficou');
  const aviso = page.getByRole('dialog', { name: 'Ficou de ontem' }).locator('[data-tipo="info"][role="status"]');
  await expect(aviso).toHaveText('Matemática não atrasaUsa 1h10 das 4h00 livres da semana. Sobram 2h50.');
});

test('no "Ficou de ontem", o erro de ler o bloco sai quando a leitura seguinte dá certo', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 21, 9));
  await page.goto('/exemplo-hoje.html?ficou');
  const janela = page.getByRole('dialog', { name: 'Ficou de ontem' });
  await janela.getByRole('radio', { name: /dia/ }).first().check();
  await page.evaluate(() => {
    const tauri = (window as unknown as { __TAURI_INTERNALS__: { invoke: (cmd: string, ...r: unknown[]) => Promise<unknown> } }).__TAURI_INTERNALS__;
    const invoke = tauri.invoke;
    let falhou = false;
    tauri.invoke = (cmd, ...r) => {
      if (cmd !== 'bloco_cheio' || falhou) return invoke(cmd, ...r);
      falhou = true;
      return Promise.reject('io');
    };
  });
  await janela.getByRole('textbox', { name: 'Dia' }).fill('22/12/2026');
  await expect(janela.getByRole('alert')).toContainText('Não deu para aplicar');
  await janela.getByRole('group', { name: 'Bloco' }).getByRole('button', { name: 'Noite' }).click();
  await expect(janela.getByRole('alert')).toHaveCount(0);
});

// Plano 11, tarefa 3: o "?" ao lado do título.
const interrogacao = (page: Page) => page.getByRole('button', { name: 'O que dá para fazer aqui', exact: true });
const painel = (page: Page) => page.getByRole('dialog', { name: 'O que dá para fazer aqui' });

test('o "?" ao lado da data abre o painel do Hoje, sem entrar no nome do título', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2027, 0, 11, 9));
  await page.goto('/exemplo-hoje.html');
  await expect(page.getByRole('heading', { level: 1, name: 'Segunda, 11 de janeiro', exact: true })).toBeVisible();
  await interrogacao(page).click();
  await expect(painel(page)).toContainText('Concluir uma tarefa:');
});

for (const [largura, altura] of [
  [1440, 900],
  [1280, 720],
]) {
  test(`na data mais larga do ano, o "?" fica entre o título e a citação, sem empurrá-la (${largura} × ${altura})`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    await page.clock.setFixedTime(new Date(2027, 10, 14, 9));
    await page.goto('/exemplo-hoje.html');
    const titulo = page.getByRole('heading', { level: 1, name: 'Domingo, 14 de novembro', exact: true });
    await expect(titulo).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    const medir = async (alvo: Locator) => (await alvo.boundingBox()) ?? { x: NaN, y: NaN, width: NaN, height: NaN };
    const t = await medir(titulo);
    const q = await medir(interrogacao(page));
    const citacao = await medir(page.locator('[class*="citacao"]').first());
    expect(citacao.x - (t.x + t.width)).toBeCloseTo(41, 0); // onde estava antes do "?"
    expect(q.x).toBeGreaterThanOrEqual(t.x + t.width + 6); // fora do anel de foco do título
    expect(q.x + q.width + 2).toBeLessThanOrEqual(citacao.x); // 2 da sombra
    expect(q.y + q.height / 2).toBeCloseTo(t.y + t.height / 2, 0);
  });
}

test('o Hoje sem plano não tem "?"', async ({ page }) => {
  await page.goto('/exemplo-vazio.html');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await expect(interrogacao(page)).toHaveCount(0);
});

test('com o Ficou de ontem aberto, o foco fica na janela, e não no "?"', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?ficou');
  await expect(page.getByRole('dialog', { name: 'Ficou de ontem' })).toBeVisible();
  await expect.poll(() => page.evaluate(() => document.activeElement?.closest('[role="dialog"]') !== null)).toBe(true);
  await expect(page.locator('[aria-label="O que dá para fazer aqui"]')).toHaveCount(1);
});

// Plano 11, tarefa 4: as palavras com explicação.
const explicacao = (page: Page, nome: string) => page.getByRole('dialog', { name: nome, exact: true });
const ficouDeOntem = (page: Page) => page.getByRole('dialog', { name: 'Ficou de ontem', exact: true });
const focoNaJanela = (page: Page) => page.evaluate(() => document.activeElement?.closest('.mantine-Modal-content') != null);

test('o título do "Ficou de ontem" explica o nome, o foco inicial continua no X e o Esc não fecha a janela junto', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' }); // a janela sobe enquanto aparece
  await page.goto('/exemplo-hoje.html?ficou');
  const janela = ficouDeOntem(page);
  await expect(janela.locator('[data-tipo="info"][role="status"]')).toBeVisible();
  await expect(janela.getByRole('heading', { name: 'Ficou de ontem', exact: true })).toBeVisible();
  await expect(janela.locator('.mantine-Modal-close')).toBeFocused();
  await page.waitForTimeout(700); // mais que os 500 ms de abrir
  await expect(page.getByRole('dialog')).toHaveCount(1);

  const p = janela.getByRole('heading').getByRole('button', { name: 'Ficou de ontem', exact: true });
  const c = page.getByRole('dialog').filter({ hasText: 'Tarefas que você não concluiu nos dias anteriores.' }).last();
  for (const abrir of [() => p.hover(), () => p.click()]) {
    await abrir();
    await expect(p).toHaveAttribute('aria-expanded', 'true');
    await expect(c.getByRole('button', { name: 'fila', exact: true })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(p).toHaveAttribute('aria-expanded', 'false');
    await expect(janela).toBeVisible();
  }
  await expect(p).toBeFocused();
  expect(await chamadas(page)).not.toContain('resolver_ficou_de_ontem');
});

test('virando a meia-noite com o painel do "?" aberto, o "Ficou de ontem" o fecha e fica com o foco', async ({ page }) => {
  await page.clock.install({ time: new Date(2027, 0, 11, 23, 59, 50) });
  await page.goto('/exemplo-hoje.html');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
  await interrogacao(page).click();
  await painel(page).getByRole('button', { name: 'bloco', exact: true }).click(); // e uma palavra aberta dentro dele
  await page.clock.runFor(1000);
  await expect(explicacao(page, 'bloco')).toBeVisible();

  await page.evaluate(() => (window as unknown as { __iaDesfaz: () => void }).__iaDesfaz());
  await page.clock.runFor(15_000); // o dia virou
  await expect(ficouDeOntem(page)).toBeVisible();
  await page.clock.runFor(1000);
  await expect(page.getByRole('dialog')).toHaveCount(1);
  expect(await focoNaJanela(page)).toBe(true);
  for (let i = 0; i < 5; i++) {
    await page.keyboard.press('Tab');
    expect(await focoNaJanela(page)).toBe(true);
  }
  // nada ficou na frente: o Esc já é da janela
  await page.keyboard.press('Escape');
  await page.clock.runFor(1000);
  expect(await chamadas(page)).toContain('resolver_ficou_de_ontem');
});

// Plano 12, tarefa 7: o botão de anotar em cada tarefa e as questões no bloco de Revisão. `?pendencias=revisao`:
// a Noite é de Revisão, com 12 que já podem voltar, 3 respondidas hoje e uma anotada hoje (pendencias-exemplo).
test.describe('questão errada no Hoje', () => {
  const LONGA = 'Porcentagem aplicada a descontos sucessivos, juros compostos, lucro sobre o custo e variação de preços no mês de outubro';
  const questoes = (page: Page) => page.locator('[data-questoes]');
  const abertas = (page: Page) => questoes(page).locator('[data-lista="abertas"] > li');
  const respondidas = (page: Page) => questoes(page).locator('[data-lista="respondidas"] > li');
  const linha = (page: Page, nome: string) => questoes(page).locator('li').filter({ has: page.getByText(nome, { exact: true }) });
  const circulo = (page: Page, nome: string) => linha(page, nome).getByRole('checkbox');
  const errei = (page: Page, nome: string) => questoes(page).getByRole('button', { name: `Errei de novo: ${nome}`, exact: true });
  const toggle = (page: Page) => questoes(page).getByRole('button', { name: /respondidas? hoje$/ });
  const nomes = (lista: Locator) => lista.evaluateAll((ls) => ls.map((l) => l.querySelector('[data-texto]')?.textContent));
  const aviso = (page: Page) => page.locator('[role="status"][aria-live="polite"]');
  const anotar = (page: Page, assunto: string) => page.getByRole('button', { name: `Anotar questão errada em ${assunto}`, exact: true });
  const marcadas = (page: Page) => page.evaluate(() => (window as unknown as { __chamadas: { cmd: string; args: Record<string, unknown> }[] }).__chamadas.filter((x) => x.cmd === 'marcar_lembrete').map((x) => x.args));
  const ia = (page: Page, gancho: '__iaApagaLembrete' | '__iaMoveQuestoes' | '__iaMoveTarefa' | '__iaTiraTarefa', n: number) => page.evaluate(([g, x]) => (window as unknown as Record<string, (x: number) => void>)[g as string](x as number), [gancho, n] as const);
  const corpo = (page: Page) => page.evaluate(() => document.activeElement === document.body);

  /** Às 9h de segunda, 11 de janeiro, já sem o aviso do dia. */
  async function abrir(page: Page, consulta = 'pendencias=revisao') {
    await page.clock.install({ time: new Date(2027, 0, 11, 9) });
    await page.goto(`/exemplo-hoje.html?${consulta}`);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
    await expect(anotar(page, 'Leitura livre')).toBeVisible();
    await page.clock.runFor(9000);
    await expect(aviso(page)).toBeEmpty();
  }

  test('cada tarefa tem o botão de anotar, ao lado da caixa; a atividade fixa não; clicar abre a janela e não marca', async ({ page }) => {
    await abrir(page);
    await expect(page.getByRole('button', { name: /^Anotar questão errada/ })).toHaveCount(3);
    await expect(anotar(page, 'Razão e proporção')).toBeVisible(); // também na concluída
    await expect(page.getByRole('region', { name: 'Noite, Revisão' }).getByRole('button', { name: /^Anotar/ })).toHaveCount(0);
    const botao = anotar(page, 'Porcentagem');
    // fora do rótulo da caixa, e à direita da matéria
    expect(await botao.evaluate((b) => b.closest('label') === null && b.previousElementSibling?.textContent)).toBe('Matemática');
    await botao.click();
    const janela = page.getByRole('dialog', { name: 'Novo lembrete' });
    await expect(janela.getByRole('button', { name: 'Refazer questão' })).toHaveAttribute('aria-pressed', 'true');
    await expect(janela.getByRole('combobox', { name: 'Matéria' })).toHaveValue('Matemática');
    await page.keyboard.press('Escape');
    await expect(janela).toBeHidden();
    await expect(botao).toBeFocused();
    await expect(caixa(page, 'Porcentagem')).not.toBeChecked();
    expect(await chamadas(page)).not.toContain('marcar_feita');
  });

  test('a etiqueta diz "Noite · Revisão", e "· agora" no bloco em andamento', async ({ page }) => {
    await abrir(page);
    await expect(page.getByRole('region', { name: 'Noite, Revisão', exact: true })).toContainText('Noite · Revisão');
    await expect(page.getByRole('region', { name: 'Noite, Revisão', exact: true })).not.toContainText('agora');
    await page.goto('/exemplo-hoje.html?pendencias=revisao&agora=Noite');
    await expect(page.getByRole('region', { name: 'Noite, Revisão, agora', exact: true })).toContainText('Noite · Revisão · agora');
  });

  test('5 linhas na ordem do núcleo, "mais 7 em Pendências" leva à página, e as respondidas vêm fechadas', async ({ page }) => {
    await abrir(page);
    await expect(page.getByRole('region', { name: 'Noite, Revisão' }).locator('[data-questoes]')).toHaveCount(1);
    await expect(questoes(page)).toHaveCount(1); // a lista é uma só, com dois blocos de Revisão
    expect(await nomes(abertas(page))).toEqual(['Questão 12, razão e proporção', 'Questão 31, estequiometria', 'Questão 7, simulado ENEM 2009', 'Questão 40, juros compostos', 'Questão 2, cinética']);
    await expect(linha(page, 'Questão 12, razão e proporção')).toContainText('PDF, página 4');
    await expect(linha(page, 'Questão 12, razão e proporção')).toContainText('Matemática');
    await expect(toggle(page)).toHaveText('3 respondidas hoje');
    await expect(toggle(page)).toHaveAttribute('aria-expanded', 'false');
    await expect(respondidas(page)).toHaveCount(0);
    await toggle(page).click();
    expect(await nomes(respondidas(page))).toEqual(['Questão 55, ondas', 'Questão 3, logaritmo', 'Questão 8, soluções']);
    await expect(linha(page, 'Questão 55, ondas')).toContainText('errei de novo · lista 2');
    await expect(linha(page, 'Questão 8, soluções')).toContainText('refeita · apostila');
    await expect(linha(page, 'Questão 3, logaritmo').locator('[data-texto]')).toHaveCSS('text-decoration-line', 'line-through');
    await expect(respondidas(page).getByRole('button')).toHaveCount(0);
    await questoes(page).getByRole('button', { name: 'mais 7 em Pendências' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Pendências' })).toBeFocused();
  });

  test('desmarcar uma respondida a devolve à lista, e o foco vai com ela', async ({ page }) => {
    await abrir(page);
    await toggle(page).click();
    await circulo(page, 'Questão 55, ondas').click();
    await expect(toggle(page)).toHaveText('2 respondidas hoje');
    expect((await argumentos(page, 'desmarcar_lembrete'))).toMatchObject({ id: 9, vez: '2027-01-11' });
    await expect(aviso(page)).toContainText('Desmarcada: Questão 55, ondas');
    // voltou para o terceiro lugar, e o "mais" conta a que saiu das cinco
    expect((await nomes(abertas(page)))[2]).toBe('Questão 55, ondas');
    await expect(questoes(page).getByRole('button', { name: 'mais 8 em Pendências' })).toBeVisible();
    await expect(circulo(page, 'Questão 55, ondas')).toBeFocused();
  });

  test('o texto não marca; o círculo e o Errei de novo agem com a vez da linha, e o foco vai para a próxima', async ({ page }) => {
    await abrir(page);
    await page.getByText('Questão 12, razão e proporção', { exact: true }).click();
    await page.getByText('PDF, página 4', { exact: true }).click();
    expect(await marcadas(page)).toEqual([]);
    await circulo(page, 'Questão 31, estequiometria').click();
    await expect(linha(page, 'Questão 31, estequiometria')).toHaveCount(0);
    expect(await marcadas(page)).toMatchObject([{ id: 18, vez: '2027-01-11', errou: false }]);
    await expect(aviso(page)).toContainText('Feita: Questão 31, estequiometria');
    await expect(circulo(page, 'Questão 7, simulado ENEM 2009')).toBeFocused();
    await expect(abertas(page)).toHaveCount(5); // a próxima entrou
    await expect(toggle(page)).toHaveText('4 respondidas hoje');
    await page.clock.runFor(1000);
    await errei(page, 'Questão 2, cinética').click(); // a quarta agora
    await expect(linha(page, 'Questão 2, cinética')).toHaveCount(0);
    expect((await marcadas(page)).at(-1)).toMatchObject({ id: 27, errou: true });
    await expect(aviso(page)).toContainText('Volta na semana seguinte: Questão 2, cinética');
    await expect(circulo(page, 'Questão 101')).toBeFocused();
    // a quinta, com mais por vir: a que entra no lugar dela é a próxima
    await page.clock.runFor(1000);
    await circulo(page, 'Questão 102').click();
    await expect(circulo(page, 'Questão 103')).toBeFocused();
  });

  test('marcada a última da lista, o foco vai para as respondidas; o Desfazer do aviso a traz de volta, com o foco nela', async ({ page }) => {
    await abrir(page, 'pendencias=revisaoCurta');
    await expect(abertas(page)).toHaveCount(2);
    await expect(questoes(page).getByRole('button', { name: /em Pendências$/ })).toHaveCount(0);
    await expect(toggle(page)).toHaveCount(0);
    await errei(page, 'Questão 31, estequiometria').click();
    await expect(toggle(page)).toHaveText('1 respondida hoje');
    await expect(toggle(page)).toBeFocused();
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(toggle(page)).toHaveCount(0);
    await expect(circulo(page, 'Questão 31, estequiometria')).toBeFocused();
  });

  test('o Desfazer do aviso com o mouse não esquece a linha: o foco continua na próxima questão', async ({ page }) => {
    await abrir(page);
    await errei(page, 'Questão 12, razão e proporção').click();
    await expect(circulo(page, 'Questão 31, estequiometria')).toBeFocused();
    await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
    await expect(linha(page, 'Questão 12, razão e proporção')).toHaveCount(1);
    await expect(circulo(page, 'Questão 31, estequiometria')).toBeFocused();
  });

  test('o bloco inteiro funciona só com o teclado', async ({ page }) => {
    await abrir(page);
    await circulo(page, 'Questão 12, razão e proporção').focus();
    await page.keyboard.press('Space');
    await expect(circulo(page, 'Questão 31, estequiometria')).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(errei(page, 'Questão 31, estequiometria')).toBeFocused();
    await page.clock.runFor(1000);
    await page.keyboard.press('Enter');
    await expect(circulo(page, 'Questão 7, simulado ENEM 2009')).toBeFocused();
    // das cinco, o Tab passa por círculo e Errei de novo, pelo "mais" e chega às respondidas
    for (let i = 0; i < 11; i++) await page.keyboard.press('Tab');
    await expect(toggle(page)).toBeFocused();
    await page.keyboard.press('Enter');
    await page.keyboard.press('Tab');
    await expect(circulo(page, 'Questão 12, razão e proporção')).toBeFocused();
    await page.clock.runFor(1000);
    await page.keyboard.press('Space');
    await expect(toggle(page)).toHaveText('4 respondidas hoje');
    await expect(circulo(page, 'Questão 12, razão e proporção')).toBeFocused();
  });

  test('o que some noutro lugar, com o foco nele, passa o foco à próxima; depois de um clique fora, não', async ({ page }) => {
    await abrir(page);
    await circulo(page, 'Questão 31, estequiometria').focus();
    await ia(page, '__iaApagaLembrete', 18);
    await page.clock.runFor(61_000);
    await expect(linha(page, 'Questão 31, estequiometria')).toHaveCount(0);
    await expect(circulo(page, 'Questão 7, simulado ENEM 2009')).toBeFocused();
    await page.mouse.click(1300, 500); // em nada
    await ia(page, '__iaApagaLembrete', 44);
    await page.clock.runFor(61_000);
    await expect(linha(page, 'Questão 7, simulado ENEM 2009')).toHaveCount(0);
    expect(await corpo(page)).toBe(true);
  });

  test('com o bloco em andamento mudando, a lista vai para ele aberta como estava, com o foco na questão', async ({ page }) => {
    await abrir(page);
    await toggle(page).click();
    await circulo(page, 'Questão 3, logaritmo').focus();
    await ia(page, '__iaMoveQuestoes', 3);
    await expect(page.getByRole('region', { name: 'Madrugada, Revisão' }).locator('[data-questoes]')).toHaveCount(1);
    await expect(questoes(page)).toHaveCount(1);
    await expect(respondidas(page)).toHaveCount(3);
    await expect(circulo(page, 'Questão 3, logaritmo')).toBeFocused();
  });

  test('à meia-noite, as respondidas e a errada de novo saem do bloco, e o foco vai à última questão', async ({ page }) => {
    await abrir(page);
    await toggle(page).click();
    await circulo(page, 'Questão 55, ondas').focus(); // errada de novo na segunda: só volta na segunda que vem
    await page.clock.fastForward('15:01:00');
    await page.clock.runFor(1000);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Terça, 12 de janeiro');
    await expect(toggle(page)).toHaveCount(0);
    await expect(linha(page, 'Questão 55, ondas')).toHaveCount(0);
    await expect(abertas(page)).toHaveCount(5);
    await expect(questoes(page).getByRole('button', { name: 'mais 7 em Pendências' })).toBeVisible();
    await expect(circulo(page, 'Questão 2, cinética')).toBeFocused();
  });

  test('à meia-noite sem Revisão no dia seguinte, a lista sai e o foco vai ao título', async ({ page }) => {
    await abrir(page, 'pendencias=revisao&soSegunda');
    await circulo(page, 'Questão 31, estequiometria').focus();
    await page.clock.fastForward('15:01:00');
    await page.clock.runFor(1000);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Terça, 12 de janeiro');
    await expect(questoes(page)).toHaveCount(0);
    await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
  });

  test('desmarcada a respondida que não cabe nas cinco, o foco vai à respondida seguinte', async ({ page }) => {
    await abrir(page);
    await toggle(page).click();
    await circulo(page, 'Questão 3, logaritmo').click(); // a sexta mais antiga
    await expect(toggle(page)).toHaveText('2 respondidas hoje');
    await expect(linha(page, 'Questão 3, logaritmo')).toHaveCount(0);
    await expect(questoes(page).getByRole('button', { name: 'mais 8 em Pendências' })).toBeVisible();
    await expect(circulo(page, 'Questão 8, soluções')).toBeFocused();
  });

  test('o círculo da respondida diz o resultado; o da aberta, não', async ({ page }) => {
    await abrir(page);
    await toggle(page).click();
    await expect(circulo(page, 'Questão 55, ondas')).toHaveAccessibleName('Questão 55, ondas, errei de novo, Física');
    await expect(circulo(page, 'Questão 3, logaritmo')).toHaveAccessibleName('Questão 3, logaritmo, refeita, Matemática');
    await expect(circulo(page, 'Questão 31, estequiometria')).toHaveAccessibleName('Questão 31, estequiometria, Química');
  });

  test('com a janela do marcador aberta, o toast do arrasto espera; fechada, volta com o Desfazer', async ({ page }) => {
    await page.clock.install({ time: new Date(2027, 0, 11, 9) });
    await page.goto('/exemplo-hoje.html?pendencias=revisao&arrasto');
    await expect(aviso(page)).toContainText('Porcentagem foi para Tarde');
    await anotar(page, 'Leitura livre').click();
    await expect(page.getByRole('dialog', { name: 'Novo lembrete' })).toBeVisible();
    await expect(aviso(page)).toBeEmpty();
    await page.clock.runFor(9000); // o prazo dele não corre escondido
    await page.keyboard.press('Escape');
    await expect(aviso(page)).toContainText('Porcentagem foi para Tarde');
    await expect(aviso(page).getByRole('button', { name: 'Desfazer' })).toBeVisible();
  });

  test('a gravação lenta que termina com a janela aberta só avisa depois que ela fecha', async ({ page }) => {
    await abrir(page, 'pendencias=revisao&lento');
    await caixa(page, 'Porcentagem').click();
    await anotar(page, 'Leitura livre').click();
    await expect(page.getByRole('dialog', { name: 'Novo lembrete' })).toBeVisible();
    await page.clock.runFor(2000);
    await expect(aviso(page)).toBeEmpty();
    await page.keyboard.press('Escape');
    await expect(aviso(page)).toContainText('Feita: Porcentagem');
    await expect(aviso(page).getByRole('button', { name: 'Desfazer' })).toBeVisible();
  });

  for (const [caso, gancho] of [['a tarefa muda de bloco', '__iaMoveTarefa'], ['a tarefa sai do dia', '__iaTiraTarefa']] as const)
    test(`com a janela do marcador aberta, ${caso}: ao fechar, o foco não cai no vazio`, async ({ page }) => {
      await abrir(page);
      await anotar(page, 'Porcentagem').focus();
      await page.keyboard.press('Enter');
      const janela = page.getByRole('dialog', { name: 'Novo lembrete' });
      await expect(janela).toBeVisible();
      await ia(page, gancho, 2);
      await page.clock.runFor(61_000);
      await page.keyboard.press('Escape');
      await expect(janela).toBeHidden();
      if (gancho === '__iaMoveTarefa') await expect(page.getByRole('region', { name: 'Tarde' }).getByRole('button', { name: 'Anotar questão errada em Porcentagem' })).toBeFocused();
      else await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
    });

  test('em 1280×720, o texto de 120 letras com matéria de 24 é cortado, o nome continua legível e os botões cabem', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await abrir(page, 'pendencias=revisaoLonga&longo');
    const atual = page.locator('[data-estado="atual"]');
    await expect(atual).toContainText('Matemática e Raciocínios');
    /** Dentro da linha, sem passar da borda dela. */
    const cabe = async (dentro: Locator, fora: Locator) => {
      const [d, f] = [await dentro.boundingBox(), await fora.boundingBox()];
      if (!d || !f) throw new Error('fora da tela');
      expect(d.x).toBeGreaterThanOrEqual(f.x);
      expect(d.x + d.width).toBeLessThanOrEqual(f.x + f.width);
      expect(d.width).toBeGreaterThanOrEqual(24);
    };
    const cortado = (texto: Locator) => texto.evaluate((e) => e.scrollWidth > e.clientWidth);
    await cabe(anotar(page, LONGA), atual);
    const nome = atual.getByText(LONGA, { exact: true });
    await expect(nome).toHaveAttribute('title', LONGA);
    expect(await cortado(nome)).toBe(true);
    expect((await nome.boundingBox())?.width).toBeGreaterThan(150);

    const questao = abertas(page).first();
    await cabe(questao.getByRole('button', { name: /^Errei de novo/ }), questao);
    for (const texto of [questao.locator('[data-texto]'), questao.locator('[data-detalhe]')]) {
      expect(await cortado(texto)).toBe(true);
      await expect(texto).toHaveAttribute('title', (await texto.textContent()) ?? '');
    }
    expect((await questao.locator('[data-texto]').boundingBox())?.width).toBeGreaterThan(150);
  });

  test('o "?" do Hoje tem o item da questão no lugar do Dia dourado, que passa ao do Calendário', async ({ page }) => {
    await abrir(page);
    const interrogacao = page.getByRole('button', { name: 'O que dá para fazer aqui' });
    const painel = page.getByRole('dialog', { name: 'O que dá para fazer aqui' });
    await interrogacao.click();
    await expect(painel.getByRole('listitem')).toHaveCount(5);
    await expect(painel.getByRole('listitem').last()).toHaveText('Errou uma questão? Clique no marcador da tarefa. Ela volta na Revisão da semana seguinte.');
    await expect(painel).not.toContainText('Dia dourado');
    await page.keyboard.press('Escape');
    await menu(page, 'Calendário');
    await interrogacao.click();
    await expect(painel.getByRole('listitem')).toHaveCount(5);
    await expect(painel.getByRole('listitem').last()).toHaveText('Dia dourado, no Mês: você concluiu tudo naquele dia.');
  });
});

// Plano 13, tarefa 3: os assuntos para revisar dentro do bloco. `?pendencias=assuntos`: no bloco da Manhã, quatro de
// Física (2 à vista); `misto`: no de Revisão, com duas questões (pendencias-exemplo).
test.describe('revisão de assuntos no Hoje', () => {
  const grupo = (page: Page) => page.getByRole('group', { name: 'Para revisar' });
  const abertas = (page: Page) => grupo(page).locator('[data-lista="abertas"] > li');
  const respondidas = (page: Page) => grupo(page).locator('[data-lista="respondidas"] > li');
  const circulo = (page: Page, nome: string) => grupo(page).getByRole('checkbox', { name: new RegExp(`^${nome},`) });
  const rever = (page: Page, nome: string) => grupo(page).getByRole('button', { name: `Rever de novo: ${nome}`, exact: true });
  const naoPrecisa = (page: Page, nome: string) => grupo(page).getByRole('button', { name: `Não precisa: ${nome}`, exact: true });
  const toggle = (page: Page) => grupo(page).getByRole('button', { name: /respondidas? hoje/ });
  const questoes = (page: Page) => page.locator('[data-questoes]');
  const nomes = (lista: Locator) => lista.evaluateAll((ls) => ls.map((l) => l.querySelector('[data-texto]')?.textContent));
  const aviso = (page: Page) => page.locator('[role="status"][aria-live="polite"]');
  const ia = (page: Page, gancho: '__iaMoveRevisoes' | '__iaApagaRevisao', n: number) => page.evaluate(([g, x]) => (window as unknown as Record<string, (x: number) => void>)[g as string](x as number), [gancho, n] as const);

  async function abrir(page: Page, consulta = 'pendencias=assuntos') {
    await page.clock.install({ time: new Date(2027, 0, 11, 9) });
    await page.goto(`/exemplo-hoje.html?${consulta}`);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
    await expect(page.getByRole('button', { name: 'Anotar questão errada em Leitura livre' })).toBeVisible();
    await page.clock.runFor(9000);
    await expect(aviso(page)).toBeEmpty();
  }

  test('o título, as linhas no bloco da matéria com o detalhe de cada uma, sem a pílula', async ({ page }) => {
    await abrir(page);
    await expect(page.getByRole('region', { name: 'Manhã, agora' }).getByRole('group', { name: 'Para revisar' })).toHaveCount(1);
    await expect(grupo(page)).toHaveCount(1);
    await expect(grupo(page)).toContainText('Para revisar');
    expect(await nomes(abertas(page))).toEqual(['Capacidade térmica', 'Calorimetria']);
    await expect(abertas(page).nth(0).locator('[data-detalhe]')).toHaveText('rever de novo · vista há 14 dias');
    await expect(abertas(page).nth(1).locator('[data-detalhe]')).toHaveText('vista ontem');
    await expect(circulo(page, 'Calorimetria')).toBeVisible();
    await expect(rever(page, 'Calorimetria')).toHaveText('Rever de novo');
    await expect(naoPrecisa(page, 'Calorimetria')).toBeVisible();
    await expect(grupo(page)).not.toContainText('Física');
    await expect(toggle(page)).toHaveCount(0);
  });

  test('no bloco de Revisão cada linha tem a pílula da matéria, depois das questões', async ({ page }) => {
    await abrir(page, 'pendencias=misto');
    const noite = page.getByRole('region', { name: 'Noite, Revisão' });
    await expect(noite.getByRole('group')).toHaveCount(2);
    await expect(noite.getByRole('group').nth(0)).toHaveAccessibleName('Questões para refazer');
    await expect(noite.getByRole('group').nth(1)).toHaveAccessibleName('Para revisar');
    await expect(abertas(page).nth(0)).toContainText('Física');
    await expect(abertas(page).nth(1)).toContainText('Química');
    await expect(abertas(page).nth(2)).toContainText('vista há 30 dias');
  });

  for (const [acao, agir, resposta, texto] of [
    ['o círculo', (p: Page) => circulo(p, 'Calorimetria').click(), 'Revisou', 'Revisada: Calorimetria'],
    ['"Rever de novo"', (p: Page) => rever(p, 'Calorimetria').click(), 'VaiRever', 'Volta na semana seguinte: Calorimetria'],
    ['o ✕', (p: Page) => naoPrecisa(p, 'Calorimetria').click(), 'Dispensou', 'Revisão dispensada: Calorimetria'],
  ] as const)
    test(`${acao} responde, avisa, a próxima entra; o Desfazer a traz de volta`, async ({ page }) => {
      await abrir(page);
      await agir(page);
      await expect(aviso(page)).toContainText(texto);
      expect(await argumentos(page, 'responder_revisao')).toMatchObject({ assunto: 202, resposta, visto: '2027-01-11', agora: expect.stringMatching(/^2027-01-11T09:00/) });
      expect(await nomes(abertas(page))).toEqual(['Capacidade térmica', 'Dilatação linear']);
      await expect(toggle(page)).toHaveText('1 respondida hoje');
      await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
      await expect(toggle(page)).toHaveCount(0);
      expect(await nomes(abertas(page))).toEqual(['Capacidade térmica', 'Calorimetria']);
      expect(await chamadas(page)).toContain('desfazer');
    });

  test('com a meia-noite entre a leitura e o clique, a resposta leva o dia da lista na tela', async ({ page }) => {
    await abrir(page);
    await page.clock.pauseAt(new Date(2027, 0, 11, 23, 59, 59, 900));
    await page.clock.setSystemTime(new Date(2027, 0, 12, 0, 0, 0, 200));
    await circulo(page, 'Calorimetria').click();
    await expect.poll(() => argumentos(page, 'responder_revisao')).toMatchObject({ assunto: 202, visto: '2027-01-11', agora: expect.stringMatching(/^2027-01-12T00:00/) });
  });

  test('se o dia vira e só a leitura das pendências falha, a resposta leva o dia da lista, que é o de ontem', async ({ page }) => {
    await abrir(page);
    await page.evaluate(() => void ((window as unknown as { __lembretesFalham: boolean }).__lembretesFalham = true));
    await page.clock.fastForward('15:01:00');
    await page.clock.runFor(1000);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Terça, 12 de janeiro');
    await circulo(page, 'Calorimetria').click();
    await expect.poll(() => argumentos(page, 'responder_revisao')).toMatchObject({ assunto: 202, visto: '2027-01-11' });
  });

  test('o segundo clique de um clique duplo no ✕ não dispensa a linha que entrou no lugar', async ({ page }) => {
    await abrir(page);
    await naoPrecisa(page, 'Capacidade térmica').hover();
    await page.mouse.down();
    await page.mouse.up();
    await expect(abertas(page).first()).toContainText('Calorimetria');
    await page.mouse.down({ clickCount: 2 });
    await page.mouse.up({ clickCount: 2 });
    await page.clock.runFor(1000);
    await expect(toggle(page)).toHaveText('1 respondida hoje');
    expect((await chamadas(page)).filter((c) => c === 'responder_revisao')).toHaveLength(1);
  });

  test('a revisão que mudou por fora é recusada com aviso, e a lista é relida', async ({ page }) => {
    await abrir(page);
    await ia(page, '__iaApagaRevisao', 202);
    await circulo(page, 'Calorimetria').click();
    await expect(aviso(page)).toContainText('Esta revisão mudou depois');
    await expect(circulo(page, 'Calorimetria')).toHaveCount(0);
    expect(await nomes(abertas(page))).toEqual(['Capacidade térmica', 'Dilatação linear']);
  });

  test('as respondidas vêm fechadas; abertas, riscadas e com o resultado; desmarcar devolve', async ({ page }) => {
    await abrir(page);
    await circulo(page, 'Capacidade térmica').click();
    await expect(toggle(page)).toHaveText('1 respondida hoje');
    await page.clock.runFor(1000);
    await rever(page, 'Calorimetria').click();
    await expect(toggle(page)).toHaveText('2 respondidas hoje');
    await page.clock.runFor(1000);
    await naoPrecisa(page, 'Dilatação linear').click();
    await expect(toggle(page)).toHaveText('3 respondidas hoje');
    await expect(toggle(page)).toHaveAttribute('aria-expanded', 'false');
    await expect(respondidas(page)).toHaveCount(0);
    await toggle(page).click();
    await expect(respondidas(page).locator('[data-detalhe]')).toHaveText(['revisada · vista há 14 dias', 'vai rever · vista ontem', 'dispensada · vista há 7 dias']);
    await expect(respondidas(page).locator('[data-texto]').first()).toHaveCSS('text-decoration-line', 'line-through');
    await expect(respondidas(page).getByRole('button')).toHaveCount(0);
    await circulo(page, 'Calorimetria').click();
    await expect(toggle(page)).toHaveText('2 respondidas hoje');
    expect(await argumentos(page, 'desmarcar_revisao')).toMatchObject({ assunto: 202, dia: '2027-01-11' });
    await expect(aviso(page)).toContainText('Desmarcada: Calorimetria');
    expect(await nomes(abertas(page))).toContain('Calorimetria');
    await expect(circulo(page, 'Calorimetria')).toBeFocused();
  });

  test('com questões e assuntos no bloco, cada "respondidas hoje" diz de quais é', async ({ page }) => {
    await abrir(page, 'pendencias=mistoCheio');
    const noite = page.getByRole('region', { name: 'Noite, Revisão' });
    await expect(noite.getByRole('button', { name: '3 respondidas hoje, questões', exact: true })).toHaveText('3 respondidas hoje');
    const deRevisao = noite.getByRole('button', { name: '2 respondidas hoje, revisões', exact: true });
    await expect(deRevisao).toHaveText('2 respondidas hoje');
    // cada um abre a sua
    await deRevisao.click();
    await expect(respondidas(page)).toHaveCount(2);
    await expect(questoes(page).locator('[data-lista="respondidas"]')).toHaveCount(0);
  });

  test('sem sugestão nem resposta, nenhum título', async ({ page }) => {
    await abrir(page, 'pendencias=revisao');
    await expect(questoes(page)).toHaveCount(1);
    await expect(page.getByText('Para revisar')).toHaveCount(0);
  });

  test('só com o teclado: responder leva à próxima linha e, sem ela, a "respondidas hoje"', async ({ page }) => {
    await abrir(page, 'pendencias=assuntosCurto');
    await circulo(page, 'Dilatação linear').focus();
    await page.keyboard.press('Tab');
    await expect(rever(page, 'Dilatação linear')).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(naoPrecisa(page, 'Dilatação linear')).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(circulo(page, 'Escalas termométricas')).toBeFocused();
    await page.clock.runFor(1000);
    await page.keyboard.press('Space');
    await expect(toggle(page)).toBeFocused();
    await expect(toggle(page)).toHaveText('2 respondidas hoje');
    await page.keyboard.press('Enter');
    await page.keyboard.press('Tab');
    await expect(circulo(page, 'Dilatação linear')).toBeFocused();
  });

  test('o foco continua quando a lista muda de bloco, aberta como estava', async ({ page }) => {
    await abrir(page);
    await circulo(page, 'Capacidade térmica').click();
    await toggle(page).click();
    await circulo(page, 'Calorimetria').focus();
    await ia(page, '__iaMoveRevisoes', 1);
    await expect(page.getByRole('region', { name: 'Tarde' }).getByRole('group', { name: 'Para revisar' })).toHaveCount(1);
    await expect(grupo(page)).toHaveCount(1);
    await expect(respondidas(page)).toHaveCount(1);
    await expect(circulo(page, 'Calorimetria')).toBeFocused();
  });

  test('o foco não pula de uma lista para a outra', async ({ page }) => {
    await abrir(page, 'pendencias=misto');
    await questoes(page).getByRole('button', { name: 'Errei de novo: Questão 31, estequiometria' }).focus();
    await page.keyboard.press('Tab');
    await expect(circulo(page, 'Dilatação linear')).toBeFocused();
    await page.keyboard.press('Space');
    await expect(circulo(page, 'Soluções')).toBeFocused();
    await questoes(page).getByRole('checkbox', { name: /^Questão 12/ }).focus();
    await page.clock.runFor(1000);
    await page.keyboard.press('Space');
    await expect(questoes(page).getByRole('checkbox', { name: /^Questão 31/ })).toBeFocused();
    await page.clock.runFor(1000);
    await page.keyboard.press('Space');
    await expect(questoes(page).getByRole('button', { name: '2 respondidas hoje, questões' })).toBeFocused();
  });

  test('em 1280×720, o nome de 120 letras é cortado, e os três botões ficam dentro do bloco', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await abrir(page, 'pendencias=assuntosLongo');
    const texto = abertas(page).locator('[data-texto]');
    expect(await texto.evaluate((e) => e.scrollWidth > e.clientWidth)).toBe(true);
    await expect(texto).toHaveAttribute('title', (await texto.textContent()) ?? '');
    expect((await texto.boundingBox())?.width).toBeGreaterThan(150);
    const bloco = await page.getByRole('region', { name: 'Noite, Revisão' }).boundingBox();
    for (const alvo of [abertas(page).getByRole('checkbox'), abertas(page).getByRole('button', { name: /^Rever de novo/ }), abertas(page).getByRole('button', { name: /^Não precisa/ })]) {
      const caixaDele = await alvo.boundingBox();
      if (!bloco || !caixaDele) throw new Error('fora da tela');
      expect(caixaDele.width).toBeGreaterThanOrEqual(24);
      expect(caixaDele.x).toBeGreaterThanOrEqual(bloco.x);
      expect(caixaDele.x + caixaDele.width).toBeLessThanOrEqual(bloco.x + bloco.width);
    }
  });

  test('o "?" do Hoje explica os três botões', async ({ page }) => {
    await abrir(page);
    await page.getByRole('button', { name: 'O que dá para fazer aqui' }).click();
    const itens = page.getByRole('dialog', { name: 'O que dá para fazer aqui' }).getByRole('listitem');
    await expect(itens.filter({ hasText: 'Para revisar' })).toHaveText('Para revisar: o círculo é revisei, Rever de novo traz na semana seguinte e ✕ dispensa desta vez.');
  });
});

test('a falha de leitura dos lembretes aparece no Hoje e no Calendário', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?falha-lembretes');
  const frase = page.getByText('os lembretes não puderam ser lidos');
  await expect(frase).toBeVisible();
  await menu(page, 'Calendário');
  await expect(page.getByRole('heading', { level: 1 })).not.toHaveText(/janeiro|dezembro/);
  await expect(frase).toBeVisible();
});

// Plano 14, tarefa 6: o simulado no Hoje.
const registrar = (page: Page) => page.getByRole('button', { name: /^Registrar simulado/ });
const janelaDeRegistro = (page: Page) => page.getByRole('dialog', { name: 'Registrar simulado', exact: true });
const tituloDaTela = (page: Page) => page.getByRole('heading', { level: 1 });

test('o bloco de Simulado o diz, com o botão; a tarefa arrastada para ele aparece junto', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?bloco-simulado=Manhã');
  const manha = page.getByRole('region', { name: 'Manhã, agora' });
  await expect(manha.getByText('Simulado', { exact: true })).toBeVisible();
  await expect(manha.getByRole('button', { name: 'Registrar simulado do bloco Manhã' })).toHaveText('Registrar simulado');
  await expect(caixa(page, 'Porcentagem')).toBeVisible();
  await expect(registrar(page)).toHaveCount(1);
});

test('dois blocos de Simulado: um botão em cada, com o bloco no nome', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?bloco-simulado=Tarde,Madrugada');
  for (const nome of ['Tarde', 'Madrugada']) await expect(page.getByRole('region', { name: nome }).getByRole('button', { name: `Registrar simulado do bloco ${nome}` })).toBeVisible();
  await expect(registrar(page)).toHaveCount(2);
});

for (const [situacao, frase] of [
  ['Simulado', 'Hoje é dia de simulado.'],
  ['SoSimulados', 'Reta final: hoje é dia de simulados.'],
] as const) {
  test(`${situacao}: o botão junto da frase do dia, uma vez só`, async ({ page }) => {
    await page.goto(`/exemplo-hoje.html?situacao=${situacao}`);
    await expect(page.locator('p').filter({ hasText: frase }).getByRole('button', { name: 'Registrar simulado' })).toBeVisible();
    await expect(registrar(page)).toHaveCount(1);
  });
}

for (const situacao of ['Folga', 'DiaLivre', 'Revisao'] as const) {
  test(`${situacao}: sem botão de registrar simulado`, async ({ page }) => {
    await page.goto(`/exemplo-hoje.html?situacao=${situacao}`);
    await expect(page.getByText(/^Hoje é/)).toBeVisible();
    await expect(registrar(page)).toHaveCount(0);
  });
}

for (const [de, consulta] of [
  ['do bloco', 'bloco-simulado=Tarde'],
  ['da frase do dia', 'situacao=SoSimulados'],
] as const) {
  test(`o botão ${de} abre a página com a janela; voltar pelo menu não a reabre`, async ({ page }) => {
    await page.goto(`/exemplo-hoje.html?simulados=cheio&${consulta}`);
    await registrar(page).click();
    await expect(janelaDeRegistro(page).getByRole('combobox', { name: 'Prova' })).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(janelaDeRegistro(page)).toBeHidden();
    await expect(tituloDaTela(page)).toHaveText('Simulados');
    await expect(tituloDaTela(page)).toBeFocused();
    await menu(page, 'Hoje');
    await expect(registrar(page)).toHaveCount(1);
    await menu(page, 'Simulados');
    await expect(tituloDaTela(page)).toBeFocused();
    await page.waitForTimeout(300);
    await expect(page.getByRole('dialog')).toHaveCount(0);
  });
}

test('sem categoria, o botão abre só a página, com o quadro', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?bloco-simulado=Tarde');
  await registrar(page).click();
  await expect(page.getByRole('heading', { name: 'Nenhuma categoria de simulado' })).toBeVisible();
  await expect(tituloDaTela(page)).toBeFocused();
  await page.waitForTimeout(300);
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('o aviso de uma marcação não fica por baixo da janela aberta pelo Hoje', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?simulados=cheio&bloco-simulado=Tarde');
  await caixa(page, 'Porcentagem').check();
  await expect(page.getByRole('status')).toContainText('Feita: Porcentagem');
  await registrar(page).click();
  await expect(janelaDeRegistro(page)).toBeVisible();
  await expect(page.getByText('Feita: Porcentagem')).toHaveCount(0);
});

test('sem categoria, nenhuma janela abre e o aviso da marcação fica, com o Desfazer', async ({ page }) => {
  await page.goto('/exemplo-hoje.html?bloco-simulado=Tarde');
  await caixa(page, 'Porcentagem').check();
  await registrar(page).click();
  await expect(page.getByRole('heading', { name: 'Nenhuma categoria de simulado' })).toBeVisible();
  await expect(page.getByText('Feita: Porcentagem')).toBeVisible();
});

test('o bloco de Simulado não é tarefa: as caixas e o sino ficam iguais', async ({ page }) => {
  const sino = page.getByRole('button', { name: /^Notificações/ });
  const ler = async (consulta: string) => {
    await page.goto(`/exemplo-hoje.html?lembretes=2${consulta}`);
    await expect(sino).toHaveAccessibleName(/para hoje/);
    return [await page.getByRole('checkbox').count(), await sino.getAttribute('aria-label')];
  };
  expect(await ler('&bloco-simulado=Tarde')).toEqual(await ler(''));
});
