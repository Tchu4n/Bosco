import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 5, tarefa 8: reordenar a fila, com os comandos trocados por um falso (exemplo-configuracao.html).
type Chamada = { cmd: string; args: Record<string, unknown> };
type Janela = { __chamadas: Chamada[]; __ia: () => void };
const chamadas = (page: Page, cmd: string) => page.evaluate((c) => (window as unknown as Janela).__chamadas.filter((x) => x.cmd === c).map((x) => x.args), cmd);
const movidos = async (page: Page) => (await chamadas(page, 'mudar_fila')).map((a) => (a.mudanca as { Mover: unknown }).Mover);
const fila = (page: Page) => page.getByRole('region', { name: /^Cursos e filas/ });
const lista = (page: Page) => fila(page).getByRole('list');
const linhas = (page: Page) => fila(page).getByRole('listitem');
const linha = (page: Page, nome: string) => linhas(page).filter({ hasText: nome });
const alca = (page: Page, nome: string) => page.getByRole('button', { name: `Mover ${nome}`, exact: true });
const item = (page: Page, nome: string) => page.getByRole('menuitem', { name: nome });
const aviso = (page: Page) => page.getByRole('status').filter({ hasText: 'Fila de Química reordenada' });
const rolagem = (page: Page) => lista(page).evaluate((ol) => ol.scrollTop);
const ordem = async (page: Page) => (await linhas(page).allInnerTexts()).map((t) => t.split('\n').slice(0, 2).join(' ').slice(0, 9));

const AGORA = 'Substâncias e misturas';
const GRAFICOS = 'Gráficos de mudança de fase';
const SEPARACAO = 'Separação de misturas 1, 2 e 3';
const ESTEQ = 'Estequiometria';
const cima = { x: 120, y: 5 };
const baixo = async (alvo: Locator) => ({ x: 120, y: ((await alvo.boundingBox())?.height ?? 0) - 5 });

test.beforeEach(({ page }) => page.clock.setFixedTime(new Date(2027, 0, 11, 9)));

async function abrir(page: Page, consulta = '') {
  await page.goto(`/exemplo-configuracao.html${consulta}`);
  await page.getByRole('link', { name: 'Configuração' }).click();
  await expect(linhas(page).first()).toBeAttached();
}

// o menu põe o foco nele um instante depois de abrir
const focoNoMenu = (page: Page) => expect(page.locator('[role="menu"] [data-autofocus]')).toBeFocused();

/** Muda, por fora, o que os comandos devolvem daqui em diante, e faz a tela reler. */
type Mexida = { linha?: { assunto: number; como: 'parte' | 'sumiu' }; demora?: number; historicoFalha?: boolean; loteDaIa?: number };
const mexer = (page: Page, mexida: Mexida, reler = true) =>
  page.evaluate(
    ([m, r]) => {
      type Invocar = (cmd: string, ...resto: unknown[]) => Promise<Record<string, unknown>>;
      const w = window as unknown as Janela & { __TAURI_INTERNALS__: { invoke: Invocar }; __invocar?: Invocar };
      const invocar = (w.__invocar ??= w.__TAURI_INTERNALS__.invoke);
      w.__TAURI_INTERNALS__.invoke = async (cmd, ...resto) => {
        const lido = await invocar(cmd, ...resto);
        if (cmd === 'mudar_fila' && m.demora) await new Promise((ok) => setTimeout(ok, m.demora));
        if (cmd === 'historico' && m.historicoFalha) throw 'Não deu para ler o Histórico.';
        if (cmd === 'historico' && m.loteDaIa) return { linhas: [{ lote: m.loteDaIa, autor: 'IaMcp', quando: '2027-01-11T12:00:00Z', acao: 'CriouPlano', impedimento: null }], tem_mais: false };
        if (cmd !== 'configuracao' || !m.linha) return lido;
        const { assunto, como } = m.linha;
        const linhas = lido.linhas as { assunto: number }[];
        return { ...lido, linhas: como === 'sumiu' ? linhas.filter((l) => l.assunto !== assunto) : linhas.map((l) => (l.assunto === assunto ? { ...l, blocos: 4, situacao: { EmParte: { feitos: 1 } }, solto: false } : l)) };
      };
      if (r) w.__ia();
    },
    [mexida, reler] as const,
  );

async function pelaAlca(page: Page, nome: string, opcao: string) {
  await expect(page.getByRole('menu')).toHaveCount(0); // o de antes acabou de fechar
  await alca(page, nome).focus();
  await page.keyboard.press('Enter');
  await focoNoMenu(page);
  await item(page, opcao).focus();
  await page.keyboard.press('Enter');
}

test('arrastar a 5ª para antes da linha amarela manda o começo, com a linha de onde cai, o aviso e o foco na alça', async ({ page }) => {
  await abrir(page);
  const destino = await linha(page, AGORA).boundingBox();
  if (!destino) throw new Error('linha fora da tela');
  await alca(page, SEPARACAO).hover();
  await page.mouse.down();
  await page.mouse.move(destino.x + 120, destino.y + 12, { steps: 4 });
  await expect(linha(page, AGORA)).toHaveAttribute('data-cair', 'antes');
  await expect(page.locator('[data-cair]')).toHaveCount(1);
  await page.mouse.up();
  await expect(page.locator('[data-cair]')).toHaveCount(0);
  await expect(linhas(page).nth(2)).toContainText(SEPARACAO);
  await expect(linhas(page).nth(2)).toContainText('03');
  await expect(aviso(page)).toBeVisible();
  await expect(alca(page, SEPARACAO)).toBeFocused();
  expect(await movidos(page)).toEqual([{ assunto: 5, lugar: 'Comeco' }]);
});

test('arrastar para baixo da 3ª manda depois dela; por cima dos concluídos, o começo; no fim, depois da última', async ({ page }) => {
  await abrir(page);
  await alca(page, ESTEQ).dragTo(linha(page, AGORA), { targetPosition: await baixo(linha(page, AGORA)) });
  await expect(linhas(page).nth(3)).toContainText(ESTEQ);
  await alca(page, ESTEQ).dragTo(linhas(page).first(), { targetPosition: cima });
  await expect(linhas(page).nth(2)).toContainText(ESTEQ);
  await alca(page, ESTEQ).dragTo(linha(page, SEPARACAO), { targetPosition: await baixo(linha(page, SEPARACAO)) });
  await expect(linhas(page).nth(5)).toContainText(ESTEQ);
  expect(await movidos(page)).toEqual([
    { assunto: 6, lugar: { DepoisDe: 3 } },
    { assunto: 6, lugar: 'Comeco' },
    { assunto: 6, lugar: { DepoisDe: 5 } },
  ]);
});

test('soltar no próprio lugar, ou fora da lista, não grava nem deixa a linha de onde cai', async ({ page }) => {
  await abrir(page);
  await alca(page, GRAFICOS).dragTo(linha(page, GRAFICOS), { targetPosition: cima });
  await alca(page, GRAFICOS).dragTo(linha(page, SEPARACAO), { targetPosition: cima });
  await alca(page, GRAFICOS).dragTo(linha(page, AGORA), { targetPosition: await baixo(linha(page, AGORA)) });
  await alca(page, GRAFICOS).dragTo(page.getByRole('region', { name: 'Histórico de alterações' }));
  await expect(page.locator('[data-cair]')).toHaveCount(0);
  await expect(aviso(page)).toHaveCount(0);
  expect(await movidos(page)).toEqual([]);
});

test('arquivo, dia da Semana ou assunto forjado solto na lista é recusado e não faz nada', async ({ page }) => {
  await abrir(page);
  const soltar = (tipo: string, valor: string) =>
    linha(page, AGORA).evaluate(
      (el, [t, v]) => {
        const dataTransfer = new DataTransfer();
        if (t === 'Files') dataTransfer.items.add(new File(['x'], 'lista.txt'));
        else dataTransfer.setData(t, v);
        return ['dragover', 'drop'].map((nome) => {
          const e = new DragEvent(nome, { bubbles: true, cancelable: true, dataTransfer });
          el.dispatchEvent(e);
          return e.defaultPrevented; // recusado pelo documento: o WebView não abre o arquivo
        });
      },
      [tipo, valor],
    );
  for (const [tipo, valor] of [
    ['Files', ''],
    ['application/x-bosco-dia', '2027-01-12'],
    ['application/x-bosco-assunto', '5'],
    ['text/plain', '5'],
  ]) {
    expect(await soltar(tipo, valor)).toEqual([true, true]);
    await expect(page.locator('[data-cair]')).toHaveCount(0);
  }
  expect(await movidos(page)).toEqual([]);
});

test('pelo teclado: as quatro opções, as pontas desabilitadas, e o foco volta à alça no lugar novo', async ({ page }) => {
  await abrir(page);
  await alca(page, AGORA).focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menuitem')).toHaveText(['Uma acima', 'Uma abaixo', 'Para o começo', 'Para o fim']);
  await expect(item(page, 'Uma acima')).toBeDisabled();
  await expect(item(page, 'Para o começo')).toBeDisabled();
  await expect(item(page, 'Uma abaixo')).toBeEnabled();
  await expect(page.getByRole('menu', { name: `Mover ${AGORA}` })).toBeVisible();
  await expect(alca(page, AGORA)).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menuitem')).toHaveCount(0);
  await expect(alca(page, AGORA)).toBeFocused();

  // só com as setas, do começo ao fim
  await page.keyboard.press('Enter');
  await focoNoMenu(page);
  await page.keyboard.press('ArrowDown');
  await expect(item(page, 'Uma abaixo')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(linhas(page).nth(3)).toContainText(AGORA);
  await expect(alca(page, AGORA)).toBeFocused();
  await expect(aviso(page)).toBeVisible();

  for (const [opcao, posicao] of [
    ['Uma acima', 2],
    ['Para o fim', 5],
    ['Para o começo', 2],
  ] as const) {
    await pelaAlca(page, AGORA, opcao);
    await expect(linhas(page).nth(posicao)).toContainText(AGORA);
    await expect(page.getByRole('menuitem')).toHaveCount(0);
    await expect(alca(page, AGORA)).toBeFocused();
  }
  expect(await movidos(page)).toEqual([
    { assunto: 3, lugar: { DepoisDe: 4 } },
    { assunto: 3, lugar: 'Comeco' },
    { assunto: 3, lugar: 'Fim' },
    { assunto: 3, lugar: 'Comeco' },
  ]);
});

test('com o mouse: a alça abre e fecha o menu dela, e a de outra linha o troca', async ({ page }) => {
  await abrir(page);
  await alca(page, ESTEQ).click();
  await expect(item(page, 'Uma acima')).toBeVisible();
  await alca(page, ESTEQ).click();
  await expect(page.getByRole('menu')).toHaveCount(0);
  await alca(page, ESTEQ).click();
  await expect(page.getByRole('menu', { name: `Mover ${ESTEQ}` })).toBeVisible();
  await alca(page, AGORA).click();
  const menu = page.getByRole('menu', { name: `Mover ${AGORA}` });
  await expect(menu).toBeVisible();
  await expect(page.getByRole('menu')).toHaveCount(1);
  // embaixo da alça de quem ele move
  const [m, a] = await Promise.all([menu.boundingBox(), alca(page, AGORA).boundingBox()]);
  expect(Math.abs((m?.y ?? 0) - (a?.y ?? 0) - (a?.height ?? 0))).toBeLessThan(15);
  await item(page, 'Uma abaixo').click();
  await expect(linhas(page).nth(3)).toContainText(AGORA);
  await expect(alca(page, AGORA)).toBeFocused();
});

test('um assunto com parte feita não tem alça, mas os outros passam por ele', async ({ page }) => {
  await abrir(page, '?parte');
  await expect(linha(page, GRAFICOS)).toContainText('1 de 3 blocos feitos');
  await expect(alca(page, GRAFICOS)).toHaveCount(0);
  await expect(alca(page, 'Matéria, corpo e objeto')).toHaveCount(0); // concluído
  await pelaAlca(page, AGORA, 'Uma abaixo');
  await expect(linhas(page).nth(3)).toContainText(AGORA);
  await pelaAlca(page, SEPARACAO, 'Uma acima');
  await expect(linhas(page).nth(3)).toContainText(SEPARACAO);
  expect(await movidos(page)).toEqual([
    { assunto: 3, lugar: { DepoisDe: 4 } },
    { assunto: 5, lugar: { DepoisDe: 4 } },
  ]);
});

test('Enter segurado na alça move uma vez só', async ({ page }) => {
  await abrir(page);
  await alca(page, ESTEQ).focus();
  await page.keyboard.press('Enter');
  await focoNoMenu(page);
  await item(page, 'Uma acima').focus();
  await page.keyboard.down('Enter');
  await expect(linhas(page).nth(4)).toContainText(ESTEQ);
  for (let i = 0; i < 12; i++) {
    await page.keyboard.down('Enter'); // com a tecla já apertada, é a repetição
    await page.waitForTimeout(30);
  }
  await page.keyboard.up('Enter');
  await expect(page.getByRole('menuitem')).toHaveCount(0);
  expect(await movidos(page)).toHaveLength(1);
});

test('o Desfazer do aviso desfaz só aquele lote, uma vez, no clique duplo e no Enter segurado', async ({ page }) => {
  await abrir(page);
  const antes = await ordem(page);
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(aviso(page)).toBeVisible();
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(linhas(page).nth(3)).toContainText(ESTEQ);
  await aviso(page).getByRole('button', { name: 'Desfazer' }).dblclick();
  await expect(linhas(page).nth(4)).toContainText(ESTEQ);
  // fica no lugar, apagado: o segundo clique não cai no que está embaixo do aviso
  await expect(aviso(page).getByRole('button', { name: 'Desfazer' })).toBeDisabled();
  expect((await chamadas(page, 'desfazer_lote')).map((a) => a.lote)).toEqual([2]);

  await pelaAlca(page, ESTEQ, 'Para o começo');
  const botao = aviso(page).getByRole('button', { name: 'Desfazer' });
  await expect(botao).toBeEnabled();
  await botao.focus();
  for (let i = 0; i < 6; i++) {
    await page.keyboard.down('Enter');
    await page.waitForTimeout(30);
  }
  await page.keyboard.up('Enter');
  await expect(linhas(page).nth(4)).toContainText(ESTEQ);
  expect(await chamadas(page, 'desfazer_lote')).toHaveLength(2);
  expect(await chamadas(page, 'desfazer')).toHaveLength(0);
  await page.keyboard.press('Control+z');
  await expect.poll(() => ordem(page)).toEqual(antes);
});

test('o aviso sai quando a IA grava ou quando o Ctrl+Z já desfez', async ({ page }) => {
  await abrir(page);
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(aviso(page)).toBeVisible();
  await page.evaluate(() => (window as unknown as Janela).__ia());
  await expect(aviso(page)).toHaveCount(0);
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(aviso(page)).toBeVisible();
  await page.keyboard.press('Control+z');
  await expect(aviso(page)).toHaveCount(0);
});

test('a IA grava entre a gravação e a releitura: a ordem muda, mas o aviso não oferece desfazer o lote dela', async ({ page }) => {
  await abrir(page, '?ianomeio');
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(linhas(page).nth(4)).toContainText(ESTEQ);
  await expect(linhas(page).last()).toContainText('Assunto da IA');
  await page.waitForTimeout(300);
  await expect(aviso(page)).toHaveCount(0);
});

test('assunto que sumiu: relê a fila e avisa, sem o aviso de reordenada', async ({ page }) => {
  await abrir(page, '?recusa=assunto_inexistente');
  const lidas = (await chamadas(page, 'configuracao')).length;
  await alca(page, ESTEQ).dragTo(linha(page, AGORA), { targetPosition: cima });
  await expect(page.getByRole('alert')).toContainText('Esse assunto não existe mais.');
  expect((await chamadas(page, 'configuracao')).length).toBeGreaterThan(lidas);
  await expect(aviso(page)).toHaveCount(0);
  await expect(linhas(page).nth(5)).toContainText(ESTEQ);
});

test('clicar na seção já aberta não apaga a recusa à vista; trocar de seção apaga', async ({ page }) => {
  await abrir(page, '?recusa=ontem_sem_resposta');
  const irPara = (nome: string) => page.getByRole('navigation', { name: 'Seções' }).getByRole('button', { name: nome }).click();
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(page.getByRole('alert')).toContainText('Primeiro responda o que ficou de ontem.');
  await irPara('Cursos e filas');
  await expect(fila(page)).toBeFocused();
  await expect(page.getByRole('alert')).toBeVisible();
  await irPara('Perfil');
  await irPara('Cursos e filas');
  await expect(page.getByRole('alert')).toHaveCount(0);
});

test('com o que ficou de ontem sem resposta, a frase e o botão que leva ao Hoje', async ({ page }) => {
  await abrir(page, '?recusa=ontem_sem_resposta');
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(page.getByRole('alert')).toContainText('Primeiro responda o que ficou de ontem.');
  await expect(aviso(page)).toHaveCount(0);
  await page.getByRole('button', { name: 'Ir para o Hoje' }).click();
  await expect(page.getByRole('link', { name: 'Hoje' })).toHaveAttribute('aria-current', 'page');
});

test('150 abertos: com o mouse parado na borda a lista rola, e "Para o fim" mostra a alça', async ({ page }) => {
  await abrir(page, '?abertos=150');
  const caixa = await lista(page).boundingBox();
  if (!caixa) throw new Error('lista fora da tela');
  await alca(page, ESTEQ).hover();
  await page.mouse.down();
  await page.mouse.move(caixa.x + 120, caixa.y + caixa.height - 20, { steps: 4 });
  await expect.poll(() => rolagem(page)).toBeGreaterThan(400);
  await page.mouse.move(caixa.x + 120, caixa.y + 15, { steps: 4 });
  await expect.poll(() => rolagem(page)).toBe(0);
  // fora da borda, para
  await page.mouse.move(caixa.x + 120, caixa.y + caixa.height - 20, { steps: 4 });
  await expect.poll(() => rolagem(page)).toBeGreaterThan(100);
  await page.mouse.move(caixa.x + 120, caixa.y + caixa.height / 2, { steps: 4 });
  const parada = await rolagem(page);
  await page.waitForTimeout(200);
  expect(await rolagem(page)).toBe(parada);
  await page.mouse.move(caixa.x + caixa.width + 100, caixa.y + 100, { steps: 4 });
  await expect(page.locator('[data-cair]')).toHaveCount(0);
  await page.mouse.up();
  expect(await movidos(page)).toEqual([]);

  await pelaAlca(page, ESTEQ, 'Para o fim');
  await expect(linhas(page).last()).toContainText(ESTEQ);
  await expect(alca(page, ESTEQ)).toBeFocused();
  await expect(alca(page, ESTEQ)).toBeInViewport({ ratio: 1 });
});

test('a releitura não mexe na rolagem; outra matéria, sem linha amarela, abre no topo', async ({ page }) => {
  await abrir(page, '?longa&abertos=60');
  await expect(linha(page, AGORA)).toBeInViewport({ ratio: 1 });
  await lista(page).evaluate((ol) => (ol.scrollTop = 900));
  const lidas = (await chamadas(page, 'configuracao')).length;
  await page.evaluate(() => (window as unknown as Janela).__ia());
  await expect.poll(async () => (await chamadas(page, 'configuracao')).length).toBeGreaterThan(lidas);
  await page.waitForTimeout(100);
  expect(await rolagem(page)).toBe(900);

  await fila(page).getByRole('button', { name: /^Cursos e filas/ }).click();
  await item(page, 'Física').click();
  await expect(linhas(page)).toHaveCount(60);
  expect(await rolagem(page)).toBe(0);
});

test('com 18 matérias em 1280 × 720 o menu cabe na janela e rola', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await abrir(page, '?materias');
  await fila(page).getByRole('button', { name: /^Cursos e filas/ }).click();
  const menu = page.getByRole('menu');
  await expect(page.getByRole('menuitem')).toHaveCount(18);
  await expect.poll(() => menu.evaluate((m) => m.getBoundingClientRect().bottom)).toBeLessThanOrEqual(720);
  await focoNoMenu(page);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('End');
  await expect(item(page, 'Matéria 15')).toBeFocused();
  await expect(item(page, 'Matéria 15')).toBeInViewport({ ratio: 1 });
});

for (const como of ['parte', 'sumiu'] as const)
  test(`o menu aberto fecha quando a linha perde a alça (${como}), com o foco no cartão`, async ({ page }) => {
    await abrir(page);
    await alca(page, ESTEQ).focus();
    await page.keyboard.press('Enter');
    await focoNoMenu(page);
    await mexer(page, { linha: { assunto: 6, como } });
    await expect(alca(page, ESTEQ)).toHaveCount(0);
    await expect(page.getByRole('menu')).toHaveCount(0);
    await expect(fila(page)).toBeFocused();
    // a alça volta (a IA desfez): sem menu, e dizendo isso
    await mexer(page, {});
    await expect(alca(page, ESTEQ)).toHaveAttribute('aria-expanded', 'false');
    await expect(page.getByRole('menu')).toHaveCount(0);
  });

/** Arrasta Estequiometria até a linha amarela, sem soltar. */
async function levar(page: Page) {
  const destino = await linha(page, AGORA).boundingBox();
  if (!destino) throw new Error('linha fora da tela');
  await alca(page, ESTEQ).hover();
  await page.mouse.down();
  await page.mouse.move(destino.x + 120, destino.y + 12, { steps: 4 });
  await expect(linha(page, AGORA)).toHaveAttribute('data-cair', 'antes');
}

test('a alça some no meio do arrasto: cancelar tira a marca', async ({ page }) => {
  await abrir(page);
  await levar(page);
  await mexer(page, { linha: { assunto: 6, como: 'parte' } });
  await expect(alca(page, ESTEQ)).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(page.locator('[data-cair]')).toHaveCount(0);
  await page.mouse.up();
  expect(await movidos(page)).toEqual([]);
});

test('a alça some no meio do arrasto: soltar não manda mover', async ({ page }) => {
  await abrir(page);
  await levar(page);
  await mexer(page, { linha: { assunto: 6, como: 'parte' } });
  await expect(alca(page, ESTEQ)).toHaveCount(0);
  await page.mouse.up();
  await expect(page.locator('[data-cair]')).toHaveCount(0);
  expect(await movidos(page)).toEqual([]);
});

test('arrastar com o menu da alça aberto fecha o menu, e o arrasto vale', async ({ page }) => {
  await abrir(page);
  await alca(page, ESTEQ).click();
  await focoNoMenu(page);
  await levar(page);
  await expect(page.getByRole('menu')).toHaveCount(0);
  await page.mouse.up();
  await expect(linhas(page).nth(2)).toContainText(ESTEQ);
  await expect(page.getByRole('menu')).toHaveCount(0);
  expect(await movidos(page)).toEqual([{ assunto: 6, lugar: 'Comeco' }]);
});

test('a gravação demorada, que muda a linha de lugar depois de o menu fechar, ainda devolve o foco à alça', async ({ page }) => {
  await abrir(page);
  await mexer(page, { demora: 150 }, false);
  await pelaAlca(page, AGORA, 'Uma abaixo');
  await expect(linhas(page).nth(3)).toContainText(AGORA);
  await expect(alca(page, AGORA)).toBeFocused();
});

test('o assunto sumiu ao gravar: o foco vai para o cartão', async ({ page }) => {
  await abrir(page);
  await mexer(page, { demora: 150, linha: { assunto: 3, como: 'sumiu' } }, false);
  await pelaAlca(page, AGORA, 'Uma abaixo');
  await expect(alca(page, AGORA)).toHaveCount(0);
  await expect(fila(page)).toBeFocused();
});

test('o Histórico não foi lido: sem aviso, porque o lote mais novo da tela é outro', async ({ page }) => {
  await abrir(page);
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(aviso(page)).toBeVisible();
  await mexer(page, { historicoFalha: true }, false);
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(linhas(page).nth(3)).toContainText(ESTEQ);
  await expect(page.getByRole('alert')).toContainText('Não deu para ler o Histórico.');
  await expect(aviso(page)).toHaveCount(0);
});

test('a IA desfez o lote do aviso e gravou outro com o mesmo número: a versão tira o aviso', async ({ page }) => {
  await abrir(page);
  await pelaAlca(page, ESTEQ, 'Uma acima');
  await expect(aviso(page)).toBeVisible();
  await mexer(page, { loteDaIa: 1 });
  await expect(aviso(page)).toHaveCount(0);
});

// Plano 11, tarefa 4: a palavra marcada (o título do Histórico) não atrapalha o arrasto.
test('com as palavras sublinhadas, arrastar um assunto continua mandando, e nenhuma caixa abre', async ({ page }) => {
  await abrir(page);
  await expect(page.getByRole('button', { name: 'Histórico de alterações', exact: true })).toHaveCSS('text-decoration-style', 'dotted');
  await alca(page, ESTEQ).dragTo(linha(page, AGORA), { targetPosition: await baixo(linha(page, AGORA)) });
  await expect(linhas(page).nth(3)).toContainText(ESTEQ);
  await page.waitForTimeout(700); // mais que os 500 ms de abrir
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(await movidos(page)).toEqual([{ assunto: 6, lugar: { DepoisDe: 3 } }]);
});
