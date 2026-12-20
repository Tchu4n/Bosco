import { expect, test, type Page } from '@playwright/test';

// Plano 2, tarefa 8: o assistente com os comandos trocados por um falso (exemplo-assistente.html).
type Chamada = { cmd: string; args: { r?: { passo: number; limite: string | null; reta_final: unknown; blocos: { nome: string; inicio: string; fim: string }[]; perfil: { nome: string }; materias: { nome: string; marcada: boolean; assuntos: string[] }[] } } };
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
  await page.getByRole('textbox', { name: 'Início' }).click(); // sair do campo grava na hora
  await page.waitForTimeout(500); // mais que os 300 ms do Gravador
  const gravacoes = await chamadas(page, 'salvar_rascunho');
  expect(gravacoes.length).toBeGreaterThan(0);
  expect(gravacoes.every((c) => c.args.r?.limite === '2027-11-07')).toBe(true);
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
  // com a gravação falhando, Continuar é a nova tentativa: não deixa seguir e não perde a resposta
  await expect(continuar(page)).toBeEnabled();
  await continuar(page).click();
  await expect(page.getByText('1 de 5', { exact: true })).toBeVisible();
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

test('Personalizada: semanas antes da data limite vêm do núcleo e a data acompanha', async ({ page }) => {
  await abrir(page, 'passo=2');
  await page.getByRole('radio', { name: 'Personalizada' }).click();
  const semanas = page.getByRole('textbox', { name: 'Ou semanas antes da data limite' });
  await semanas.fill('8');
  await expect(page.getByRole('textbox', { name: 'Começa em' })).toHaveValue('12 / 09 / 2027');
  expect((await chamadas(page, 'data_da_reta_final')).length).toBeGreaterThan(0);
});

test('o aviso da reta final Padrão lê a data da prévia', async ({ page }) => {
  await abrir(page, 'passo=2');
  await expect(page.getByText('começa 9 semanas antes da data limite (1º set)', { exact: false })).toBeVisible();
});

test('tirar o bloco do meio mantém nome e horas certos nas outras linhas', async ({ page }) => {
  await abrir(page, 'passo=4');
  await page.getByRole('button', { name: 'Tirar bloco 2' }).click();
  await expect(page.getByRole('textbox', { name: 'Nome do bloco 1' })).toHaveValue('Manhã');
  await expect(page.getByRole('textbox', { name: 'Nome do bloco 2' })).toHaveValue('Noite');
  await expect(page.getByRole('textbox', { name: 'Início do bloco 2' })).toHaveValue('19:00');
  await expect(page.getByRole('textbox', { name: 'Fim do bloco 2' })).toHaveValue('21:00');
  await expect(page.getByRole('textbox', { name: 'Início do bloco 1' })).toHaveValue('06:00');
});

test('hora inválida some junto com o bloco e não trava Continuar', async ({ page }) => {
  await abrir(page, 'passo=4');
  await page.getByRole('textbox', { name: 'Início do bloco 2' }).fill('25');
  await expect(continuar(page)).toBeDisabled();
  await page.getByRole('button', { name: 'Tirar bloco 2' }).click();
  await expect(continuar(page)).toBeEnabled();
});

test('+ Bloco e + Matéria usam os padrões do núcleo', async ({ page }) => {
  await abrir(page, 'passo=4');
  await page.getByRole('button', { name: 'Bloco', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Nome do bloco 4' })).toHaveValue('Bloco 4');
  await expect(page.getByRole('textbox', { name: 'Início do bloco 4' })).toHaveValue('21:00');
  expect((await chamadas(page, 'bloco_novo')).length).toBe(1);
  await abrir(page, 'modelo=DoZero&passo=3');
  await page.getByRole('button', { name: 'Matéria', exact: true }).click();
  expect((await chamadas(page, 'sugestao_de_materia')).map((c) => c.args)).toEqual([{ posicao: 0 }]);
});

test('cartão de IA usa os meses da prévia', async ({ page }) => {
  await abrir(page, 'passo=5');
  await expect(page.getByText('Seu plano tem 10 meses.', { exact: false })).toBeVisible();
  expect((await chamadas(page, 'previa')).length).toBeGreaterThan(0);
});

test('falha de gravação: o X e o Continuar tentam de novo, sem perder a resposta', async ({ page }) => {
  await abrir(page, 'passo=1&falha-salvar');
  await expect(page.getByRole('alert')).toContainText('Não deu para guardar suas respostas');
  await page.getByRole('textbox', { name: 'Nome', exact: true }).fill('Fulana');
  await page.getByRole('button', { name: 'Sair do assistente' }).click();
  await expect(page.getByRole('alert')).toBeVisible();
  expect(await saidas(page)).toHaveLength(0);
  await expect(continuar(page)).toBeEnabled();
  await page.evaluate(() => ((window as unknown as { __falhaSalvar: boolean }).__falhaSalvar = false));
  await page.getByRole('button', { name: 'Sair do assistente' }).click();
  await expect.poll(async () => (await saidas(page)).length).toBe(1);
  expect((await saidas(page))[0].perfil.nome).toBe('Fulana');
});

test('falha da prévia aparece na tela', async ({ page }) => {
  await abrir(page, 'passo=1&falha-previa');
  await expect(page.getByRole('alert')).toContainText('prévia');
});

test.describe('Resumo com erro', () => {
  test('mostra o erro, desabilita Começar e o Ajustar leva ao passo do erro', async ({ page }) => {
    await abrir(page, `passo=6&nome=${'x'.repeat(41)}`);
    await expect(page.getByText('O nome pode ter até 40 caracteres.')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Começar' })).toBeDisabled();
    await page.getByRole('button', { name: 'Ajustar: O nome pode ter até 40 caracteres.' }).click();
    await expect(page.getByText('1 de 5', { exact: true })).toBeVisible();
  });

  test('não mostra o item Revisões (o núcleo ainda não agenda revisões)', async ({ page }) => {
    await abrir(page, 'passo=6');
    await expect(page.getByText('Revisões', { exact: true })).toHaveCount(0);
  });
});

test.describe('Rodada 2', () => {
  test('Resumo mostra cada erro uma vez, mesmo com várias matérias repetidas', async ({ page }) => {
    await abrir(page, 'modelo=DoZero&passo=6&limite=2027-11-07&materias=Física,Física,Física');
    await expect(page.getByText('Já existe uma matéria com esse nome.')).toHaveCount(1);
    await expect(page.getByRole('button', { name: /^Ajustar: Já existe/ })).toHaveCount(1);
  });

  test('+ Matéria, + Bloco e o campo de semanas mostram a falha do comando', async ({ page }) => {
    await abrir(page, 'modelo=DoZero&passo=3&falha-comando');
    await page.getByRole('button', { name: 'Matéria', exact: true }).click();
    await expect(page.getByRole('alert')).toContainText('Não deu para');
    await abrir(page, 'passo=4&falha-comando');
    await page.getByRole('button', { name: 'Bloco', exact: true }).click();
    await expect(page.getByRole('alert')).toContainText('Não deu para');
    await abrir(page, 'passo=2&falha-comando');
    await page.getByRole('radio', { name: 'Personalizada' }).click();
    await page.getByRole('textbox', { name: 'Ou semanas antes da data limite' }).fill('8');
    await expect(page.getByRole('alert')).toContainText('Não deu para');
  });

  test('clique duplo em + Bloco cria um bloco só', async ({ page }) => {
    await abrir(page, 'passo=4');
    await page.getByRole('button', { name: 'Bloco', exact: true }).dblclick();
    await expect(page.getByRole('textbox', { name: 'Nome do bloco 4' })).toBeVisible();
    await page.waitForTimeout(600);
    await expect(page.getByRole('textbox', { name: 'Nome do bloco 5' })).toHaveCount(0);
  });

  test('digitar 12 rápido no campo de semanas fica 12', async ({ page }) => {
    await abrir(page, 'passo=2');
    await page.getByRole('radio', { name: 'Personalizada' }).click();
    const semanas = page.getByRole('textbox', { name: 'Ou semanas antes da data limite' });
    await semanas.click();
    await semanas.pressSequentially('12', { delay: 30 });
    await page.waitForTimeout(700); // a prévia chega depois
    await expect(semanas).toHaveValue('12');
    await expect(page.getByRole('textbox', { name: 'Começa em' })).toHaveValue('15 / 08 / 2027');
  });
});

test('passo 4: o "?" dos blocos mostra a ajuda e Esc fecha', async ({ page }) => {
  await abrir(page, 'passo=4');
  const ajuda = page.getByRole('button', { name: 'Ajuda sobre os blocos' });
  const texto = page.getByText('Cada bloco recebe uma matéria por vez.');
  await expect(texto).toHaveCount(0);
  await ajuda.click();
  await expect(texto).toBeVisible();
  await expect(page.getByText('Tarde 1 (14:00–16:00) e Tarde 2 (16:00–18:00)')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(texto).toHaveCount(0);
});
