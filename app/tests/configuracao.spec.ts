import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 5, tarefa 7: a Configuração no app inteiro, com os comandos trocados por um falso (exemplo-configuracao.html).
type Chamada = { cmd: string; args: Record<string, unknown> };
const chamadas = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as { __chamadas: Chamada[] }).__chamadas.filter((x) => x.cmd === c).map((x) => x.args), cmd);
const titulo = (page: Page) => page.getByRole('heading', { level: 1, name: 'Configuração' });
const fila = (page: Page) => page.getByRole('region', { name: /^Cursos e filas/ });
const historico = (page: Page) => page.getByRole('region', { name: 'Histórico de alterações' });
const secoes = (page: Page) => page.getByRole('navigation', { name: 'Seções' });
const linhas = (page: Page) => fila(page).getByRole('listitem');

test.beforeEach(({ page }) => page.clock.setFixedTime(new Date(2027, 0, 11, 9)));

async function abrir(page: Page, consulta = '') {
  await page.goto(`/exemplo-configuracao.html${consulta}`);
  await page.getByRole('link', { name: 'Configuração' }).click();
  await expect(titulo(page)).toBeFocused();
}

test('abre pelo menu: as pílulas, a fila da matéria da tarefa atual e o Histórico', async ({ page }) => {
  await abrir(page);
  await expect(page.getByRole('link', { name: 'Configuração' })).toHaveAttribute('aria-current', 'page');
  for (const pilula of ['Plano ENEM 2027', 'Início 4 jan', 'Reta final 1º set', 'Data limite 7 nov']) await expect(page.getByText(pilula, { exact: true })).toBeVisible();
  await expect(fila(page).getByRole('button', { name: 'Cursos e filas · Química' })).toBeVisible();
  await expect(linhas(page)).toHaveCount(6);
  await expect(linhas(page).nth(0)).toContainText('01Matéria, corpo e objetoAulaconcluído 5 jan');
  await expect(linhas(page).nth(2)).toContainText('próximo · 1 bloco');
  await expect(linhas(page).nth(4)).toContainText('2 blocos');
  // a alça só em quem não tem parte feita
  await expect(linhas(page).nth(0).locator('svg')).toHaveCount(0);
  await expect(linhas(page).nth(2).locator('svg')).toHaveCount(1);
  await expect(historico(page)).toBeVisible();
  expect((await chamadas(page, 'configuracao'))[0]).toMatchObject({ materia: null });
});

test('a matéria muda pelo teclado; a que não tem assuntos diz isso, com os mesmos botões', async ({ page }) => {
  await abrir(page);
  const botao = fila(page).getByRole('button', { name: /^Cursos e filas/ });
  await botao.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menuitem')).toHaveText(['Matemática', 'Física', 'Química']);
  await expect(page.locator('[role="menu"] [data-autofocus]')).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('menuitem', { name: 'Física' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(botao).toHaveText('Cursos e filas · Física');
  await expect(botao).toBeFocused();
  await expect(fila(page)).toContainText('Física ainda não tem assuntos.');
  await expect(fila(page).getByRole('button', { name: 'Importar cronograma' })).toBeVisible();
  await expect(fila(page).getByRole('button', { name: 'Assunto', exact: true })).toBeVisible();
});

test('seção apagada não abre; a de Histórico e a de Cursos e filas levam o foco ao cartão', async ({ page }) => {
  await abrir(page);
  const apagada = secoes(page).getByRole('button', { name: 'IA', exact: true });
  await expect(apagada).toHaveAttribute('aria-disabled', 'true');
  // o motivo vale também com a dica fechada
  await expect(apagada).toHaveAccessibleDescription('Em breve');
  await expect(secoes(page).getByRole('button', { name: 'Histórico' })).toHaveAccessibleDescription('');
  await secoes(page).getByRole('button', { name: 'Histórico' }).focus();
  await page.keyboard.press('Tab'); // a dica abre no foco do teclado
  await expect(apagada).toBeFocused();
  await expect(page.getByRole('tooltip')).toHaveText('Em breve');
  await expect(apagada).toHaveAccessibleDescription('Em breve');
  await page.keyboard.press('Enter');
  await expect(apagada).toBeFocused();
  await expect(secoes(page).getByRole('button', { name: 'Cursos e filas' })).toHaveAttribute('aria-current', 'true');

  await secoes(page).getByRole('button', { name: 'Histórico' }).press('Enter');
  await expect(historico(page).getByRole('heading', { name: 'Histórico de alterações' })).toBeFocused();
  await expect(secoes(page).getByRole('button', { name: 'Histórico' })).toHaveAttribute('aria-current', 'true');
  await secoes(page).getByRole('button', { name: 'Cursos e filas' }).click();
  await expect(fila(page)).toBeFocused();
});

const botaoNovo = (page: Page) => fila(page).getByRole('button', { name: 'Assunto', exact: true });
const botaoImportar = (page: Page) => fila(page).getByRole('button', { name: 'Importar cronograma' });
// o botão da linha começa pelo número; o da alça, por "Mover"
const linhaDaFila = (page: Page, nome: string) => fila(page).getByRole('button', { name: new RegExp(`^\\d\\d.*${nome}`) });
const janela = (page: Page) => page.getByRole('dialog');
const campoNome = (page: Page) => janela(page).getByRole('textbox', { name: 'Assunto', exact: true });
const mudancas = async (page: Page) => (await chamadas(page, 'mudar_fila')).map((a) => a.mudanca);

test('"+ Assunto" cria pela tela: a fila e o Histórico mostram, e o foco volta ao botão', async ({ page }) => {
  await abrir(page);
  await botaoNovo(page).click();
  await expect(page.getByRole('dialog', { name: 'Novo assunto' })).toBeVisible();
  await expect(janela(page).getByRole('combobox', { name: 'Onde entra na fila' })).toBeVisible();
  await campoNome(page).fill('Soluções');
  await page.keyboard.press('Enter');
  await expect(janela(page)).toBeHidden();
  await expect(linhas(page)).toHaveCount(7);
  await expect(linhas(page).nth(6)).toContainText('Soluções');
  await expect(historico(page).getByRole('listitem').first()).toContainText('Criou Soluções em Química');
  await expect(botaoNovo(page)).toBeFocused();
  expect(await mudancas(page)).toEqual([{ Criar: { dados: { nome: 'Soluções', materia: 3, tipo: 'Aula', blocos: 1 }, lugar: 'Fim' } }]);
});

test('clicar na linha edita; o Esc devolve o foco a ela, e outra linha não mostra a anterior', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Gráficos').click();
  await expect(page.getByRole('dialog', { name: 'Editar assunto' })).toBeVisible();
  await expect(campoNome(page)).toHaveValue('Gráficos de mudança de fase');
  await campoNome(page).fill('Gráficos revistos');
  await page.keyboard.press('Enter');
  await expect(janela(page)).toBeHidden();
  await expect(linhaDaFila(page, 'Gráficos revistos')).toBeFocused();
  expect(await mudancas(page)).toMatchObject([{ Editar: { assunto: 4, lugar: null } }]);

  await linhaDaFila(page, 'Estequiometria').click();
  await expect(campoNome(page)).toHaveValue('Estequiometria');
  await campoNome(page).fill('não salvo');
  await page.keyboard.press('Escape');
  await expect(janela(page)).toBeHidden();
  await expect(linhaDaFila(page, 'Estequiometria')).toBeFocused();

  await botaoNovo(page).click();
  await expect(page.getByRole('dialog', { name: 'Novo assunto' })).toBeVisible();
  await expect(campoNome(page)).toHaveValue('');
});

test('apagado o assunto, o foco vai para o cartão da fila', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await janela(page).getByRole('button', { name: 'Apagar assunto' }).click();
  await janela(page).getByRole('button', { name: 'Apagar', exact: true }).click();
  await expect(janela(page)).toBeHidden();
  await expect(linhas(page)).toHaveCount(5);
  await expect(fila(page)).toBeFocused();
});

test('com a gravação demorando, o Ctrl+Z não desfaz nada por baixo da janela', async ({ page }) => {
  await abrir(page, '?historico&recusa=assunto_inexistente&lento-gravar');
  await botaoNovo(page).click();
  await campoNome(page).fill('Soluções');
  const salvar = janela(page).getByRole('button', { name: 'Adicionar assunto' });
  await salvar.click();
  await expect(salvar).toBeDisabled();
  await expect.poll(() => page.evaluate(() => document.activeElement === document.body)).toBe(true); // o botão desabilitado perde o foco, no quadro seguinte
  await page.keyboard.press('Control+z');
  await page.keyboard.press('Control+Shift+z');
  await expect(salvar).toBeEnabled(); // a recusa chegou
  expect(await chamadas(page, 'desfazer')).toEqual([]);
  expect(await chamadas(page, 'refazer')).toEqual([]);
  // fechada a janela, o atalho volta
  await janela(page).getByRole('button', { name: 'Cancelar' }).click();
  await expect(janela(page)).toBeHidden();
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await chamadas(page, 'desfazer')).length).toBe(1);
});

const iaEdita = (page: Page) => page.evaluate(() => (window as unknown as { __iaEdita: () => void }).__iaEdita());
const campoBlocos = (page: Page) => janela(page).getByRole('textbox', { name: 'Quantos blocos' });

test('a IA muda o assunto com a janela aberta: salvar só o tipo não desfaz o que ela fez', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await expect(campoNome(page)).toHaveValue('Estequiometria');
  await iaEdita(page);
  await expect(campoNome(page)).toHaveValue('Nome da IA');
  await expect(campoBlocos(page)).toHaveValue('5');
  await janela(page).getByRole('button', { name: 'Questões' }).click();
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  expect(await mudancas(page)).toEqual([{ Editar: { assunto: 6, dados: { nome: 'Nome da IA', materia: 3, tipo: 'Questoes', blocos: 5 }, lugar: null } }]);
});

test('o que a pessoa digitou fica, mesmo com a IA mudando depois', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await campoNome(page).fill('Meu nome');
  await iaEdita(page);
  await expect(campoBlocos(page)).toHaveValue('5');
  await expect(campoNome(page)).toHaveValue('Meu nome');
  await campoNome(page).press('Enter');
  await expect(janela(page)).toBeHidden();
  expect(await mudancas(page)).toMatchObject([{ Editar: { dados: { nome: 'Meu nome', blocos: 5, tipo: 'Aula' } } }]);
});

test('salvar com "Onde entra" numa fila longa deixa a linha, com o foco, à vista', async ({ page }) => {
  await abrir(page, '?abertos=60');
  await linhaDaFila(page, 'Substâncias').click();
  await janela(page).getByRole('combobox', { name: 'Onde entra na fila' }).click();
  await page.getByRole('option', { name: 'No fim' }).click();
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  await expect(linhas(page).last()).toContainText('Substâncias');
  await expect(linhaDaFila(page, 'Substâncias')).toBeFocused();
  await expect(linhaDaFila(page, 'Substâncias')).toBeInViewport({ ratio: 1 });
});

test('mudado de matéria, o assunto sai da fila e o foco vai para o cartão', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await janela(page).getByRole('combobox', { name: 'Matéria' }).click();
  await page.getByRole('option', { name: 'Física' }).click();
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  await expect(linhas(page)).toHaveCount(5);
  await expect(fila(page)).toBeFocused();
});

const SAIU = 'Esse assunto saiu desta fila. Feche e escolha de novo.';
const chamar = (page: Page, nome: '__iaTira' | '__iaParte') => page.evaluate((n) => (window as unknown as Record<string, () => void>)[n](), nome);

test('clicada uma linha antes de a fila trocar, a janela segue a matéria dela, e salvar não a muda', async ({ page }) => {
  await abrir(page, '?lenta-fila');
  await fila(page).getByRole('button', { name: /^Cursos e filas/ }).click();
  await page.getByRole('menuitem', { name: 'Física' }).click();
  await linhaDaFila(page, 'Estequiometria').click();
  const materia = janela(page).getByRole('combobox', { name: 'Matéria' });
  await expect(materia).toHaveValue('Química');
  await expect(page.getByText('Física ainda não tem assuntos.')).toBeVisible(); // a fila trocou por trás
  await expect(materia).toHaveValue('Química');
  await expect(janela(page)).not.toContainText(SAIU);
  await janela(page).getByRole('button', { name: 'Questões' }).click();
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  expect(await mudancas(page)).toMatchObject([{ Editar: { assunto: 6, dados: { materia: 3, tipo: 'Questoes' }, lugar: null } }]);
});

test('o assunto sai da fila com a janela aberta: ela diz, e nem Salvar nem Apagar gravam', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await expect(campoNome(page)).toHaveValue('Estequiometria');
  await chamar(page, '__iaTira');
  await expect(janela(page).getByRole('alert')).toHaveText(SAIU);
  await expect(janela(page).getByRole('button', { name: 'Salvar' })).toBeDisabled();
  await campoNome(page).press('Enter');
  await janela(page).getByRole('button', { name: 'Apagar assunto' }).click();
  await expect(janela(page).getByRole('alert')).toHaveText(SAIU);
  await expect(janela(page).getByRole('button', { name: 'Apagar', exact: true })).toBeDisabled();
  expect(await mudancas(page)).toEqual([]);
});

test('a própria gravação tira a linha e a frase não pisca', async ({ page }) => {
  await abrir(page);
  await page.evaluate((frase) => {
    const w = window as unknown as { __piscou: boolean };
    w.__piscou = false;
    new MutationObserver(() => (w.__piscou ||= document.body.textContent.includes(frase))).observe(document.body, { subtree: true, childList: true, characterData: true });
  }, SAIU);
  await linhaDaFila(page, 'Estequiometria').click();
  await janela(page).getByRole('button', { name: 'Apagar assunto' }).click();
  await janela(page).getByRole('button', { name: 'Apagar', exact: true }).click();
  await expect(janela(page)).toBeHidden();
  await linhaDaFila(page, 'Gráficos').click();
  await janela(page).getByRole('combobox', { name: 'Matéria' }).click();
  await page.getByRole('option', { name: 'Física' }).click();
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  expect(await page.evaluate(() => (window as unknown as { __piscou: boolean }).__piscou)).toBe(false);
});

test('ganhada parte feita com a janela aberta, a matéria escolhida não vale', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  const materia = janela(page).getByRole('combobox', { name: 'Matéria' });
  await materia.click();
  await page.getByRole('option', { name: 'Física' }).click();
  await chamar(page, '__iaParte');
  await expect(materia).toBeDisabled();
  await expect(materia).toHaveValue('Química');
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  expect(await mudancas(page)).toMatchObject([{ Editar: { dados: { materia: 3 }, lugar: null } }]);
});

test('ganhada parte feita com a janela aberta, o "Onde entra" escolhido não vale', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  const lugar = janela(page).getByRole('combobox', { name: 'Onde entra na fila' });
  await lugar.click();
  await page.getByRole('option', { name: 'No começo' }).click();
  await chamar(page, '__iaParte');
  await expect(lugar).toBeDisabled();
  await expect(lugar).not.toHaveValue('No começo');
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  expect(await mudancas(page)).toMatchObject([{ Editar: { lugar: null } }]);
});

test('em 1280 × 720, com a recusa no topo a tela não ganha outra rolagem', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, '?muitas&longa');
  await expect(linhasDoHistorico(page)).toHaveCount(50);
  await ia(page, true);
  await desfazer(page, CRIOU).click();
  await expect(page.getByRole('alert').filter({ hasText: 'não pode mais ser desfeita' })).toBeVisible();
  const sobra = await page.locator('.mantine-ScrollArea-viewport').first().evaluate((v) => v.scrollHeight - v.clientHeight);
  expect(sobra).toBeLessThanOrEqual(0);
  for (const cartao of [fila(page), historico(page), page.getByRole('region', { name: 'Seções' })]) {
    const caixa = await cartao.boundingBox();
    expect((caixa?.y ?? 0) + (caixa?.height ?? 9999)).toBeLessThanOrEqual(720);
  }
});

test('"Importar cronograma" importa pela tela, o foco volta ao botão e a janela reabre limpa', async ({ page }) => {
  await abrir(page);
  await botaoImportar(page).click();
  await expect(page.getByRole('dialog', { name: /^Importar cronograma/ })).toContainText('Química');
  const lista = janela(page).getByRole('textbox', { name: 'Lista de assuntos' });
  await lista.fill('Soluções\nGases');
  await janela(page).getByRole('button', { name: 'Importar 2 assuntos' }).click();
  await expect(janela(page)).toBeHidden();
  await expect(linhas(page)).toHaveCount(8);
  await expect(historico(page).getByRole('listitem').first()).toContainText('Importou 2 assuntos em Química');
  await expect(botaoImportar(page)).toBeFocused();
  await botaoImportar(page).click();
  await expect(lista).toHaveValue('');
});

test('trocada a matéria, as janelas são as dela', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await page.keyboard.press('Escape');
  await expect(janela(page)).toBeHidden();
  await fila(page).getByRole('button', { name: /^Cursos e filas/ }).click();
  await page.getByRole('menuitem', { name: 'Física' }).click();
  await expect(fila(page)).toContainText('Física ainda não tem assuntos.');
  await botaoNovo(page).click();
  await expect(page.getByRole('dialog', { name: 'Novo assunto' })).toBeVisible();
  await expect(campoNome(page)).toHaveValue('');
  await expect(janela(page).getByRole('combobox', { name: 'Matéria' })).toHaveValue('Física');
  await page.keyboard.press('Escape');
  await botaoImportar(page).click();
  await expect(page.getByRole('dialog', { name: /^Importar cronograma/ })).toContainText('Física');
  await expect(janela(page)).not.toContainText('Química');
});

test('com o "Ficou de ontem" sem resposta, o botão da janela leva ao Hoje', async ({ page }) => {
  await abrir(page, '?recusa=ontem_sem_resposta');
  for (const botao of [botaoNovo(page), botaoImportar(page)]) {
    await botao.click();
    await expect(janela(page)).toBeVisible();
    if (await campoNome(page).isVisible()) await campoNome(page).fill('Soluções');
    else await janela(page).getByRole('textbox', { name: 'Lista de assuntos' }).fill('Soluções');
    await janela(page).getByRole('button', { name: 'Ir para o Hoje' }).click();
    await expect(janela(page)).toBeHidden();
    await expect(titulo(page)).toBeHidden();
    await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
    await page.getByRole('link', { name: 'Configuração' }).click();
    await expect(titulo(page)).toBeFocused();
    await expect(janela(page)).toBeHidden();
  }
});

const linhasDoHistorico = (page: Page) => historico(page).getByRole('listitem');
const desfazer = (page: Page, frase: string) => historico(page).getByRole('button', { name: `Desfazer: ${frase}` });
const ia = (page: Page, quieta = false) => page.evaluate((q) => (window as unknown as { __ia: (quieta?: boolean) => void }).__ia(q), quieta);
const FILA = 'Reordenou a fila de Química';
const CRIOU = 'Criou Estequiometria em Química';

const FOLGA = 'Sábado 9 virou folga';
const semFoco = (page: Page) => page.evaluate(() => document.activeElement === document.body);

test('Desfazer a linha mais nova: ela sai e o foco vai para a vizinha', async ({ page }) => {
  await abrir(page, '?historico');
  await expect(linhasDoHistorico(page)).toHaveCount(4);
  await desfazer(page, FOLGA).press('Enter');
  await expect(linhasDoHistorico(page)).toHaveCount(3);
  await expect(desfazer(page, CRIOU)).toBeFocused();
  expect(await chamadas(page, 'desfazer_lote')).toMatchObject([{ lote: 4 }]);
});

test('Desfazer uma do meio: ela fica apagada, com o foco, entra o "Desfez", e o Ctrl+Z a libera', async ({ page }) => {
  await abrir(page, '?historico');
  await desfazer(page, CRIOU).press('Enter');
  await expect(linhasDoHistorico(page)).toHaveCount(5);
  await expect(linhasDoHistorico(page).first()).toContainText(`Desfez: ${CRIOU}`);
  await expect(desfazer(page, CRIOU)).toHaveAttribute('aria-disabled', 'true');
  await expect(desfazer(page, CRIOU)).toHaveAccessibleDescription('Já foi desfeita');
  await expect(desfazer(page, CRIOU)).toBeFocused();
  await page.keyboard.press('Control+z');
  await expect(linhasDoHistorico(page)).toHaveCount(4);
  await expect(desfazer(page, CRIOU)).not.toHaveAttribute('aria-disabled', 'true');
});

test('a linha que ficou não puxa o foco quando sair, mais tarde', async ({ page }) => {
  // os temporizadores sem espera atrasam, como numa máquina lenta: o pedido de foco não pode depender deles
  await page.addInitScript(() => {
    const original = window.setTimeout;
    window.setTimeout = ((f: () => void, ms?: number, ...resto: unknown[]) => original(f, ms || 3000, ...resto)) as typeof window.setTimeout;
  });
  await abrir(page, '?historico');
  await desfazer(page, CRIOU).press('Enter');
  await expect(linhasDoHistorico(page)).toHaveCount(5);
  // saem o "Desfez", a folga e a própria linha, que está com o foco
  for (const restam of [4, 3, 2]) {
    await page.keyboard.press('Control+z');
    await expect(linhasDoHistorico(page)).toHaveCount(restam);
  }
  await page.waitForTimeout(100);
  expect(await semFoco(page)).toBe(true);
});

test('Enter duas vezes no mesmo Desfazer: o foco ainda vai para a vizinha', async ({ page }) => {
  await abrir(page, '?historico&lento');
  await desfazer(page, FOLGA).press('Enter');
  await desfazer(page, FOLGA).press('Enter');
  await expect(desfazer(page, FOLGA)).toHaveCount(0);
  await expect(desfazer(page, CRIOU)).toBeFocused();
  expect(await chamadas(page, 'desfazer_lote')).toHaveLength(1);
});

test('com a releitura no meio do Desfazer (virou o minuto), o foco ainda vai para a vizinha', async ({ page }) => {
  await abrir(page, '?historico&lento');
  const lidas = (await chamadas(page, 'historico')).length;
  await desfazer(page, FOLGA).press('Enter');
  await page.clock.setFixedTime(new Date(2027, 0, 11, 9, 1));
  await expect.poll(async () => (await chamadas(page, 'historico')).length).toBeGreaterThan(lidas);
  await expect(desfazer(page, FOLGA)).toHaveCount(1); // a tela releu com a linha ainda lá
  await expect(desfazer(page, FOLGA)).toHaveCount(0);
  await expect(desfazer(page, CRIOU)).toBeFocused();
});

test('o que a IA grava aparece com "IA", e o Desfazer da linha em que ela mexeu apaga', async ({ page }) => {
  await abrir(page, '?historico');
  await expect(desfazer(page, CRIOU)).not.toHaveAttribute('aria-disabled', 'true');
  await ia(page);
  await expect(linhas(page).nth(6)).toContainText('Assunto da IA');
  await expect(linhasDoHistorico(page).first()).toContainText('IA via MCP');
  await expect(desfazer(page, CRIOU)).toHaveAttribute('aria-disabled', 'true');
  await expect(desfazer(page, CRIOU)).toHaveAccessibleDescription('Este assunto mudou depois');
});

test('clicar antes da releitura: a recusa aparece como frase e a lista é relida', async ({ page }) => {
  await abrir(page, '?historico');
  await expect(linhasDoHistorico(page)).toHaveCount(4);
  await ia(page, true);
  await desfazer(page, CRIOU).click();
  await expect(page.getByRole('alert').filter({ hasText: 'Essa mudança não pode mais ser desfeita sozinha: confira o Histórico.' })).toBeVisible();
  await expect(linhasDoHistorico(page)).toHaveCount(6);
  await expect(desfazer(page, CRIOU)).toHaveAttribute('aria-disabled', 'true');
});

const aviso = (page: Page) => page.getByRole('status').filter({ hasText: 'Fila de Química reordenada' });
async function subir(page: Page, nome: string) {
  await fila(page).getByRole('button', { name: `Mover ${nome}` }).click();
  await page.getByRole('menuitem', { name: 'Uma acima' }).click();
  await expect(aviso(page)).toBeVisible();
}

test('reordenar mostra o aviso e a linha nova; desfazer pela linha do Histórico tira o aviso', async ({ page }) => {
  await abrir(page, '?historico');
  await subir(page, 'Estequiometria');
  await expect(linhas(page).nth(4)).toContainText('Estequiometria');
  await expect(linhasDoHistorico(page)).toHaveCount(5);
  await expect(linhasDoHistorico(page).first()).toContainText(FILA);
  await linhasDoHistorico(page).first().getByRole('button').click();
  await expect(linhasDoHistorico(page)).toHaveCount(4);
  await expect(linhas(page).nth(5)).toContainText('Estequiometria');
  await expect(aviso(page)).toHaveCount(0);
});

test('desfazer pelo aviso devolve a fila e atualiza o Histórico', async ({ page }) => {
  await abrir(page, '?historico');
  await subir(page, 'Estequiometria');
  await expect(linhasDoHistorico(page)).toHaveCount(5);
  await aviso(page).getByRole('button', { name: 'Desfazer' }).click();
  await expect(linhasDoHistorico(page)).toHaveCount(4);
  await expect(linhas(page).nth(5)).toContainText('Estequiometria');
});

test('em 1280 × 720, 50 linhas rolam dentro do cartão e a página não estica; "Mostrar mais" traz o resto', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, '?muitas');
  await expect(linhasDoHistorico(page)).toHaveCount(50);
  const medir = () =>
    page.evaluate(() => ({
      pagina: document.documentElement.scrollHeight,
      rolam: [...document.querySelectorAll('*')].filter((e) => /auto|scroll/.test(getComputedStyle(e).overflowY) && e.scrollHeight > e.clientHeight + 1).map((e) => e.tagName),
    }));
  expect(await medir()).toEqual({ pagina: 720, rolam: ['DIV'] });
  const caixa = await historico(page).boundingBox();
  expect((caixa?.y ?? 0) + (caixa?.height ?? 9999)).toBeLessThanOrEqual(720);
  await historico(page).getByRole('button', { name: 'Mostrar mais' }).click();
  await expect(linhasDoHistorico(page)).toHaveCount(64);
  expect(await medir()).toEqual({ pagina: 720, rolam: ['DIV'] });
});

test('uma fila longa abre com a linha amarela à vista', async ({ page }) => {
  await abrir(page, '?longa');
  await expect(linhas(page)).toHaveCount(46);
  await expect(linhas(page).filter({ hasText: 'próximo · 1 bloco' })).toBeInViewport({ ratio: 1 });
  await expect(linhas(page).first()).not.toBeInViewport();
});

test('em 1280 × 720 os dois cartões ficam lado a lado e nada transborda', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, '?longa');
  await expect(linhas(page)).toHaveCount(46);
  const caixaDe = async (alvo: Locator) => {
    const caixa = await alvo.boundingBox();
    if (!caixa) throw new Error('cartão fora da tela');
    return caixa;
  };
  const [f, h, s] = await Promise.all([caixaDe(fila(page)), caixaDe(historico(page)), caixaDe(page.getByRole('region', { name: 'Seções' }))]);
  expect(h.x).toBeGreaterThanOrEqual(f.x + f.width);
  expect(Math.abs(h.y - f.y)).toBeLessThan(1);
  for (const caixa of [f, h, s]) {
    expect(caixa.x + caixa.width).toBeLessThanOrEqual(1280);
    expect(caixa.y + caixa.height).toBeLessThanOrEqual(720);
  }
  // nem a janela nem as seções rolam; a fila longa rola por dentro
  const rolam = await page.evaluate(() =>
    [...document.querySelectorAll('*')].filter((e) => /auto|scroll/.test(`${getComputedStyle(e).overflowY} ${getComputedStyle(e).overflowX}`) && (e.scrollHeight > e.clientHeight + 1 || e.scrollWidth > e.clientWidth + 1)).map((e) => e.tagName),
  );
  expect(rolam).toEqual(['OL']);
});

test('o que a IA grava com a tela aberta aparece na fila', async ({ page }) => {
  await abrir(page);
  await expect(linhas(page)).toHaveCount(6);
  await page.evaluate(() => (window as unknown as { __ia: () => void }).__ia());
  await expect(linhas(page)).toHaveCount(7);
  await expect(linhas(page).nth(6)).toContainText('Assunto da IA');
});

test('em 1440 × 900 o Histórico vai de 982 a 1402, como no desenho', async ({ page }) => {
  await abrir(page);
  await expect(linhas(page)).toHaveCount(6);
  const caixa = await historico(page).boundingBox();
  expect([caixa?.x, caixa?.width]).toEqual([982, 420]);
});

test('o nome de matéria de 24 letras não sai do cartão: "…" no fim, com a seta à vista', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, '?nomelongo');
  const botao = fila(page).getByRole('button', { name: 'Cursos e filas · Literatura Luso-Africana' });
  const medida = await botao.evaluate((b) => {
    const caixa = (e: Element) => e.getBoundingClientRect();
    const [etiqueta, cartao] = [b.closest('h2'), b.closest('section')];
    const seta = b.querySelector(':scope > svg');
    if (!etiqueta || !cartao || !seta) throw new Error('título incompleto');
    return {
      sobra: caixa(cartao).right - caixa(etiqueta).right,
      cortado: b.scrollWidth > b.clientWidth && getComputedStyle(b).textOverflow === 'ellipsis',
      setaDentro: caixa(seta).right <= caixa(b).right && caixa(seta).width > 0,
    };
  });
  expect(medida.sobra).toBeGreaterThanOrEqual(15);
  expect(medida).toMatchObject({ cortado: true, setaDentro: true });
});

// a posição da marca das Seções logo depois do clique, com as animações paradas no começo
const escolherEParar = (page: Page, nome: string) =>
  secoes(page).evaluate(async (nav, nome) => {
    Array.from(nav.querySelectorAll('button')).find((b) => b.textContent === nome)?.click();
    await new Promise(requestAnimationFrame);
    const marca = nav.querySelector('[data-marca]') as Element;
    for (const a of marca.getAnimations()) {
      a.pause();
      a.currentTime = 0;
    }
    return marca.getBoundingClientRect().top;
  }, nome);

test('no cartão Seções, a marca desliza do item de antes até o escolhido; ao abrir a página, não', async ({ page }) => {
  await abrir(page);
  const marca = secoes(page).locator('[data-marca]');
  await expect(marca).toHaveCount(1);
  expect(await marca.evaluate((e) => e.getAnimations().length)).toBe(0);
  const antes = await marca.boundingBox();
  expect(await escolherEParar(page, 'Histórico')).toBeCloseTo(antes?.y ?? NaN, 0);
  await marca.evaluate((e) => e.getAnimations().forEach((a) => a.finish()));
  expect(await marca.boundingBox()).toEqual(await secoes(page).getByRole('button', { name: 'Histórico' }).boundingBox());

  // sair e voltar à página: a marca volta a "Cursos e filas" sem deslizar
  await page.getByRole('link', { name: 'Hoje' }).click();
  await page.getByRole('link', { name: 'Configuração' }).click();
  await expect(marca).toHaveCount(1);
  expect(await marca.evaluate((e) => e.getAnimations().length)).toBe(0);
});

test('com movimento reduzido, a marca das Seções troca de lugar na hora', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await abrir(page);
  await escolherEParar(page, 'Histórico');
  expect(await secoes(page).locator('[data-marca]').boundingBox()).toEqual(await secoes(page).getByRole('button', { name: 'Histórico' }).boundingBox());
  await expect(secoes(page).getByRole('button', { name: 'Histórico' })).toHaveAttribute('aria-current', 'true');
});

// Plano 6, tarefa 6: os cartões Perfil e Matérias e cores.
const cartao = (page: Page, nome: string) => page.getByRole('region', { name: nome, exact: true });
const irPara = (page: Page, nome: string) => secoes(page).getByRole('button', { name: nome }).click();
const daRotina = async (page: Page) => (await chamadas(page, 'mudar_rotina')).map((a) => a.mudanca);
const campoDoPerfil = (page: Page, nome: string) => cartao(page, 'Perfil').getByRole('textbox', { name: nome });
const avisoCom = (page: Page, texto: string) => page.getByRole('status').filter({ hasText: texto });
const pilula = (page: Page, nome: string) => cartao(page, 'Matérias e cores').getByRole('button', { name: `Editar ${nome}` });
const maisMateria = (page: Page) => cartao(page, 'Matérias e cores').getByRole('button', { name: 'Matéria', exact: true });
const nomeDaMateria = (page: Page) => janela(page).getByRole('textbox', { name: 'Nome', exact: true });
async function abrirEm(page: Page, secao: string, consulta = '') {
  await abrir(page, consulta);
  await irPara(page, secao);
}

test('as seções mostram o grupo delas e levam o foco ao cartão; a página abre em Cursos e filas', async ({ page }) => {
  await abrir(page);
  await expect(fila(page)).toBeVisible();
  await expect(cartao(page, 'Perfil')).toHaveCount(0);
  await irPara(page, 'Perfil');
  await expect(cartao(page, 'Perfil')).toBeFocused();
  await expect(secoes(page).getByRole('button', { name: 'Perfil' })).toHaveAttribute('aria-current', 'true');
  await expect(fila(page)).toHaveCount(0);
  await expect(historico(page)).toHaveCount(0);
  await irPara(page, 'Grade semanal');
  await expect(cartao(page, 'Grade semanal')).toBeFocused();
  await expect(cartao(page, 'Matérias e cores')).toBeVisible();
  await expect(cartao(page, 'Perfil')).toHaveCount(0);
  await secoes(page).getByRole('button', { name: 'Matérias e cores' }).press('Enter');
  await expect(cartao(page, 'Matérias e cores')).toBeFocused();
  await secoes(page).getByRole('button', { name: 'Histórico' }).press('Enter');
  await expect(historico(page).getByRole('heading', { name: 'Histórico de alterações' })).toBeFocused();
  await expect(fila(page)).toBeVisible();
});

test('o Perfil grava uma vez ao sair do campo, com "Perfil salvo" e Desfazer', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Fulana');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Tab');
  await expect(avisoCom(page, 'Perfil salvo')).toBeVisible();
  await page.keyboard.press('Tab'); // o aniversário, sem mudar
  expect(await daRotina(page)).toEqual([{ Perfil: { nome: 'Ana', aniversario: null } }]);
  await avisoCom(page, 'Perfil salvo').getByRole('button', { name: 'Desfazer' }).click();
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Fulana');
  expect(await chamadas(page, 'desfazer_lote')).toHaveLength(1);
});

test('o Perfil grava com Enter, e sair depois não grava de novo', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('1101');
  await page.keyboard.press('Enter');
  await expect(avisoCom(page, 'Perfil salvo')).toBeVisible();
  await page.keyboard.press('Shift+Tab');
  expect(await daRotina(page)).toEqual([{ Perfil: { nome: 'Fulana', aniversario: { dia: 11, mes: 1 } } }]);
});

// Alt+F4: o sistema fecha a janela sem tirar o foco do campo
const fecharAJanela = (page: Page) => page.evaluate(() => (window as unknown as { __fechar: () => Promise<void> }).__fechar());
const janelasFechadas = async (page: Page) => (await chamadas(page, 'plugin:window|destroy')).length;

test('fechar a janela com o cursor no nome grava antes de fechar', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?janela&lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await fecharAJanela(page);
  await expect.poll(() => daRotina(page)).toEqual([{ Perfil: { nome: 'Ana', aniversario: null } }]);
  expect(await janelasFechadas(page)).toBe(0); // a gravação ainda não terminou
  await expect.poll(() => janelasFechadas(page)).toBe(1);
});

test('fechar a janela no Perfil sem mudar nada fecha sem gravar', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?janela');
  await campoDoPerfil(page, 'Nome').focus();
  await fecharAJanela(page);
  await expect.poll(() => janelasFechadas(page)).toBe(1);
  expect(await daRotina(page)).toEqual([]);
});

test('o aniversário digitado enquanto o nome ainda grava não se perde', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Tab');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('1101');
  await expect(avisoCom(page, 'Perfil salvo')).toBeVisible(); // a releitura do nome chegou
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await daRotina(page)).at(-1)).toEqual({ Perfil: { nome: 'Ana', aniversario: { dia: 11, mes: 1 } } });
});

test('31/2 mostra o erro e não grava; sair sem mudar não chama o núcleo', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await campoDoPerfil(page, 'Nome').focus();
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  expect(await daRotina(page)).toEqual([]);
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.keyboard.press('Tab');
  await expect(cartao(page, 'Perfil')).toContainText('Esse dia não existe. Confira o dia e o mês.');
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAttribute('aria-invalid', 'true');
  await expect(avisoCom(page, 'Perfil salvo')).toHaveCount(0);
  await irPara(page, 'Histórico');
  await expect(historico(page)).toBeVisible();
  await expect(linhasDoHistorico(page)).toHaveCount(0);
});

test('nome com mais de 40 letras: o erro fica embaixo do campo', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await campoDoPerfil(page, 'Nome').fill('a'.repeat(41));
  await page.keyboard.press('Enter');
  await expect(campoDoPerfil(page, 'Nome')).toHaveAccessibleDescription('O nome pode ter até 40 caracteres.');
  await expect(avisoCom(page, 'Perfil salvo')).toHaveCount(0);
});

const avisoDaPagina = (page: Page) => page.getByRole('alert').filter({ hasText: 'Algo deu errado' });
const RECUSAS_DO_PERFIL = [
  { caso: '31/2', consulta: '', campo: 'Aniversário', texto: '3102', fica: '31 / 02', frase: 'Esse dia não existe. Confira o dia e o mês.', noCampo: 'Esse dia não existe. Confira o dia e o mês.' },
  { caso: '"11" incompleto', consulta: '', campo: 'Aniversário', texto: '11', fica: '11', frase: 'o aniversário não foi gravado. Confira o dia e o mês.', noCampo: 'Complete o dia e o mês.' },
  { caso: 'falha do banco', consulta: '?recusa=io', campo: 'Nome', texto: 'Ana', fica: 'Ana', frase: 'Não deu para gravar. Tente de novo.', noCampo: '' },
];
for (const r of RECUSAS_DO_PERFIL)
  test(`recusa do Perfil (${r.caso}) ao clicar em outra seção: aparece na página, e o digitado fica`, async ({ page }) => {
    await abrirEm(page, 'Perfil', r.consulta);
    await campoDoPerfil(page, r.campo).fill('');
    await campoDoPerfil(page, r.campo).pressSequentially(r.texto);
    await irPara(page, 'Histórico');
    await expect(avisoDaPagina(page)).toContainText(r.frase);
    await irPara(page, 'Perfil');
    await expect(avisoDaPagina(page)).toHaveCount(0);
    await expect(campoDoPerfil(page, r.campo)).toHaveValue(r.fica);
    if (r.noCampo) await expect(campoDoPerfil(page, r.campo)).toHaveAccessibleDescription(r.noCampo);
    else await expect(cartao(page, 'Perfil').getByRole('alert')).toHaveText(r.frase);
  });

for (const pagina of ['Hoje', 'Calendário'])
  test(`31/2 ao sair para ${pagina}: o aviso aparece lá`, async ({ page }) => {
    await abrirEm(page, 'Perfil');
    await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
    await page.getByRole('link', { name: pagina }).click();
    await expect(avisoDaPagina(page)).toContainText('Esse dia não existe. Confira o dia e o mês.');
  });

test('gravando devagar, o que se continua a digitar no nome não é trocado pela releitura', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Enter');
  await page.keyboard.type(' Maria');
  await expect(avisoCom(page, 'Perfil salvo')).toBeVisible(); // a releitura de "Ana" chegou
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Ana Maria');
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await daRotina(page)).at(-1)).toEqual({ Perfil: { nome: 'Ana Maria', aniversario: null } });
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Ana Maria');
});

test('gravando devagar, voltar ao nome de antes e sair grava o de antes', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Enter');
  await campoDoPerfil(page, 'Nome').fill('Fulana');
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await daRotina(page)).map((m) => (m as { Perfil: { nome: string } }).Perfil.nome)).toEqual(['Ana', 'Fulana']);
  await page.waitForTimeout(2500); // as duas gravações e releituras
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Fulana');
});

test('Desfazer antes da releitura: o campo mostra o gravado e dá para gravar de novo', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lenta-releitura');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'Desfazer', exact: true }).click();
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Fulana', { timeout: 6000 });
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await daRotina(page)).length).toBe(2);
});

// Correções, rodada 2: o estado do cartão Perfil.
const falhar = (page: Page, cmd: string, sim = true) => page.evaluate(([c, s]) => (window as unknown as { __falhar: (c: string, s: boolean) => void }).__falhar(c as string, s as boolean), [cmd, sim] as const);

test('a releitura que falha depois de gravar não devolve o campo ao valor velho', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await falhar(page, 'rotina');
  await page.keyboard.press('Enter');
  await expect(avisoDaPagina(page)).toContainText('falha em rotina');
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Ana');
  await falhar(page, 'rotina', false);
  await expect(avisoDaPagina(page)).toHaveCount(0);
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Ana');
});

test('a mesma recusa de novo, com o nome mudado por fora: o campo segue', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.keyboard.press('Enter');
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAccessibleDescription('Esse dia não existe. Confira o dia e o mês.');
  await page.keyboard.press('Enter');
  await page.evaluate(() => (window as unknown as { __iaPerfil: (n: string) => void }).__iaPerfil('Bia'));
  await expect.poll(async () => (await daRotina(page)).length).toBe(2);
  await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Bia', { timeout: 6000 });
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveValue('31 / 02');
});

test('data incompleta com a gravação em curso não devolve a data antiga', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('1101');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Backspace');
  await page.keyboard.press('Tab');
  await expect(avisoCom(page, 'Perfil salvo')).toBeVisible();
  expect(await daRotina(page)).toEqual([{ Perfil: { nome: 'Fulana', aniversario: { dia: 11, mes: 1 } } }]);
});

test('apagar parte da data recusada troca a recusa pelo aviso de data incompleta', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.keyboard.press('Enter');
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAccessibleDescription('Esse dia não existe. Confira o dia e o mês.');
  await page.keyboard.press('Backspace');
  await irPara(page, 'Histórico');
  await expect(avisoDaPagina(page)).toContainText('o aniversário não foi gravado');
});

test('editar o nome não apaga a recusa da data', async ({ page }) => {
  await abrirEm(page, 'Perfil');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.keyboard.press('Enter');
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAccessibleDescription('Esse dia não existe. Confira o dia e o mês.');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAccessibleDescription('Esse dia não existe. Confira o dia e o mês.');
});

for (const [pagina, cmd] of [['Hoje', 'hoje'], ['Calendário', 'semana']] as const)
  test(`no ${pagina}, o erro da própria página vem antes do aviso do Perfil`, async ({ page }) => {
    await abrirEm(page, 'Perfil');
    await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
    await falhar(page, cmd);
    await page.getByRole('link', { name: pagina }).click();
    await expect.poll(async () => (await daRotina(page)).length).toBe(1);
    await expect(avisoDaPagina(page)).toContainText(`falha em ${cmd}`);
    await page.waitForTimeout(500);
    await expect(avisoDaPagina(page)).not.toContainText('Perfil:');
  });

test('a recusa que chega a um cartão já substituído não fica presa no aviso', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.keyboard.press('Tab');
  await page.getByRole('link', { name: 'Hoje' }).click();
  await page.getByRole('link', { name: 'Configuração' }).click();
  await irPara(page, 'Perfil');
  await page.waitForTimeout(2500); // a recusa do cartão de antes chega
  await irPara(page, 'Histórico');
  await expect(historico(page)).toBeVisible();
  await expect(avisoDaPagina(page)).toHaveCount(0);
});

// Correções, rodada 3: dois pedidos seguidos; recusado, vale o último gravado, não o pedido anterior.
const pedidos = (page: Page) => expect.poll(async () => (await daRotina(page)).length);

test('dois pedidos recusados: a data apagada não manda a data recusada de novo', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Enter');
  await pedidos(page).toBe(2);
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAccessibleDescription('Esse dia não existe. Confira o dia e o mês.');
  // focar a data tira o foco do Nome, e o `blur` manda o nome ainda com a data recusada (pedido 3)
  await campoDoPerfil(page, 'Aniversário').press('End');
  await pedidos(page).toBe(3);
  // a recusa dele é igual à de antes e não muda a tela: espera o atraso do falso (1,5 s)
  await page.waitForTimeout(2000);
  await page.keyboard.press('Backspace');
  await page.keyboard.press('Enter');
  await pedidos(page).toBe(4);
  expect((await daRotina(page)).at(-1)).toEqual({ Perfil: { nome: 'Ana', aniversario: null } });
});

test('duas falhas do banco: dá para tentar de novo cada nome', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar&recusa=io');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Enter');
  await campoDoPerfil(page, 'Nome').fill('Bia');
  await page.keyboard.press('Enter');
  await pedidos(page).toBe(2);
  await expect(cartao(page, 'Perfil').getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await page.keyboard.press('Enter');
  await pedidos(page).toBe(3);
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Enter');
  await pedidos(page).toBe(4);
});

test('o primeiro pedido aceito e o segundo recusado: o gravado é o primeiro, mesmo sem a releitura', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await falhar(page, 'rotina');
  await page.keyboard.press('Enter');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.keyboard.press('Tab');
  await pedidos(page).toBe(2);
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveAccessibleDescription('Esse dia não existe. Confira o dia e o mês.');
  await campoDoPerfil(page, 'Aniversário').press('End');
  await page.keyboard.press('Backspace');
  await campoDoPerfil(page, 'Nome').fill('Fulana');
  await page.keyboard.press('Enter');
  // a lista inteira: um pedido a mais (o `blur` com a base errada) também reprova
  await expect.poll(() => daRotina(page)).toEqual([
    { Perfil: { nome: 'Ana', aniversario: null } },
    { Perfil: { nome: 'Ana', aniversario: { dia: 31, mes: 2 } } },
    { Perfil: { nome: 'Fulana', aniversario: null } },
  ]);
});

// Correções, rodada 4: um pedido por vez; a recusa não passa na frente da releitura do pedido anterior.
for (const [caso, consulta] of [['funciona', '?lenta-releitura'], ['falha', '?lenta-releitura&releitura-falha']] as const)
  test(`recusa enquanto o nome gravado ainda é relido (a releitura ${caso}): voltar ao nome de antes grava`, async ({ page }) => {
    await abrirEm(page, 'Perfil', consulta);
    await campoDoPerfil(page, 'Nome').fill('Ana');
    await page.keyboard.press('Tab');
    await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
    await page.keyboard.press('Tab');
    await campoDoPerfil(page, 'Nome').fill('Fulana');
    await campoDoPerfil(page, 'Aniversário').fill('');
    await page.keyboard.press('Enter'); // tudo antes de a releitura de "Ana" terminar (1,5 s)
    await expect.poll(async () => (await daRotina(page)).at(-1)).toEqual({ Perfil: { nome: 'Fulana', aniversario: null } });
    await page.waitForTimeout(3500); // nenhuma releitura atrasada troca o campo
    await expect(campoDoPerfil(page, 'Nome')).toHaveValue('Fulana');
    await expect(campoDoPerfil(page, 'Aniversário')).toHaveValue('');
  });

test('dois pedidos aceitos, só a segunda releitura falha: a primeira não apaga a data gravada', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Tab');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('1101');
  await page.keyboard.press('Tab');
  await expect(avisoCom(page, 'Perfil salvo')).toBeVisible(); // a releitura de "Ana" chegou
  await pedidos(page).toBe(2);
  await falhar(page, 'rotina');
  await expect(avisoDaPagina(page)).toContainText('falha em rotina');
  await expect(campoDoPerfil(page, 'Aniversário')).toHaveValue('11 / 01');
});

test('o pedido na espera sai mesmo com a pessoa em outra página, e a recusa dele vai para o aviso', async ({ page }) => {
  await abrirEm(page, 'Perfil', '?lento-gravar');
  await campoDoPerfil(page, 'Nome').fill('Ana');
  await page.keyboard.press('Tab');
  await campoDoPerfil(page, 'Aniversário').pressSequentially('3102');
  await page.getByRole('link', { name: 'Hoje' }).click();
  await pedidos(page).toBe(2);
  await expect(avisoDaPagina(page)).toContainText('Esse dia não existe. Confira o dia e o mês.');
});

test('criar "Redação": o aviso, a pílula com "sem bloco na grade" e o foco no botão', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await expect(pilula(page, 'Física')).toHaveAccessibleDescription('');
  await maisMateria(page).press('Enter');
  await expect(page.getByRole('dialog', { name: 'Nova matéria' })).toBeVisible();
  await expect(nomeDaMateria(page)).toBeFocused();
  await page.keyboard.type('física');
  await page.keyboard.press('Enter');
  await expect(janela(page).getByRole('alert')).toHaveText('Já existe uma matéria com esse nome.');
  await nomeDaMateria(page).fill('Redação');
  await page.keyboard.press('Enter');
  await expect(janela(page)).toBeHidden();
  await expect(avisoCom(page, 'Redação criada. Escolha um bloco para ela na Grade semanal.')).toBeVisible();
  await expect(pilula(page, 'Redação')).toHaveAccessibleDescription('sem bloco na grade');
  await expect(maisMateria(page)).toBeFocused();
  expect((await daRotina(page)).at(-1)).toEqual({ CriarMateria: { nome: 'Redação', icone: 'globe', cor: 'materia/hum' } });
  await avisoCom(page, 'Redação criada.').getByRole('button', { name: 'Desfazer' }).click();
  await expect(pilula(page, 'Redação')).toHaveCount(0);
});

test('editar pelo teclado: cor e ícone; o foco volta à pílula', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await pilula(page, 'Física').press('Enter');
  await expect(page.getByRole('dialog', { name: 'Editar matéria' })).toBeVisible();
  await expect(nomeDaMateria(page)).toHaveValue('Física');
  await page.keyboard.press('Escape');
  await expect(janela(page)).toBeHidden();
  await expect(pilula(page, 'Física')).toBeFocused();

  await page.keyboard.press('Enter');
  await janela(page).getByRole('button', { name: 'Rosa pastel' }).press('Space');
  await janela(page).getByRole('button', { name: 'Planeta' }).press('Space');
  await expect(janela(page).getByRole('button', { name: 'Planeta' })).toHaveAttribute('aria-pressed', 'true');
  await janela(page).getByRole('button', { name: 'Salvar' }).press('Enter');
  await expect(janela(page)).toBeHidden();
  await expect(pilula(page, 'Física')).toBeFocused();
  expect(await daRotina(page)).toEqual([{ EditarMateria: { id: 2, nome: 'Física', icone: 'planet', cor: 'paleta/rosa' } }]);
});

test('a IA troca o nome com a janela aberta: salvar só a cor não desfaz o que ela fez', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await pilula(page, 'Física').click();
  await janela(page).getByRole('button', { name: 'Rosa pastel' }).click();
  await page.evaluate(() => (window as unknown as { __iaRenomeia: () => void }).__iaRenomeia());
  await expect(nomeDaMateria(page)).toHaveValue('Física da IA');
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  expect(await daRotina(page)).toEqual([{ EditarMateria: { id: 2, nome: 'Física da IA', icone: 'atom', cor: 'paleta/rosa' } }]);
});

const SAI = '12 assuntos saem da fila e 3 blocos por semana ficam livres.';
const FEITAS = 'As 5 tarefas que você já fez continuam guardadas.';
const botaoApagar = (page: Page) => janela(page).getByRole('button', { name: 'Apagar matéria' });
const confirmarApagar = (page: Page) => janela(page).getByRole('button', { name: 'Apagar', exact: true });

test('apagar diz o que sai e o que fica; Cancelar não grava; apagada, o foco vai para o cartão', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await pilula(page, 'Química').press('Enter');
  await expect(nomeDaMateria(page)).toBeFocused(); // a janela já pôs o foco nela
  await botaoApagar(page).press('Enter');
  await expect(janela(page)).toContainText('Apagar “Química”?');
  await expect(janela(page)).toContainText(`${SAI} ${FEITAS}`);
  await expect(janela(page)).toContainText('Matemática termina 1 semana antes (5 ago)');
  await expect(janela(page).getByRole('button', { name: 'Cancelar' })).toBeFocused();
  // a IA cria um assunto na matéria: a janela relê
  await page.evaluate(() => (window as unknown as { __iaMateria: () => void }).__iaMateria());
  await expect(janela(page)).toContainText('13 assuntos saem da fila');
  await page.keyboard.press('Enter');
  await expect(botaoApagar(page)).toBeFocused();
  expect(await daRotina(page)).toEqual([]);
  await page.keyboard.press('Enter');
  await confirmarApagar(page).press('Enter');
  await expect(janela(page)).toBeHidden();
  await expect(pilula(page, 'Química')).toHaveCount(0);
  await expect(cartao(page, 'Matérias e cores')).toBeFocused();
  expect(await daRotina(page)).toEqual([{ ApagarMateria: { id: 3 } }]);
});

test('sem nada feito, a frase das tarefas não aparece', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?sem-feitas');
  await pilula(page, 'Química').click();
  await botaoApagar(page).click();
  await expect(janela(page)).toContainText(SAI);
  await expect(janela(page)).not.toContainText('continua');
});

test('a única matéria não se apaga, e a janela diz por quê', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?unica');
  await pilula(page, 'Química').click();
  await expect(botaoApagar(page)).toBeDisabled();
  await expect(botaoApagar(page)).toHaveAccessibleDescription('O plano precisa de pelo menos uma matéria.');
});

test('com o "Ficou de ontem" pendente, apagar espera e leva ao Hoje', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?recusa=ontem_sem_resposta');
  await pilula(page, 'Química').click();
  await botaoApagar(page).click();
  await expect(janela(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(confirmarApagar(page)).toBeDisabled();
  await janela(page).getByRole('button', { name: 'Ir para o Hoje' }).click();
  await expect(janela(page)).toBeHidden();
  await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
});

test('pedir de novo o efeito de apagar limpa o de antes: "Apagar" só liga com a resposta nova', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?lento-efeito');
  await pilula(page, 'Química').click();
  await botaoApagar(page).click();
  await expect(confirmarApagar(page)).toBeEnabled();
  await janela(page).getByRole('button', { name: 'Cancelar' }).click();
  await botaoApagar(page).click();
  await expect(confirmarApagar(page)).toBeDisabled({ timeout: 500 });
  await expect(confirmarApagar(page)).toBeEnabled();
  // a IA grava: outra `versao`, outro pedido
  await page.evaluate(() => (window as unknown as { __iaMateria: () => void }).__iaMateria());
  await expect(confirmarApagar(page)).toBeDisabled({ timeout: 1200 });
  await expect(janela(page)).toContainText('13 assuntos saem da fila');
  await expect(confirmarApagar(page)).toBeEnabled();
});

test('"Apagar matéria" de novo depois de Cancelar: "Apagar" não pisca ligado', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?lento-efeito');
  await pilula(page, 'Química').click();
  await botaoApagar(page).click();
  await expect(confirmarApagar(page)).toBeEnabled();
  await janela(page).getByRole('button', { name: 'Cancelar' }).click();
  await page.evaluate(() => {
    const w = window as unknown as { __piscou: boolean };
    w.__piscou = false;
    // ganhou `disabled` sem ter antes: entrou na tela ligado
    new MutationObserver((ms) => ms.forEach((m) => (w.__piscou ||= m.oldValue === null && m.target.textContent === 'Apagar'))).observe(document.body, { subtree: true, attributeFilter: ['disabled'], attributeOldValue: true });
  });
  await botaoApagar(page).click();
  await expect(confirmarApagar(page)).toBeDisabled();
  expect(await page.evaluate(() => (window as unknown as { __piscou: boolean }).__piscou)).toBe(false);
});

/** À vista de verdade: no centro dele, o que está por cima é ele (e não o rodapé fixo). */
const aVista = (alvo: Locator) =>
  expect
    .poll(() =>
      alvo.evaluate((el) => {
        const r = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
      }),
    )
    .toBe(true);
for (const altura of [720, 768])
  test(`em 1280 × ${altura} a recusa da janela de matéria fica à vista`, async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: altura });
    await abrirEm(page, 'Matérias e cores');
    await maisMateria(page).click();
    await nomeDaMateria(page).fill('física');
    await janela(page).getByRole('group', { name: 'Cor' }).getByRole('button').last().click(); // rola a janela
    await janela(page).getByRole('button', { name: 'Criar matéria' }).click();
    await expect(nomeDaMateria(page)).toBeFocused();
    await expect(nomeDaMateria(page)).toBeInViewport();
    await expect(nomeDaMateria(page)).toHaveAttribute('aria-invalid', 'true');
    await aVista(janela(page).getByRole('alert'));

    await abrirEm(page, 'Matérias e cores', '?recusa=io');
    await pilula(page, 'Física').click();
    await janela(page).getByRole('button', { name: 'Salvar' }).click();
    await aVista(janela(page).getByRole('alert'));

    await abrirEm(page, 'Matérias e cores', '?unica');
    await pilula(page, 'Química').click();
    await expect(botaoApagar(page)).toBeDisabled();
    await aVista(janela(page).getByText('O plano precisa de pelo menos uma matéria.'));
  });

test('a falha da sugestão de ícone e cor some ao trocar de seção', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?sem-sugestao');
  await maisMateria(page).click();
  await expect(avisoDaPagina(page)).toContainText('Não deu para sugerir ícone e cor');
  await irPara(page, 'Histórico');
  await expect(avisoDaPagina(page)).toHaveCount(0);
});

test('salvar a matéria sem mudar nada só fecha: sem erro e sem linha no Histórico', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await pilula(page, 'Física').click();
  await janela(page).getByRole('button', { name: 'Salvar' }).click();
  await expect(janela(page)).toBeHidden();
  await irPara(page, 'Histórico');
  await expect(historico(page)).toBeVisible();
  await expect(linhasDoHistorico(page)).toHaveCount(0);
});

test('a busca "música" deixa só o ícone de notas', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await maisMateria(page).click();
  const icones = janela(page).getByRole('group', { name: 'Ícone' }).getByRole('button');
  await expect(icones).toHaveCount(48);
  const busca = janela(page).getByRole('textbox', { name: 'Buscar ícone' });
  await busca.fill('música');
  await expect(icones).toHaveCount(1);
  await expect(icones).toHaveAccessibleName('Música');
  await busca.fill('MUSICA');
  await expect(icones).toHaveCount(1);
  await busca.press('Enter'); // a busca não cria a matéria
  await expect(janela(page)).toBeVisible();
  await busca.fill('xyz');
  await expect(janela(page)).toContainText('Nenhum ícone com esse nome.');
});

test('o texto sobre as 19 cores passa no contraste AA', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await maisMateria(page).click();
  await nomeDaMateria(page).fill('Redação');
  const amostras = janela(page).getByRole('group', { name: 'Cor' }).getByRole('button');
  await expect(amostras).toHaveCount(19);
  const previa = janela(page).getByTestId('previa').locator('.mantine-Badge-root');
  const fundos = new Set<string>();
  for (const amostra of await amostras.all()) {
    await amostra.click();
    const { razao, fundo } = await previa.evaluate((el) => {
      const s = getComputedStyle(el);
      const luz = (cor: string) => {
        const [r, g, b] = (cor.match(/\d+/g) ?? []).slice(0, 3).map((v) => {
          const c = Number(v) / 255;
          return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
      };
      const [a, b] = [luz(s.color), luz(s.backgroundColor)].sort((x, y) => y - x);
      return { razao: (a + 0.05) / (b + 0.05), fundo: s.backgroundColor };
    });
    fundos.add(fundo);
    expect(razao, await amostra.getAttribute('aria-label') ?? '').toBeGreaterThanOrEqual(4.5);
  }
  expect(fundos.size).toBeGreaterThanOrEqual(18); // o roxo de matéria e o violeta pastel são parecidos, não iguais
});

// Plano 6, tarefa 7: a Grade semanal. O falso: segunda a sexta com matéria, sábado de simulado, domingo livre.
const grade = (page: Page) => cartao(page, 'Grade semanal');
const tabela = (page: Page) => grade(page).getByRole('table', { name: 'Grade semanal' });
const celula = (page: Page, nome: string) => tabela(page).getByRole('button', { name: new RegExp(`^${nome}:`) });
// o nome do menu é o da célula que o abriu (`aria-labelledby` do Popover), como na Semana
const menu = (page: Page, nome = 'Terça, Tarde') => page.getByRole('dialog', { name: new RegExp(`^${nome}:`) });
const escolher = (page: Page, nome: string) => menu(page).getByRole('button', { name: nome }).click();
const trocar = (page: Page) => menu(page).getByRole('button', { name: 'Trocar' });
const abrirGrade = (page: Page, consulta = '') => abrirEm(page, 'Grade semanal', consulta);

test('a grade é uma tabela com os dias nas colunas e os blocos nas linhas', async ({ page }) => {
  await abrirGrade(page);
  await expect(tabela(page).getByRole('columnheader')).toHaveText(['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb', 'Dom']);
  await expect(tabela(page).getByRole('columnheader', { name: 'Terça' })).toBeVisible();
  await expect(tabela(page).getByRole('rowheader')).toHaveText(['Manhã', 'Tarde', 'Noite']);
  await expect(celula(page, 'Terça, Tarde')).toHaveAccessibleName('Terça, Tarde: Química');
  await expect(celula(page, 'Segunda, Noite')).toHaveText('Treino');
  await expect(celula(page, 'Quarta, Tarde')).toHaveText('Revisão');
  await expect(celula(page, 'Sábado, Manhã')).toHaveText('Simulado');
  await expect(celula(page, 'Sexta, Noite')).toHaveText('—');
  await expect(celula(page, 'Sexta, Noite')).toHaveAccessibleName('Sexta, Noite: Livre');
});

test('na grade, Física na terça à tarde pede confirmação; só "Trocar" grava, com aviso e Desfazer', async ({ page }) => {
  await abrirGrade(page);
  await celula(page, 'Terça, Tarde').click();
  await expect(menu(page).getByRole('button', { name: 'Química', pressed: true })).toBeVisible();
  await expect(menu(page).getByRole('button', { name: /atividade fixa$/i })).toHaveCount(2); // o Treino e o "+ atividade fixa"
  await escolher(page, 'Física');
  await expect(menu(page)).toContainText('Terça · Tarde: Química → Física');
  await expect(menu(page)).toContainText('Vale toda semana, a partir de ter 12 jan.');
  await expect(menu(page)).toContainText('Química termina 1 semana depois (19 ago)');
  await expect(menu(page)).toContainText('Física termina 1 semana antes (26 jun)');
  await expect(menu(page)).toContainText('O plano termina em 19 ago, em vez de 12 ago.');
  await expect(menu(page)).not.toContainText('como você trocou');
  await expect(menu(page).getByRole('button', { name: 'Cancelar' })).toBeFocused();
  expect(await daRotina(page)).toEqual([]);
  await trocar(page).click();
  await expect(menu(page)).toBeHidden();
  await expect(celula(page, 'Terça, Tarde')).toHaveAccessibleName('Terça, Tarde: Física');
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
  expect(await daRotina(page)).toEqual([{ Grade: { celulas: [{ dia: 2, bloco: 1 }], conteudo: { Materia: 2 } } }]);
  await avisoCom(page, 'Terça à tarde virou Física, toda semana').getByRole('button', { name: 'Desfazer' }).click();
  await expect(celula(page, 'Terça, Tarde')).toHaveAccessibleName('Terça, Tarde: Química');
});

test('a confirmação da grade avisa a troca do Calendário que continua', async ({ page }) => {
  await abrirGrade(page, '?continua');
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
  await expect(menu(page)).toContainText('Em ter 19 jan continua Biologia, como você trocou no Calendário.');
});

test('o menu da grade pelo teclado: Enter abre, Esc fecha, o foco volta à célula; Cancelar não grava', async ({ page }) => {
  await abrirGrade(page);
  const alvo = celula(page, 'Terça, Tarde');
  await alvo.press('Enter');
  await expect(menu(page).locator(':focus')).toBeVisible(); // o Esc só vale com o foco no menu
  await page.keyboard.press('Escape');
  await expect(menu(page)).toBeHidden();
  await expect(alvo).toBeFocused();
  await page.keyboard.press('Space');
  await menu(page).getByRole('button', { name: 'Revisão' }).press('Enter');
  await expect(menu(page)).toContainText('Terça · Tarde: Química → Revisão');
  await expect(menu(page).getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(menu(page)).toBeHidden();
  await expect(alvo).toBeFocused();
  await page.keyboard.press('Enter');
  await menu(page).getByRole('button', { name: /^Treino/ }).press('Enter');
  await expect(menu(page)).toContainText('Terça · Tarde: Química → Treino');
  await expect(menu(page).getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(menu(page)).toBeHidden();
  await expect(alvo).toBeFocused();
  expect(await daRotina(page)).toEqual([]);
});

test('na grade, escolher o que a célula já tem só fecha o menu', async ({ page }) => {
  await abrirGrade(page);
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Química');
  await expect(menu(page)).toBeHidden();
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
  expect(await chamadas(page, 'efeito_na_rotina')).toEqual([]);
  expect(await daRotina(page)).toEqual([]);
  await expect(grade(page)).not.toContainText('Não há mais um dia');
});

test('a mudança da grade que não valeria em dia nenhum fecha o menu e diz', async ({ page }) => {
  await abrirGrade(page, '?recusa=lote_vazio');
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
  await expect(menu(page)).toBeHidden();
  await expect(grade(page)).toContainText('Não há mais um dia em que essa mudança valeria.');
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
});

test('com o "Ficou de ontem" pendente, a grade espera e leva ao Hoje', async ({ page }) => {
  await abrirGrade(page, '?recusa=ontem_sem_resposta');
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
  await expect(menu(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(trocar(page)).toBeDisabled();
  await menu(page).getByRole('button', { name: 'Ir para o Hoje' }).click();
  await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
});

test('o "+" do menu da grade cria a matéria e volta à confirmação da célula com ela', async ({ page }) => {
  await abrirGrade(page);
  const alvo = celula(page, 'Terça, Tarde');
  await alvo.click();
  await menu(page).getByRole('button', { name: '+ matéria' }).click();
  const nova = page.getByRole('dialog', { name: 'Nova matéria' });
  await expect(nomeDaMateria(page)).toBeFocused();
  await page.keyboard.press('Escape'); // desistir devolve o foco à célula
  await expect(nova).toBeHidden();
  await expect(alvo).toBeFocused();
  await expect(menu(page)).toBeHidden();

  await alvo.press('Enter');
  await menu(page).getByRole('button', { name: '+ matéria' }).press('Enter');
  await nomeDaMateria(page).fill('Redação');
  await page.keyboard.press('Enter');
  await expect(nova).toBeHidden();
  await expect(menu(page)).toContainText('Terça · Tarde: Química → Redação');
  await expect(menu(page).getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await trocar(page).click();
  await expect(alvo).toHaveAccessibleName('Terça, Tarde: Redação');
  await expect(alvo).toBeFocused();
  expect((await daRotina(page)).map((m) => Object.keys(m as object)[0])).toEqual(['CriarMateria', 'Grade']);
});

test('dia livre e célula sem data não abrem, e a grade diz por quê', async ({ page }) => {
  await abrirGrade(page, '?sem-data');
  for (const [antes, nome, motivo] of [['Sábado, Manhã', 'Domingo, Manhã', 'Dia livre'], ['Sexta, Noite', 'Sábado, Noite', 'Não há mais dias de conteúdo para este bloco.']]) {
    const alvo = celula(page, nome);
    await expect(alvo).toHaveAttribute('aria-disabled', 'true');
    await expect(alvo).toHaveAccessibleDescription(motivo);
    // a dica só abre com o foco de teclado
    await celula(page, antes).focus();
    await page.keyboard.press('Tab');
    await expect(alvo).toBeFocused();
    await expect(page.getByRole('tooltip').filter({ hasText: motivo })).toBeVisible(); // a dica anterior ainda pode estar saindo
    await page.keyboard.press('Enter');
    await expect(page.getByRole('dialog')).toHaveCount(0);
  }
  await expect(grade(page)).not.toContainText('a grade não muda mais');
});

test('na reta final, nenhuma célula abre e a grade diz que não muda mais', async ({ page }) => {
  await abrirGrade(page, '?reta');
  await expect(grade(page)).toContainText('Não há mais dias de conteúdo: a grade não muda mais.');
  await expect(tabela(page).getByRole('button', { disabled: false })).toHaveCount(0);
});

const quando = (page: Page) => grade(page).getByRole('group', { name: 'Quando termina' });
/** As linhas de "Quando termina": o rótulo e o que ele diz. */
const linhasDoFim = (page: Page) =>
  quando(page).locator('dl > div').evaluateAll((ls) => ls.map((l) => [l.querySelector('dt')?.textContent, [...l.querySelectorAll('li')].map((i) => i.textContent).join(' | ') || l.querySelector('dd')?.textContent]));

test('"Quando termina" antes da reta final', async ({ page }) => {
  await abrirGrade(page);
  await expect(quando(page)).toBeVisible();
  expect(await linhasDoFim(page)).toEqual([
    ['Assuntos até', '31 ago, véspera da reta final'],
    ['No ritmo atual, termina em', '12 ago, 19 dias antes'],
    ['Terminam a tempo', 'Matemática 12 ago | Física 3 jul | Química 20 jul'],
  ]);
  await expect(quando(page).locator('[data-vermelha]')).toHaveCount(0);
});

test('"Quando termina" depois: a data em vermelho, com ícone, e quem passa', async ({ page }) => {
  await abrirGrade(page, '?fim=passa');
  await expect(quando(page)).toBeVisible();
  expect(await linhasDoFim(page)).toEqual([
    ['Assuntos até', '31 ago, véspera da reta final'],
    ['No ritmo atual, termina em', '8 set, 8 dias depois'],
    ['Terminam depois', 'Química 8 set'],
    ['Terminam a tempo', 'Matemática 12 ago | Física 3 jul'],
  ]);
  const vermelhas = quando(page).locator('[data-vermelha]');
  await expect(vermelhas).toHaveText(['8 set', '8 set']);
  await expect(vermelhas.first().locator('svg')).toHaveCount(1);
});

test('"Quando termina" sem terminar, sem assuntos e sem reta final', async ({ page }) => {
  await abrirGrade(page, '?fim=nao');
  await expect(quando(page)).toBeVisible();
  expect(await linhasDoFim(page)).toEqual([
    ['Assuntos até', '31 ago, véspera da reta final'],
    ['Não terminam: faltam blocos na grade', 'Química'],
    ['Terminam a tempo', 'Matemática 12 ago | Física 3 jul'],
  ]);
  await abrirGrade(page, '?fim=vazio');
  await expect(quando(page)).toBeVisible();
  expect(await linhasDoFim(page)).toEqual([
    ['Assuntos até', '31 ago, véspera da reta final'],
    ['Sem assuntos', 'Matemática | Física | Química'],
  ]);
  await abrirGrade(page, '?fim=limite');
  await expect(quando(page)).toBeVisible();
  expect((await linhasDoFim(page)).slice(0, 2)).toEqual([
    ['Assuntos até', '7 nov, data limite'],
    ['No ritmo atual, termina em', '12 ago, 87 dias antes'],
  ]);
});

for (const [largura, altura] of [[1280, 720], [1024, 720]]) {
  test(`em ${largura} × ${altura} a grade não vaza do cartão`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    await abrirGrade(page, '?nomelongo');
    await expect(tabela(page)).toBeVisible();
    const vazam = await grade(page).evaluate((cartao) => {
      const limite = cartao.getBoundingClientRect();
      return [...cartao.querySelectorAll('table, table *, p, [role="group"]')].filter((e) => {
        const r = e.getBoundingClientRect();
        return r.width > 0 && (r.left < limite.left - 1 || r.right > limite.right + 1);
      }).length;
    });
    expect(vazam).toBe(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(largura);
  });
}

for (const largura of [1440, 1280]) {
  test(`em ${largura} o nome comprido de uma atividade não espreme as colunas das matérias`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: 900 });
    await abrirGrade(page);
    const terca = () => tabela(page).locator('thead th').nth(1).evaluate((e) => e.getBoundingClientRect().width);
    const antes = await terca();
    await abrirGrade(page, '?atividadelonga');
    await expect(tabela(page)).toContainText('Provas isoladas');
    expect(await terca()).toBeGreaterThan(antes * 0.9);
  });
}

// Correções da tarefa 7, rodada 1
type Gancho = { __iaCelula: (dia: number, bloco: number, conteudo: unknown, quieta?: boolean) => void; __iaFecha: (dia: number, bloco: number) => void; __iaApaga: (id: number) => void };
const iaCelula = (page: Page, conteudo: unknown, quieta = false, dia = 2, bloco = 1) =>
  page.evaluate(([d, b, c, q]) => (window as unknown as Gancho).__iaCelula(d as number, b as number, c, q as boolean), [dia, bloco, conteudo, quieta] as const);
const iaFecha = (page: Page) => page.evaluate(() => (window as unknown as Gancho).__iaFecha(2, 1));
const iaApaga = (page: Page, id: number) => page.evaluate((i) => (window as unknown as Gancho).__iaApaga(i), id);
const recado = (page: Page, frase: string) => grade(page).getByRole('status').filter({ hasText: frase });
async function pedirFisica(page: Page, consulta = '') {
  await abrirGrade(page, consulta);
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
}

test('a rotina muda com a confirmação da grade aberta: o efeito é outro, e "Trocar" espera por ele', async ({ page }) => {
  await pedirFisica(page, '?lento-efeito');
  await expect(menu(page)).toContainText('Química termina');
  await iaCelula(page, { Materia: 1 });
  await expect(menu(page)).toContainText('Terça · Tarde: Matemática → Física');
  // o efeito velho some, e o botão não liga até o novo
  await expect(menu(page)).not.toContainText('Química termina');
  await expect(trocar(page)).toBeDisabled();
  await expect(menu(page)).toContainText('Matemática termina');
  await expect(trocar(page)).toBeEnabled();
});

test('a matéria escolhida na grade some: a confirmação fecha e o cartão diz', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await iaApaga(page, 2);
  await expect(menu(page)).toBeHidden();
  await expect(recado(page, 'Essa matéria não existe mais.')).toBeVisible();
  expect(await daRotina(page)).toEqual([]);
});

test('criada pelo "+" sem a releitura, a matéria não vira "Química → " vazio', async ({ page }) => {
  await abrirGrade(page, '?releitura-falha');
  await celula(page, 'Terça, Tarde').click();
  await menu(page).getByRole('button', { name: '+ matéria' }).click();
  await nomeDaMateria(page).fill('Redação');
  await page.keyboard.press('Enter');
  await expect(recado(page, 'Essa matéria não existe mais.')).toBeVisible();
  await expect(menu(page)).toBeHidden();
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
});

test('a célula deixa de abrir com o menu aberto: fecha, o foco fica nela e o menu não volta', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await iaFecha(page);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(celula(page, 'Terça, Tarde')).toHaveAttribute('aria-disabled', 'true');
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
  await iaFecha(page); // volta a abrir
  await expect(celula(page, 'Terça, Tarde')).not.toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('a célula deixa de abrir com "Nova matéria" aberta: a matéria fica, sem confirmação, mesmo se a célula voltar', async ({ page }) => {
  await abrirGrade(page);
  await celula(page, 'Terça, Tarde').click();
  await menu(page).getByRole('button', { name: '+ matéria' }).click();
  await expect(nomeDaMateria(page)).toBeFocused();
  await iaFecha(page);
  await expect(page.locator('[data-celula="2:1"]')).toHaveAttribute('aria-disabled', 'true'); // atrás da janela
  await nomeDaMateria(page).fill('Redação');
  await page.keyboard.press('Enter');
  await expect(pilula(page, 'Redação')).toBeVisible();
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
  await iaFecha(page);
  await expect(celula(page, 'Terça, Tarde')).not.toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

for (const [quando, consulta] of [['no efeito', ''], ['ao trocar', '?falha-gravar=lote_vazio']]) {
  test(`lote_vazio ${quando} com a célula já trocada por outro: relê e só fecha`, async ({ page }) => {
    await abrirGrade(page, consulta);
    await celula(page, 'Terça, Tarde').click();
    if (consulta) {
      await escolher(page, 'Física');
      await expect(trocar(page)).toBeEnabled();
      await iaCelula(page, { Materia: 2 }, true);
      await trocar(page).click();
    } else {
      await iaCelula(page, { Materia: 2 }, true);
      await escolher(page, 'Física');
    }
    await expect(menu(page)).toBeHidden();
    await expect(celula(page, 'Terça, Tarde')).toHaveAccessibleName('Terça, Tarde: Física');
    await page.waitForTimeout(300);
    await expect(grade(page)).not.toContainText('Não há mais um dia');
  });
}

test('a recusa que pede ação fora dali desliga "Trocar" até chegar um efeito novo', async ({ page }) => {
  await pedirFisica(page, '?falha-gravar=ontem_sem_resposta');
  await trocar(page).click();
  await expect(menu(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(trocar(page)).toBeDisabled();
  await page.waitForTimeout(700); // nada mudou: a recusa continua
  await expect(menu(page).getByRole('alert')).toBeVisible();
  await iaCelula(page, { Materia: 1 }, false, 1, 1);
  await expect(menu(page).getByRole('alert')).toHaveCount(0);
  await expect(trocar(page)).toBeEnabled();
});

test('depois de uma falha do banco, "Trocar" tenta de novo', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await falhar(page, 'mudar_rotina');
  await trocar(page).click();
  await expect(menu(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await expect(trocar(page)).toBeEnabled();
  await falhar(page, 'mudar_rotina', false);
  await trocar(page).click();
  await expect(menu(page)).toBeHidden();
  expect(await daRotina(page)).toHaveLength(2);
});

test('dois "Trocar" seguidos gravam uma vez; gravando, "Cancelar" fica desligado', async ({ page }) => {
  await pedirFisica(page, '?lento-gravar');
  await expect(trocar(page)).toBeEnabled();
  await trocar(page).evaluate((b: HTMLButtonElement) => (b.click(), b.click()));
  const cancelar = menu(page).getByRole('button', { name: 'Cancelar' });
  await expect(cancelar).toHaveAttribute('data-disabled', 'true');
  await expect(cancelar).toBeDisabled();
  await expect(menu(page)).toBeHidden();
  expect(await daRotina(page)).toHaveLength(1);
});

test('trocada a seção durante a gravação da grade, a falha aparece no aviso da página', async ({ page }) => {
  await pedirFisica(page, '?lento-gravar&falha-gravar=io');
  await trocar(page).click();
  await irPara(page, 'Cursos e filas');
  await expect(page.getByText('Não deu para gravar. Tente de novo.')).toBeVisible();
  await irPara(page, 'Perfil');
  await expect(page.getByText('Não deu para gravar. Tente de novo.')).toHaveCount(0);
});

for (const nome of ['Livre', 'Simulado', 'Revisão']) {
  test(`o clique duplo em "${nome}" deixa a confirmação da grade aberta`, async ({ page }) => {
    await abrirGrade(page);
    await celula(page, 'Terça, Tarde').click();
    await menu(page).getByRole('button', { name: new RegExp(`^${nome}`) }).dblclick();
    await page.waitForTimeout(300);
    await expect(menu(page)).toContainText(`Terça · Tarde: Química → ${nome}`);
    await expect(page.getByRole('dialog')).toHaveCount(1);
    expect(await daRotina(page)).toEqual([]);
  });
}

test('com matéria que não termina, a confirmação não diz quando o plano termina', async ({ page }) => {
  await pedirFisica(page, '?fim=nao');
  await expect(menu(page)).toContainText('Química termina');
  await expect(menu(page)).not.toContainText('O plano termina');
});

test('"Quando termina" com quem passa e quem não termina, com dois que passam e no último dia', async ({ page }) => {
  await abrirGrade(page, '?fim=nao-passa');
  await expect(quando(page)).toBeVisible();
  expect(await linhasDoFim(page)).toEqual([
    ['Assuntos até', '31 ago, véspera da reta final'],
    ['Não terminam: faltam blocos na grade', 'Química'],
    ['Terminam depois', 'Física 8 set'],
    ['Terminam a tempo', 'Matemática 12 ago'],
  ]);
  await abrirGrade(page, '?fim=passam');
  await expect(quando(page)).toBeVisible();
  expect((await linhasDoFim(page)).slice(1)).toEqual([
    ['No ritmo atual, termina em', '8 set, 8 dias depois'],
    ['Terminam depois', 'Física 8 set | Química 8 set'],
    ['Terminam a tempo', 'Matemática 12 ago'],
  ]);
  await abrirGrade(page, '?fim=ultimo');
  await expect(quando(page)).toBeVisible();
  expect((await linhasDoFim(page))[1]).toEqual(['No ritmo atual, termina em', '31 ago, no último dia']);
});

test('em outro ano, as datas da grade levam o ano', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 24, 9));
  await pedirFisica(page);
  await expect(menu(page)).toContainText('Vale toda semana, a partir de ter 12 jan 2027.');
  await expect(menu(page)).toContainText('O plano termina em 19 ago 2027, em vez de 12 ago 2027.');
  await expect(quando(page)).toContainText('31 ago 2027, véspera da reta final');
});

test('"Cancelar" e "Trocar" da grade são descritos pela troca e por quando vale', async ({ page }) => {
  await pedirFisica(page);
  for (const botao of [menu(page).getByRole('button', { name: 'Cancelar' }), trocar(page)]) {
    await expect(botao).toHaveAccessibleDescription('Terça · Tarde: Química → Física Vale toda semana, a partir de ter 12 jan.');
  }
});

const cortados = (page: Page) =>
  tabela(page)
    .locator('tbody td, tbody th')
    .evaluateAll((celulas) => celulas.flatMap((td) => [...td.querySelectorAll('*')].filter((e) => e instanceof HTMLElement && (e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 1)).map((e) => e.textContent)));
const colunas = (page: Page) => tabela(page).getByRole('columnheader').evaluateAll((ths) => ths.map((th) => Math.round(th.getBoundingClientRect().x)));

test('em 1440 × 900 nenhum nome da grade é cortado, e abrir o menu não mexe nas colunas', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await abrirGrade(page);
  await page.evaluate(() => document.fonts.ready);
  expect(await cortados(page)).toEqual([]);
  const antes = await colunas(page);
  await celula(page, 'Terça, Tarde').click();
  await expect(menu(page)).toBeVisible();
  expect(await colunas(page)).toEqual(antes);
  await escolher(page, 'Física');
  await expect(trocar(page)).toBeEnabled();
  expect(await colunas(page)).toEqual(antes);
});

for (const [largura, altura] of [[1280, 720], [1024, 720]]) {
  test(`em ${largura} × ${altura} o menu da grade cabe inteiro na janela`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    await abrirGrade(page, '?continua');
    const dentro = async () => {
      const caixa = await page.getByRole('dialog').boundingBox();
      return !!caixa && caixa.x >= 0 && caixa.y >= 0 && caixa.x + caixa.width <= largura && caixa.y + caixa.height <= altura;
    };
    for (const nome of ['Terça, Manhã', 'Sábado, Noite']) {
      await celula(page, nome).click();
      await expect.poll(dentro).toBe(true);
      await page.getByRole('dialog').getByRole('button', { name: 'Física' }).click();
      await expect(page.getByRole('dialog').getByRole('button', { name: 'Trocar' })).toBeEnabled();
      await expect.poll(dentro).toBe(true);
      await page.getByRole('dialog').getByRole('button', { name: 'Cancelar' }).click();
      await expect(page.getByRole('dialog')).toHaveCount(0);
    }
  });
}

test('sem fila, a tela relê a cada meio segundo e a confirmação da grade não pisca', async ({ page }) => {
  await pedirFisica(page, '?sem-fila&falha-gravar=io');
  await expect(trocar(page)).toBeEnabled();
  const piscou = await trocar(page).evaluate(
    (b) =>
      new Promise<boolean>((responder) => {
        let desligou = false;
        new MutationObserver(() => (desligou ||= b.hasAttribute('data-disabled'))).observe(b, { attributes: true });
        setTimeout(() => responder(desligou), 1600);
      }),
  );
  expect(piscou).toBe(false);
  await trocar(page).click();
  await page.waitForTimeout(1200);
  await expect(menu(page).getByRole('alert')).toBeVisible(); // a recusa não some sozinha
});

// Correções da tarefa 7, rodada 2
/** Um clique só, contado pelo navegador como o segundo de um duplo. */
async function segundoClique(page: Page, alvo: ReturnType<typeof trocar>) {
  const caixa = await alvo.boundingBox();
  if (!caixa) throw new Error('o alvo não está à vista');
  await page.mouse.move(caixa.x + caixa.width / 2, caixa.y + caixa.height / 2);
  await page.mouse.down({ clickCount: 2 });
  await page.mouse.up({ clickCount: 2 });
}

test('passada a troca das opções pela confirmação, um clique contado como segundo vale', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await page.waitForTimeout(700);
  await segundoClique(page, trocar(page));
  await expect(menu(page)).toBeHidden();
  expect(await daRotina(page)).toHaveLength(1);
});

test('um clique novo na confirmação não faz o seguinte ser engolido', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await menu(page).getByText(/^Vale toda semana/).click(); // logo em seguida à escolha
  await segundoClique(page, trocar(page));
  await expect(menu(page)).toBeHidden();
  expect(await daRotina(page)).toHaveLength(1);
});

test('o duplo clique seleciona o texto da confirmação', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await menu(page).getByText(/^Vale toda semana/).dblclick();
  expect(await page.evaluate(() => window.getSelection()?.toString().trim())).not.toBe('');
});

test('a célula deixa de abrir durante a gravação que falha: a frase vai para o aviso da página', async ({ page }) => {
  await pedirFisica(page, '?lento-gravar&falha-gravar=io');
  await trocar(page).click();
  await iaFecha(page);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByText('Não deu para gravar. Tente de novo.')).toBeVisible();
  await celula(page, 'Quarta, Manhã').click();
  await expect(page.getByText('Não deu para gravar. Tente de novo.')).toHaveCount(0);
});

test('o erro novo do efeito não fica atrás de uma recusa antiga', async ({ page }) => {
  await pedirFisica(page);
  await expect(trocar(page)).toBeEnabled();
  await falhar(page, 'mudar_rotina');
  await trocar(page).click();
  await expect(menu(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await falhar(page, 'efeito_na_rotina');
  await iaCelula(page, { Materia: 1 }, false, 1, 1);
  await expect(menu(page).getByRole('alert')).toHaveText('Não deu para calcular o efeito.');
});

test('os nomes cortados da grade têm a altura de uma linha fixada', async ({ page }) => {
  await abrirGrade(page);
  const soltos = await tabela(page)
    .locator('tbody th > span, .mantine-Badge-label, [data-tipo] > span')
    // a Nunito pede uns 1,36em: menos que isso raspa os acentos e as descidas
    .evaluateAll((es) => es.map((e) => getComputedStyle(e)).filter((e) => e.maxHeight !== e.lineHeight || !(parseFloat(e.lineHeight) >= 1.37 * parseFloat(e.fontSize))).length);
  expect(soltos).toBe(0);
  expect(await tabela(page).locator('[data-tipo]').first().evaluate((e) => getComputedStyle(e).overflow)).toBe('hidden');
});

test('aberta outra célula durante a releitura, o recado da anterior não aparece', async ({ page }) => {
  await abrirGrade(page, '?recusa=lote_vazio&lenta-releitura');
  await page.evaluate(() => (window as unknown as { __iaMateria: () => void }).__iaMateria()); // com um lote, a releitura demora
  await page.waitForTimeout(2500);
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await celula(page, 'Quarta, Manhã').click();
  await expect(menu(page, 'Quarta, Manhã')).toBeVisible();
  await page.waitForTimeout(2500);
  await expect(grade(page)).not.toContainText('Não há mais um dia');
});

// Plano 6, tarefa 8: "Nova atividade fixa" e as portas do Calendário.
const botaoFixa = (page: Page) => grade(page).getByRole('button', { name: 'Atividade fixa', exact: true });
const fixa = (page: Page) => page.getByRole('dialog', { name: 'Nova atividade fixa' });
const nomeDaFixa = (page: Page) => fixa(page).getByRole('textbox', { name: 'Nome' });
const diasDaFixa = (page: Page) => fixa(page).getByRole('group', { name: 'Dias' }).getByRole('button');
const diaDaFixa = (page: Page, nome: string) => fixa(page).getByRole('group', { name: 'Dias' }).getByRole('button', { name: nome });
const blocoDaFixa = (page: Page, nome: string) => fixa(page).getByRole('group', { name: 'Bloco' }).getByRole('button', { name: nome });
const criar = (page: Page) => fixa(page).getByRole('button', { name: 'Criar atividade' });
const marcados = (page: Page) => fixa(page).getByRole('group', { name: 'Dias' }).locator('[aria-pressed="true"]');
const pelaCelula = async (page: Page, nome: string) => {
  await celula(page, nome).click();
  await menu(page, nome).getByRole('button', { name: '+ atividade fixa' }).click();
  await expect(nomeDaFixa(page)).toBeFocused();
};
async function preencher(page: Page, consulta = '', nome = 'Natação', dias = ['Segunda', 'Quarta', 'Sexta']) {
  await abrirGrade(page, consulta);
  await botaoFixa(page).click();
  await expect(nomeDaFixa(page)).toBeFocused();
  await nomeDaFixa(page).fill(nome);
  await blocoDaFixa(page, 'Noite').click();
  for (const dia of dias) await diaDaFixa(page, dia).click();
}

test('"+ Atividade fixa" põe "Treino" em seg, qua e sex à noite num lote só, e um Desfazer tira os três', async ({ page }) => {
  await abrirGrade(page);
  await iaCelula(page, 'Livre', false, 1, 2); // no falso, a segunda à noite já é Treino
  await expect(celula(page, 'Segunda, Noite')).toHaveText('—');
  await botaoFixa(page).click();
  await expect(nomeDaFixa(page)).toBeFocused();
  await expect(criar(page)).toBeDisabled();
  await expect(diasDaFixa(page)).toHaveText(['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb']); // domingo não é de estudo
  await expect(marcados(page)).toHaveCount(0);
  await nomeDaFixa(page).fill('  Treino ');
  await blocoDaFixa(page, 'Noite').click();
  for (const dia of ['Sexta', 'Segunda', 'Quarta']) await diaDaFixa(page, dia).click();
  // o efeito antes de criar, com as frases da confirmação da célula
  await expect(fixa(page)).toContainText('Vale toda semana, a partir de seg 11 jan.'); // a noite de hoje não começou
  await expect(fixa(page)).toContainText('O plano termina em 19 ago, em vez de 12 ago.');
  await expect(criar(page)).toBeEnabled();
  expect(await daRotina(page)).toEqual([]);
  await nomeDaFixa(page).press('Enter');
  await expect(fixa(page)).toBeHidden();
  await expect(botaoFixa(page)).toBeFocused();
  expect(await daRotina(page)).toEqual([{ Grade: { celulas: [{ dia: 1, bloco: 2 }, { dia: 3, bloco: 2 }, { dia: 5, bloco: 2 }], conteudo: { AtividadeFixa: 'Treino' } } }]);
  for (const dia of ['Segunda', 'Quarta', 'Sexta']) await expect(celula(page, `${dia}, Noite`)).toHaveText('Treino');
  await expect(avisoCom(page, 'Pôs Treino na grade em 3 dias')).toBeVisible();
  await irPara(page, 'Histórico');
  await desfazer(page, 'Pôs Treino na grade em 3 dias').click();
  await irPara(page, 'Grade semanal');
  await expect(celula(page, 'Segunda, Noite')).toHaveText('—');
  await expect(celula(page, 'Quarta, Noite')).not.toHaveText('Treino');
  await expect(celula(page, 'Sexta, Noite')).toHaveText('—');
});

test('pelo menu da célula, a atividade fixa vem com o dia e o bloco; fechada, o foco volta à célula', async ({ page }) => {
  await abrirGrade(page);
  await pelaCelula(page, 'Terça, Tarde');
  await expect(marcados(page)).toHaveText(['Ter']);
  await expect(blocoDaFixa(page, 'Tarde')).toHaveAttribute('aria-pressed', 'true');
  await page.keyboard.press('Escape');
  await expect(fixa(page)).toBeHidden();
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
  await expect(menu(page)).toBeHidden();

  // pelo teclado, e gravando um dia só: o aviso é o da célula
  await celula(page, 'Terça, Tarde').press('Enter');
  await menu(page).getByRole('button', { name: '+ atividade fixa' }).press('Enter');
  await nomeDaFixa(page).fill('Inglês');
  await expect(criar(page)).toBeEnabled();
  await page.keyboard.press('Enter');
  await expect(fixa(page)).toBeHidden();
  await expect(celula(page, 'Terça, Tarde')).toHaveText('Inglês');
  await expect(celula(page, 'Terça, Tarde')).toBeFocused();
  await expect(avisoCom(page, 'Terça à tarde virou Inglês, toda semana')).toBeVisible();
});

test('mudando o bloco, o dia que não abre nele sai da escolha e não volta', async ({ page }) => {
  await abrirGrade(page, '?sem-data'); // o sábado à noite não abre
  await pelaCelula(page, 'Sábado, Manhã');
  await diaDaFixa(page, 'Segunda').click();
  await blocoDaFixa(page, 'Noite').click();
  await expect(diasDaFixa(page)).toHaveText(['Seg', 'Ter', 'Qua', 'Qui', 'Sex']);
  await expect(marcados(page)).toHaveText(['Seg']);
  await blocoDaFixa(page, 'Manhã').click();
  await expect(marcados(page)).toHaveText(['Seg']);
});

test('o dia deixa de abrir com a janela aberta: sai da escolha, não volta marcado e o foco não se perde', async ({ page }) => {
  await preencher(page, '', 'Natação', ['Segunda', 'Terça']);
  const fecha = () => page.evaluate(() => (window as unknown as Gancho).__iaFecha(2, 2));
  await diaDaFixa(page, 'Terça').focus();
  await fecha();
  await expect(marcados(page)).toHaveText(['Seg']);
  await expect(diaDaFixa(page, 'Terça')).toHaveCount(0);
  await expect(nomeDaFixa(page)).toBeFocused();
  await fecha();
  await expect(diaDaFixa(page, 'Terça')).toHaveAttribute('aria-pressed', 'false');
  await expect(criar(page)).toBeEnabled();
  await criar(page).click();
  await expect(fixa(page)).toBeHidden();
  expect(await daRotina(page)).toEqual([{ Grade: { celulas: [{ dia: 1, bloco: 2 }], conteudo: { AtividadeFixa: 'Natação' } } }]);
});

test('a rotina muda com a janela aberta: o efeito velho some e "Criar" espera o novo', async ({ page }) => {
  await preencher(page, '?lento-efeito', 'Natação', ['Terça']);
  await expect(criar(page)).toBeEnabled();
  await expect(fixa(page)).toContainText('Física termina');
  await iaCelula(page, { Materia: 1 }, false, 2, 2);
  await expect(fixa(page)).not.toContainText('Física termina');
  await expect(criar(page)).toBeDisabled();
  await nomeDaFixa(page).press('Enter');
  await expect(fixa(page)).toContainText('Matemática termina');
  await expect(criar(page)).toBeEnabled();
  expect(await daRotina(page)).toEqual([]);
});

test('dois Enters e o clique duplo gravam uma vez; gravando, nada muda na janela', async ({ page }) => {
  await preencher(page, '?lento-gravar');
  await expect(criar(page)).toBeEnabled();
  await criar(page).focus();
  await criar(page).evaluate((b: HTMLButtonElement) => (b.click(), b.click()));
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await expect(fixa(page).getByRole('button', { name: 'Cancelar' })).toBeDisabled();
  await expect(criar(page)).toBeDisabled();
  await expect(criar(page)).toBeFocused();
  await expect(nomeDaFixa(page)).not.toBeEditable();
  await diaDaFixa(page, 'Terça').click({ force: true });
  await expect(marcados(page)).toHaveText(['Seg', 'Qua', 'Sex']);
  await page.keyboard.press('Escape');
  await expect(fixa(page)).toBeVisible();
  await expect(fixa(page)).toBeHidden();
  expect(await daRotina(page)).toHaveLength(1);
});

for (const [codigo, consulta, frase] of [
  ['ontem_sem_resposta', '?recusa=ontem_sem_resposta', 'Primeiro responda o que ficou de ontem.'],
  ['dia_nao_trocavel', '?falha-gravar=dia_nao_trocavel', 'Um dos dias deixou de ser de estudo: escolha de novo.'],
  ['lote_vazio', '?falha-gravar=lote_vazio', 'Não há mais um dia em que essa mudança valeria.'],
  ['io', '?falha-gravar=io', 'Não deu para gravar. Tente de novo.'],
]) {
  test(`em 1280 × 720 a recusa ${codigo} da atividade fixa fica à vista, e a janela fica`, async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await preencher(page, consulta);
    if (codigo !== 'ontem_sem_resposta') await criar(page).click();
    const alerta = fixa(page).getByRole('alert');
    await expect(alerta).toHaveText(frase);
    await aVista(alerta);
    await aVista(criar(page));
    // só a falha do banco deixa tentar de novo
    await (codigo === 'io' ? expect(criar(page)).toBeEnabled() : expect(criar(page)).toBeDisabled());
    await expect(nomeDaFixa(page)).toHaveValue('Natação');
    // mudou o que se ia gravar: a recusa sai
    if (codigo !== 'ontem_sem_resposta') {
      await diaDaFixa(page, 'Sexta').click();
      await expect(alerta).toHaveCount(0);
      await expect(criar(page)).toBeEnabled();
    } else {
      await fixa(page).getByRole('button', { name: 'Ir para o Hoje' }).click();
      await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
    }
  });
}

test('o nome recusado diz no campo', async ({ page }) => {
  await preencher(page, '?falha-gravar=nome_de_atividade_invalido');
  await criar(page).click();
  await expect(nomeDaFixa(page)).toHaveAccessibleDescription(/O nome da atividade precisa ter de 1 a 24 caracteres\./);
  await expect(nomeDaFixa(page)).toHaveAttribute('aria-invalid', 'true');
  await expect(nomeDaFixa(page)).toBeFocused();
  await nomeDaFixa(page).fill('Treino');
  await expect(nomeDaFixa(page)).not.toHaveAttribute('aria-invalid', 'true');
});

test('a atividade que os dias já têm não grava, e a janela diz; outro dia libera', async ({ page }) => {
  await preencher(page, '', 'Treino', ['Segunda']);
  await expect(fixa(page).getByRole('alert')).toHaveText('A grade já tem Treino aí: nada muda.');
  await expect(criar(page)).toBeDisabled();
  await diaDaFixa(page, 'Terça').click();
  await expect(fixa(page).getByRole('alert')).toHaveCount(0);
  await criar(page).click();
  await expect(fixa(page)).toBeHidden();
  await expect(avisoCom(page, 'Terça à noite virou Treino, toda semana')).toBeVisible();
});

test('na reta final, "+ Atividade fixa" não abre', async ({ page }) => {
  await abrirGrade(page, '?reta');
  await expect(botaoFixa(page)).toBeDisabled();
  await botaoFixa(page).click({ force: true });
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

const noCalendario = async (page: Page, consulta = '') => {
  await page.goto(`/exemplo-configuracao.html${consulta}`);
  await page.getByRole('link', { name: 'Calendário' }).click();
  const terca = page.getByRole('region', { name: 'Terça, 12 de janeiro' });
  await terca.getByRole('button', { name: /^Tarde:/ }).click();
  return page.getByRole('dialog');
};

test('no Calendário, "+" abre a Configuração com "Nova matéria"; fechada, o foco fica na página', async ({ page }) => {
  await (await noCalendario(page)).getByRole('button', { name: '+ matéria' }).click();
  const nova = page.getByRole('dialog', { name: 'Nova matéria' });
  await expect(nova).toBeVisible();
  await expect(nomeDaMateria(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(nova).toBeHidden();
  await expect(titulo(page)).toBeFocused();
  await expect(secoes(page).getByRole('button', { name: 'Grade semanal' })).toHaveAttribute('aria-current', 'true');
  // voltar à Configuração pelo menu não reabre a janela
  await page.getByRole('link', { name: 'Hoje' }).click();
  await page.getByRole('link', { name: 'Configuração' }).click();
  await expect(historico(page)).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('no Calendário, "+ atividade fixa" abre a Configuração com a janela e o dia e o bloco da célula', async ({ page }) => {
  await (await noCalendario(page)).getByRole('button', { name: '+ atividade fixa' }).click();
  await expect(fixa(page)).toBeVisible();
  await expect(marcados(page)).toHaveText(['Ter']);
  await expect(blocoDaFixa(page, 'Tarde')).toHaveAttribute('aria-pressed', 'true');
  await expect(nomeDaFixa(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(fixa(page)).toBeHidden();
  await expect(titulo(page)).toBeFocused();
  // a Semana não fica com o menu aberto
  await page.getByRole('link', { name: 'Calendário' }).click();
  await expect(page.getByRole('region', { name: 'Terça, 12 de janeiro' })).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

// Tarefa 8, correções da rodada 1.
const gancho = (page: Page, nome: '__iaFecha' | '__iaCelula', ...args: unknown[]) => page.evaluate(([n, a]) => (window as unknown as Record<string, (...x: unknown[]) => void>)[n as string](...(a as unknown[])), [nome, args] as const);

for (const jeito of ['clique', 'Enter']) {
  test(`depois de uma falha do banco, "Criar atividade" funciona de novo pelo ${jeito}`, async ({ page }) => {
    await preencher(page);
    await falhar(page, 'mudar_rotina');
    await criar(page).click();
    await expect(fixa(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
    await falhar(page, 'mudar_rotina', false);
    await (jeito === 'clique' ? criar(page).click() : nomeDaFixa(page).press('Enter'));
    await expect(fixa(page)).toBeHidden();
    expect(await daRotina(page)).toHaveLength(2);
  });
}

test('com o banco falhando também para o efeito, "Criar atividade" não fica desligado', async ({ page }) => {
  await preencher(page);
  await falhar(page, 'mudar_rotina');
  await falhar(page, 'efeito_na_rotina');
  await criar(page).click();
  await expect(fixa(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await page.waitForTimeout(700); // o efeito já calculado destes dados não se pede de novo
  await falhar(page, 'mudar_rotina', false);
  await falhar(page, 'efeito_na_rotina', false);
  await expect(criar(page)).toBeEnabled();
  await criar(page).click();
  await expect(fixa(page)).toBeHidden();
});

test('o erro novo do efeito não fica atrás da recusa da janela', async ({ page }) => {
  await preencher(page, '?lento-gravar&falha-gravar=io');
  await criar(page).click();
  await falhar(page, 'efeito_na_rotina');
  await gancho(page, '__iaCelula', 1, 0, { Materia: 2 });
  await expect(fixa(page).getByRole('alert')).toHaveText('Não deu para calcular o efeito.');
  await expect(criar(page)).toBeDisabled();
});

test('os dados mudam durante a gravação: a recusa aparece mesmo assim', async ({ page }) => {
  await preencher(page, '?lento-gravar&falha-gravar=io');
  await criar(page).click();
  await gancho(page, '__iaCelula', 1, 0, { Materia: 2 });
  await expect(page.locator('[data-celula="1:0"]')).toHaveText('Física'); // relido atrás da janela
  await expect(fixa(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
});

test('todos os dias deixam de abrir durante a gravação: a recusa diz que não há mais dia', async ({ page }) => {
  await preencher(page, '?lento-gravar&falha-gravar=lote_vazio', 'Natação', ['Segunda']);
  await criar(page).click();
  await gancho(page, '__iaFecha', 1, 2);
  await expect(page.locator('[data-celula="1:2"]')).toHaveAttribute('aria-disabled', 'true');
  await expect(fixa(page).getByRole('alert')).toHaveText('Não há mais um dia em que essa mudança valeria.');
});

const virar = async (page: Page, hora: number, minuto: number, segundo = 0) => page.clock.setFixedTime(new Date(2027, 0, 11, hora, minuto, segundo));

test('virado o minuto, a janela pede o efeito de novo e diz a data nova', async ({ page }) => {
  await virar(page, 17, 59);
  await preencher(page, '', 'Natação', ['Segunda']);
  await expect(fixa(page)).toContainText('a partir de seg 11 jan.');
  await virar(page, 18, 0);
  await expect(fixa(page)).toContainText('a partir de seg 18 jan.');
});

test('virado o minuto, a confirmação da célula pede o efeito de novo', async ({ page }) => {
  await virar(page, 17, 59);
  await abrirGrade(page);
  await celula(page, 'Segunda, Noite').click();
  await menu(page, 'Segunda, Noite').getByRole('button', { name: 'Física' }).click();
  await expect(menu(page, 'Segunda, Noite')).toContainText('a partir de seg 11 jan.');
  await virar(page, 18, 0);
  await expect(menu(page, 'Segunda, Noite')).toContainText('a partir de seg 18 jan.');
});

test('no mesmo minuto, as releituras não fazem o efeito da janela piscar', async ({ page }) => {
  await preencher(page, '?sem-fila'); // sem fila, a tela relê a cada meio segundo
  await expect(criar(page)).toBeEnabled();
  const vigia = criar(page).evaluate(
    (b) =>
      new Promise<boolean>((responder) => {
        let desligou = false;
        new MutationObserver(() => (desligou ||= b.hasAttribute('data-disabled'))).observe(b, { attributes: true });
        setTimeout(() => responder(desligou), 1600);
      }),
  );
  await virar(page, 9, 0, 40);
  expect(await vigia).toBe(false);
});

test('"Vale toda semana" esmaece junto com o efeito enquanto o novo não chega', async ({ page }) => {
  await preencher(page, '?lento-efeito', 'Natação', ['Segunda']);
  const vale = fixa(page).getByText(/^Vale toda semana/);
  await expect(criar(page)).toBeEnabled();
  await expect(vale).toHaveCSS('opacity', '1');
  await diaDaFixa(page, 'Terça').click();
  await expect(vale).toHaveCSS('opacity', '0.55');
  await expect(criar(page)).toBeEnabled();
  await expect(vale).toHaveCSS('opacity', '1');
});

// Revisão final do Plano 6: a IA grava, ou o relógio vira, com uma janela aberta
test('a IA apaga a matéria com "Importar cronograma" aberto: a lista não vai para outra', async ({ page }) => {
  await abrir(page);
  await botaoImportar(page).click();
  await janela(page).getByRole('textbox', { name: 'Lista de assuntos' }).fill('Soluções\nGases');
  await iaApaga(page, 3);
  await expect(janela(page)).toContainText('Essa matéria não existe mais: feche a janela e escolha de novo.');
  await expect(page.getByRole('dialog', { name: /^Importar cronograma/ })).toContainText('Química');
  await expect(janela(page).getByRole('textbox', { name: 'Lista de assuntos' })).toHaveValue('Soluções\nGases');
  await expect(janela(page).getByRole('button', { name: 'Importar 2 assuntos' })).toBeDisabled();
  expect(await chamadas(page, 'mudar_fila')).toEqual([]);
});

test('a IA apaga a matéria com "Importar cronograma" ainda vazio: a janela diz e a pílula fica', async ({ page }) => {
  await abrir(page);
  await botaoImportar(page).click();
  await expect(janela(page).getByRole('combobox', { name: 'Onde entra' })).toBeEnabled();
  await iaApaga(page, 3);
  await expect(janela(page)).toContainText('Essa matéria não existe mais: feche a janela e escolha de novo.');
  await expect(janela(page)).not.toContainText('Não deu para ler a fila');
  await expect(page.getByRole('dialog', { name: /^Importar cronograma.*Química/ })).toBeVisible();
});

test('a IA apaga a matéria com "Editar assunto" aberto: a janela diz e não salva', async ({ page }) => {
  await abrir(page);
  await linhaDaFila(page, 'Estequiometria').click();
  await iaApaga(page, 3);
  await expect(janela(page)).toContainText('Esse assunto saiu desta fila. Feche e escolha de novo.');
  await expect(janela(page).getByRole('button', { name: 'Salvar' })).toBeDisabled();
});

test('a IA grava com "Novo assunto" aberto: o efeito e a fila são lidos de novo', async ({ page }) => {
  await abrir(page);
  await botaoNovo(page).click();
  await campoNome(page).fill('Gases');
  await expect.poll(async () => (await chamadas(page, 'efeito_na_fila')).length).toBe(1);
  await page.evaluate(() => (window as unknown as { __ia: () => void }).__ia());
  await expect.poll(async () => (await chamadas(page, 'efeito_na_fila')).length).toBe(2);
  await janela(page).getByRole('combobox', { name: 'Onde entra na fila' }).click();
  await expect(page.getByRole('option', { name: /Assunto da IA/ })).toBeVisible();
});

test('sobrou uma matéria só com "Apagar matéria" aberto: a janela diz por quê', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores', '?recusa=ultima_materia');
  await pilula(page, 'Química').click();
  await botaoApagar(page).click();
  await expect(janela(page)).toContainText('O plano precisa de pelo menos uma matéria.');
});

test('o minuto vira com "Apagar matéria" aberto: o efeito é lido de novo', async ({ page }) => {
  await abrirEm(page, 'Matérias e cores');
  await pilula(page, 'Química').click();
  await botaoApagar(page).click();
  await expect.poll(async () => (await chamadas(page, 'efeito_na_rotina')).length).toBe(1);
  await virar(page, 9, 1);
  await expect.poll(async () => (await chamadas(page, 'efeito_na_rotina')).length).toBe(2);
});

test('a mesma troca do Calendário em dois dias da atividade fixa: a frase aparece uma vez', async ({ page }) => {
  await abrirGrade(page, '?continua');
  await grade(page).getByRole('button', { name: 'Atividade fixa' }).click();
  await janela(page).getByRole('textbox', { name: 'Nome' }).fill('Treino novo');
  for (const dia of ['Ter', 'Qua']) await janela(page).getByRole('button', { name: dia }).click();
  await expect(janela(page).getByText('continua Biologia')).toHaveCount(1);
});

// Plano 7, tarefa 8: o cartão Blocos e dias (relógio: segunda, 11 jan 2027, 9h)
const blocosEDias = (page: Page) => cartao(page, 'Blocos e dias');
const abrirBlocos = (page: Page, consulta = '') => abrirEm(page, 'Blocos e dias', consulta);
const nomeDoBloco = (page: Page, i: number) => blocosEDias(page).getByRole('textbox', { name: `Nome do bloco ${i}` });
const inicioDe = (page: Page, i: number) => blocosEDias(page).getByRole('textbox', { name: `Início do bloco ${i}` });
const fimDe = (page: Page, i: number) => blocosEDias(page).getByRole('textbox', { name: `Fim do bloco ${i}` });
const tirar = (page: Page, i: number) => blocosEDias(page).getByRole('button', { name: `Tirar bloco ${i}` }).click();
const diaDeEstudo = (page: Page, nome: string) => blocosEDias(page).getByRole('button', { name: nome, exact: true }).click();
const salvar = (page: Page) => blocosEDias(page).getByRole('button', { name: 'Salvar' });
const cancelar = (page: Page) => blocosEDias(page).getByRole('button', { name: 'Cancelar' });
const valeHoje = (page: Page) => blocosEDias(page).getByRole('radio', { name: /^Hoje/ });
const valeAmanha = (page: Page) => blocosEDias(page).getByRole('radio', { name: /^Amanhã/ });
const tempoLivre = (page: Page) => blocosEDias(page).getByRole('textbox', { name: 'Quanto (horas)' });
const blocosDaGrade = (page: Page) => tabela(page).getByRole('rowheader');
const pedidosDeEfeito = async (page: Page) => (await chamadas(page, 'efeito_nos_horarios')).length;
const NAO_SALVO = 'Mudanças não salvas';
const MUDARAM = 'Os blocos mudaram. Confira de novo.';

test('em "Blocos e dias" não há Dividir', async ({ page }) => {
  await abrirBlocos(page);
  await expect(blocosEDias(page).getByRole('button', { name: 'Tirar bloco 1' })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Dividir bloco/ })).toHaveCount(0);
});

test('"Blocos e dias" abre o grupo da Grade, com o cartão em cima dela', async ({ page }) => {
  await abrirBlocos(page);
  await expect(secoes(page).getByRole('button', { name: 'Blocos e dias' })).toHaveAttribute('aria-current', 'true');
  await expect(blocosEDias(page)).toBeFocused();
  await expect(grade(page)).toBeVisible();
  await expect(cartao(page, 'Matérias e cores')).toBeVisible();
  const topo = async (l: Locator) => (await l.boundingBox())?.y ?? NaN;
  expect(await topo(blocosEDias(page))).toBeLessThan(await topo(grade(page)));
  await expect(nomeDoBloco(page, 1)).toHaveValue('Manhã');
  await expect(inicioDe(page, 1)).toHaveValue('06:00');
  await expect(salvar(page)).toHaveCount(0);
  await expect(blocosEDias(page)).not.toContainText(NAO_SALVO);
});

test('mudar os blocos mostra o efeito; Cancelar volta aos gravados e sair da seção descarta', async ({ page }) => {
  await abrirBlocos(page);
  await nomeDoBloco(page, 1).fill('Cedo');
  await expect(blocosEDias(page)).toContainText(NAO_SALVO);
  await expect(blocosEDias(page)).toContainText('Só o nome muda.');
  await expect(valeAmanha(page)).toHaveCount(0);
  await expect(salvar(page)).toBeEnabled();
  await cancelar(page).click();
  await expect(nomeDoBloco(page, 1)).toHaveValue('Manhã');
  await expect(salvar(page)).toHaveCount(0);
  await expect(blocosEDias(page)).toBeFocused();
  for (const secao of ['Grade semanal', 'Perfil']) {
    await nomeDoBloco(page, 1).fill('Cedo');
    await irPara(page, secao);
    await irPara(page, 'Blocos e dias');
    await expect(nomeDoBloco(page, 1)).toHaveValue('Manhã');
    await expect(salvar(page)).toHaveCount(0);
  }
  expect(await chamadas(page, 'mudar_horarios')).toEqual([]);
});

test('"Vale a partir de" só com bloco criado, tirado ou de horário mudado; começa em Amanhã, e a escolha troca o efeito', async ({ page }) => {
  await abrirBlocos(page);
  await diaDeEstudo(page, 'Sáb');
  await expect(blocosEDias(page)).toContainText('Os dias que já passaram ficam como estão.');
  await expect(valeAmanha(page)).toHaveCount(0);
  await cancelar(page).click();
  await fimDe(page, 3).fill('2130');
  await expect(valeAmanha(page)).toBeChecked();
  await expect(valeAmanha(page)).toHaveAccessibleName('Amanhã, ter 12 jan');
  await expect(valeHoje(page)).toHaveAccessibleName('Hoje, seg 11 jan');
  await cancelar(page).click();
  await tirar(page, 2);
  await expect(blocosEDias(page)).toContainText('2 tarefas marcadas para a Tarde voltam para a fila.');
  await expect(blocosEDias(page)).not.toContainText('passa da Tarde');
  await valeHoje(page).check();
  await expect(blocosEDias(page)).toContainText('Cálculo mental passa da Tarde para a Noite.');
  await expect(salvar(page)).toBeEnabled();
  await salvar(page).click();
  await expect(salvar(page)).toHaveCount(0);
  expect((await chamadas(page, 'mudar_horarios'))[0].pedido).toEqual({
    blocos: [
      { linha: 0, bloco: { nome: 'Manhã', inicio: '06:00:00', fim: '10:50:00' } },
      { linha: 2, bloco: { nome: 'Noite', inicio: '19:00:00', fim: '21:00:00' } },
    ],
    dias_ativos: [1, 2, 3, 4, 5, 6],
    tempo_livre_minutos_semana: 240,
    desde: 'Hoje',
  });
});

for (const [caso, motivo] of [['feito', 'A Noite de hoje já tem tarefa feita.'], ['vazio', 'Hoje ficaria sem nenhum bloco.']]) {
  test(`"Hoje" fica apagado: ${motivo}`, async ({ page }) => {
    await abrirBlocos(page, `?hoje-nao-da=${caso}`);
    await tirar(page, 3);
    await expect(valeHoje(page)).toBeDisabled();
    await expect(valeHoje(page)).toHaveAccessibleDescription(motivo);
    await expect(valeAmanha(page)).toBeChecked();
  });
}

test('escolhido "Hoje" que deixa de dar, a escolha volta para Amanhã, com o motivo', async ({ page }) => {
  await abrirBlocos(page);
  await tirar(page, 3);
  await valeHoje(page).check();
  await expect(salvar(page)).toBeEnabled();
  await page.evaluate(() => (window as unknown as { __hojeNaoDa: () => void }).__hojeNaoDa());
  await expect(valeHoje(page)).toBeDisabled();
  await expect(valeAmanha(page)).toBeChecked();
  await expect(salvar(page)).toBeEnabled();
});

test('as frases do efeito: quem volta para a fila, o tempo livre e só o nome', async ({ page }) => {
  await abrirBlocos(page);
  await tirar(page, 3);
  await tempoLivre(page).fill('5');
  for (const frase of ['Os dias que já passaram ficam como estão.', 'Matemática termina 2 semanas depois (26 ago)', '2 tarefas marcadas para a Noite voltam para a fila.', 'O tempo livre novo vale de seg 18 jan.']) {
    await expect(blocosEDias(page)).toContainText(frase);
  }
  await cancelar(page).click();
  await nomeDoBloco(page, 3).fill('Serão');
  await expect(blocosEDias(page)).toContainText('Só o nome muda.');
  await expect(blocosEDias(page)).not.toContainText('Os dias que já passaram');
});

test('o bloco novo: o aviso diz o próximo passo, a Grade ganha a linha dele e o Desfazer a tira', async ({ page }) => {
  await abrirBlocos(page);
  await blocosEDias(page).getByRole('button', { name: 'Bloco', exact: true }).click();
  await expect(nomeDoBloco(page, 4)).toHaveValue('Bloco 4');
  await nomeDoBloco(page, 4).fill('Tarde 2');
  await salvar(page).click();
  const aviso = avisoCom(page, 'Bloco Tarde 2 criado, ainda sem matéria. Escolha na Grade semanal.');
  await expect(aviso).toBeVisible();
  await expect(blocosDaGrade(page)).toHaveText(['Manhã', 'Tarde', 'Noite', 'Tarde 2']);
  await expect(salvar(page)).toHaveCount(0);
  await expect(blocosEDias(page)).not.toContainText(MUDARAM);
  await expect(blocosEDias(page)).toBeFocused();
  expect((await chamadas(page, 'mudar_horarios'))[0].pedido).toMatchObject({ blocos: [{ linha: 0 }, { linha: 1 }, { linha: 2 }, { linha: null, bloco: { nome: 'Tarde 2', inicio: '21:00:00', fim: '22:00:00' } }], desde: 'Amanha' });
  await aviso.getByRole('button', { name: 'Desfazer' }).click();
  await expect(blocosDaGrade(page)).toHaveText(['Manhã', 'Tarde', 'Noite']);
  await expect(nomeDoBloco(page, 4)).toHaveCount(0);
});

test('trocar os horários de dois blocos passa por sobrepostos e salva', async ({ page }) => {
  await abrirBlocos(page);
  await inicioDe(page, 1).fill('1400');
  await fimDe(page, 1).fill('1800');
  await expect(blocosEDias(page)).toContainText('Os horários dos blocos não podem se sobrepor.');
  await expect(salvar(page)).toBeDisabled();
  await inicioDe(page, 2).fill('0600');
  await fimDe(page, 2).fill('1050');
  await expect(blocosEDias(page)).not.toContainText('não podem se sobrepor');
  await salvar(page).click();
  await expect(avisoCom(page, 'Blocos e dias salvos').getByRole('button', { name: 'Desfazer' })).toBeVisible();
  await expect(nomeDoBloco(page, 1)).toHaveValue('Tarde');
  await expect(nomeDoBloco(page, 2)).toHaveValue('Manhã');
  await expect(blocosDaGrade(page)).toHaveText(['Tarde', 'Manhã', 'Noite']);
});

test('sem bloco, sem dia e hora pela metade apagam o Salvar', async ({ page }) => {
  await abrirBlocos(page);
  for (const dia of ['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb']) await diaDeEstudo(page, dia);
  await expect(blocosEDias(page)).toContainText('Escolha pelo menos um dia de estudo.');
  await expect(salvar(page)).toBeDisabled();
  await cancelar(page).click();
  for (let i = 0; i < 3; i++) await tirar(page, 1);
  await expect(blocosEDias(page)).toContainText('Inclua pelo menos um bloco.');
  await expect(salvar(page)).toBeDisabled();
  await cancelar(page).click();
  await inicioDe(page, 1).fill('060');
  await expect(blocosEDias(page)).toContainText(NAO_SALVO);
  await expect(salvar(page)).toBeDisabled();
  await cancelar(page).click();
  await expect(inicioDe(page, 1)).toHaveValue('06:00');
  await nomeDoBloco(page, 1).fill('Cedo');
  await expect(salvar(page)).toBeEnabled();
  await inicioDe(page, 1).fill('2599');
  await expect(salvar(page)).toBeDisabled();
});

test('o efeito é pedido depois da última tecla, de novo se a IA grava ou o minuto vira, e o digitado fica', async ({ page }) => {
  await abrirBlocos(page);
  await nomeDoBloco(page, 1).press('End');
  await nomeDoBloco(page, 1).pressSequentially(' cedo', { delay: 30 });
  await expect(salvar(page)).toBeEnabled();
  expect(await pedidosDeEfeito(page)).toBe(1);
  await virar(page, 9, 1);
  await expect.poll(() => pedidosDeEfeito(page)).toBe(2);
  await page.evaluate(() => (window as unknown as { __ia: () => void }).__ia());
  await expect.poll(() => pedidosDeEfeito(page)).toBe(3);
  await expect(nomeDoBloco(page, 1)).toHaveValue('Manhã cedo');
  await expect(salvar(page)).toBeEnabled();
  await expect(blocosEDias(page)).not.toContainText(MUDARAM);
});

test('a resposta de um pedido velho não vale', async ({ page }) => {
  await abrirBlocos(page, '?lento-efeito');
  await tirar(page, 3);
  await expect.poll(() => pedidosDeEfeito(page)).toBe(1);
  await cancelar(page).click();
  await nomeDoBloco(page, 1).fill('Cedo');
  await expect.poll(() => pedidosDeEfeito(page)).toBe(2);
  await expect(salvar(page)).toBeDisabled();
  await expect(blocosEDias(page)).not.toContainText('voltam para a fila');
  await expect(blocosEDias(page)).toContainText('Só o nome muda.');
  await expect(salvar(page)).toBeEnabled();
});

test('os blocos mudados por fora (IA ou Desfazer do menu): o cartão mostra os gravados e avisa', async ({ page }) => {
  await abrirBlocos(page);
  await nomeDoBloco(page, 2).fill('Meu nome');
  await page.evaluate(() => (window as unknown as { __iaBlocos: () => void }).__iaBlocos());
  await expect(nomeDoBloco(page, 1)).toHaveValue('Cedo');
  await expect(nomeDoBloco(page, 2)).toHaveValue('Tarde');
  await expect(blocosEDias(page)).toContainText(MUDARAM);
  await expect(salvar(page)).toHaveCount(0);
  await nomeDoBloco(page, 1).fill('Aurora');
  await expect(blocosEDias(page)).not.toContainText(MUDARAM);
  await salvar(page).click();
  await expect(salvar(page)).toHaveCount(0);
  await expect(blocosEDias(page)).not.toContainText(MUDARAM);
  await page.keyboard.press('Control+z');
  await expect(nomeDoBloco(page, 1)).toHaveValue('Cedo');
  await expect(blocosEDias(page)).toContainText(MUDARAM);
});

test('a data de outro ano leva o ano', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 31, 9));
  await abrirBlocos(page);
  await tirar(page, 3);
  await expect(valeAmanha(page)).toHaveAccessibleName('Amanhã, sex 1º jan 2027');
  await expect(blocosEDias(page)).toContainText('(26 ago 2027)');
});

test('no último dia do plano, o cartão não abre e diz quando terminou', async ({ page }) => {
  await abrirBlocos(page, '?terminou');
  await expect(blocosEDias(page)).toContainText('O plano terminou em 7 nov.');
  await expect(blocosEDias(page).getByRole('textbox')).toHaveCount(0);
  await expect(blocosEDias(page).getByRole('button')).toHaveCount(0);
});

test('com o "Ficou de ontem" sem resposta, o efeito leva ao Hoje', async ({ page }) => {
  await abrirBlocos(page, '?recusa=ontem_sem_resposta');
  await tirar(page, 3);
  await expect(blocosEDias(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(salvar(page)).toBeDisabled();
  await blocosEDias(page).getByRole('button', { name: 'Ir para o Hoje' }).click();
  await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
});

test('a falha do banco fica no cartão com o digitado, e Salvar tenta de novo uma vez só', async ({ page }) => {
  await abrirBlocos(page, '?lento-gravar');
  await nomeDoBloco(page, 1).fill('Cedo');
  await falhar(page, 'mudar_horarios');
  await salvar(page).click();
  await expect(blocosEDias(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await expect(nomeDoBloco(page, 1)).toHaveValue('Cedo');
  await falhar(page, 'mudar_horarios', false);
  await salvar(page).dblclick();
  await expect(cancelar(page)).toBeDisabled();
  await expect(salvar(page)).toHaveCount(0);
  expect((await chamadas(page, 'mudar_horarios')).length).toBe(2);
});

test('trocada a seção durante a gravação, a falha aparece no aviso da página', async ({ page }) => {
  await abrirBlocos(page, '?lento-gravar&falha-gravar=io');
  await nomeDoBloco(page, 1).fill('Cedo');
  await salvar(page).click();
  await irPara(page, 'Cursos e filas');
  await expect(page.getByRole('alert').filter({ hasText: 'Não deu para gravar.' })).toBeVisible();
});

test('trocada uma célula na Grade com mudança por salvar, o efeito é pedido de novo', async ({ page }) => {
  await abrirBlocos(page);
  await tirar(page, 3);
  await expect(salvar(page)).toBeEnabled();
  expect(await pedidosDeEfeito(page)).toBe(1);
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
  await trocar(page).click();
  await expect.poll(() => pedidosDeEfeito(page)).toBe(2);
  await expect(blocosEDias(page)).toContainText(NAO_SALVO);
});

// Plano 7, tarefa 7: o cartão Plano.
const cartaoPlano = (page: Page) => cartao(page, 'Plano');
const campoDoPlano = (page: Page, nome: string) => cartaoPlano(page).getByRole('textbox', { name: nome, exact: true });
const doPlano = async (page: Page) => (await chamadas(page, 'mudar_plano')).map((a) => a.mudanca);
const efeitosPedidos = async (page: Page) => (await chamadas(page, 'efeito_no_plano')).length;
const efeitoDoPlano = (page: Page) => cartaoPlano(page).getByRole('status');
const botaoDoPlano = (page: Page, nome: string) => cartaoPlano(page).getByRole('button', { name: nome, exact: true });
const chaveDaReta = (page: Page) => cartaoPlano(page).getByRole('switch', { name: 'Reta final' });

test('"Plano" nas Seções abre o grupo do Perfil e leva o foco ao cartão', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await expect(cartaoPlano(page)).toBeFocused();
  await expect(secoes(page).getByRole('button', { name: 'Plano' })).toHaveAttribute('aria-current', 'true');
  await expect(cartao(page, 'Perfil')).toBeVisible();
  await expect(fila(page)).toHaveCount(0);
  await expect(campoDoPlano(page, 'Nome do plano')).toHaveValue('ENEM 2027');
  await expect(campoDoPlano(page, 'Início')).toHaveValue('04 / 01 / 2027');
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('07 / 11 / 2027');
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('05 / 09 / 2027');
  await expect(efeitoDoPlano(page)).toBeEmpty();
});

test('o nome do plano grava ao sair do campo e com Enter, uma vez, com Desfazer', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Nome do plano').fill('Fuvest');
  await page.keyboard.press('Tab');
  await expect(avisoCom(page, 'Nome do plano salvo')).toBeVisible();
  await campoDoPlano(page, 'Nome do plano').fill('Unicamp');
  await page.keyboard.press('Enter');
  await expect.poll(() => doPlano(page)).toEqual([{ Nome: 'Fuvest' }, { Nome: 'Unicamp' }]);
  await page.keyboard.press('Tab');
  await avisoCom(page, 'Nome do plano salvo').getByRole('button', { name: 'Desfazer' }).click();
  await expect(campoDoPlano(page, 'Nome do plano')).toHaveValue('Fuvest');
  expect(await doPlano(page)).toHaveLength(2);
});

test('nome vazio: o erro fica no campo, nada é gravado, e a página avisa fora do cartão', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Nome do plano').fill('');
  await page.keyboard.press('Enter');
  await expect(campoDoPlano(page, 'Nome do plano')).toHaveAccessibleDescription('O nome do plano precisa ter de 1 a 40 caracteres.');
  await expect(avisoCom(page, 'Nome do plano salvo')).toHaveCount(0);
  await irPara(page, 'Histórico');
  await expect(linhasDoHistorico(page)).toHaveCount(0);
  await expect(avisoDaPagina(page)).toContainText('Plano: O nome do plano precisa ter de 1 a 40 caracteres.');
  await irPara(page, 'Plano');
  await expect(avisoDaPagina(page)).toHaveCount(0);
});

test('fechar a janela com o cursor no nome do plano grava antes de fechar', async ({ page }) => {
  await abrirEm(page, 'Plano', '?janela&lento-gravar');
  await campoDoPlano(page, 'Nome do plano').fill('Fuvest');
  await fecharAJanela(page);
  await expect.poll(() => doPlano(page)).toEqual([{ Nome: 'Fuvest' }]);
  expect(await janelasFechadas(page)).toBe(0); // a gravação ainda não terminou
  await expect.poll(() => janelasFechadas(page)).toBe(1);
});

test('escolher outra data mostra o efeito sem gravar; Cancelar volta ao de antes', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
  await campoDoPlano(page, 'Data limite').fill('21112027');
  for (const frase of ['Data limite: 7 nov → 21 nov', 'A reta final vai junto: começa em 19 set, em vez de 5 set.', 'O plano recebe assuntos até 18 set. No ritmo atual, termina em 12 ago.'])
    await expect(efeitoDoPlano(page)).toContainText(frase);
  await expect(botaoDoPlano(page, 'Mudar datas')).toBeEnabled();
  expect(await doPlano(page)).toEqual([]);
  await botaoDoPlano(page, 'Cancelar').click();
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('07 / 11 / 2027');
  await expect(efeitoDoPlano(page)).toBeEmpty();
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
  await expect(cartaoPlano(page)).toBeFocused();
  // data pela metade: não há o que gravar, e Cancelar a desfaz
  await campoDoPlano(page, 'Data limite').fill('21');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveAttribute('aria-disabled', 'true');
  await botaoDoPlano(page, 'Cancelar').click();
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('07 / 11 / 2027');
});

test('"Não sobra tempo antes da reta final": Mudar datas espera outra data para ela, ou desligar', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Data limite').fill('01032027');
  await expect(cartaoPlano(page).getByRole('alert')).toContainText('Não sobra tempo antes da reta final');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveAttribute('aria-disabled', 'true');
  await botaoDoPlano(page, 'Mudar datas').click({ force: true });
  expect(await doPlano(page)).toEqual([]);
  await campoDoPlano(page, 'Reta final').fill('01022027');
  await expect(efeitoDoPlano(page)).toContainText('Reta final: 5 set → 1º fev');
  await expect(botaoDoPlano(page, 'Mudar datas')).not.toHaveAttribute('aria-disabled', 'true');
  await expect(chaveDaReta(page)).toBeChecked();
  await chaveDaReta(page).click();
  await expect(chaveDaReta(page)).not.toBeChecked();
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('');
  await expect(campoDoPlano(page, 'Reta final')).toBeDisabled();
  await expect(efeitoDoPlano(page)).toContainText('Reta final: 5 set → Sem');
  await expect(cartaoPlano(page).getByRole('alert')).toHaveCount(0);
  await botaoDoPlano(page, 'Mudar datas').click();
  await expect.poll(() => doPlano(page)).toEqual([{ Datas: { inicio: '2027-01-04', limite: '2027-03-01', reta_final: 'Sem' } }]);
});

test('o efeito diz o que sai, o que volta para a fila e quem passa, em vermelho', async ({ page }) => {
  await abrirEm(page, 'Plano', '?efeito-tudo');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  for (const frase of [
    'As semanas novas são de reta final. Para voltar a receber assuntos, mude a data dela.',
    'A fase 2º semestre sai do plano.',
    '2 tarefas com dia marcado voltam para a fila.',
    '1 dia de folga, simulado ou revisão deixa de estar marcado.',
    'A troca de qua 13 com sex 15 deixa de valer: o plano muda nessa semana.',
    'são 3 semanas',
  ])
    await expect(efeitoDoPlano(page)).toContainText(frase);
  await expect(efeitoDoPlano(page).locator('[data-vermelha]', { hasText: 'Matemática' })).toContainText('depois da reta final');
});

test('"Mudar datas" grava uma vez, avisa com Desfazer e deixa o foco no cartão', async ({ page }) => {
  await abrirEm(page, 'Plano', '?lento-gravar');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(botaoDoPlano(page, 'Mudar datas')).not.toHaveAttribute('aria-disabled', 'true');
  await botaoDoPlano(page, 'Mudar datas').focus();
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await expect(avisoCom(page, 'Datas do plano mudadas')).toBeVisible();
  expect(await doPlano(page)).toEqual([{ Datas: { inicio: '2027-01-04', limite: '2027-11-21', reta_final: 'Junto' } }]);
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('21 / 11 / 2027');
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('19 / 09 / 2027');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
  await expect(cartaoPlano(page)).toBeFocused();
  await avisoCom(page, 'Datas do plano mudadas').getByRole('button', { name: 'Desfazer' }).click();
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('07 / 11 / 2027');
});

test('a gravação que falha deixa a escolha e a frase, e dá para tentar de novo', async ({ page }) => {
  await abrirEm(page, 'Plano', '?falha-gravar=io');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await botaoDoPlano(page, 'Mudar datas').click();
  await expect(cartaoPlano(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('21 / 11 / 2027');
  await botaoDoPlano(page, 'Mudar datas').click();
  await expect.poll(async () => (await doPlano(page)).length).toBe(2);
});

test('a IA grava ou o minuto vira: o efeito é pedido de novo, e a data escolhida fica', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect.poll(() => efeitosPedidos(page)).toBe(1);
  await page.evaluate(() => (window as unknown as { __iaPlano: (d: { nome: string }) => void }).__iaPlano({ nome: 'Da IA' }));
  await expect.poll(() => efeitosPedidos(page)).toBe(2);
  await expect(campoDoPlano(page, 'Nome do plano')).toHaveValue('Da IA');
  await virar(page, 9, 1);
  await expect.poll(() => efeitosPedidos(page)).toBe(3);
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('21 / 11 / 2027');
  await expect(efeitoDoPlano(page)).toContainText('Data limite: 7 nov → 21 nov');
});

test('o início abre antes de o plano começar; depois, o campo diz por quê', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await expect(campoDoPlano(page, 'Início')).not.toBeEditable();
  await expect(campoDoPlano(page, 'Início')).toHaveAccessibleDescription('O plano já começou');
  await abrirEm(page, 'Plano', '?inicio=2027-02-01');
  await campoDoPlano(page, 'Início').fill('08022027');
  await expect(efeitoDoPlano(page)).toContainText('Início: 1º fev → 8 fev');
});

test('com o plano terminado, as datas fecham e dizem quando; o nome continua aberto', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2027, 10, 8, 9));
  await abrirEm(page, 'Plano');
  for (const campo of ['Data limite', 'Reta final']) {
    await expect(campoDoPlano(page, campo)).not.toBeEditable();
    await expect(campoDoPlano(page, campo)).toHaveAccessibleDescription('O plano terminou em 7 nov');
  }
  await expect(chaveDaReta(page)).toHaveCount(0);
  await expect(campoDoPlano(page, 'Nome do plano')).toBeEditable();
});

test('no dia da data limite, só a reta final fecha', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2027, 10, 7, 9));
  await abrirEm(page, 'Plano');
  await expect(campoDoPlano(page, 'Data limite')).toBeEditable();
  await expect(campoDoPlano(page, 'Reta final')).not.toBeEditable();
  await expect(campoDoPlano(page, 'Reta final')).toHaveAccessibleDescription('Só muda até a véspera da data limite');
});

test('com o "Ficou de ontem" sem resposta, o cartão diz e leva ao Hoje', async ({ page }) => {
  await abrirEm(page, 'Plano', '?recusa=ontem_sem_resposta');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(cartaoPlano(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveAttribute('aria-disabled', 'true');
  await botaoDoPlano(page, 'Ir para o Hoje').click();
  await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
});

test('o cartão Plano inteiro pelo teclado', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Nome do plano').focus();
  await page.keyboard.press('Tab'); // Início, fechado
  await page.keyboard.press('Tab');
  await expect(campoDoPlano(page, 'Data limite')).toBeFocused();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.type('21112027');
  await page.keyboard.press('Tab');
  await expect(campoDoPlano(page, 'Reta final')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(chaveDaReta(page)).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(botaoDoPlano(page, 'Cancelar')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(botaoDoPlano(page, 'Mudar datas')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(avisoCom(page, 'Datas do plano mudadas')).toBeVisible();
});

// O cartão Blocos e dias com respostas do núcleo que o falso não dá sozinho.
type Invocar = (cmd: string, args: { pedido?: { desde: string } }, o?: unknown) => Promise<unknown>;
/** `cmd` passa a responder por `resposta`: um valor a somar ao que viria, `{ recusa }`, ou `{ espera }` em ms; com `so`, só para esse "Vale a partir de". */
const responder = (page: Page, cmd: string, resposta: { soma?: object; recusa?: string; espera?: number }, so?: string) =>
  page.evaluate(
    ([cmd, resposta, so]) => {
      const tauri = (window as unknown as { __TAURI_INTERNALS__: { invoke: Invocar } }).__TAURI_INTERNALS__;
      const antes = tauri.invoke;
      tauri.invoke = async (c, args, o) => {
        if (c !== cmd || (so && args.pedido?.desde !== so)) return antes(c, args, o);
        if (resposta.recusa) throw resposta.recusa;
        if (resposta.espera) await new Promise((r) => setTimeout(r, resposta.espera));
        const veio = await antes(c, args, o);
        return resposta.soma ? { ...(veio as object), ...resposta.soma } : veio;
      };
    },
    [cmd, resposta, so] as const,
  );

test('duas partes do mesmo assunto que pulam dão uma frase só, e ela sai ao voltar para Amanhã', async ({ page }) => {
  await abrirBlocos(page);
  const pulo = { nome: 'Funções', de: 'Tarde', para: 'Noite' };
  await responder(page, 'efeito_nos_horarios', { soma: { pulam: [pulo, pulo] } }, 'Hoje');
  await tirar(page, 2);
  await valeHoje(page).check();
  await expect(blocosEDias(page).getByText('Funções passa da Tarde para a Noite.')).toHaveCount(1);
  await valeAmanha(page).check();
  await expect(salvar(page)).not.toHaveAttribute('aria-disabled', 'true');
  await expect(blocosEDias(page).getByText('Funções passa')).toHaveCount(0);
});

test('só "Hoje" recusado pelo "Ficou de ontem": a escolha fica à vista, e Amanhã volta a dar', async ({ page }) => {
  await abrirBlocos(page);
  await responder(page, 'efeito_nos_horarios', { recusa: 'ontem_sem_resposta' }, 'Hoje');
  await tirar(page, 2);
  await valeHoje(page).check();
  await expect(blocosEDias(page).getByRole('alert')).toHaveText('Primeiro responda o que ficou de ontem.');
  await expect(valeHoje(page)).toBeFocused();
  await valeAmanha(page).check();
  await expect(blocosEDias(page).getByRole('alert')).toHaveCount(0);
  await expect(salvar(page)).not.toHaveAttribute('aria-disabled', 'true');
});

test('"Hoje" que deixa de dar na hora de gravar, ou porque o dia virou, volta para Amanhã', async ({ page }) => {
  await abrirBlocos(page);
  await tirar(page, 3);
  await valeHoje(page).check();
  await responder(page, 'mudar_horarios', { recusa: 'hoje_nao_da' });
  await expect(salvar(page)).not.toHaveAttribute('aria-disabled', 'true');
  await salvar(page).click();
  await expect(valeAmanha(page)).toBeChecked();
  await valeHoje(page).check();
  await page.clock.setFixedTime(new Date(2027, 0, 12, 0, 0));
  await expect(blocosEDias(page).getByRole('radio', { name: /^Hoje, ter 12 jan/ })).toBeVisible();
  await expect(blocosEDias(page).getByRole('radio', { name: /^Amanhã, qua 13 jan/ })).toBeChecked();
});

test('gravou, mas a releitura falhou: os campos ficam com o gravado, e a leitura seguinte não acusa outra mudança', async ({ page }) => {
  await abrirBlocos(page);
  await nomeDoBloco(page, 1).fill('Cedo');
  await expect(salvar(page)).not.toHaveAttribute('aria-disabled', 'true');
  const falhar = (sim: boolean) => page.evaluate((sim) => (window as unknown as { __falhar: (cmd: string, sim: boolean) => void }).__falhar('horarios', sim), sim);
  await falhar(true);
  await salvar(page).click();
  await expect(salvar(page)).toHaveCount(0);
  await expect(nomeDoBloco(page, 1)).toHaveValue('Cedo');
  await falhar(false);
  await virar(page, 9, 1);
  await expect(nomeDoBloco(page, 1)).toHaveValue('Cedo');
  await expect(blocosEDias(page).getByText('Os blocos mudaram')).toHaveCount(0);
});

test('"+ Bloco" cancelado antes da resposta não volta depois', async ({ page }) => {
  await abrirBlocos(page);
  await responder(page, 'bloco_novo', { espera: 500 });
  await nomeDoBloco(page, 1).fill('Cedo');
  await blocosEDias(page).getByRole('button', { name: 'Bloco', exact: true }).click();
  await cancelar(page).click();
  await page.waitForTimeout(800);
  await expect(blocosEDias(page).getByRole('textbox', { name: /^Nome do bloco/ })).toHaveCount(3);
});

test('a recusa que tem frase aparece com ela também no efeito', async ({ page }) => {
  await abrirBlocos(page, '?recusa=rotinas_invalidas');
  await tirar(page, 3);
  await expect(blocosEDias(page).getByRole('alert')).toHaveText('Os blocos mudaram. Confira de novo.');
});

test('com o plano por começar, Cancelar e Mudar datas não repetem os campos', async ({ page }) => {
  await abrirEm(page, 'Plano', '?inicio=2027-02-01');
  const campos = async () => {
    await expect(campoDoPlano(page, 'Início')).toHaveCount(1);
    await expect(campoDoPlano(page, 'Data limite')).toHaveCount(1);
  };
  for (const botao of ['Cancelar', 'Cancelar', 'Mudar datas']) {
    await campoDoPlano(page, 'Data limite').fill('21112027');
    await expect(botaoDoPlano(page, 'Mudar datas')).not.toHaveAttribute('aria-disabled', 'true');
    await botaoDoPlano(page, botao).click();
    await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
    await campos();
  }
});

test('a reta final posta de volta na data gravada volta a ir junto com a data limite', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Reta final').fill('12092027');
  await expect(botaoDoPlano(page, 'Mudar datas')).toBeVisible();
  await campoDoPlano(page, 'Reta final').fill('05092027');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(efeitoDoPlano(page)).toContainText('A reta final vai junto: começa em 19 set, em vez de 5 set.');
});

test('a data digitada de volta não reaparece quando o Desfazer muda a gravada', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await botaoDoPlano(page, 'Mudar datas').click();
  await expect(avisoCom(page, 'Datas do plano mudadas')).toBeVisible();
  await campoDoPlano(page, 'Data limite').fill('28112027');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await avisoCom(page, 'Datas do plano mudadas').getByRole('button', { name: 'Desfazer' }).click();
  await expect(campoDoPlano(page, 'Data limite')).toHaveValue('07 / 11 / 2027');
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
});

test('trocada uma célula na Grade com uma data escolhida, o efeito das datas é pedido de novo', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect.poll(() => efeitosPedidos(page)).toBe(1);
  await irPara(page, 'Grade semanal');
  await celula(page, 'Terça, Tarde').click();
  await escolher(page, 'Física');
  await trocar(page).click();
  await expect(avisoCom(page, 'Terça à tarde virou Física, toda semana')).toBeVisible();
  await irPara(page, 'Plano');
  await expect.poll(() => efeitosPedidos(page)).toBe(2);
  await expect(botaoDoPlano(page, 'Mudar datas')).not.toHaveAttribute('aria-disabled', 'true');
});

test('com a Reta final pela metade, o primeiro clique na chave e em Cancelar vale', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Reta final').fill('21');
  await chaveDaReta(page).click({ delay: 80 });
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('');
  // ligada de novo, volta a data que estava valendo
  await chaveDaReta(page).click();
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('05 / 09 / 2027');
  await campoDoPlano(page, 'Reta final').fill('21');
  await botaoDoPlano(page, 'Cancelar').click({ delay: 80 });
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('05 / 09 / 2027');
});

test('o efeito das datas que falha diz que não deu para calcular, e não para gravar', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await page.evaluate(() => (window as unknown as { __falhar: (c: string, s: boolean) => void }).__falhar('efeito_no_plano', true));
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(cartaoPlano(page).getByRole('alert')).toHaveText('Não deu para calcular o efeito.');
});

test('numa tela de 720 de altura, o efeito das datas traz os botões à vista', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrirEm(page, 'Plano', '?efeito-tudo');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(botaoDoPlano(page, 'Mudar datas')).toBeInViewport({ ratio: 1 });
  await expect(botaoDoPlano(page, 'Cancelar')).toBeInViewport({ ratio: 1 });
  await expect(campoDoPlano(page, 'Data limite')).toBeInViewport({ ratio: 1 });
});

test('com o cursor na Reta final, desligar leva o foco à chave, e não ao vazio', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Reta final').click();
  await chaveDaReta(page).click();
  await expect(chaveDaReta(page)).toBeFocused();
});

test('desligar e ligar a Reta final: a data escolhida volta, e a gravada volta a ir junto', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await campoDoPlano(page, 'Reta final').fill('12092027');
  await chaveDaReta(page).click();
  await expect(efeitoDoPlano(page)).toContainText('Reta final: 5 set → Sem');
  await chaveDaReta(page).click();
  await expect(campoDoPlano(page, 'Reta final')).toHaveValue('12 / 09 / 2027');
  await botaoDoPlano(page, 'Cancelar').click();
  await chaveDaReta(page).click();
  await chaveDaReta(page).click();
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveCount(0);
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(efeitoDoPlano(page)).toContainText('A reta final vai junto: começa em 19 set, em vez de 5 set.');
});

test('ligar a Reta final num plano sem ela pede a data, e nada muda até ela estar completa', async ({ page }) => {
  await abrirEm(page, 'Plano');
  await chaveDaReta(page).click();
  await botaoDoPlano(page, 'Mudar datas').click();
  await expect(avisoCom(page, 'Datas do plano mudadas')).toBeVisible();
  await expect(chaveDaReta(page)).not.toBeChecked();
  await chaveDaReta(page).click();
  await expect(campoDoPlano(page, 'Reta final')).toBeFocused();
  await expect(botaoDoPlano(page, 'Mudar datas')).toHaveAttribute('aria-disabled', 'true');
  // apagar tudo para escrever de novo não desliga
  await page.keyboard.type('12');
  await campoDoPlano(page, 'Reta final').fill('');
  await expect(chaveDaReta(page)).toBeChecked();
  await page.keyboard.type('12092027');
  await expect(botaoDoPlano(page, 'Mudar datas')).not.toHaveAttribute('aria-disabled', 'true');
  await botaoDoPlano(page, 'Cancelar').click();
  await expect(chaveDaReta(page)).not.toBeChecked();
});

test('clicar no dia, no mês ou no ano muda só aquela parte da data', async ({ page }) => {
  await abrirEm(page, 'Plano');
  const campo = campoDoPlano(page, 'Data limite');
  /** Clica no meio de uma parte do texto (o campo não diz onde fica cada letra). */
  const clicarEm = async (comeco: number, fim: number) => {
    const x = await campo.evaluate((el: HTMLInputElement, [a, b]) => {
      const estilo = getComputedStyle(el);
      const tela = document.createElement('canvas').getContext('2d');
      if (!tela) return NaN;
      tela.font = estilo.font;
      const largura = (t: string) => tela.measureText(t).width;
      return parseFloat(estilo.paddingLeft) + (largura(el.value.slice(0, a)) + largura(el.value.slice(0, b))) / 2;
    }, [comeco, fim]);
    await campo.click({ position: { x, y: 20 } });
  };
  await clicarEm(5, 7);
  await page.keyboard.type('12');
  await expect(campo).toHaveValue('07 / 12 / 2027');
  await clicarEm(0, 2);
  await page.keyboard.press('Backspace');
  await expect(campo).toHaveValue(' / 12 / 2027');
  await page.keyboard.type('21');
  await expect(campo).toHaveValue('21 / 12 / 2027');
  // o mês já está selecionado: dá para seguir digitando
  await page.keyboard.type('11');
  await expect(campo).toHaveValue('21 / 11 / 2027');
  await clicarEm(10, 14);
  await page.keyboard.type('2028');
  await expect(campo).toHaveValue('21 / 11 / 2028');
  // apagar do fim para o começo esvazia o campo
  for (let i = 0; i < 12; i++) await page.keyboard.press('Backspace');
  await expect(campo).toHaveValue('');
  await page.keyboard.type('21112027');
  await expect(campo).toHaveValue('21 / 11 / 2027');
});

test('Cancelar em "Blocos e dias" leva embora o erro de acrescentar bloco', async ({ page }) => {
  await abrirEm(page, 'Blocos e dias');
  await responder(page, 'bloco_novo', { recusa: 'banco' });
  await cartao(page, 'Blocos e dias').getByRole('button', { name: 'Bloco', exact: true }).click();
  await expect(cartao(page, 'Blocos e dias')).toContainText('Não deu para acrescentar o bloco.');
  await nomeDoBloco(page, 1).fill('Aurora');
  await cancelar(page).click();
  await expect(cartao(page, 'Blocos e dias')).not.toContainText('Não deu para acrescentar o bloco.');
});

test('devolvido o horário e mudado só o nome, com "Hoje" escolhido, a pergunta sai da tela', async ({ page }) => {
  await abrirBlocos(page);
  const fim = await fimDe(page, 2).inputValue();
  await fimDe(page, 2).fill('1700');
  await valeHoje(page).check();
  await fimDe(page, 2).fill(fim);
  await nomeDoBloco(page, 1).fill('Cedo');
  await expect(blocosEDias(page)).toContainText('Só o nome muda.');
  await expect(valeHoje(page)).toHaveCount(0);
});

test('com uma data escolhida, o minuto que vira não tira da vista o campo em que se escreve', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrirEm(page, 'Plano', '?efeito-tudo');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await expect(botaoDoPlano(page, 'Mudar datas')).toBeInViewport({ ratio: 1 });
  const nome = cartao(page, 'Perfil').getByRole('textbox', { name: 'Nome', exact: true });
  await nome.click();
  const antes = await nome.boundingBox();
  await virar(page, 9, 1);
  await expect.poll(() => efeitosPedidos(page)).toBe(2);
  await expect(botaoDoPlano(page, 'Mudar datas')).not.toHaveAttribute('aria-disabled', 'true');
  expect((await nome.boundingBox())?.y).toBe(antes?.y);
});

test('numa tela de 720 de altura, a recusa ao gravar as datas não esconde os botões', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrirEm(page, 'Plano', '?efeito-tudo&falha-gravar=io');
  await campoDoPlano(page, 'Data limite').fill('21112027');
  await botaoDoPlano(page, 'Mudar datas').click();
  await expect(cartaoPlano(page).getByRole('alert')).toHaveText('Não deu para gravar. Tente de novo.');
  await expect(botaoDoPlano(page, 'Mudar datas')).toBeInViewport({ ratio: 1 });
});

test('ir para a Grade durante a gravação dos blocos não acusa outra mudança', async ({ page }) => {
  await abrirBlocos(page, '?lento-gravar');
  await nomeDoBloco(page, 1).fill('Cedo');
  await salvar(page).click();
  await irPara(page, 'Grade semanal');
  await expect(avisoCom(page, 'Blocos e dias salvos')).toBeVisible();
  await expect(nomeDoBloco(page, 1)).toHaveValue('Cedo');
  await expect(blocosEDias(page)).not.toContainText(MUDARAM);
});

test('numa tela de 720 de altura, "Mudanças não salvas" fica à vista ao mudar o primeiro bloco', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrirBlocos(page);
  // com um bloco a mais, o cartão passa da altura da tela
  await blocosEDias(page).getByRole('button', { name: 'Bloco', exact: true }).click();
  await expect(nomeDoBloco(page, 4)).toBeVisible();
  await nomeDoBloco(page, 1).fill('Cedo');
  const aviso = blocosEDias(page).getByText(NAO_SALVO);
  await expect(aviso).toBeInViewport({ ratio: 1 });
  // nada do cartão aparece por baixo dele
  expect(await aviso.evaluate((el) => {
    const grupo = el.closest('[class*="grupo"]');
    return (grupo?.getBoundingClientRect().bottom ?? NaN) - (el.closest('[role="status"]')?.getBoundingClientRect().bottom ?? NaN);
  })).toBeLessThan(1);
});

// 27/12/2026: no teste da cliente o aviso, igual a um rótulo do formulário, não foi visto.
test('"Mudanças não salvas" se destaca do formulário: ícone e fundo próprio', async ({ page }) => {
  await abrirBlocos(page);
  await inicioDe(page, 1).fill('0610');
  const aviso = blocosEDias(page).getByText(NAO_SALVO);
  await expect(aviso.locator('svg')).toBeVisible();
  const fundo = (l: Locator) => l.evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(['rgba(0, 0, 0, 0)', await fundo(blocosEDias(page))]).not.toContain(await fundo(aviso));
});

// Plano 11, tarefa 3: o painel do "?" segue a seção.
test('o "?" mostra o painel da seção aberta, e trocar de seção fecha o que estava aberto', async ({ page }) => {
  await abrir(page);
  const interrogacao = page.getByRole('button', { name: 'O que dá para fazer aqui', exact: true });
  const painel = page.getByRole('dialog', { name: 'O que dá para fazer aqui' });
  await expect(page.getByRole('heading', { level: 1, name: 'Configuração', exact: true })).toBeVisible();
  for (const [secao, item] of [
    ['Cursos e filas', 'Mudar a ordem de estudo:'],
    ['Perfil', 'Mudar um nome:'],
    ['Blocos e dias', 'Mudar seus horários:'],
    ['Histórico', 'Mudar a ordem de estudo:'],
    ['Plano', 'Mudar um nome:'],
    ['Grade semanal', 'Mudar seus horários:'],
    ['Matérias e cores', 'Mudar seus horários:'],
    ['Revisão', 'Cada número:'],
  ]) {
    const botao = secoes(page).getByRole('button', { name: secao, exact: true });
    // esta sem mousedown: o clique do mouse já fecharia o painel por ser fora dele, com ou sem a `key`
    if (secao === 'Grade semanal') await botao.evaluate((e: HTMLElement) => e.click());
    else await botao.click();
    await expect(painel).toHaveCount(0);
    await interrogacao.click();
    await expect(painel.getByRole('listitem').first()).toContainText(item);
  }
});

// Plano 11, tarefa 4: as palavras com explicação.
test('na Grade semanal, o título, "No ritmo atual" e "Tempo livre planejado" abrem o texto de cada um, e os nomes não mudam', async ({ page }) => {
  await abrirGrade(page);
  for (const [onde, nome, inicio] of [
    [grade(page).getByRole('heading', { level: 2 }), 'Grade semanal', 'Sua semana padrão'],
    [grade(page).getByRole('group', { name: 'Quando termina' }), 'No ritmo atual', 'O dia em que você termina'],
    [blocosEDias(page), 'Tempo livre planejado', 'Horas que o Bosco deixa vazias'],
  ] as const) {
    const p = onde.getByRole('button', { name: nome, exact: true });
    const c = page.getByRole('dialog', { name: nome, exact: true });
    await p.click();
    await expect(c).toContainText(inicio);
    await page.keyboard.press('Escape');
    await expect(c).toHaveCount(0);
    await expect(p).toBeFocused();
  }
  await expect(page.getByRole('button', { name: 'No ritmo atual' })).toHaveCount(1);
  await expect(grade(page).getByRole('heading', { level: 2, name: 'Grade semanal', exact: true })).toBeVisible();
  await expect(tabela(page)).toBeVisible(); // a tabela tem o nome do título
});

// Plano 13, tarefa 4: o cartão Intervalos das revisões
const intervalos = (page: Page) => cartao(page, 'Intervalos das revisões');
const abrirRevisao = (page: Page, consulta = '') => abrirEm(page, 'Revisão', consulta);
const rev = (page: Page, i: number) => intervalos(page).getByRole('textbox', { name: `Rev ${i}` });
const campos = (page: Page) => intervalos(page).getByRole('textbox');
const tirarRev = (page: Page, i: number) => intervalos(page).getByRole('button', { name: `Tirar Rev ${i}` });
const maisRev = (page: Page) => intervalos(page).getByRole('button', { name: 'Acrescentar revisão' });
const salvarRev = (page: Page) => intervalos(page).getByRole('button', { name: 'Salvar' });
const gravados = async (page: Page) => (await chamadas(page, 'definir_intervalos')).map((a) => a.intervalos);
const valores = (page: Page) => campos(page).evaluateAll((els) => els.map((e) => (e as HTMLInputElement).value));
const FORA = 'De 1 a 365 dias.';
const ORDEM = 'Cada revisão vem depois da anterior.';

test('a seção Revisão abre com o cartão dos intervalos, em dias, sem nada a salvar', async ({ page }) => {
  await abrirRevisao(page);
  const secao = secoes(page).getByRole('button', { name: 'Revisão' });
  await expect(secao).toHaveAttribute('aria-current', 'true');
  await expect(secao).toHaveAccessibleDescription('');
  await expect(intervalos(page)).toBeFocused();
  await expect(campos(page)).toHaveCount(2);
  await expect(rev(page, 1)).toHaveValue('7');
  await expect(rev(page, 2)).toHaveValue('30');
  await expect(intervalos(page)).toContainText('dias');
  await expect(salvarRev(page)).toHaveCount(0);
  await expect(intervalos(page)).not.toContainText(NAO_SALVO);
});

test('"+" cria o campo seguinte, vazio e com o foco, e some com seis; sem nenhum, fica só ele', async ({ page }) => {
  await abrirRevisao(page);
  await maisRev(page).click();
  await expect(rev(page, 3)).toBeFocused();
  await expect(rev(page, 3)).toHaveValue('');
  // recém-criado, ainda não acusa o vazio; ao sair, acusa
  await expect(intervalos(page)).not.toContainText(FORA);
  await page.keyboard.press('Tab');
  await expect(rev(page, 3)).toHaveAccessibleDescription(FORA);
  for (let i = 4; i <= 6; i++) await maisRev(page).click();
  await expect(campos(page)).toHaveCount(6);
  await expect(maisRev(page)).toHaveCount(0);
  // o foco vai ao campo que tomou o lugar; no último, ao de antes; sem nenhum, ao "+"
  await tirarRev(page, 1).click();
  await expect(rev(page, 1)).toBeFocused();
  await expect(rev(page, 1)).toHaveValue('30');
  await tirarRev(page, 5).click();
  await expect(rev(page, 4)).toBeFocused();
  for (let i = 0; i < 4; i++) await tirarRev(page, 1).click();
  await expect(campos(page)).toHaveCount(0);
  await expect(maisRev(page)).toBeFocused();
  await salvarRev(page).click();
  await expect(avisoCom(page, 'Intervalos das revisões salvos')).toBeVisible();
  expect(await gravados(page)).toEqual([[]]);
  await expect(campos(page)).toHaveCount(0);
});

test('vazio, fora de 1 a 365 ou que não é número inteiro: o campo diz e Salvar não grava', async ({ page }) => {
  await abrirRevisao(page);
  for (const texto of ['', '0', '366', '7,5', '7.5', '-7', '+7', '7a', '1e2']) {
    await rev(page, 2).fill(texto);
    await expect(rev(page, 2)).toHaveValue(texto);
    await expect(rev(page, 2)).toHaveAccessibleDescription(FORA);
    await expect(rev(page, 2)).toHaveAttribute('aria-invalid', 'true');
    await expect(salvarRev(page)).toBeDisabled();
  }
  await salvarRev(page).click({ force: true });
  expect(await gravados(page)).toEqual([]);
  await rev(page, 2).fill('365');
  await expect(intervalos(page)).not.toContainText(FORA);
  await expect(salvarRev(page)).toBeEnabled();
});

test('fora de ordem ou repetido: o campo diz e Salvar não grava', async ({ page }) => {
  await abrirRevisao(page);
  for (const texto of ['7', '3']) {
    await rev(page, 2).fill(texto);
    await expect(rev(page, 2)).toHaveAccessibleDescription(ORDEM);
    await expect(rev(page, 1)).toHaveAccessibleDescription('');
    await expect(salvarRev(page)).toBeDisabled();
  }
  await salvarRev(page).click({ force: true });
  expect(await gravados(page)).toEqual([]);
});

test('o mesmo número escrito de outro jeito não é mudança; Cancelar e sair da seção descartam', async ({ page }) => {
  await abrirRevisao(page);
  await rev(page, 1).fill('07');
  await expect(salvarRev(page)).toHaveCount(0);
  await rev(page, 1).fill('10');
  await expect(intervalos(page).getByText(NAO_SALVO)).toBeVisible();
  await intervalos(page).getByRole('button', { name: 'Cancelar' }).click();
  await expect(rev(page, 1)).toHaveValue('7');
  await expect(intervalos(page)).toBeFocused();
  await expect(salvarRev(page)).toHaveCount(0);
  for (const secao of ['Histórico', 'Blocos e dias']) {
    await rev(page, 1).fill('10');
    await irPara(page, secao);
    await irPara(page, 'Revisão');
    await expect(rev(page, 1)).toHaveValue('7');
    await expect(salvarRev(page)).toHaveCount(0);
  }
  await rev(page, 1).fill('10');
  await page.getByRole('link', { name: 'Hoje' }).click();
  await page.getByRole('link', { name: 'Configuração' }).click();
  await irPara(page, 'Revisão');
  await expect(rev(page, 1)).toHaveValue('7');
  expect(await gravados(page)).toEqual([]);
});

test('salvar grava, vai ao Histórico, e o Desfazer volta os campos', async ({ page }) => {
  await abrirRevisao(page);
  await rev(page, 1).fill('1');
  await expect(intervalos(page)).toContainText('dia');
  await maisRev(page).click();
  await rev(page, 3).fill('60');
  await salvarRev(page).click();
  await expect(avisoCom(page, 'Intervalos das revisões salvos').getByRole('button', { name: 'Desfazer' })).toBeVisible();
  expect(await gravados(page)).toEqual([[1, 30, 60]]);
  await expect(intervalos(page)).toBeFocused();
  await expect(salvarRev(page)).toHaveCount(0);
  await expect(intervalos(page)).not.toContainText(NAO_SALVO);
  await expect(intervalos(page)).not.toContainText('Os intervalos mudaram'); // foi daqui que mudaram
  await irPara(page, 'Histórico');
  await expect(historico(page)).toContainText('Mudou os intervalos das revisões para 1, 30 e 60 dias');
  await irPara(page, 'Revisão');
  await expect.poll(() => valores(page)).toEqual(['1', '30', '60']);
  await irPara(page, 'Histórico');
  await historico(page).getByRole('button', { name: 'Desfazer: Mudou os intervalos das revisões para 1, 30 e 60 dias' }).click();
  await irPara(page, 'Revisão');
  await expect.poll(() => valores(page)).toEqual(['7', '30']);
});

test('o Desfazer do aviso troca os campos à vista, e o cartão diz que mudaram', async ({ page }) => {
  await abrirRevisao(page);
  await rev(page, 1).fill('10');
  await salvarRev(page).click();
  await avisoCom(page, 'Intervalos das revisões salvos').getByRole('button', { name: 'Desfazer' }).click();
  await expect(rev(page, 1)).toHaveValue('7');
  await expect(intervalos(page)).toContainText('Os intervalos mudaram. Confira de novo.');
});

for (const [codigo, frase] of [
  ['intervalos_invalidos', 'Confira os intervalos: de 1 a 365 dias, cada um depois do anterior, até 6.'],
  ['io', 'Não deu para gravar. Tente de novo.'],
]) {
  test(`a recusa do núcleo (${codigo}) aparece no cartão, e o digitado fica`, async ({ page }) => {
    await abrirRevisao(page, `?falha-gravar=${codigo}`);
    await rev(page, 1).fill('10');
    await salvarRev(page).click();
    await expect(intervalos(page).getByRole('alert')).toHaveText(frase);
    await expect(rev(page, 1)).toHaveValue('10');
    await expect(intervalos(page)).toContainText(NAO_SALVO);
    await rev(page, 1).fill('11');
    await expect(intervalos(page).getByRole('alert')).toHaveCount(0);
  });
}

test('sair da seção durante a gravação que falha: a frase vai para o alto da página', async ({ page }) => {
  await abrirRevisao(page, '?falha-gravar=io&lento-gravar');
  await rev(page, 1).fill('10');
  await salvarRev(page).click();
  await irPara(page, 'Cursos e filas');
  await expect(page.getByRole('alert').filter({ hasText: 'Não deu para gravar.' })).toBeVisible();
});

test('só com o teclado', async ({ page }) => {
  await abrirRevisao(page);
  await page.keyboard.press('Tab');
  await expect(rev(page, 1)).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(tirarRev(page, 1)).toBeFocused();
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await expect(maisRev(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(rev(page, 3)).toBeFocused();
  await page.keyboard.type('60');
  await page.keyboard.press('Tab'); // Tirar Rev 3
  await page.keyboard.press('Tab'); // "+"
  await page.keyboard.press('Tab'); // Cancelar
  await page.keyboard.press('Tab');
  await expect(salvarRev(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(avisoCom(page, 'Intervalos das revisões salvos')).toBeVisible();
  expect(await gravados(page)).toEqual([[7, 30, 60]]);
});

test('em 1280×720, os seis campos e os botões cabem sem cortar', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrirRevisao(page);
  for (let i = 3; i <= 6; i++) await maisRev(page).click();
  await page.keyboard.press('Tab');
  for (let i = 1; i <= 6; i++) {
    await expect(rev(page, i)).toBeInViewport({ ratio: 1 });
    await expect(tirarRev(page, i)).toBeInViewport({ ratio: 1 });
  }
  await expect(salvarRev(page)).toBeInViewport({ ratio: 1 });
  expect(await intervalos(page).evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0);
});
