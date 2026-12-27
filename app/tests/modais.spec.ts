import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 2, tarefa 10: Novo assunto e Colar lista, com os comandos trocados por um falso
// (exemplo-modais.html). `?rascunho` liga o modo rascunho (aoSalvar), que não chama comando.
const chamadas = (page: Page) => page.evaluate(() => (window as unknown as { __chamadas: { cmd: string; args: Record<string, unknown> }[] }).__chamadas);
const salvos = (page: Page) => page.evaluate(() => (window as unknown as { __salvos: unknown[] }).__salvos);

test.describe('Novo assunto', () => {
  test('abre com a matéria da linha, Aula e 1 bloco; nome vazio desabilita Salvar', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await expect(modal).toBeVisible();
    await expect(modal.getByRole('textbox', { name: 'Assunto' })).toBeFocused();
    await expect(modal.getByRole('combobox', { name: 'Matéria' })).toHaveValue('Química');
    await expect(modal.getByRole('button', { name: 'Aula', pressed: true })).toBeVisible();
    for (const tipo of ['Questões', 'Leitura', 'Projeto']) await expect(modal.getByRole('button', { name: tipo, pressed: false })).toBeVisible();
    await expect(modal.getByRole('textbox', { name: 'Quantos blocos' })).toHaveValue('1');
    const salvar = modal.getByRole('button', { name: 'Adicionar assunto' });
    await expect(salvar).toBeDisabled();
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('   ');
    await expect(salvar).toBeDisabled();
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Equilíbrio químico');
    await expect(salvar).toBeEnabled();
  });

  test('modo Hoje: Salvar põe o assunto no fim da fila, uma vez, e fecha', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Equilíbrio químico');
    await modal.getByRole('combobox', { name: 'Matéria' }).click();
    await page.getByRole('option', { name: 'Física' }).click();
    await modal.getByRole('button', { name: 'Questões' }).click();
    await modal.getByRole('textbox', { name: 'Quantos blocos' }).fill('3');
    await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
    await expect(modal).toBeHidden();
    expect(await chamadas(page)).toEqual([{ cmd: 'mudar_fila', args: { mudanca: { Criar: { dados: { nome: 'Equilíbrio químico', materia: 1, tipo: 'Questoes', blocos: 3 }, lugar: 'Fim' } }, agora: expect.any(String) } }]);
  });

  test('modo rascunho: Salvar devolve o assunto e não chama comando', async ({ page }) => {
    await page.goto('/exemplo-modais.html?rascunho');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('  Ondas  ');
    await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
    await expect(modal).toBeHidden();
    expect(await salvos(page)).toEqual([{ materia: 2, nome: 'Ondas', tipo: 'Aula', blocos: 1 }]);
    expect(await chamadas(page)).toEqual([]);
  });

  test('Esc fecha e o foco volta para quem abriu', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    const abrir = page.getByRole('button', { name: 'Abrir Novo assunto' });
    await abrir.click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await expect(modal).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(modal).toBeHidden();
    await expect(abrir).toBeFocused();
    expect(await chamadas(page)).toEqual([]);
  });

  test('o foco fica preso dentro do modal', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    for (let i = 0; i < 12; i++) {
      await page.keyboard.press('Tab');
      expect(await modal.evaluate((m) => m.contains(document.activeElement))).toBe(true);
    }
  });
});

test.describe('modo rascunho esconde o que o rascunho não guarda', () => {
  test('Novo assunto sem Tipo nem Blocos; no modo Hoje eles aparecem', async ({ page }) => {
    await page.goto('/exemplo-modais.html?rascunho');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await expect(modal.getByRole('textbox', { name: 'Assunto' })).toBeVisible();
    await expect(modal.getByRole('button', { name: 'Questões' })).toHaveCount(0);
    await expect(modal.getByRole('textbox', { name: 'Quantos blocos' })).toHaveCount(0);
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    await expect(page.getByRole('dialog', { name: 'Novo assunto' }).getByRole('button', { name: 'Questões' })).toBeVisible();
  });

  test('Colar lista sem Blocos por assunto; no modo Hoje ele aparece', async ({ page }) => {
    await page.goto('/exemplo-modais.html?rascunho');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    await expect(page.getByRole('dialog', { name: 'Colar lista' }).getByRole('textbox', { name: 'Blocos por assunto' })).toHaveCount(0);
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    await expect(page.getByRole('dialog', { name: 'Colar lista' }).getByRole('textbox', { name: 'Blocos por assunto' })).toBeVisible();
  });
});

test.describe('Colar lista', () => {
  const lista = '  Cinemática \n\n   \nDinâmica\nDinâmica\n';

  test('conta só as linhas não vazias; Salvar importa no fim da fila uma vez só', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    const modal = page.getByRole('dialog', { name: 'Colar lista' });
    await expect(modal.getByText('Física')).toBeVisible();
    const importar = modal.getByRole('button', { name: /^Importar/ });
    await expect(importar).toBeDisabled();
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill(lista);
    await expect(modal.getByText('3 assuntos', { exact: true })).toBeVisible();
    await expect(importar).toHaveText('Importar 3 assuntos');
    await importar.click();
    await expect(modal).toBeHidden();
    const gravacoes = (await chamadas(page)).filter((c) => c.cmd === 'mudar_fila');
    expect(gravacoes).toEqual([{ cmd: 'mudar_fila', args: { mudanca: { Importar: { materia: 1, texto: lista, blocos: 1, lugar: 'Fim' } }, agora: expect.any(String) } }]);
  });

  test('Blocos por assunto vai na gravação; vazio, Importar espera', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    const modal = page.getByRole('dialog', { name: 'Colar lista' });
    const importar = modal.getByRole('button', { name: /^Importar/ });
    const blocos = modal.getByRole('textbox', { name: 'Blocos por assunto' });
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill(lista);
    await expect(importar).toBeEnabled();
    await blocos.fill('');
    await expect(importar).toBeDisabled();
    await blocos.fill('3');
    await importar.click();
    await expect(modal).toBeHidden();
    const gravacoes = (await chamadas(page)).filter((c) => c.cmd === 'mudar_fila');
    expect(gravacoes.map((c) => c.args)).toEqual([{ mudanca: { Importar: { materia: 1, texto: lista, blocos: 3, lugar: 'Fim' } }, agora: expect.any(String) }]);
  });

  test('1 linha é "1 assunto"; lista de espaços deixa Importar desabilitado', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    const modal = page.getByRole('dialog', { name: 'Colar lista' });
    const area = modal.getByRole('textbox', { name: 'Lista de assuntos' });
    await area.fill('Só um');
    await expect(modal.getByText('1 assunto', { exact: true })).toBeVisible();
    await area.fill(' \n  \n');
    await expect(modal.getByText('0 assuntos', { exact: true })).toBeVisible();
    await expect(modal.getByRole('button', { name: /^Importar/ })).toBeDisabled();
  });

  test('modo rascunho: devolve as linhas limpas e os blocos, sem gravar', async ({ page }) => {
    await page.goto('/exemplo-modais.html?rascunho');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    const modal = page.getByRole('dialog', { name: 'Colar lista' });
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill(lista);
    await modal.getByRole('button', { name: 'Importar 3 assuntos' }).click();
    await expect(modal).toBeHidden();
    expect(await salvos(page)).toEqual([{ linhas: ['Cinemática', 'Dinâmica', 'Dinâmica'], blocos: 1 }]);
    expect((await chamadas(page)).filter((c) => c.cmd === 'mudar_fila')).toEqual([]);
  });

  test('Esc fecha e o foco volta para quem abriu', async ({ page }) => {
    await page.goto('/exemplo-modais.html');
    const abrir = page.getByRole('button', { name: 'Abrir Colar lista' });
    await abrir.click();
    await expect(page.getByRole('dialog', { name: 'Colar lista' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog', { name: 'Colar lista' })).toBeHidden();
    await expect(abrir).toBeFocused();
  });

  test('linhas_da_lista falha: a mensagem aparece e Importar fica desabilitado', async ({ page }) => {
    await page.goto('/exemplo-modais.html?falha-lista');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    const modal = page.getByRole('dialog', { name: 'Colar lista' });
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill(lista);
    await expect(modal.getByRole('alert')).toHaveText('Não deu para ler a lista. Tente de novo.');
    await expect(modal.getByRole('button', { name: /^Importar/ })).toBeDisabled();
  });

  test('modo rascunho: digitar e clicar em Importar em seguida entrega todas as linhas', async ({ page }) => {
    await page.goto('/exemplo-modais.html?rascunho&lento');
    await page.getByRole('button', { name: 'Abrir Colar lista' }).click();
    const modal = page.getByRole('dialog', { name: 'Colar lista' });
    const area = modal.getByRole('textbox', { name: 'Lista de assuntos' });
    await area.fill('Um\nDois');
    await expect(modal.getByRole('button', { name: 'Importar 2 assuntos' })).toBeEnabled({ timeout: 5000 });
    // a resposta do falso demora; o texto muda e o clique vem antes da resposta nova
    await area.fill('Um\nDois\nTrês');
    await modal.getByRole('button', { name: /^Importar/ }).click({ noWaitAfter: true });
    await expect(modal).toBeHidden();
    expect(await salvos(page)).toEqual([{ linhas: ['Um', 'Dois', 'Três'], blocos: 1 }]);
  });
});

// Plano 5, tarefa 9: as janelas na fila (`?fila`).
test.describe('na fila', () => {
  test.beforeEach(async ({ page }) => {
    await page.clock.setFixedTime(new Date(2027, 0, 9, 8, 0));
    await page.goto('/exemplo-modais.html?fila');
  });

  const pedidos = async (page: Page, cmd: string) => (await chamadas(page)).filter((c) => c.cmd === cmd).map((c) => c.args.mudanca);
  const abrir = async (page: Page, botao: string, nome: string) => {
    await page.getByRole('button', { name: botao }).click();
    return page.getByRole('dialog', { name: nome });
  };
  const editar = (page: Page, linha: string) => abrir(page, `Editar ${linha}`, 'Editar assunto');
  const lugar = (modal: Locator) => modal.getByRole('combobox', { name: /^Onde entra/ });

  test('novo: entra no fim, escolhe "depois de" entre os abertos e grava o que o efeito calculou', async ({ page }) => {
    const modal = await abrir(page, 'Abrir Novo assunto', 'Novo assunto');
    await expect(lugar(modal)).toHaveValue('No fim');
    await lugar(modal).click();
    await expect(page.getByRole('option')).toHaveText(['No fim', 'No começo', 'Depois de Soluções', 'Depois de Gases', 'Depois de Estequiometria']);
    await lugar(modal).fill('gas');
    await page.getByRole('option', { name: 'Depois de Gases' }).click();
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Equilíbrio químico');
    await expect(modal.getByRole('status')).toHaveText('Química termina 1 semana depois (1º set)');
    const criar = { Criar: { dados: { nome: 'Equilíbrio químico', materia: 2, tipo: 'Aula', blocos: 1 }, lugar: { DepoisDe: 3 } } };
    expect((await pedidos(page, 'efeito_na_fila')).at(-1)).toEqual(criar);
    await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
    await expect(modal).toBeHidden();
    expect(await pedidos(page, 'mudar_fila')).toEqual([criar]);
  });

  test('o efeito é pedido uma vez, depois que a pessoa para de digitar', async ({ page }) => {
    const modal = await abrir(page, 'Abrir Novo assunto', 'Novo assunto');
    await modal.getByRole('textbox', { name: 'Assunto' }).pressSequentially('Equilíbrio', { delay: 20 });
    await expect(modal.getByRole('status')).toContainText('1 semana depois');
    expect(await pedidos(page, 'efeito_na_fila')).toHaveLength(1);
  });

  test('a resposta de uma digitação antiga não vale', async ({ page }) => {
    const modal = await abrir(page, 'Abrir Novo assunto', 'Novo assunto');
    const nome = modal.getByRole('textbox', { name: 'Assunto' });
    await nome.fill('devagar');
    await expect.poll(async () => (await pedidos(page, 'efeito_na_fila')).length).toBe(1);
    await nome.fill('rápido');
    await expect(modal.getByRole('status')).toContainText('(1º set)');
    await page.waitForTimeout(1200);
    await expect(modal.getByRole('status')).toContainText('(1º set)');
  });

  test('editar: abre no lugar atual; sem mudar nada, Salvar só fecha', async ({ page }) => {
    const modal = await editar(page, 'Gases');
    await expect(modal.getByRole('textbox', { name: 'Assunto' })).toHaveValue('Gases');
    await expect(lugar(modal)).toHaveValue('Depois de Soluções');
    await expect(modal.getByRole('combobox', { name: 'Matéria' })).toBeEnabled();
    await expect(modal.getByRole('button', { name: 'Apagar assunto' })).toBeEnabled();
    await expect.poll(async () => (await pedidos(page, 'efeito_na_fila')).length).toBe(1);
    await expect(modal.getByRole('status')).toHaveText('');
    await expect(modal.getByRole('alert')).toHaveCount(0);
    await modal.getByRole('button', { name: 'Salvar' }).click();
    await expect(modal).toBeHidden();
    expect(await pedidos(page, 'mudar_fila')).toEqual([{ Editar: { assunto: 3, dados: { nome: 'Gases', materia: 2, tipo: 'Aula', blocos: 1 }, lugar: null } }]);
  });

  test('trocar de matéria vai para o fim e mostra uma frase por matéria, com o vermelho', async ({ page }) => {
    const modal = await editar(page, 'Gases');
    await modal.getByRole('combobox', { name: 'Matéria' }).click();
    await page.getByRole('option', { name: 'Física' }).click();
    await expect(lugar(modal)).toHaveValue('No fim');
    const status = modal.getByRole('status');
    await expect(status.getByText('Química termina 2 dias antes (30 ago)')).toBeVisible();
    await expect(status.getByText('Física termina 1 semana depois (1º set), depois da reta final')).toHaveAttribute('data-vermelha', 'true');
    await expect(modal.getByRole('button', { name: 'Salvar' })).toBeEnabled();
  });

  test('com parte feita: matéria, lugar e apagar desabilitados, com o porquê, e os blocos têm mínimo', async ({ page }) => {
    const modal = await editar(page, 'Soluções');
    await expect(modal.getByRole('combobox', { name: 'Matéria' })).toBeDisabled();
    await expect(lugar(modal)).toBeDisabled();
    await expect(lugar(modal)).toHaveValue('No começo');
    await expect(modal.getByRole('button', { name: 'Apagar assunto' })).toBeDisabled();
    await expect(modal.getByText('Já tem parte feita. Para encerrar, diminua os blocos.')).toBeVisible();
    await expect(modal.getByText('No mínimo 2: a parte 2 já foi feita.')).toBeVisible();
    const blocos = modal.getByRole('textbox', { name: 'Quantos blocos' });
    await blocos.fill('1');
    await expect(modal.getByRole('button', { name: 'Salvar' })).toBeDisabled();
    await blocos.blur();
    await expect(blocos).toHaveValue('2');
    await blocos.fill('12');
    await expect(modal.getByRole('button', { name: 'Salvar' })).toBeEnabled();
  });

  test('concluído: só os blocos para mais, o nome e o tipo', async ({ page }) => {
    const modal = await editar(page, 'Mol e massa molar');
    await expect(modal.getByRole('combobox', { name: 'Matéria' })).toBeDisabled();
    await expect(lugar(modal)).toBeDisabled();
    await expect(modal.getByRole('button', { name: 'Apagar assunto' })).toBeDisabled();
    await expect(modal.getByText('Assunto concluído: não muda de matéria nem de lugar e não pode ser apagado. Os blocos só aumentam.')).toBeVisible();
    await expect(modal.getByRole('textbox', { name: 'Assunto' })).toBeEnabled();
    const blocos = modal.getByRole('textbox', { name: 'Quantos blocos' });
    await blocos.fill('1');
    await blocos.blur();
    await expect(blocos).toHaveValue('2');
  });

  test('apagar pede confirmação na própria janela, com o efeito e o foco em Cancelar', async ({ page }) => {
    const modal = await editar(page, 'Estequiometria');
    await modal.getByRole('button', { name: 'Apagar assunto' }).click();
    await expect(modal.getByRole('button', { name: 'Cancelar' })).toBeFocused();
    await expect(modal.getByRole('button', { name: 'Cancelar' })).toHaveAccessibleDescription('Apagar “Estequiometria”?');
    await expect(modal.getByRole('status')).toHaveText('Química termina 2 dias antes (30 ago)');
    expect(await pedidos(page, 'mudar_fila')).toEqual([]);
    await modal.getByRole('button', { name: 'Cancelar' }).click();
    await expect(modal.getByRole('button', { name: 'Apagar assunto' })).toBeFocused();
    expect(await pedidos(page, 'mudar_fila')).toEqual([]);
    await modal.getByRole('button', { name: 'Apagar assunto' }).click();
    await modal.getByRole('button', { name: 'Apagar', exact: true }).click();
    await expect(modal).toBeHidden();
    expect(await pedidos(page, 'mudar_fila')).toEqual([{ Apagar: { assunto: 4 } }]);
  });

  test('Esc fecha e o foco volta à linha', async ({ page }) => {
    const modal = await editar(page, 'Gases');
    await expect(modal).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(modal).toBeHidden();
    await expect(page.getByRole('button', { name: 'Editar Gases' })).toBeFocused();
    expect(await pedidos(page, 'mudar_fila')).toEqual([]);
  });

  test('importar cronograma: nome limpo na prévia, onde entra, efeito e gravação', async ({ page }) => {
    const modal = await abrir(page, 'Abrir Colar lista', 'Importar cronograma');
    await expect(modal.getByText('Física', { exact: true })).toBeVisible();
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill('Semana 1 — Termologia\n2. Escalas');
    await expect(modal.getByRole('list', { name: 'Prévia' }).getByRole('listitem')).toHaveText(['01Termologia1 bloco', '02Escalas1 bloco']);
    await expect(modal.getByText('2 assuntos encontrados')).toBeVisible();
    await expect(modal.getByRole('status')).toContainText('Física termina em 12 ago');
    await expect(modal.getByRole('status')).toContainText('Dá para desfazer a importação no Histórico.');
    await lugar(modal).click();
    await page.getByRole('option', { name: 'No começo' }).click();
    await modal.getByRole('button', { name: 'Importar 2 assuntos' }).click();
    await expect(modal).toBeHidden();
    expect(await pedidos(page, 'mudar_fila')).toEqual([{ Importar: { materia: 1, texto: 'Semana 1 — Termologia\n2. Escalas', blocos: 1, lugar: 'Comeco' } }]);
  });

  test('ontem sem resposta: diz o porquê, não deixa gravar e leva ao Hoje', async ({ page }) => {
    await page.goto('/exemplo-modais.html?fila&ontem');
    const modal = await abrir(page, 'Abrir Novo assunto', 'Novo assunto');
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
    await expect(modal.getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
    await expect(modal.getByRole('button', { name: 'Adicionar assunto' })).toBeDisabled();
    await modal.getByRole('button', { name: 'Ir para o Hoje' }).click();
    await expect(modal).toBeHidden();
    expect(await salvos(page)).toEqual(['hoje']);
  });
});

// Correção, rodada 1.
test.describe('recusa, gravação em curso e altura', () => {
  test.beforeEach(async ({ page }) => {
    await page.clock.setFixedTime(new Date(2027, 0, 9, 8, 0));
  });
  const ir = (page: Page, consulta = 'fila') => page.goto(`/exemplo-modais.html?${consulta}`);
  const abrir = async (page: Page, botao: string, nome: string) => {
    await page.getByRole('button', { name: botao }).click();
    return page.getByRole('dialog', { name: nome });
  };
  const novo = (page: Page) => abrir(page, 'Abrir Novo assunto', 'Novo assunto');
  const importar = (page: Page) => abrir(page, 'Abrir Colar lista', 'Importar cronograma');
  const gravacoes = async (page: Page) => (await chamadas(page)).filter((c) => c.cmd === 'mudar_fila');
  const altura = async (modal: Locator) => (await modal.boundingBox())?.height;
  const pedidos = async (page: Page) => (await chamadas(page)).filter((c) => c.cmd === 'efeito_na_fila').length;

  for (const [codigo, frase] of [
    ['blocos_abaixo_do_feito', 'Os blocos não podem ficar abaixo da última parte feita.'],
    ['sqlite', 'Não deu para gravar. Tente de novo.'],
  ]) {
    test(`gravação recusada (${codigo}): o texto fica, e a frase some quando a pessoa corrige`, async ({ page }) => {
      await ir(page, `fila&falha=${codigo}`);
      let modal = await novo(page);
      const nome = modal.getByRole('textbox', { name: 'Assunto' });
      await nome.fill('Ondas');
      await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
      await expect(modal.getByRole('alert')).toHaveText(frase);
      await expect(nome).toHaveValue('Ondas');
      await expect(modal.getByRole('button', { name: 'Adicionar assunto' })).toBeEnabled();
      await nome.fill('Ondas 2');
      await expect(modal.getByRole('alert')).toHaveCount(0);
      await page.keyboard.press('Escape');
      await expect(modal).toBeHidden();

      modal = await importar(page);
      const lista = modal.getByRole('textbox', { name: 'Lista de assuntos' });
      await lista.fill('Um\nDois');
      await modal.getByRole('button', { name: 'Importar 2 assuntos' }).click();
      await expect(modal.getByRole('alert')).toHaveText(frase);
      await expect(lista).toHaveValue('Um\nDois');
      await lista.fill('Um');
      await expect(modal.getByRole('alert')).toHaveCount(0);
    });
  }

  for (const caso of ['novo', 'importar'] as const) {
    test(`${caso}: durante a gravação não fecha, e a recusa aparece`, async ({ page }) => {
      await ir(page, 'fila&lento-gravar&falha=sqlite');
      const modal = caso === 'novo' ? await novo(page) : await importar(page);
      const campo = modal.getByRole('textbox', { name: caso === 'novo' ? 'Assunto' : 'Lista de assuntos' });
      await campo.fill('Ondas');
      await modal.getByRole('button', { name: caso === 'novo' ? 'Adicionar assunto' : 'Importar 1 assunto' }).click();
      await expect(modal.getByRole('button', { name: 'Cancelar' })).toBeDisabled();
      await expect(modal.getByRole('button', { name: 'Fechar' })).toBeDisabled();
      await page.keyboard.press('Escape');
      await page.mouse.click(5, 300);
      await expect(modal.getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
      await expect(campo).toHaveValue('Ondas');
      await expect(modal.getByRole('button', { name: 'Cancelar' })).toBeEnabled();
    });

    test(`${caso}: gravou e a releitura falhou: fecha, sem travar nem dizer que falhou`, async ({ page }) => {
      await ir(page, 'fila&falha-reler');
      const modal = caso === 'novo' ? await novo(page) : await importar(page);
      await modal.getByRole('textbox', { name: caso === 'novo' ? 'Assunto' : 'Lista de assuntos' }).fill('Ondas');
      await modal.getByRole('button', { name: caso === 'novo' ? 'Adicionar assunto' : 'Importar 1 assunto' }).click();
      await expect(modal).toBeHidden();
      expect(await gravacoes(page)).toHaveLength(1);
    });
  }

  test('clique duplo em "Apagar assunto" não fecha a janela nem perde a edição', async ({ page }) => {
    await ir(page);
    const modal = await abrir(page, 'Editar Gases', 'Editar assunto');
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Gases ideais');
    await modal.getByRole('button', { name: 'Apagar assunto' }).dblclick();
    await expect(modal.getByText('Apagar “Gases”?')).toBeVisible();
    await page.waitForTimeout(400); // a transição de fechar, se tivesse começado
    await expect(modal).toBeVisible();
    await modal.getByRole('button', { name: 'Cancelar' }).click();
    await expect(modal.getByRole('textbox', { name: 'Assunto' })).toHaveValue('Gases ideais');
    expect(await gravacoes(page)).toEqual([]);
  });

  test('novo: a altura não muda entre calcular e mostrar; o efeito anterior fica esmaecido', async ({ page }) => {
    await ir(page, 'fila&lento-efeito');
    const modal = await novo(page);
    const nome = modal.getByRole('textbox', { name: 'Assunto' });
    await page.waitForTimeout(400); // a janela termina de abrir
    const vazia = await altura(modal);
    await nome.fill('Ondas');
    await expect.poll(() => pedidos(page)).toBe(1);
    expect(await altura(modal)).toBe(vazia);
    const aviso = modal.getByRole('status');
    await expect(aviso.getByText('1 semana depois')).toBeVisible();
    expect(await altura(modal)).toBe(vazia);
    await nome.fill('Ondas 2');
    await expect(aviso).toHaveAttribute('aria-busy', 'true');
    await expect(aviso.getByText('1 semana depois')).toBeVisible();
    await expect(aviso.locator('[data-velho]')).toHaveCount(1);
    expect(await altura(modal)).toBe(vazia);
    await expect(aviso).toHaveAttribute('aria-busy', 'false');
    await expect(aviso.locator('[data-velho]')).toHaveCount(0);
    await nome.fill('');
    await expect(aviso.getByText('1 semana depois')).toHaveCount(0);
    expect(await altura(modal)).toBe(vazia);
  });

  test('importar: a altura do aviso é a mesma calculando e mostrando', async ({ page }) => {
    await ir(page, 'fila&lento-efeito');
    const modal = await importar(page);
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill('Um');
    await expect.poll(() => pedidos(page)).toBe(1);
    await expect(modal.getByRole('listitem')).toHaveCount(1);
    const calculando = await altura(modal);
    await expect(modal.getByText('Física termina em 12 ago')).toBeVisible();
    expect(await altura(modal)).toBe(calculando);
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill('Dois');
    await expect(modal.getByRole('status')).toHaveAttribute('aria-busy', 'true');
    expect(await altura(modal)).toBe(calculando);
  });

  test('editar com troca de matéria: duas frases cabem no lugar já reservado', async ({ page }) => {
    await ir(page, 'fila&lento-efeito');
    const modal = await abrir(page, 'Editar Gases', 'Editar assunto');
    await modal.getByRole('combobox', { name: 'Matéria' }).click();
    await page.getByRole('option', { name: 'Física' }).click();
    await expect.poll(async () => (await pedidos(page)) >= 1).toBe(true);
    await expect(modal.getByRole('combobox', { name: /^Onde entra/ })).toBeEnabled();
    const calculando = await altura(modal);
    await expect(modal.getByText('depois da reta final')).toBeVisible();
    expect(await altura(modal)).toBe(calculando);
  });

  test('a fila carregando deixa o lugar desabilitado; se falhar, diz', async ({ page }) => {
    await ir(page, 'fila&lento-fila');
    let modal = await novo(page);
    const lugar = () => modal.getByRole('combobox', { name: /^Onde entra/ });
    await expect(lugar()).toBeDisabled();
    await expect(lugar()).toBeEnabled();
    await ir(page, 'fila&falha-fila');
    for (modal of [await novo(page)]) {
      await expect(modal.getByText('Não deu para ler a fila. Tente de novo.')).toBeVisible();
      await expect(lugar()).toBeDisabled();
      await page.keyboard.press('Escape');
      await expect(modal).toBeHidden();
    }
    modal = await importar(page);
    await expect(modal.getByText('Não deu para ler a fila. Tente de novo.')).toBeVisible();
    await expect(lugar()).toBeDisabled();
  });

  test('ontem sem resposta aparece uma vez só, com um botão', async ({ page }) => {
    await ir(page, 'fila&ontem&lento-efeito');
    const modal = await novo(page);
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
    // clica antes de o efeito chegar: a recusa vem da gravação e, depois, do efeito
    await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
    await expect(modal.getByRole('button', { name: 'Adicionar assunto' })).toBeDisabled({ timeout: 5000 });
    await page.waitForTimeout(1500);
    await expect(modal.getByRole('alert')).toHaveCount(1);
    await expect(modal.getByRole('button', { name: 'Ir para o Hoje' })).toHaveCount(1);
  });

  // 801 é a primeira altura que ainda mostra as 6 linhas da prévia
  for (const height of [720, 801]) {
    test(`em 1280 x ${height}, com 44 linhas, o efeito e Importar ficam à vista ao mesmo tempo`, async ({ page }) => {
      await page.setViewportSize({ width: 1280, height });
      await ir(page);
      const modal = await importar(page);
      await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill(Array.from({ length: 44 }, (_, i) => `Assunto ${i}`).join('\n'));
      await expect(modal.getByText('Física termina em 12 ago')).toBeVisible();
      await expect(modal.getByRole('button', { name: 'Importar 44 assuntos' })).toBeInViewport({ ratio: 1 });
      await expect(modal.getByRole('status')).toBeInViewport({ ratio: 1 });
      // "no viewport" não vê o que o rodapé fixo cobre: o aviso tem de acabar antes dele
      const base = async () => {
        const aviso = await modal.getByRole('status').boundingBox();
        const rodape = await modal.getByRole('button', { name: 'Cancelar' }).locator('..').boundingBox();
        return aviso && rodape ? aviso.y + aviso.height - rodape.y : Number.NaN;
      };
      await expect.poll(base).toBeLessThanOrEqual(0);
      const mostradas = height === 720 ? 3 : 6;
      await expect(modal.getByRole('listitem')).toHaveCount(mostradas);
      await expect(modal.getByText(`… e mais ${44 - mostradas}`)).toBeAttached();
    });
  }

  test('sem naFila (Hoje e assistente), as janelas são como eram', async ({ page }) => {
    await ir(page, '');
    let modal = await novo(page);
    await expect(modal.getByRole('group', { name: 'Tipo' }).locator('svg')).toHaveCount(0);
    await expect.poll(async () => (await modal.boundingBox())?.width).toBe(440);
    await page.keyboard.press('Escape');
    await expect(modal).toBeHidden();
    modal = await abrir(page, 'Abrir Colar lista', 'Colar lista');
    await modal.getByRole('textbox', { name: 'Lista de assuntos' }).fill('Um');
    await expect(modal.getByRole('listitem')).toHaveText(['01Um']);
    await expect(modal.getByText('A contagem do começo ("Semana 1 —", "1.") sai do nome.')).toBeVisible();
    await expect.poll(async () => (await modal.boundingBox())?.width).toBe(440);
  });
});

// Correção, rodada 2: a janela continua na tela enquanto sai, e o segundo clique de um duplo não grava de novo.
test.describe('clique duplo ao gravar', () => {
  const ir = async (page: Page, consulta: string) => {
    await page.clock.setFixedTime(new Date(2027, 0, 9, 8, 0));
    await page.goto(`/exemplo-modais.html?${consulta}`);
  };
  const doisCliques = async (page: Page, botao: Locator) => {
    await expect(botao).toBeEnabled();
    await page.waitForTimeout(400); // a janela termina de abrir: o botão já está parado
    const caixa = await botao.boundingBox();
    if (!caixa) throw new Error('sem botão');
    const [x, y] = [caixa.x + caixa.width / 2, caixa.y + caixa.height / 2];
    await page.mouse.click(x, y);
    await page.waitForTimeout(50);
    await page.mouse.click(x, y);
  };
  const gravacoes = async (page: Page) => (await chamadas(page)).filter((c) => c.cmd === 'mudar_fila').length;

  const casos = [
    { caso: 'Adicionar assunto', abrir: 'Abrir Novo assunto', janela: 'Novo assunto', campo: 'Assunto', botao: 'Adicionar assunto' },
    { caso: 'Salvar', abrir: 'Editar Gases', janela: 'Editar assunto', campo: 'Assunto', botao: 'Salvar' },
    { caso: 'Importar', abrir: 'Abrir Colar lista', janela: 'Importar cronograma', campo: 'Lista de assuntos', botao: 'Importar 1 assunto' },
    { caso: 'Apagar', abrir: 'Editar Gases', janela: 'Editar assunto', campo: null, botao: 'Apagar' },
  ];
  for (const movimento of ['no-preference', 'reduce'] as const) {
    for (const { caso, abrir, janela, campo, botao } of casos) {
      test(`${caso} (movimento: ${movimento}): grava uma vez, e reaberta vem com os botões ativos`, async ({ page }) => {
        await page.emulateMedia({ reducedMotion: movimento });
        await ir(page, 'fila');
        const modal = page.getByRole('dialog', { name: janela });
        const preparar = async () => {
          if (campo) await modal.getByRole('textbox', { name: campo }).fill('Ondas');
          else await modal.getByRole('button', { name: 'Apagar assunto' }).click();
        };
        await page.getByRole('button', { name: abrir }).click();
        await preparar();
        await doisCliques(page, modal.getByRole('button', { name: botao, exact: true }));
        await expect(modal).toBeHidden();
        expect(await gravacoes(page)).toBe(1);
        await page.getByRole('button', { name: abrir }).click();
        await expect(modal.getByRole('button', { name: 'Fechar' })).toBeEnabled();
        await preparar();
        await expect(modal.getByRole('button', { name: 'Cancelar' })).toBeEnabled();
        await expect(modal.getByRole('button', { name: botao, exact: true })).toBeEnabled();
      });
    }
  }

  test('reaberta antes de terminar de sair, vem com os botões ativos', async ({ page }) => {
    await ir(page, 'fila');
    await page.getByRole('button', { name: 'Abrir Novo assunto' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
    await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
    // a tela reabre no meio da saída (o fundo ainda cobre o botão: o clique vai direto nele)
    await page.getByRole('button', { name: 'Abrir Novo assunto', includeHidden: true }).dispatchEvent('click');
    await page.waitForTimeout(600);
    await expect(modal.getByRole('button', { name: 'Fechar' })).toBeEnabled();
    await expect(modal.getByRole('button', { name: 'Cancelar' })).toBeEnabled();
  });

  for (const { caso, abrir, janela, campo, botao } of [casos[0], { ...casos[2], janela: 'Colar lista' }]) {
    test(`rascunho (assistente), ${caso}: devolve uma vez só, e reaberta funciona`, async ({ page }) => {
      await ir(page, 'rascunho');
      const modal = page.getByRole('dialog', { name: janela });
      await page.getByRole('button', { name: abrir }).click();
      await modal.getByRole('textbox', { name: campo ?? '' }).fill('Ondas');
      await doisCliques(page, modal.getByRole('button', { name: botao }));
      await expect(modal).toBeHidden();
      expect(await salvos(page)).toHaveLength(1);
      await page.getByRole('button', { name: abrir }).click();
      await modal.getByRole('textbox', { name: campo ?? '' }).fill('Ondas');
      await expect(modal.getByRole('button', { name: botao })).toBeEnabled();
    });
  }
});
