import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 2, tarefa 9: o Hoje do banco, com os comandos trocados por um falso (exemplo-hoje.html).
const chamadas = (page: Page) => page.evaluate(() => (window as unknown as { __chamadas: { cmd: string; args: Record<string, unknown> }[] }).__chamadas.map((c) => c.cmd));
const argumentos = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as { __chamadas: { cmd: string; args: Record<string, unknown> }[] }).__chamadas.find((x) => x.cmd === c)?.args ?? {}, cmd);
const caixa = (page: Page, nome: string) => page.getByRole('checkbox', { name: new RegExp(`^${nome}`) });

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
