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

test('o foco vai para o título ao mudar de passo, e não ao abrir', async ({ page }) => {
  await abrir(page, 'passo=4');
  await expect(page.getByRole('heading', { level: 1, name: 'Como é o seu dia de estudo?' })).toBeVisible();
  await expect(page.locator('h1')).not.toBeFocused();
  await pular(page).click();
  await expect(page.getByRole('heading', { level: 1, name: 'De onde vêm os assuntos?' })).toBeFocused();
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

test('data limite depois de 2150: o erro diz até onde vai, e Continuar espera', async ({ page }) => {
  await abrir(page, 'passo=2');
  const limite = page.getByRole('textbox', { name: 'Data limite' });
  await limite.fill('07119999');
  await expect(page.getByText('A data limite pode ir até 31 de dezembro de 2150.')).toBeVisible();
  await expect(continuar(page)).toBeDisabled();
  await limite.fill('31122150');
  await expect(page.getByText('A data limite pode ir até 31 de dezembro de 2150.')).toBeHidden();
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
    await page.getByRole('textbox', { name: 'Nome', exact: true }).fill(nome);
    await page.getByRole('button', { name: 'Criar matéria' }).click();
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
    expect((await chamadas(page)).filter((c) => c.cmd === 'mudar_fila')).toEqual([]);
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
  await expect(page.getByText('Começa em 1º set, 9 semanas antes da data limite.')).toBeVisible();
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

const interrogacao = (page: Page) => page.getByRole('button', { name: 'O que dá para fazer aqui', exact: true });
const painel = (page: Page) => page.getByRole('dialog', { name: 'O que dá para fazer aqui' });

// Plano 11, tarefa 3: o "?" da tela substituiu o que ficava ao lado de "+ Bloco".
test('passo 4: duas matérias na mesma tarde está no "?" da tela, e Esc fecha', async ({ page }) => {
  await abrir(page, 'passo=4');
  await expect(page.getByRole('button', { name: 'Ajuda sobre os blocos' })).toHaveCount(0);
  await interrogacao(page).click();
  await expect(painel(page)).toContainText('Duas matérias na mesma tarde? Clique nas setas ao lado da lixeira para dividir o bloco.');
  await page.keyboard.press('Escape');
  await expect(painel(page)).toHaveCount(0);
});

test('do passo 2 ao 5 o "?" abre o painel do passo, sem entrar no nome do título', async ({ page }) => {
  for (const [passo, titulo, item] of [
    [2, 'Para quando é o plano?', 'Data limite:'],
    [3, 'O que você vai estudar?', 'Escolher:'],
    [4, 'Como é o seu dia de estudo?', 'Seus blocos:'],
    [5, 'De onde vêm os assuntos?', 'Tem uma lista pronta?'],
  ] as const) {
    await abrir(page, `passo=${passo}`);
    await expect(page.getByRole('heading', { level: 1, name: titulo, exact: true })).toBeVisible();
    await interrogacao(page).click();
    await expect(painel(page).getByRole('listitem').first()).toContainText(item);
  }
});

test('o passo 1 e o Resumo não têm "?"', async ({ page }) => {
  for (const passo of [1, 6]) {
    await abrir(page, `passo=${passo}`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(interrogacao(page)).toHaveCount(0);
  }
});

test('passo 2, sem reta final: a data some, e o "?" diz que dá para mudar em Configuração > Plano', async ({ page }) => {
  await abrir(page, 'passo=2');
  const chave = page.getByRole('switch', { name: 'Reta final' });
  await chave.click();
  await expect(chave).not.toBeChecked();
  await expect(page.getByText(/^Começa em .+ antes da data limite\.$/)).toHaveCount(0);
  await expect(page.getByRole('radio', { name: 'Padrão' })).toBeDisabled();
  await expect(page.getByRole('radio', { name: 'Personalizada' })).toBeDisabled();
  await page.getByRole('button', { name: 'O que dá para fazer aqui', exact: true }).click();
  await expect(page.getByRole('dialog', { name: 'O que dá para fazer aqui' })).toContainText('A data limite e a reta final mudam depois, em Configuração > Plano.');
});

test('passo 2: ligar a reta final de novo traz a escolha de antes', async ({ page }) => {
  await abrir(page, 'passo=2');
  await page.getByRole('radio', { name: 'Personalizada' }).click();
  await page.getByRole('textbox', { name: 'Começa em' }).fill('12092027');
  const chave = page.getByRole('switch', { name: 'Reta final' });
  await chave.click();
  await expect(page.getByRole('textbox', { name: 'Começa em' })).toHaveCount(0);
  await chave.click();
  await expect(page.getByRole('radio', { name: 'Personalizada' })).toBeChecked();
  await expect(page.getByRole('textbox', { name: 'Começa em' })).toHaveValue('12 / 09 / 2027');
});

test.describe('Dividir um bloco (passo 4)', () => {
  const campo = (page: Page, rotulo: 'Nome' | 'Início' | 'Fim', n: number) => page.getByRole('textbox', { name: `${rotulo} do bloco ${n}` });
  const botao = (page: Page, n: number) => page.getByRole('button', { name: `Dividir bloco ${n}` });
  async function dividir(page: Page, n: number, partes: 2 | 3) {
    await botao(page, n).click();
    await page.getByRole('menuitem', { name: `Em ${partes} blocos` }).click();
  }
  const blocos = async (page: Page) => {
    const linhas = page.getByRole('group', { name: /^Bloco \d+$/ });
    const saida: string[] = [];
    for (let n = 1; n <= (await linhas.count()); n++) saida.push(`${await campo(page, 'Nome', n).inputValue()} ${await campo(page, 'Início', n).inputValue()}–${await campo(page, 'Fim', n).inputValue()}`);
    return saida;
  };
  const TRES = ['Manhã 06:00–10:50', 'Tarde 14:00–18:00', 'Noite 19:00–21:00'];
  const CINCO = ['Manhã 06:00–10:50', 'Tarde 1 14:00–15:20', 'Tarde 2 15:20–16:40', 'Tarde 3 16:40–18:00', 'Noite 19:00–21:00'];
  const selo = (page: Page, n: number) => page.getByRole('group', { name: `Bloco ${n}` }).locator('.mantine-ThemeIcon-root');
  const escolha = (page: Page) => page.getByRole('group', { name: 'Quando um período tem mais de um bloco' });

  test('a Tarde em 3 vira cinco blocos, com a Noite no lugar e o foco na primeira parte', async ({ page }) => {
    await abrir(page, 'passo=4');
    await dividir(page, 2, 3);
    await expect(campo(page, 'Nome', 5)).toHaveValue('Noite');
    expect(await blocos(page)).toEqual(CINCO);
    await expect(campo(page, 'Nome', 2)).toBeFocused();
    expect((await chamadas(page, 'dividir_bloco')).map((c) => c.args)).toEqual([{ bloco: { nome: 'Tarde', inicio: '14:00:00', fim: '18:00:00' }, partes: 3 }]);
    await expect.poll(async () => (await chamadas(page, 'salvar_rascunho')).at(-1)?.args.r?.blocos.length).toBe(5);
  });

  test('o selo segue a hora de início, e não a posição', async ({ page }) => {
    await abrir(page, 'passo=4');
    await dividir(page, 2, 3);
    for (const [n, periodo] of ['manha', 'tarde', 'tarde', 'tarde', 'noite'].entries()) await expect(selo(page, n + 1)).toHaveAttribute('style', new RegExp(`--selo-${periodo}`));
    await campo(page, 'Início', 2).fill('0700');
    await expect(selo(page, 2)).toHaveAttribute('style', /--selo-manha/);
  });

  test('tudo pelo teclado: dividir e escolher o jeito', async ({ page }) => {
    await abrir(page, 'passo=4');
    await botao(page, 2).focus();
    await page.keyboard.press('Enter');
    const em2 = page.getByRole('menuitem', { name: 'Em 2 blocos' });
    await expect(em2).toBeVisible();
    // o menu recebe o foco um instante depois de aparecer
    await expect(page.locator('[role="menu"] [data-autofocus]')).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(em2).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect(page.getByRole('menuitem', { name: 'Em 3 blocos' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(campo(page, 'Nome', 2)).toBeFocused();
    await expect(campo(page, 'Nome', 2)).toHaveValue('Tarde 1');
    const uma = escolha(page).getByRole('button', { name: 'Uma matéria só' });
    await uma.focus();
    await page.keyboard.press('Space');
    await expect(uma).toHaveAttribute('aria-pressed', 'true');
  });

  test('a escolha só aparece depois da divisão e muda a prévia', async ({ page }) => {
    await abrir(page, 'passo=4');
    await expect(botao(page, 2)).toBeVisible();
    await expect(escolha(page)).toHaveCount(0);
    await dividir(page, 2, 3);
    const variado = escolha(page).getByRole('button', { name: 'Matérias diferentes' });
    await expect(variado).toHaveAttribute('aria-pressed', 'true');
    // as três partes da tarde na terça, na prévia (cada dia é uma coluna: a letra e um traço por bloco)
    const tarde = () => page.getByRole('img', { name: /^Sua semana/ }).locator(':scope > div').nth(1).locator('span').evaluateAll((s) => s.slice(2, 5).map((x) => (x as HTMLElement).style.background));
    await expect.poll(async () => new Set(await tarde()).size).toBe(3);
    await escolha(page).getByRole('button', { name: 'Uma matéria só' }).click();
    await expect(variado).toHaveAttribute('aria-pressed', 'false');
    await expect.poll(async () => new Set(await tarde()).size).toBe(1);
    await expect.poll(async () => (await chamadas(page, 'salvar_rascunho')).at(-1)?.args.r).toMatchObject({ uso_do_periodo: 'UmaMateria' });
    // enquanto a prévia nova não chega, a escolha não pisca
    await page.evaluate(() => {
      const w = window as unknown as { __sumiu: number };
      w.__sumiu = 0;
      new MutationObserver(() => !document.getElementById('rotulo-uso') && w.__sumiu++).observe(document.body, { childList: true, subtree: true });
    });
    await campo(page, 'Nome', 2).pressSequentially(' ab', { delay: 200 });
    expect(await page.evaluate(() => (window as unknown as { __sumiu: number }).__sumiu)).toBe(0);
    // com um bloco só em cada período ela some
    await page.getByRole('button', { name: 'Tirar bloco 3' }).click();
    await page.getByRole('button', { name: 'Tirar bloco 3' }).click();
    await expect(escolha(page)).toHaveCount(0);
  });

  test('a escolha não aparece com duas manhãs nem no plano do zero', async ({ page }) => {
    await abrir(page, 'passo=4');
    await dividir(page, 1, 2);
    await expect(campo(page, 'Nome', 4)).toHaveValue('Noite');
    await page.waitForTimeout(500); // mais que o atraso da prévia
    await expect(escolha(page)).toHaveCount(0);
    await abrir(page, 'modelo=DoZero&passo=4');
    await dividir(page, 2, 2);
    await expect(campo(page, 'Nome', 4)).toHaveValue('Noite');
    await page.waitForTimeout(500);
    await expect(escolha(page)).toHaveCount(0);
  });

  test('com duas noites a escolha aparece', async ({ page }) => {
    await abrir(page, 'passo=4');
    await dividir(page, 3, 2);
    await expect(campo(page, 'Nome', 4)).toHaveValue('Noite 2');
    await expect(escolha(page)).toBeVisible();
    // embaixo dos dias: aparecer ou sumir não os tira de baixo do mouse
    const topo = (nome: string) => page.getByRole('group', { name: nome }).evaluate((e) => e.getBoundingClientRect().top);
    expect(await topo('Dias de estudo')).toBeLessThan(await topo('Quando um período tem mais de um bloco'));
  });

  test('sem manhã e com duas tardes a grade não muda, e a escolha não aparece', async ({ page }) => {
    await abrir(page, 'passo=4');
    await page.getByRole('button', { name: 'Tirar bloco 1' }).click();
    await dividir(page, 1, 2);
    await expect(campo(page, 'Nome', 2)).toHaveValue('Tarde 2');
    await page.waitForTimeout(500);
    await expect(escolha(page)).toHaveCount(0);
  });

  test('se o comando falhar, os blocos ficam e a tela avisa', async ({ page }) => {
    await abrir(page, 'passo=4&falha-comando');
    await dividir(page, 2, 3);
    await expect(page.getByRole('alert')).toContainText('Não deu para dividir o bloco. Confira o início e o fim.');
    expect(await blocos(page)).toEqual(TRES);
    // a falha não trava o botão
    await dividir(page, 2, 3);
    await expect.poll(async () => (await chamadas(page, 'dividir_bloco')).length).toBe(2);
  });

  test('com a hora pela metade nada é dividido nem apagado', async ({ page }) => {
    await abrir(page, 'passo=4');
    await campo(page, 'Início', 2).fill('1');
    await dividir(page, 2, 2);
    await expect(page.getByRole('alert')).toContainText('Não deu para dividir o bloco.');
    await expect(campo(page, 'Início', 2)).toHaveValue('1');
    await expect(campo(page, 'Nome', 2)).toHaveValue('Tarde');
    expect(await chamadas(page, 'dividir_bloco')).toEqual([]);
  });

  test('o Fim pela metade também recusa, e o aviso some quando a divisão dá certo', async ({ page }) => {
    await abrir(page, 'passo=4');
    await campo(page, 'Fim', 2).fill('1');
    await dividir(page, 2, 2);
    await expect(page.getByRole('alert')).toContainText('Não deu para dividir o bloco.');
    expect(await chamadas(page, 'dividir_bloco')).toEqual([]);
    await campo(page, 'Fim', 2).fill('1800');
    await dividir(page, 2, 2);
    await expect(campo(page, 'Nome', 3)).toHaveValue('Tarde 2');
    await expect(page.getByRole('alert')).toHaveCount(0);
  });

  const soltar = async (page: Page) => {
    await page.evaluate(() => (window as unknown as { __soltar: () => void }).__soltar());
    await page.waitForTimeout(100); // nada deve mudar: não há o que esperar na tela
  };

  for (const [rotulo, escrito, naTela] of [
    ['Nome', 'Cursinho', 'Cursinho'],
    ['Início', '1500', '15:00'],
    ['Fim', '1700', '17:00'],
    ['Início', '1', '1'],
  ] as const) {
    test(`resposta atrasada não passa por cima de ${rotulo} "${escrito}"`, async ({ page }) => {
      await abrir(page, 'passo=4&segura-divisao');
      await dividir(page, 2, 2);
      await campo(page, rotulo, 2).fill(escrito);
      await soltar(page);
      await expect(campo(page, rotulo, 2)).toHaveValue(naTela);
      await expect(campo(page, 'Nome', 3)).toHaveValue('Noite');
      await expect(page.getByRole('group', { name: /^Bloco \d+$/ })).toHaveCount(3);
      await expect(page.getByRole('alert')).toHaveCount(0);
    });
  }

  for (const falha of ['', '&falha-comando']) {
    test(`resposta que chega depois de sair do passo é ignorada${falha && ', falha também'}`, async ({ page }) => {
      await abrir(page, `passo=4&segura-divisao${falha}`);
      await dividir(page, 2, 2);
      await continuar(page).click();
      await expect(page.getByText('5 de 5', { exact: true })).toBeVisible();
      await page.getByRole('button', { name: 'Voltar' }).click();
      await page.getByRole('button', { name: 'Tirar bloco 1' }).click();
      await soltar(page);
      expect(await blocos(page)).toEqual(TRES.slice(1));
      await expect(page.getByRole('alert')).toHaveCount(0);
    });
  }

  test('enquanto o núcleo não responde, outro clique não divide; tirar um bloco não troca o alvo', async ({ page }) => {
    await abrir(page, 'passo=4&segura-divisao');
    await dividir(page, 2, 2);
    await dividir(page, 3, 2);
    await page.getByRole('button', { name: 'Tirar bloco 1' }).click();
    expect(await chamadas(page, 'dividir_bloco')).toHaveLength(1);
    await page.evaluate(() => (window as unknown as { __soltar: () => void }).__soltar());
    await expect(campo(page, 'Nome', 3)).toHaveValue('Noite');
    await expect(campo(page, 'Nome', 1)).toBeFocused();
    expect(await blocos(page)).toEqual(['Tarde 1 14:00–16:00', 'Tarde 2 16:00–18:00', 'Noite 19:00–21:00']);
  });

  test('a linha não estoura a coluna no tamanho mínimo da janela', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await abrir(page, 'passo=4');
    await dividir(page, 2, 3);
    await expect(campo(page, 'Nome', 5)).toBeVisible();
    for (const n of [1, 5]) {
      const lixeira = await page.getByRole('button', { name: `Tirar bloco ${n}` }).boundingBox();
      const corta = await botao(page, n).boundingBox();
      if (!lixeira || !corta) throw new Error(`os botões do bloco ${n} não estão na tela`);
      expect(corta.x + corta.width).toBeLessThan(lixeira.x);
      expect(lixeira.x + lixeira.width).toBeLessThanOrEqual(860 - 64);
      expect([corta.width, corta.height]).toEqual([lixeira.width, lixeira.height]);
    }
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(1280);
  });
});

test.describe('Aviso de que não cabe', () => {
  const previa = (page: Page) => page.getByRole('complementary', { name: 'Prévia do seu plano' });
  const aviso = (page: Page) => previa(page).getByRole('status');
  const PASSAM = 'Física e Química passam de 31 de agosto, véspera da reta final.';
  const NAO = 'Humanas não termina: faltam blocos na grade.';
  const carregada = (page: Page) => expect(page.getByText('6 matérias', { exact: true })).toBeVisible();

  test('a prévia avisa nos passos 4 e 5, e não antes', async ({ page }) => {
    await abrir(page, 'passo=3&fim=misto');
    await carregada(page);
    await expect(page.getByText(PASSAM)).toHaveCount(0);
    await continuar(page).click();
    await expect(aviso(page)).toContainText(PASSAM);
    await expect(aviso(page)).toContainText(NAO);
    await expect(aviso(page)).toContainText('Se ainda faltar, depois do Começar troque um bloco em Configuração > Grade semanal.');
    // "plano que não cabe: aviso em vermelho" (docs/sistema/INDEX.md), na borda e no ícone
    const vermelho = 'rgb(201, 42, 42)';
    await expect(aviso(page).locator(':scope > div')).toHaveCSS('box-shadow', new RegExp(vermelho.replace(/[()]/g, '\\$&')));
    await expect(aviso(page).locator('svg')).toHaveCSS('color', vermelho);
    await continuar(page).click();
    await expect(page.getByText('5 de 5', { exact: true })).toBeVisible();
    await expect(aviso(page)).toContainText(PASSAM);
    for (const passo of [1, 2]) {
      await abrir(page, `passo=${passo}&fim=misto`);
      await expect(previa(page).getByText('Saudação')).toBeVisible();
      await expect(page.getByText(PASSAM)).toHaveCount(0);
    }
  });

  test('o Resumo avisa uma vez, o Ajustar leva ao passo 4 e o Começar fica ativo', async ({ page }) => {
    await abrir(page, 'passo=6&fim=misto');
    await carregada(page);
    await expect(page.getByText(PASSAM)).toHaveCount(1);
    await expect(page.getByText(NAO)).toHaveCount(1);
    await expect(previa(page).getByText(PASSAM)).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Começar' })).toBeEnabled();
    await page.getByRole('button', { name: `Ajustar: ${PASSAM}` }).click();
    await expect(page.getByText('4 de 5', { exact: true })).toBeVisible();
  });

  test('com erro no rascunho, o Resumo mostra o erro e nenhum aviso', async ({ page }) => {
    await abrir(page, 'passo=6&fim=passa');
    await expect(page.getByRole('region', { name: 'Não cabe' })).toBeVisible();
    await abrir(page, `passo=6&fim=passa&nome=${'x'.repeat(41)}`);
    await carregada(page);
    await expect(page.getByRole('region', { name: 'Falta acertar' })).toBeVisible();
    await expect(page.getByRole('region', { name: 'Não cabe' })).toHaveCount(0);
  });

  test('com tudo cabendo não há aviso', async ({ page }) => {
    for (const passo of [4, 6]) {
      await abrir(page, `passo=${passo}`);
      await carregada(page);
      await expect(page.getByText(/faltam blocos|véspera da reta final\.|a data limite\./)).toHaveCount(0);
      await expect(page.getByRole('button', { name: /^Ajustar: / })).toHaveCount(0);
    }
  });

  test('o aviso some quando a prévia seguinte vem sem ele', async ({ page }) => {
    await abrir(page, 'passo=4&fim=passam');
    await expect(aviso(page)).toContainText(PASSAM);
    await page.evaluate(() => ((window as unknown as { __cabe: boolean }).__cabe = true));
    await page.getByRole('button', { name: 'Tirar bloco 3' }).click();
    await expect(aviso(page)).toBeEmpty();
  });

  test('sem reta final, a frase fala da data limite', async ({ page }) => {
    await abrir(page, 'passo=4&fim=limite');
    await expect(aviso(page)).toContainText('Física passa de 7 de novembro, a data limite.');
  });

  for (const [largura, altura] of [[1366, 768], [1280, 720]]) {
    test(`nomes de 24 letras cabem na prévia e no Resumo em ${largura} × ${altura}`, async ({ page }) => {
      await page.setViewportSize({ width: largura, height: altura });
      for (const passo of [4, 6]) {
        await abrir(page, `passo=${passo}&fim=longo`);
        const caixa = passo === 4 ? aviso(page) : page.getByRole('region', { name: 'Não cabe' });
        await expect(caixa).toContainText('W'.repeat(24)); // sem espaço e larga: só cabe se quebrar no meio
        // nenhum filho passa da borda da caixa, e a página não rola para o lado
        expect(await caixa.evaluate((x) => [x, ...x.querySelectorAll('*')].filter((y) => y.getBoundingClientRect().right > x.getBoundingClientRect().right + 0.5 || y.scrollWidth > y.clientWidth + 1 && y.clientWidth > 0).length)).toBe(0);
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(largura);
      }
    });
  }
});

// Plano 11, tarefa 4.
test('no passo 4, "Tempo livre planejado" abre o texto dele', async ({ page }) => {
  await abrir(page, 'passo=4');
  await page.getByRole('button', { name: 'Tempo livre planejado', exact: true }).click();
  await expect(page.getByRole('dialog', { name: 'Tempo livre planejado', exact: true })).toContainText('Horas que o Bosco deixa vazias');
});
