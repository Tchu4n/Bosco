import { expect, test, type Page } from '@playwright/test';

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
