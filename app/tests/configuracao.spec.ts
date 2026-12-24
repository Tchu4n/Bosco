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
  await expect(historico(page)).toContainText('Tudo pode ser desfeito.');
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
  const perfil = secoes(page).getByRole('button', { name: 'Perfil' });
  await expect(perfil).toHaveAttribute('aria-disabled', 'true');
  // o motivo vale também com a dica fechada
  await expect(perfil).toHaveAccessibleDescription('Em breve');
  await expect(secoes(page).getByRole('button', { name: 'Histórico' })).toHaveAccessibleDescription('');
  await page.keyboard.press('Tab'); // do título para a primeira seção: a dica abre no foco do teclado
  await expect(perfil).toBeFocused();
  await expect(page.getByRole('tooltip')).toHaveText('Em breve');
  await expect(perfil).toHaveAccessibleDescription('Em breve');
  await page.keyboard.press('Enter');
  await expect(perfil).toBeFocused();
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
