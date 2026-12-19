import { expect, test, type Page } from '@playwright/test';

// Plano 2, tarefa 8: o assistente com os comandos trocados por um falso (exemplo-assistente.html).
type Chamada = { cmd: string; args: { r?: { passo: number; perfil: { nome: string }; materias: { nome: string; marcada: boolean; assuntos: string[] }[] } } };
const chamadas = (page: Page, cmd?: string) =>
  page.evaluate((c) => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((x) => c === undefined || x.cmd === c), cmd);
const saidas = (page: Page) => page.evaluate(() => (window as unknown as { __saidas: { perfil: { nome: string } }[] }).__saidas);
const comecou = (page: Page) => page.evaluate(() => (window as unknown as { __comecou: number }).__comecou);
const abrir = (page: Page, consulta = '') => page.goto(`/exemplo-assistente.html?${consulta}`);
const continuar = (page: Page) => page.getByRole('button', { name: 'Continuar' });
const pular = (page: Page) => page.getByRole('button', { name: 'Pular por enquanto' });

test('mostra "N de 5" e o título de cada passo', async ({ page }) => {
  const titulos = ['Como te chamamos?', 'Para quando é o plano?', 'O que você vai estudar?', 'Como é o seu dia de estudo?', 'De onde vêm os assuntos?', 'Seu plano está pronto'];
  for (const [i, titulo] of titulos.entries()) {
    await abrir(page, `passo=${i + 1}`);
    await expect(page.getByRole('heading', { level: 1, name: titulo })).toBeVisible();
    if (i < 5) await expect(page.getByText(`${i + 1} de 5`, { exact: true })).toBeVisible();
  }
});

test('Pular por enquanto existe só nos passos 1, 4 e 5', async ({ page }) => {
  const com: number[] = [];
  for (let passo = 1; passo <= 6; passo++) {
    await abrir(page, `passo=${passo}`);
    await expect(page.getByRole('button', { name: 'Sair do assistente' })).toBeVisible();
    if ((await pular(page).count()) > 0) com.push(passo);
  }
  expect(com).toEqual([1, 4, 5]);
});

test('Continuar fica desabilitado enquanto há erro, e o erro aparece embaixo do campo', async ({ page }) => {
  await abrir(page, 'passo=1');
  const nome = page.getByRole('textbox', { name: 'Nome', exact: true });
  await nome.fill('x'.repeat(41));
  await expect(page.getByText('O nome pode ter até 40 caracteres.')).toBeVisible();
  await expect(continuar(page)).toBeDisabled();
  await nome.fill('Fulana');
  await expect(page.getByText('O nome pode ter até 40 caracteres.')).toBeHidden();
  await expect(continuar(page)).toBeEnabled();
});

test('sem data limite: o erro fica embaixo do campo e Continuar espera a data', async ({ page }) => {
  await abrir(page, 'modelo=DoZero&passo=2');
  await expect(page.getByText('Escolha a data limite do plano.')).toBeVisible();
  await expect(continuar(page)).toBeDisabled();
  await page.getByRole('textbox', { name: 'Data limite' }).fill('07112027');
  await expect(page.getByRole('textbox', { name: 'Data limite' })).toHaveValue('07 / 11 / 2027');
  await expect(page.getByText('Escolha a data limite do plano.')).toBeHidden();
  await expect(continuar(page)).toBeEnabled();
});

test('data que não existe fica marcada e não é gravada', async ({ page }) => {
  await abrir(page, 'passo=2');
  await page.getByRole('textbox', { name: 'Data limite' }).fill('31022027');
  await expect(page.getByText('Essa data não existe.')).toBeVisible();
  await expect(continuar(page)).toBeDisabled();
  expect((await chamadas(page, 'salvar_rascunho')).filter((c) => c.args.r?.passo === 2)).toHaveLength(1); // só a gravação de abrir o passo
});

test('plano com menos de 4 semanas mostra o aviso e deixa seguir', async ({ page }) => {
  await abrir(page, 'passo=2&limite=2027-01-24');
  await expect(page.getByText('Plano com menos de 4 semanas')).toBeVisible();
  await expect(continuar(page)).toBeEnabled();
  await continuar(page).click();
  await expect(page.getByText('3 de 5', { exact: true })).toBeVisible();
});

test('Voltar mantém as respostas', async ({ page }) => {
  await abrir(page, 'passo=3');
  await page.getByRole('checkbox', { name: 'Física' }).uncheck();
  await continuar(page).click();
  await expect(page.getByText('4 de 5', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Voltar' }).click();
  await expect(page.getByText('3 de 5', { exact: true })).toBeVisible();
  await expect(page.getByRole('checkbox', { name: 'Física' })).not.toBeChecked();
  await expect(page.getByRole('checkbox', { name: 'Matemática' })).toBeChecked();
});

test('matéria com nome repetido: o erro aparece na linha repetida e Continuar espera', async ({ page }) => {
  await abrir(page, 'modelo=DoZero&passo=3');
  for (const nome of ['Física', 'Física']) {
    await page.getByRole('button', { name: 'Matéria', exact: true }).click();
    await page.getByRole('textbox', { name: 'Nome da matéria' }).fill(nome);
    await page.getByRole('button', { name: 'Salvar' }).click();
  }
  const linhas = page.getByRole('group', { name: 'Física' });
  await expect(linhas).toHaveCount(2);
  await expect(linhas.nth(1).getByText('Já existe uma matéria com esse nome.')).toBeVisible();
  await expect(linhas.nth(0).getByText('Já existe uma matéria com esse nome.')).toBeHidden();
  await expect(continuar(page)).toBeDisabled();
});

test('do zero sem matéria: pede pelo menos uma', async ({ page }) => {
  await abrir(page, 'modelo=DoZero&passo=3');
  await expect(page.getByText('Escolha pelo menos uma matéria.')).toBeVisible();
  await expect(continuar(page)).toBeDisabled();
});

test('Sair chama aoSair com o rascunho já gravado', async ({ page }) => {
  await abrir(page, 'passo=1');
  await page.getByRole('textbox', { name: 'Nome', exact: true }).fill('Fulana');
  await page.getByRole('button', { name: 'Sair do assistente' }).click();
  await expect.poll(async () => (await saidas(page)).length).toBe(1);
  expect((await saidas(page))[0].perfil.nome).toBe('Fulana');
  const gravacoes = await chamadas(page, 'salvar_rascunho');
  expect(gravacoes.at(-1)?.args.r?.perfil.nome).toBe('Fulana');
});

test('digitar não faz uma gravação por tecla, e a última resposta é gravada ao sair do campo', async ({ page }) => {
  await abrir(page, 'passo=1');
  const nome = page.getByRole('textbox', { name: 'Nome', exact: true });
  await nome.click();
  await nome.pressSequentially('Fulana de Tal', { delay: 10 });
  await page.getByRole('textbox', { name: 'Aniversário' }).click(); // sair do campo grava na hora
  await expect.poll(async () => (await chamadas(page, 'salvar_rascunho')).at(-1)?.args.r?.perfil.nome).toBe('Fulana de Tal');
  expect((await chamadas(page, 'salvar_rascunho')).length).toBeLessThan(6);
});

test('falha ao gravar: a tela avisa e Continuar espera', async ({ page }) => {
  await abrir(page, 'passo=1&falha-salvar');
  await expect(page.getByRole('alert')).toContainText('Não deu para guardar suas respostas');
  await expect(continuar(page)).toBeDisabled();
});

test.describe('Assuntos (passo 5)', () => {
  test('Digitar e Colar lista usam os modais em modo rascunho e não gravam no banco', async ({ page }) => {
    await abrir(page, 'passo=5');
    const fisica = page.getByRole('group', { name: 'Física' });
    await expect(fisica.getByRole('button', { name: 'Depois', pressed: true })).toBeVisible();
    await fisica.getByRole('button', { name: 'Digitar' }).click();
    const modal = page.getByRole('dialog', { name: 'Novo assunto' });
    await modal.getByRole('textbox', { name: 'Assunto' }).fill('Ondas');
    await modal.getByRole('button', { name: 'Adicionar assunto' }).click();
    await expect(fisica.getByText('1 assunto digitado', { exact: true })).toBeVisible();

    const quimica = page.getByRole('group', { name: 'Química' });
    await quimica.getByRole('button', { name: 'Importar cronograma' }).click();
    const lista = page.getByRole('dialog', { name: 'Colar lista' });
    await lista.getByRole('textbox', { name: 'Lista de assuntos' }).fill('Ligações\n\n  Soluções  ');
    await lista.getByRole('button', { name: 'Importar 2 assuntos' }).click();
    await expect(quimica.getByText('2 assuntos importados', { exact: true })).toBeVisible();

    await page.getByRole('button', { name: 'Sair do assistente' }).click();
    await expect(async () => expect(await saidas(page)).toHaveLength(1)).toPass();
    const gravado = (await chamadas(page, 'salvar_rascunho')).at(-1)?.args.r?.materias;
    expect(gravado?.find((m) => m.nome === 'Física')?.assuntos).toEqual(['Ondas']);
    expect(gravado?.find((m) => m.nome === 'Química')?.assuntos).toEqual(['Ligações', 'Soluções']);
    expect((await chamadas(page)).filter((c) => c.cmd === 'criar_assunto' || c.cmd === 'colar_assuntos')).toEqual([]);
  });

  test('o cartão de IA tem só o texto, sem botão', async ({ page }) => {
    await abrir(page, 'passo=5');
    await expect(page.getByText('Seu plano tem 10 meses.', { exact: false })).toBeVisible();
    await expect(page.getByRole('button', { name: /minha IA/ })).toHaveCount(0);
    await abrir(page, 'passo=5&limite=2027-03-01');
    await expect(page.getByText('Você também pode planejar com a sua IA, pelo conector do Bosco.')).toBeVisible();
  });
});

test.describe('Resumo', () => {
  test('Ajustar volta ao passo do item; não há "Configurar mais detalhes"', async ({ page }) => {
    await abrir(page, 'passo=6');
    await expect(page.getByRole('button', { name: /Configurar mais detalhes/ })).toHaveCount(0);
    await page.getByRole('button', { name: 'Ajustar Fases' }).click();
    await expect(page.getByText('2 de 5', { exact: true })).toBeVisible();
    await continuar(page).click();
    await continuar(page).click();
    await continuar(page).click();
    await page.getByRole('button', { name: 'Pular por enquanto' }).click();
    await expect(page.getByRole('heading', { name: 'Seu plano está pronto' })).toBeVisible();
    await page.getByRole('button', { name: 'Ajustar Blocos' }).click();
    await expect(page.getByText('4 de 5', { exact: true })).toBeVisible();
  });

  test('Começar chama o comando uma vez, vai para o Hoje e não grava depois', async ({ page }) => {
    await abrir(page, 'passo=6');
    await page.getByRole('button', { name: 'Começar' }).click();
    await expect.poll(() => comecou(page)).toBe(1);
    await page.waitForTimeout(600);
    const todas = await chamadas(page);
    expect(todas.filter((c) => c.cmd === 'comecar')).toHaveLength(1);
    expect(todas.findLastIndex((c) => c.cmd === 'salvar_rascunho')).toBeLessThan(todas.findIndex((c) => c.cmd === 'comecar'));
  });

  test('erro do Começar aparece na tela e o rascunho fica', async ({ page }) => {
    await abrir(page, 'passo=6&falha-comecar');
    await page.getByRole('button', { name: 'Começar' }).click();
    await expect(page.getByRole('alert')).toContainText('Escolha pelo menos uma matéria.');
    expect(await comecou(page)).toBe(0);
    await expect(page.getByRole('button', { name: 'Começar' })).toBeEnabled();
  });
});
