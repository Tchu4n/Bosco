import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 14, tarefa 3: a página Simulados, no app inteiro (exemplo-hoje.html) com os comandos trocados por um falso.
type Chamada = { cmd: string; args: Record<string, unknown> };
const chamadas = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((x) => x.cmd === c).map((x) => x.args), cmd);
const aviso = (page: Page) => page.locator('[role="status"][aria-live="polite"]');
const titulo = (page: Page) => page.getByRole('heading', { level: 1, name: 'Simulados' });
const botao = (page: Page, nome: string) => page.getByRole('button', { name: nome, exact: true });
const tabela = (page: Page) => page.getByRole('table');
const cabecalhos = (page: Page) => tabela(page).getByRole('columnheader').allTextContents();
/** A linha de uma prova: o botão que a abre. */
const prova = (page: Page, nome: string) => tabela(page).getByRole('button', { name: nome, exact: true });
const celulas = (page: Page, nome: string) => prova(page, nome).locator('xpath=ancestor::tr').locator('th, td').allTextContents();
const registros = (page: Page) => page.locator('[data-registro]');
const opcoes = (page: Page, nome: string) => page.getByRole('button', { name: `Opções de ${nome}` });
const apagar = (page: Page) => page.getByRole('menuitem', { name: 'Apagar' }).click();
type Ia = { __iaApagaSimulado: (id: number) => void; __gravarFora: () => void };
/** A IA apaga um registro de outra conexão; com `avisa`, a versão muda e a tela relê. */
const ia = (page: Page, id: number, avisa = true) =>
  page.evaluate(
    ([x, mudar]) => {
      (window as unknown as Ia).__iaApagaSimulado(x as number);
      if (mudar) (window as unknown as Ia).__gravarFora();
    },
    [id, avisa],
  );

const R9 = 'ENEM 2012 Regular, sáb 9 jan';
const R2 = 'ENEM 2012 Regular, sáb 2 jan';

async function abrir(page: Page, consulta = 'simulados=cheio') {
  await page.clock.install({ time: new Date(2027, 0, 11, 9) });
  await page.goto(`/exemplo-hoje.html?${consulta}`);
  await page.getByRole('link', { name: 'Simulados', exact: true }).click();
  await expect(titulo(page)).toBeFocused();
}

test('o menu abre a página, com o foco no título e o item marcado', async ({ page }) => {
  await abrir(page);
  await expect(page.getByRole('link', { name: 'Simulados', exact: true })).toHaveAttribute('aria-current', 'page');
  await expect(botao(page, 'Registrar simulado')).toBeVisible();
});

test('sem plano, o quadro leva a montar o plano', async ({ page }) => {
  await abrir(page, 'situacao=SemPlano');
  await expect(page.getByText('Plano ainda não criado')).toBeVisible();
  await expect(botao(page, 'Registrar simulado')).toHaveCount(0);
  await expect(botao(page, 'Nova categoria')).toHaveCount(0);
  await botao(page, 'Montar o plano').click();
  await expect(titulo(page)).toHaveCount(0);
});

test('sem categoria, oferece as do ENEM e a nova, sem o botão de registrar', async ({ page }) => {
  await abrir(page, 'x=1');
  await expect(page.getByRole('heading', { name: 'Nenhuma categoria de simulado' })).toBeVisible();
  await expect(botao(page, 'Nova categoria')).toBeVisible();
  await expect(botao(page, 'Registrar simulado')).toHaveCount(0);

  await botao(page, 'Usar as do ENEM').click();
  await expect(aviso(page)).toContainText('Categorias do ENEM criadas');
  await expect(botao(page, 'Treinamento ENEM')).toBeVisible();
  await expect(titulo(page)).toBeFocused();
  expect(await chamadas(page, 'usar_categorias_do_enem')).toHaveLength(1);
  await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
  await expect(botao(page, 'Usar as do ENEM')).toBeVisible();
});

test('o clique duplo em "Usar as do ENEM" grava uma vez, e o aviso fica com o Desfazer', async ({ page }) => {
  await abrir(page, 'lento'); // o quadro ainda está lá no segundo clique
  await botao(page, 'Usar as do ENEM').dblclick();
  await expect(aviso(page)).toContainText('Categorias do ENEM criadas');
  expect(await chamadas(page, 'usar_categorias_do_enem')).toHaveLength(1);
});

test('Enter duas vezes em "Usar as do ENEM" também grava uma vez', async ({ page }) => {
  await abrir(page, 'lento');
  await botao(page, 'Usar as do ENEM').focus();
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await expect(aviso(page)).toContainText('Categorias do ENEM criadas');
  expect(await chamadas(page, 'usar_categorias_do_enem')).toHaveLength(1);
});

test('sem registro na categoria, o quadro com o botão de registrar', async ({ page }) => {
  await abrir(page, 'simulados=vazio');
  await expect(page.getByRole('heading', { name: 'Nenhum simulado registrado' })).toBeVisible();
  await expect(botao(page, 'Registrar simulado')).toHaveCount(2);
  await expect(tabela(page)).toHaveCount(0);
});

test('a pílula da semana, e o "?" da página', async ({ page }) => {
  await abrir(page, 'simulados=cheio&pendencias=cheio');
  await expect(page.getByText('Semana 2 de 34')).toBeVisible();
  await expect(page.locator('header').getByText(/pendências|para hoje/)).toHaveCount(0);
  await botao(page, 'O que dá para fazer aqui').click();
  await expect(page.getByRole('dialog', { name: /.*/ }).getByRole('listitem')).toHaveCount(5);
});

test('as pílulas trocam a tabela e dizem qual está ligada', async ({ page }) => {
  await abrir(page);
  await expect(botao(page, 'ENEM')).toHaveAttribute('aria-pressed', 'true');
  await expect(botao(page, 'Treinamento ENEM')).toHaveAttribute('aria-pressed', 'false');
  await botao(page, 'Treinamento ENEM').click();
  await expect(botao(page, 'Treinamento ENEM')).toHaveAttribute('aria-pressed', 'true');
  await expect(botao(page, 'ENEM')).toHaveAttribute('aria-pressed', 'false');
  await expect(prova(page, 'Lista 4')).toBeVisible();
  await expect(botao(page, 'Editar a categoria Treinamento ENEM')).toBeVisible();
  await botao(page, 'ENCCEJA · Fatec · UERJ').click();
  await expect(page.getByRole('heading', { name: 'Nenhum simulado registrado' })).toBeVisible();
});

test('a categoria escolhida some por Desfazer: abre a primeira', async ({ page }) => {
  await abrir(page, 'x=1');
  await botao(page, 'Usar as do ENEM').click();
  await botao(page, 'Treinamento ENEM').click();
  await page.keyboard.press('Control+z');
  await expect(botao(page, 'Usar as do ENEM')).toBeVisible();
  await page.keyboard.press('Control+Shift+z');
  await expect(botao(page, 'ENEM')).toHaveAttribute('aria-pressed', 'true');
});

test('com áreas: uma coluna por área e o total, com "—" no que não foi feito, na ordem do núcleo', async ({ page }) => {
  await abrir(page);
  expect(await cabecalhos(page)).toEqual(['Prova', 'Data', 'Linguagens', 'Humanas', 'Natureza', 'Matemática', 'Total']);
  expect(await celulas(page, 'ENEM 2012 Regular')).toEqual(['ENEM 2012 Regular', 'sáb 9 jan', '31/45', '29/45', '—', '18/25', '78/115']);
  expect(await celulas(page, 'ENEM 2012 Regular · 2ª vez')).toEqual(['ENEM 2012 Regular · 2ª vez', 'ter 5 jan', '33/45', '—', '—', '—', '33/45']);
  expect(await celulas(page, 'ENEM 2009 PPL')).toEqual(['ENEM 2009 PPL', 'sáb 16 mai 2026', '—', '—', '—', '—', '—']);
  await expect(tabela(page).locator('tbody th')).toHaveText(['ENEM 2012 Regular', 'ENEM 2012 Regular · 2ª vez', 'ENEM 2009 PPL']);
});

test('sem áreas: acertos, acerto, tempo e o resultado com ícone e texto', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Treinamento ENEM').click();
  expect(await cabecalhos(page)).toEqual(['Prova', 'Data', 'Acertos', 'Acerto', 'Tempo', 'Resultado']);
  expect(await celulas(page, 'Lista 4')).toEqual(['Lista 4', 'sex 8 jan', '13/15', '86%', '36 min', 'Dentro do tempo']);
  expect(await celulas(page, 'Lista 3')).toEqual(['Lista 3', 'qui 7 jan', '12/15', '80%', '52 min', 'Acertou, passou do tempo']);
  expect(await celulas(page, 'Lista 2')).toEqual(['Lista 2', 'qua 6 jan', '8/15', '53%', '22 min', 'Rápida, abaixo de 60%']);
  expect(await celulas(page, 'Lista 1')).toEqual(['Lista 1', 'ter 5 jan', '10/15', '66%', '—', '—']);
  await expect(tabela(page).locator('[data-resultado] svg')).toHaveCount(3);
});

test('sem áreas e sem meta, não há a coluna Resultado', async ({ page }) => {
  await abrir(page, 'simulados=sem-meta');
  expect(await cabecalhos(page)).toEqual(['Prova', 'Data', 'Acertos', 'Acerto', 'Tempo']);
  await prova(page, 'Lista 1').click();
  await expect(page.locator('tbody td[colspan]')).toHaveAttribute('colspan', '5');
});

test('a linha que a pessoa fechou continua fechada quando o Desfazer devolve um registro', async ({ page }) => {
  await abrir(page);
  const linha = prova(page, 'ENEM 2012 Regular');
  await linha.click();
  await opcoes(page, R2).click();
  await apagar(page);
  await expect(registros(page)).toHaveCount(1);
  await linha.click();
  await expect(linha).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press('Control+z');
  await expect(aviso(page)).not.toContainText('Apagado');
  await expect(page.locator('[data-linha="4 5"]')).toBeVisible();
  await expect(linha).toHaveAttribute('aria-expanded', 'false');
});

test('a linha abre e fecha com clique, Enter e Espaço; dentro, cada registro com o menu', async ({ page }) => {
  await abrir(page);
  const linha = prova(page, 'ENEM 2012 Regular');
  await expect(linha).toHaveAttribute('aria-expanded', 'false');
  await expect(registros(page)).toHaveCount(0);

  // o clique em qualquer célula da linha
  await linha.locator('xpath=ancestor::tr').getByRole('cell', { name: '31/45' }).click();
  await expect(linha).toHaveAttribute('aria-expanded', 'true');
  await expect(registros(page)).toHaveText([/sáb 2 jan.*Linguagens 31\/45/, /sáb 9 jan.*Humanas 29\/45.*Matemática 18\/25.*5h12/]);
  await linha.click();
  await expect(linha).toHaveAttribute('aria-expanded', 'false');

  await linha.focus();
  await page.keyboard.press('Enter');
  await expect(linha).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press(' ');
  await expect(linha).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press(' ');
  await opcoes(page, R2).click();
  await expect(page.getByRole('menuitem')).toHaveText(['Editar', 'Apagar']);
});

test('abrir outra linha pelo mouse não puxa o foco de volta para a que o tinha', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2012 Regular').focus();
  await prova(page, 'ENEM 2009 PPL').locator('xpath=ancestor::tr').getByRole('cell').first().click();
  await expect(registros(page)).toHaveCount(1);
  await expect(prova(page, 'ENEM 2012 Regular')).not.toBeFocused();
});

test('a prova só marcada e a lista dizem o que há no registro', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2009 PPL').click();
  await expect(registros(page)).toHaveText(/só marcada como feita/i);
  await botao(page, 'Treinamento ENEM').click();
  await prova(page, 'Lista 4').click();
  await expect(registros(page).last()).toContainText('13/15');
  await expect(registros(page).last()).toContainText('36 min');
});

test('apagar avisa com Desfazer, e o foco vai para o registro seguinte, a linha seguinte ou o título', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2012 Regular').click();
  await opcoes(page, R2).click();
  await apagar(page);
  await expect(aviso(page)).toContainText('Apagado: ENEM 2012 Regular');
  await expect(registros(page)).toHaveCount(1);
  await expect(opcoes(page, R9)).toBeFocused();
  expect(await chamadas(page, 'apagar_simulado')).toMatchObject([{ id: 4 }]);

  await opcoes(page, R9).click();
  await apagar(page);
  await expect(prova(page, 'ENEM 2012 Regular · 2ª vez')).toBeFocused();

  await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
  await expect(registros(page)).toHaveText(/Humanas 29/);

  await botao(page, 'Treinamento ENEM').click();
  await prova(page, 'Lista 1').click();
  await opcoes(page, 'Lista 1, ter 5 jan').click();
  await apagar(page);
  await expect(prova(page, 'Lista 1')).toHaveCount(0);
  await expect(titulo(page)).toBeFocused();
});

test('abrir uma janela fecha o aviso, que agiria por baixo dela', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2009 PPL').click();
  await opcoes(page, 'ENEM 2009 PPL, sáb 16 mai 2026').click();
  await apagar(page);
  await expect(aviso(page)).toContainText('Apagado');
  await botao(page, 'Registrar simulado').click();
  await expect(aviso(page)).toBeEmpty();
});

test('a recusa de apagar é dita no aviso', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2012 Regular').click();
  await opcoes(page, R2).click();
  // apagado fora, antes de a tela reler
  await ia(page, 4, false);
  await apagar(page);
  await expect(aviso(page)).toContainText('Este simulado mudou depois');
});

test('Ctrl+Z, o Desfazer do menu e uma gravação da IA atualizam a tabela sem sair da página', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2009 PPL').click();
  await opcoes(page, 'ENEM 2009 PPL, sáb 16 mai 2026').click();
  await apagar(page);
  await expect(prova(page, 'ENEM 2009 PPL')).toHaveCount(0);
  await page.keyboard.press('Control+z');
  await expect(prova(page, 'ENEM 2009 PPL')).toBeVisible();
  await page.keyboard.press('Control+Shift+z');
  await expect(prova(page, 'ENEM 2009 PPL')).toHaveCount(0);
  await botao(page, 'Desfazer').first().click();
  await expect(prova(page, 'ENEM 2009 PPL')).toBeVisible();
  await ia(page, 6);
  await page.clock.runFor(600);
  await expect(prova(page, 'ENEM 2012 Regular · 2ª vez')).toHaveCount(0);
  await expect(titulo(page)).toBeVisible();
});

test('o registro focado que a IA apaga passa o foco ao seguinte', async ({ page }) => {
  await abrir(page);
  await prova(page, 'ENEM 2012 Regular').click();
  await opcoes(page, R2).focus();
  await ia(page, 4);
  await page.clock.runFor(600);
  await expect(opcoes(page, R9)).toBeFocused();
});

test('falha na leitura: o aviso aparece e a tabela de antes fica', async ({ page }) => {
  await abrir(page);
  await page.evaluate(() => ((window as unknown as { __simuladosFalham: boolean }).__simuladosFalham = true));
  await ia(page, 6);
  await page.clock.runFor(600);
  await expect(page.getByRole('alert')).toContainText('os simulados não puderam ser lidos');
  await expect(prova(page, 'ENEM 2012 Regular · 2ª vez')).toBeVisible();
});

test('falha na leitura dos simulados não esconde o dia', async ({ page }) => {
  await page.clock.install({ time: new Date(2027, 0, 11, 9) });
  await page.goto('/exemplo-hoje.html?falha-simulados');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Segunda, 11 de janeiro');
  await expect(page.getByRole('alert')).toContainText('os simulados não puderam ser lidos');
});

test('10 áreas em 1280×720 rolam no cartão, com a Prova parada; o nome comprido é cortado e inteiro na linha aberta', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, 'simulados=largo');
  const nome = 'Vestibular unificado das estaduais, segunda fase, caderno 12';
  const linha = prova(page, `${nome} · 2ª vez`);
  const cortado = linha.locator('[data-nome]');
  expect(await cortado.evaluate((e) => e.scrollWidth > e.clientWidth)).toBe(true);
  await expect(cortado).toHaveAttribute('title', nome);
  await expect(linha).toContainText('2ª vez');

  const rolagem = page.locator('[data-rolagem]');
  expect(await rolagem.evaluate((e) => e.scrollWidth > e.clientWidth)).toBe(true);
  const pagina = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
  expect(pagina).toBe(true);
  const antes = (await linha.boundingBox())?.x;
  await rolagem.evaluate((e) => (e.scrollLeft = e.scrollWidth));
  expect((await linha.boundingBox())?.x).toBeCloseTo(antes ?? 0, 0);

  // e pelo teclado
  await rolagem.evaluate((e) => (e.scrollLeft = 0));
  await linha.focus();
  await page.keyboard.press('Shift+Tab');
  await expect(rolagem).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => rolagem.evaluate((e) => e.scrollLeft)).toBeGreaterThan(0);

  // aberta, o nome inteiro e o menu ficam à vista, com a tabela rolada
  await rolagem.evaluate((e) => (e.scrollLeft = e.scrollWidth));
  await linha.click();
  await expect(registros(page).first()).toBeVisible();
  await expect(page.locator('[data-inteiro]')).toHaveText(`${nome} · 2ª vez`);
  await expect(page.locator('[data-inteiro]')).toBeInViewport({ ratio: 1 });
  await expect(opcoes(page, `${nome}, sáb 9 jan`)).toBeInViewport({ ratio: 1 });
});

// Plano 14, tarefa 4: as janelas Registrar simulado e Categoria.
const dialogo = (page: Page, nome: string) => page.getByRole('dialog', { name: nome, exact: true });
const registrar = (page: Page) => dialogo(page, 'Registrar simulado');
const editando = (page: Page) => dialogo(page, 'Editar simulado');
const nova = (page: Page) => dialogo(page, 'Nova categoria de simulado');
const editarCategoria = (page: Page) => dialogo(page, 'Editar categoria de simulado');
const prov = (j: Locator) => j.getByRole('combobox', { name: 'Prova' });
const escolhida = (j: Locator) => j.getByRole('combobox', { name: 'Categoria', exact: true });
const campo = (j: Locator, nome: string) => j.getByRole('textbox', { name: nome, exact: true });
const acertos = (j: Locator, area: string) => campo(j, `Acertos de ${area}`);
const questoes = (j: Locator, area: string) => campo(j, `Questões de ${area}`);
const salvar = (j: Locator) => j.getByRole('button', { name: /^(Registrar|Salvar|Criar categoria)$/ });
const segunda = (j: Locator) => j.getByText(/Este registro vai para a 2ª vez\. Para somar ao que já anotou, edite aquele registro\./);
const salvos = (page: Page) => chamadas(page, 'salvar_simulado');
const iaMuda = (page: Page, id: number, nome: string) =>
  page.evaluate(
    ([x, n]) => {
      (window as unknown as { __iaMudaSimulado: (id: number, prova: string) => void }).__iaMudaSimulado(x as number, n as string);
      (window as unknown as Ia).__gravarFora();
    },
    [id, nome],
  );
const iaApagaCategoria = (page: Page, id: number) =>
  page.evaluate((x) => {
    (window as unknown as { __iaApagaCategoriaDeSimulado: (id: number) => void }).__iaApagaCategoriaDeSimulado(x);
    (window as unknown as Ia).__gravarFora();
  }, id);

async function novoRegistro(page: Page, consulta?: string) {
  await abrir(page, consulta);
  await botao(page, 'Registrar simulado').first().click();
  await expect(prov(registrar(page))).toBeFocused();
  return registrar(page);
}
async function editarR9(page: Page) {
  await abrir(page);
  await prova(page, 'ENEM 2012 Regular').click();
  await opcoes(page, R9).click();
  await page.getByRole('menuitem', { name: 'Editar' }).click();
  await expect(prov(editando(page))).toBeFocused();
  return editando(page);
}

test('registrar: abre com a categoria da página, hoje e o foco em Prova; uma área, ou só o nome, já grava', async ({ page }) => {
  let j = await novoRegistro(page);
  await expect(escolhida(j)).toHaveValue('ENEM');
  await expect(campo(j, 'Data')).toHaveValue('11 / 01 / 2027');
  await expect(salvar(j)).toHaveAttribute('aria-disabled', 'true');
  await prov(j).fill('ENEM 2013 Regular');
  await acertos(j, 'Humanas').fill('20');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(aviso(page)).toContainText('Simulado registrado');
  await expect(prova(page, 'ENEM 2013 Regular')).toBeVisible();
  await expect(botao(page, 'Registrar simulado')).toBeFocused();

  await botao(page, 'Registrar simulado').click();
  j = registrar(page);
  await expect(prov(j)).toHaveValue('');
  await prov(j).fill('Só a prova');
  await prov(j).press('Enter');
  await expect(j).toHaveCount(0);
  expect(await salvos(page)).toMatchObject([
    { mostrado: null, dados: { categoria: 1, prova: 'ENEM 2013 Regular', data: '2027-01-11', minutos: null, acertos: [{ area: 2, certas: 20, questoes: 45 }] } },
    { mostrado: null, dados: { prova: 'Só a prova', acertos: [] } },
  ]);

  await botao(page, 'Treinamento ENEM').click();
  await botao(page, 'Registrar simulado').click();
  await expect(escolhida(registrar(page))).toHaveValue('Treinamento ENEM');
});

test('registrar noutra categoria abre a dela: o registro novo fica à vista', async ({ page }) => {
  const j = await novoRegistro(page);
  await escolhida(j).click();
  await page.getByRole('option', { name: 'Treinamento ENEM' }).click();
  await prov(j).fill('Lista 90');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(botao(page, 'Treinamento ENEM')).toHaveAttribute('aria-pressed', 'true');
  await expect(prova(page, 'Lista 90')).toBeVisible();
  await expect(botao(page, 'Registrar simulado')).toBeFocused();
});

test('registrar: a categoria muda os campos de acertos e deixa nome, data e tempo; em branco não vai, zero vai', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('Prova nova');
  await campo(j, 'Data').fill('03/01/2027');
  await campo(j, 'Tempo (opcional)').fill('5h7');
  await escolhida(j).click();
  await page.getByRole('option', { name: 'ENCCEJA · Fatec · UERJ' }).click();
  await expect(acertos(j, 'Linguagens')).toHaveCount(0);
  await expect(questoes(j, 'Matemática')).toHaveValue('30');
  await expect(prov(j)).toHaveValue('Prova nova');
  await expect(campo(j, 'Data')).toHaveValue('03 / 01 / 2027');
  await expect(campo(j, 'Tempo (opcional)')).toHaveValue('5h7');
  await escolhida(j).click();
  await page.getByRole('option', { name: 'ENEM', exact: true }).click();
  await acertos(j, 'Natureza').fill('0');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  expect((await salvos(page))[0]).toMatchObject({ dados: { categoria: 1, data: '2027-01-03', minutos: 307, acertos: [{ area: 3, certas: 0, questoes: 45 }] } });
  expect((await salvos(page))[0]).toHaveProperty('dados.acertos.length', 1);
});

test('registrar: o total soma o preenchido, e o "de N" muda só naquele registro', async ({ page }) => {
  let j = await novoRegistro(page);
  await expect(j.locator('[data-total]')).toHaveText('');
  await acertos(j, 'Linguagens').fill('35');
  await expect(j.locator('[data-total]')).toHaveText('35 de 45');
  await acertos(j, 'Matemática').fill('05');
  await questoes(j, 'Matemática').fill('25');
  await expect(j.locator('[data-total]')).toHaveText('40 de 70');
  await prov(j).fill('Prova curta');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  expect((await salvos(page))[0]).toMatchObject({ dados: { acertos: [{ area: 1, certas: 35, questoes: 45 }, { area: 4, certas: 5, questoes: 25 }] } });
  await botao(page, 'Registrar simulado').click();
  j = registrar(page);
  await expect(questoes(j, 'Matemática')).toHaveValue('45');
});

test('registrar: "19" de "30" continua 19 de 30 ao reabrir', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('Lista torta');
  await acertos(j, 'Humanas').pressSequentially('19');
  await questoes(j, 'Humanas').fill('30');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await prova(page, 'Lista torta').click();
  await opcoes(page, 'Lista torta, seg 11 jan').click();
  await page.getByRole('menuitem', { name: 'Editar' }).click();
  await expect(acertos(editando(page), 'Humanas')).toHaveValue('19');
  await expect(questoes(editando(page), 'Humanas')).toHaveValue('30');
});

test('registrar: o que não é número inteiro fica como está, com o aviso no campo, e não grava', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('Prova nova');
  const a = acertos(j, 'Linguagens');
  for (const ruim of ['4,5', '3/5', '-3', 'abc']) {
    await a.fill(''); // `fill` escreve de uma vez, como colar
    await a.fill(ruim);
    await expect(a).toHaveValue(ruim);
    await expect(j.getByText('Use só números inteiros.')).toHaveCount(1);
    await expect(a).toHaveAttribute('aria-invalid', 'true');
    await a.press('Enter');
  }
  await a.fill('');
  await a.pressSequentially('4,5');
  await expect(a).toHaveValue('4,5');
  await a.fill('46');
  await expect(j.getByText('No máximo 45.')).toBeVisible();
  await a.press('Enter');
  await a.fill('10');
  await questoes(j, 'Linguagens').fill('');
  await expect(j.getByText('De 1 a 1.000.')).toBeVisible();
  await a.press('Enter');
  await questoes(j, 'Linguagens').fill('1001');
  await expect(j.getByText('De 1 a 1.000.')).toBeVisible();
  await questoes(j, 'Linguagens').fill('45');
  await campo(j, 'Tempo (opcional)').fill('4,5');
  await expect(j.getByText('Use 5h12, 5:12 ou 45 min.')).toBeVisible();
  await expect(salvar(j)).toHaveAttribute('aria-disabled', 'true');
  await a.press('Enter');
  expect(await salvos(page)).toEqual([]);
  await campo(j, 'Tempo (opcional)').fill('45 min');
  await a.press('Enter');
  await expect(j).toHaveCount(0);
  expect(await salvos(page)).toMatchObject([{ dados: { minutos: 45 } }]);
});

test('registrar: as sugestões vêm na ordem do núcleo, escolhem-se pelo teclado, e a escolhida diz o que já tem', async ({ page }) => {
  const j = await novoRegistro(page);
  await expect(page.getByRole('option')).toHaveCount(0); // o foco sozinho não abre a lista em cima dos campos
  await prov(j).pressSequentially('ENEM');
  await expect(page.getByRole('option')).toHaveText(['ENEM 2012 Regular', 'ENEM 2010 Regular', 'ENEM 2009 PPL']);
  await prov(j).press('Escape'); // fecha só a lista
  await expect(page.getByRole('option')).toHaveCount(0);
  await expect(j).toBeVisible();
  await prov(j).press('ArrowDown');
  await prov(j).press('ArrowDown');
  await prov(j).press('Enter');
  await expect(prov(j)).toHaveValue('ENEM 2010 Regular');
  await expect(j.getByText('Já tem Linguagens e Humanas.')).toBeVisible();
  expect(await salvos(page)).toEqual([]);
  await prov(j).fill('  enem 2012   regular ');
  await expect(j.getByText('Já tem Linguagens, Humanas e Matemática.')).toBeVisible();
  // um nome que não há: um Esc só fecha a janela
  await prov(j).fill('Outra');
  await expect(j.getByText(/^Já tem/)).toHaveCount(0);
  await prov(j).press('Escape');
  await expect(j).toHaveCount(0);
});

test('registrar: o aviso da 2ª vez vem do núcleo e acompanha o nome, a data e as áreas', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('ENEM 2012 Regular');
  await expect(segunda(j)).toHaveCount(0); // sem acerto nenhum, não há o que somar
  await acertos(j, 'Linguagens').fill('30');
  await expect(segunda(j)).toBeVisible();
  await acertos(j, 'Linguagens').fill('');
  await acertos(j, 'Natureza').fill('30');
  await expect(segunda(j)).toHaveCount(0);
  await acertos(j, 'Linguagens').fill('30');
  await expect(segunda(j)).toBeVisible();
  await prov(j).fill('Outra');
  await expect(segunda(j)).toHaveCount(0);
  await prov(j).fill('ENEM 2012 Regular');
  await expect(segunda(j)).toBeVisible();
  await campo(j, 'Data').fill('02/01/2027');
  await expect.poll(async () => (await chamadas(page, 'lugar_do_simulado')).at(-1)).toMatchObject({ id: null, dados: { categoria: 1, prova: 'ENEM 2012 Regular', data: '2027-01-02', acertos: [{ area: 1 }, { area: 3 }] } });
});

test('registrar: a resposta atrasada de uma consulta antiga não troca o aviso', async ({ page }) => {
  const j = await novoRegistro(page, 'simulados=cheio&lento-lugar');
  await acertos(j, 'Linguagens').fill('30');
  await prov(j).fill('ENEM 2012 Regular');
  await expect.poll(async () => (await chamadas(page, 'lugar_do_simulado')).length).toBeGreaterThan(0);
  await prov(j).fill('Outra');
  await page.clock.runFor(2000);
  await expect(segunda(j)).toHaveCount(0);
});

test('registrar: na categoria com meta o nome vem com o seguinte, e trocar de categoria não mexe no que a pessoa escreveu', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Treinamento ENEM').click();
  await botao(page, 'Registrar simulado').click();
  const j = registrar(page);
  await expect(prov(j)).toHaveValue('Lista 5');
  await expect(acertos(j, 'Linguagens')).toHaveCount(0);
  await expect(campo(j, 'Questões')).toHaveValue('15');
  const trocar = async (nome: string) => {
    await escolhida(j).click();
    await page.getByRole('option', { name: nome, exact: true }).click();
  };
  await trocar('ENEM');
  await expect(prov(j)).toHaveValue('');
  await trocar('Treinamento ENEM');
  await expect(prov(j)).toHaveValue('Lista 5');
  await prov(j).fill('Minha lista');
  await trocar('ENEM');
  await expect(prov(j)).toHaveValue('Minha lista');
  await trocar('Treinamento ENEM');
  await campo(j, 'Acertos').fill('12');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  expect(await salvos(page)).toMatchObject([{ dados: { categoria: 2, prova: 'Minha lista', acertos: [{ area: 0, certas: 12, questoes: 15 }] } }]);
});

test('editar: traz tudo, com a categoria parada e o "de N" gravado', async ({ page }) => {
  const j = await editarR9(page);
  await expect(escolhida(j)).toBeDisabled();
  await expect(prov(j)).toHaveValue('ENEM 2012 Regular');
  await expect(campo(j, 'Data')).toHaveValue('09 / 01 / 2027');
  await expect(campo(j, 'Tempo (opcional)')).toHaveValue('5h12');
  await expect(acertos(j, 'Linguagens')).toHaveValue('');
  await expect(questoes(j, 'Linguagens')).toHaveValue('45');
  await expect(acertos(j, 'Humanas')).toHaveValue('29');
  await expect(acertos(j, 'Matemática')).toHaveValue('18');
  await expect(questoes(j, 'Matemática')).toHaveValue('25');
  await acertos(j, 'Humanas').fill('31');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(aviso(page)).toContainText('Simulado salvo');
  const [pedido] = await salvos(page);
  expect(pedido).toMatchObject({ mostrado: { id: 5, simulado: { acertos: [{ area: 2, certas: 29 }, { area: 4, certas: 18 }] } }, dados: { acertos: [{ area: 2, certas: 31 }, { area: 4, certas: 18, questoes: 25 }] } });
  expect((await chamadas(page, 'lugar_do_simulado'))[0]).toMatchObject({ id: 5 });
});

test('editar: salvar sem mudar nada só fecha', async ({ page }) => {
  const j = await editarR9(page);
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(aviso(page)).toBeEmpty();
});

test('o registro mudou com a janela aberta: a recusa fica na janela, com o digitado, e salvar de novo grava', async ({ page }) => {
  const j = await editarR9(page);
  await acertos(j, 'Humanas').fill('31');
  await iaMuda(page, 5, 'Outro nome');
  await page.clock.runFor(600);
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Este simulado mudou depois');
  await expect(acertos(j, 'Humanas')).toHaveValue('31');
  await expect(prov(j)).toHaveValue('Outro nome'); // o que a pessoa não tocou segue o registro
  await expect(aviso(page)).toBeEmpty();
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(aviso(page)).toContainText('Simulado salvo');
});

test('a categoria apagada com a janela aberta: a recusa fica na janela, com o digitado', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('Prova nova');
  await acertos(j, 'Natureza').fill('22');
  await iaApagaCategoria(page, 1);
  await page.clock.runFor(600);
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Esta categoria mudou depois');
  await expect(escolhida(j)).toHaveValue('ENEM');
  await expect(acertos(j, 'Natureza')).toHaveValue('22');
  await expect(prov(j)).toHaveValue('Prova nova');
});

test('a data de amanhã é recusada no campo dela', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('Prova nova');
  await campo(j, 'Data').fill('12/01/2027');
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Confira a data: de 1º/01/2000 até hoje.');
  await expect(campo(j, 'Data')).toHaveAttribute('aria-invalid', 'true');
});

test('o aviso com Desfazer espera enquanto a janela está aberta', async ({ page }) => {
  await abrir(page, 'simulados=cheio&lento');
  await prova(page, 'ENEM 2009 PPL').click();
  await opcoes(page, 'ENEM 2009 PPL, sáb 16 mai 2026').click();
  await apagar(page);
  await botao(page, 'Registrar simulado').click(); // antes de a gravação responder
  await expect(registrar(page)).toBeVisible();
  await page.clock.runFor(1000);
  await expect.poll(() => tabela(page).locator('tbody').count()).toBe(2); // gravou e releu
  await expect(aviso(page)).toBeEmpty();
  await page.keyboard.press('Escape');
  await expect(aviso(page)).toContainText('Apagado: ENEM 2009 PPL');
});

test('registrar e abrir de novo logo depois: o aviso da primeira não aparece por cima', async ({ page }) => {
  const j = await novoRegistro(page);
  await prov(j).fill('Prova nova');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await botao(page, 'Registrar simulado').click();
  await expect(registrar(page)).toBeVisible();
  await expect(aviso(page)).toBeEmpty();
});

test('o clique duplo em Registrar grava uma vez; o Esc fecha e devolve o foco a quem abriu', async ({ page }) => {
  const j = await novoRegistro(page, 'simulados=cheio&lento');
  await page.keyboard.press('Escape');
  await expect(j).toHaveCount(0);
  await expect(botao(page, 'Registrar simulado')).toBeFocused();
  await botao(page, 'Registrar simulado').press('Enter');
  await prov(j).fill('Prova nova');
  await salvar(j).dblclick();
  await page.clock.runFor(1000);
  await expect(j).toHaveCount(0);
  expect(await salvos(page)).toHaveLength(1);

  await prova(page, 'ENEM 2012 Regular').click();
  await opcoes(page, R9).click();
  await page.getByRole('menuitem', { name: 'Editar' }).click();
  await expect(prov(editando(page))).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(opcoes(page, R9)).toBeFocused();
});

test('com "reduzir movimento", fechar a janela também devolve o foco a quem a abriu', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await abrir(page);
  await botao(page, 'Nova categoria').click();
  await expect(campo(nova(page), 'Nome')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(nova(page)).toHaveCount(0);
  await page.waitForTimeout(100); // o foco volta num relógio
  await expect(botao(page, 'Nova categoria')).toBeFocused();
});

test('registrar pelo quadro sem registro: o botão some com ele, e o foco vai para o título', async ({ page }) => {
  await abrir(page, 'simulados=vazio');
  await page.getByRole('main').locator('section').getByRole('button', { name: 'Registrar simulado' }).click();
  await prov(registrar(page)).fill('Prova nova');
  await salvar(registrar(page)).click();
  await expect(registrar(page)).toHaveCount(0);
  await expect(titulo(page)).toBeFocused();
});

test('nova categoria com áreas: nome, cor, questões, tirar e o limite de 10', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Nova categoria').click();
  const j = nova(page);
  await expect(campo(j, 'Nome')).toBeFocused();
  await expect(j.getByRole('button', { name: 'Com áreas' })).toHaveAttribute('aria-pressed', 'true');
  await expect(salvar(j)).toHaveAttribute('aria-disabled', 'true');
  await campo(j, 'Nome').fill('UERJ');
  await campo(j, 'Área 1').fill('Linguagens');
  await campo(j, 'Questões da área 1').fill('15');
  await j.getByRole('button', { name: 'Cor de Linguagens' }).click();
  await page.getByRole('button', { name: 'Laranja', exact: true }).click();
  await expect(j.getByRole('button', { name: 'Cor de Linguagens' })).toBeFocused();
  await expect(j.getByRole('button', { name: /^Tirar/ })).toHaveCount(0); // pelo menos uma
  const mais = j.getByRole('button', { name: 'Área', exact: true });
  for (let i = 2; i <= 10; i++) {
    await mais.click();
    await expect(campo(j, `Área ${i}`)).toBeFocused();
  }
  await expect(mais).toHaveCount(0);
  await expect(campo(j, 'Questões da área 10')).toHaveValue('15');
  for (let i = 10; i > 2; i--) await j.getByRole('button', { name: 'Tirar a área 3' }).click();
  await expect(mais).toBeVisible();
  await campo(j, 'Área 2').fill('Matemática');
  await campo(j, 'Questões da área 2').fill('4,5');
  await expect(j.getByText('Use só números inteiros.')).toBeVisible();
  await campo(j, 'Questões da área 2').fill('');
  await expect(j.getByText('De 1 a 1.000.')).toBeVisible();
  await campo(j, 'Questões da área 2').fill('20');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(aviso(page)).toContainText('Categoria salva');
  await expect(botao(page, 'UERJ')).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('heading', { name: 'Nenhum simulado registrado' })).toBeVisible();
  expect(await chamadas(page, 'salvar_categoria_de_simulado')).toEqual([
    { mostrada: null, categoria: { nome: 'UERJ', apagada: null, formato: { Areas: [{ id: 0, nome: 'Linguagens', cor: 'materia/lin', questoes: 15 }, { id: 0, nome: 'Matemática', cor: expect.stringMatching(/^materia\//), questoes: 20 }] } } },
  ]);
});

test('nova categoria, prova inteira: questões e meta de tempo; nome repetido é dito no campo', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Nova categoria').click();
  const j = nova(page);
  await campo(j, 'Nome').fill('enem');
  await j.getByRole('button', { name: 'Prova inteira' }).click();
  await expect(campo(j, 'Área 1')).toHaveCount(0);
  await campo(j, 'Questões').fill('60');
  await campo(j, 'Meta de tempo (opcional)').fill('abc');
  await expect(j.getByText('Use 5h12, 5:12 ou 45 min.')).toBeVisible();
  await expect(salvar(j)).toHaveAttribute('aria-disabled', 'true');
  await campo(j, 'Meta de tempo (opcional)').fill('1h30');
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Já existe uma categoria com esse nome.');
  await expect(campo(j, 'Nome')).toHaveAttribute('aria-invalid', 'true');
  await expect(campo(j, 'Questões')).toHaveValue('60');
  await campo(j, 'Nome').fill('Vestibular');
  await expect(j.getByRole('alert')).toHaveCount(0);
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(botao(page, 'Vestibular')).toHaveAttribute('aria-pressed', 'true');
  expect((await chamadas(page, 'salvar_categoria_de_simulado')).at(-1)).toMatchObject({ categoria: { formato: { Inteira: { questoes: 60, meta: 90 } } } });
});

test('editar categoria: a área em uso não sai e o formato não muda, cada um com o motivo', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await expect(campo(j, 'Nome')).toHaveValue('ENEM');
  await expect(j.getByRole('button', { name: /^Tirar/ })).toHaveCount(1);
  await expect(j.getByRole('button', { name: 'Tirar Natureza' })).toBeVisible();
  await expect(j.getByText('Já tem resultado, mesmo que apagado.')).toHaveCount(3);
  await expect(j.getByRole('button', { name: 'Prova inteira' })).toBeDisabled();
  await expect(j.getByRole('button', { name: 'Com áreas' })).toBeDisabled();
  await expect(j.getByText('Já tem registro, mesmo que apagado.')).toBeVisible();
  await salvar(j).click(); // nada mudou
  await expect(j).toHaveCount(0);
  await expect(aviso(page)).toBeEmpty();
  await expect(botao(page, 'Editar a categoria ENEM')).toBeFocused();
});

test('editar categoria: também quando o único registro está apagado', async ({ page }) => {
  await abrir(page, 'simulados=apagado');
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await expect(j.getByRole('button', { name: /^Tirar/ })).toHaveCount(3);
  await expect(j.getByRole('button', { name: 'Tirar Linguagens' })).toHaveCount(0);
  await expect(j.getByText('Já tem resultado, mesmo que apagado.')).toHaveCount(1);
  await expect(j.getByRole('button', { name: 'Prova inteira' })).toBeDisabled();
});

test('a categoria mudou com a janela aberta: a recusa fica na janela, com o digitado', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await campo(j, 'Nome').fill('ENEM antigo');
  await iaApagaCategoria(page, 1);
  await page.clock.runFor(600);
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Esta categoria mudou depois');
  await expect(campo(j, 'Nome')).toHaveValue('ENEM antigo');
});

/** Uma categoria muda de outra conexão, e a tela relê. */
const iaMudaCategoria = (page: Page, id: number, mudanca: object) =>
  page.evaluate(
    ([x, m]) => {
      const w = window as unknown as { __iaMudaCategoriaDeSimulado: (id: unknown, m: unknown) => void; __gravarFora: () => void };
      w.__iaMudaCategoriaDeSimulado(x, m);
      w.__gravarFora();
    },
    [id, mudanca] as const,
  );
const AREAS_DO_ENEM = [
  { id: 1, nome: 'Linguagens', cor: 'materia/lin', questoes: 45 },
  { id: 2, nome: 'Humanas', cor: 'materia/hum', questoes: 45 },
  { id: 3, nome: 'Natureza', cor: 'materia/nat', questoes: 45 },
  { id: 4, nome: 'Matemática', cor: 'materia/mat', questoes: 45 },
];

test('editar categoria: nome, área mudada, área nova e a tirada são gravados, uma vez só', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await campo(j, 'Nome').fill('ENEM novo');
  await campo(j, 'Questões da área 1').fill('50');
  await j.getByRole('button', { name: 'Tirar Natureza' }).click();
  await j.getByRole('button', { name: 'Área', exact: true }).click();
  await campo(j, 'Área 4').fill('Redação');
  await salvar(j).dblclick();
  await expect(aviso(page)).toContainText('Categoria salva');
  await expect(botao(page, 'ENEM novo')).toHaveAttribute('aria-pressed', 'true');
  const [linguagens, humanas, , matematica] = AREAS_DO_ENEM;
  expect(await chamadas(page, 'salvar_categoria_de_simulado')).toEqual([
    {
      mostrada: [1, { nome: 'ENEM', apagada: null, formato: { Areas: AREAS_DO_ENEM } }],
      categoria: { nome: 'ENEM novo', apagada: null, formato: { Areas: [{ ...linguagens, questoes: 50 }, humanas, matematica, { id: 0, nome: 'Redação', cor: expect.any(String), questoes: 45 }] } },
    },
  ]);
});

test('a categoria mudou por fora: salvar de novo leva só o que a pessoa mexeu, e não desfaz o resto', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await campo(j, 'Questões da área 1').fill('50');
  const [linguagens, humanas, natureza, matematica] = AREAS_DO_ENEM;
  const redacao = { id: 5, nome: 'Redação', cor: 'materia/fis', questoes: 10 };
  const deFora = [linguagens, { ...humanas, nome: 'Ciências Humanas' }, natureza, matematica, redacao];
  await iaMudaCategoria(page, 1, { categoria: { nome: 'ENEM', apagada: null, formato: { Areas: deFora } } });
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Esta categoria mudou depois');
  await expect(campo(j, 'Área 2')).toHaveValue('Ciências Humanas');
  await expect(campo(j, 'Área 5')).toHaveValue('Redação');
  await expect(campo(j, 'Questões da área 1')).toHaveValue('50');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  expect((await chamadas(page, 'salvar_categoria_de_simulado')).at(-1)).toMatchObject({ categoria: { formato: { Areas: [{ ...linguagens, questoes: 50 }, ...deFora.slice(1)] } } });
});

test('um resultado entra por fora na área que a pessoa tirou: ela volta, e dá para salvar o resto', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await campo(j, 'Nome').fill('ENEM novo');
  await j.getByRole('button', { name: 'Tirar Natureza' }).click();
  await iaMudaCategoria(page, 1, { areas_em_uso: [1, 2, 3, 4] });
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Esta categoria está em uso');
  await expect(campo(j, 'Área 4')).toHaveValue('Natureza');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(botao(page, 'ENEM novo')).toBeVisible();
});

test('um registro entra por fora e para o formato: ele volta ao gravado, com o nome digitado', async ({ page }) => {
  await abrir(page);
  await botao(page, 'ENCCEJA · Fatec · UERJ').click();
  await botao(page, 'Editar a categoria ENCCEJA · Fatec · UERJ').click();
  const j = editarCategoria(page);
  await campo(j, 'Nome').fill('Outras');
  await j.getByRole('button', { name: 'Prova inteira' }).click();
  await campo(j, 'Questões').fill('60');
  await iaMudaCategoria(page, 3, { tem_registro: true, areas_em_uso: [1] });
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Esta categoria está em uso');
  await expect(campo(j, 'Área 1')).toHaveValue('Matemática');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  await expect(botao(page, 'Outras')).toBeVisible();
});

test('a área sai da categoria com a janela de registrar aberta: some do formulário, e o resto fica', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Registrar simulado').click();
  const j = registrar(page);
  await prov(j).fill('Prova nova');
  await campo(j, 'Acertos de Natureza').fill('25');
  await campo(j, 'Acertos de Linguagens').fill('30');
  await iaMudaCategoria(page, 1, { categoria: { nome: 'ENEM', apagada: null, formato: { Areas: AREAS_DO_ENEM.filter((x) => x.id !== 3) } } });
  await salvar(j).click();
  await expect(j.getByRole('alert')).toBeVisible();
  await expect(campo(j, 'Acertos de Natureza')).toHaveCount(0);
  await expect(campo(j, 'Acertos de Linguagens')).toHaveValue('30');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  expect((await chamadas(page, 'salvar_simulado')).at(-1)).toMatchObject({ dados: { prova: 'Prova nova', acertos: [{ area: 1, certas: 30, questoes: 45 }] } });
});

test('nome de área repetido é dito no campo, sem diferença de maiúsculas nem espaços', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Nova categoria').click();
  const j = nova(page);
  await campo(j, 'Nome').fill('Vestibular');
  await campo(j, 'Área 1').fill('Ciências  Humanas');
  await campo(j, 'Questões da área 1').fill('30');
  await j.getByRole('button', { name: 'Área', exact: true }).click();
  await campo(j, 'Área 2').fill('ciências humanas ');
  await expect(j.getByText('Nome repetido.')).toHaveCount(1);
  await expect(campo(j, 'Área 2')).toHaveAttribute('aria-invalid', 'true');
  await expect(salvar(j)).toHaveAttribute('aria-disabled', 'true');
  await campo(j, 'Área 2').fill('Natureza');
  await expect(j.getByText('Nome repetido.')).toHaveCount(0);
  await expect(salvar(j)).not.toHaveAttribute('aria-disabled', 'true');
});

test('"Apagar categoria" recusado: o foco continua nele', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  const j = editarCategoria(page);
  await iaApagaCategoria(page, 1);
  await j.getByRole('button', { name: 'Apagar categoria' }).press('Enter');
  await expect(j.getByRole('alert')).toHaveText('Esta categoria mudou depois');
  await expect(j.getByRole('button', { name: 'Apagar categoria' })).toBeFocused();
});

test('a prova de um ano antigo é aceita; antes de 2000, a recusa fica na data', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Registrar simulado').click();
  const j = registrar(page);
  await prov(j).fill('Prova antiga');
  await campo(j, 'Data').fill('31/12/1999');
  await salvar(j).click();
  await expect(j.getByRole('alert')).toHaveText('Confira a data: de 1º/01/2000 até hoje.');
  await campo(j, 'Data').fill('16/05/2026');
  await salvar(j).click();
  await expect(j).toHaveCount(0);
  expect((await chamadas(page, 'salvar_simulado')).at(-1)).toMatchObject({ dados: { data: '2026-05-16' } });
});

test('apagar a categoria fecha, avisa com Desfazer, e a página abre a primeira que sobrou', async ({ page }) => {
  await abrir(page);
  await botao(page, 'Editar a categoria ENEM').click();
  await editarCategoria(page).getByRole('button', { name: 'Apagar categoria' }).click();
  await expect(editarCategoria(page)).toHaveCount(0);
  await expect(aviso(page)).toContainText('Categoria apagada: ENEM');
  await expect(botao(page, 'Treinamento ENEM')).toHaveAttribute('aria-pressed', 'true');
  await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
  await expect(botao(page, 'ENEM')).toBeVisible();

  await abrir(page, 'simulados=vazio');
  await botao(page, 'Editar a categoria ENEM').click();
  await editarCategoria(page).getByRole('button', { name: 'Apagar categoria' }).click();
  await expect(botao(page, 'Usar as do ENEM')).toBeVisible();
  await expect(titulo(page)).toBeFocused();
});

test('em 1280×720 e só com o teclado, as janelas de 10 áreas rolam por dentro, com os botões à vista', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, 'simulados=largo');
  for (const [abre, nome, ultimo] of [
    [botao(page, 'Registrar simulado'), 'Registrar simulado', 'Questões de Noções de direito'],
    [botao(page, 'Editar a categoria Dez áreas'), 'Editar categoria de simulado', 'Questões da área 10'],
  ] as const) {
    await abre.press('Enter');
    const j = dialogo(page, nome);
    await expect(salvar(j)).toBeInViewport({ ratio: 1 });
    await expect(j.getByRole('button', { name: 'Cancelar' })).toBeInViewport({ ratio: 1 });
    for (let i = 0; i < 60 && !(await campo(j, ultimo).evaluate((e) => e === document.activeElement)); i++) await page.keyboard.press('Tab');
    await expect(campo(j, ultimo)).toBeFocused();
    await expect(campo(j, ultimo)).toBeInViewport({ ratio: 1 });
    await expect(salvar(j)).toBeInViewport({ ratio: 1 });
    expect(await page.evaluate(() => document.documentElement.scrollHeight <= window.innerHeight)).toBe(true);
    await page.keyboard.press('Escape');
    await expect(j).toHaveCount(0);
  }
});
