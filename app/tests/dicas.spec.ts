import { expect, test, type Locator, type Page } from '@playwright/test';

// Plano 11, tarefa 1: a palavra marcada, na página de exemplo (exemplo-dicas.html).
// A trilha dos testes: até quando vale › fase › reta final.
const palavra = (onde: Page | Locator, nome: string) => onde.getByRole('button', { name: nome, exact: true });
const caixa = (page: Page, nome: string) => page.getByRole('dialog', { name: nome, exact: true });

/** Leva o mouse até o meio do alvo, passando pelo caminho, como uma pessoa. */
async function ir(page: Page, alvo: Locator) {
  const r = await alvo.boundingBox();
  if (!r) throw new Error('o alvo não está na tela');
  await page.mouse.move(r.x + r.width / 2, r.y + r.height / 2, { steps: 10 });
}
const sair = (page: Page) => page.mouse.move(1000, 300, { steps: 10 });
/** Leva o mouse ao começo do texto da caixa, longe das palavras marcadas dela. */
const irAoTexto = async (page: Page, c: Locator) => {
  const r = await c.boundingBox();
  if (!r) throw new Error('a caixa não está na tela');
  await page.mouse.move(r.x + 20, r.y + 20, { steps: 10 });
};

const aberta = (p: Locator, sim: boolean) => expect(p).toHaveAttribute('aria-expanded', String(sim));

/** Para o relógio da página: daí em diante o tempo só anda com `page.clock.runFor`. */
async function pararORelogio(page: Page) {
  await page.clock.install();
  await page.clock.pauseAt(Date.now() + 1000);
}

const lugares = [
  { onde: 'na página', primeira: 'até quando vale', abrir: async () => undefined },
  {
    onde: 'dentro de uma janela',
    primeira: 'Até quando vale cada opção?',
    abrir: async (page: Page) => {
      // a janela sobe enquanto aparece, e o mouse miraria onde a palavra já não está
      await page.emulateMedia({ reducedMotion: 'reduce' });
      await page.getByRole('button', { name: 'Abrir a janela' }).click();
      await page.getByRole('radio', { name: 'Daqui pra frente' }).check();
    },
  },
];

test.beforeEach(async ({ page }) => {
  await page.goto('/exemplo-dicas.html');
});

test('abre com 500 ms de mouse parado e fecha 300 ms depois que ele sai; passar pela palavra não abre', async ({ page }) => {
  const p = palavra(page, 'até quando vale');
  await pararORelogio(page);
  await ir(page, p);
  await page.clock.runFor(200);
  await sair(page);
  await page.clock.runFor(1000);
  await aberta(p, false);

  await ir(page, p);
  await page.clock.runFor(450);
  await aberta(p, false);
  await page.clock.runFor(150);
  await aberta(p, true);
  await sair(page);
  await page.clock.runFor(250);
  await aberta(p, true);
  await page.clock.runFor(200);
  await aberta(p, false);
});

test('a caixa aberta pelo mouse mostra o texto e não mexe no foco', async ({ page }) => {
  const p = palavra(page, 'até quando vale');
  const c = caixa(page, 'até quando vale');
  await ir(page, p);
  await expect(c).toBeVisible();
  await expect(c).toHaveText('Só esta semana: as próximas não mudam. Até o fim da fase: repete até a fase acabar. Daqui pra frente: até o fim do plano. Dias passados não mudam.');
  await expect(p).not.toBeFocused(); // só o mouse: o foco fica onde estava
});

for (const { onde, primeira, abrir } of lugares) {
  const nomes = [primeira, 'fase', 'reta final'];

  /** Esc fecha uma caixa por vez, da última para a primeira; `depois` confere cada passo. */
  async function voltarComEsc(page: Page, depois: (nome: string) => Promise<void>) {
    for (const nome of nomes.toReversed()) {
      await aberta(palavra(page, nome), true);
      await page.keyboard.press('Escape');
      await aberta(palavra(page, nome), false);
      await depois(nome);
    }
  }

  /** Sem caixa aberta, o Esc seguinte é da janela, que guardou o que foi escolhido. */
  async function escDaJanela(page: Page) {
    const janela = caixa(page, 'Aplicar a troca');
    if (onde === 'na página') return;
    await expect(janela.getByRole('radio', { name: 'Daqui pra frente' })).toBeChecked();
    await page.keyboard.press('Escape');
    await expect(janela).toHaveCount(0);
  }

  test(`${onde}, as três caixas abrem andando com o mouse, e sair fecha todas`, async ({ page }) => {
    await abrir(page);
    for (const nome of nomes) {
      await ir(page, palavra(page, nome));
      await expect(caixa(page, nome)).toBeVisible();
      await irAoTexto(page, caixa(page, nome));
      await page.waitForTimeout(500); // mais que os 300 ms de fechar
      await expect(caixa(page, nome)).toBeVisible();
    }
    for (const nome of nomes) await expect(caixa(page, nome)).toBeVisible();
    await sair(page);
    for (const nome of nomes) await expect(caixa(page, nome)).toHaveCount(0);
  });

  test(`${onde}, abertas só pelo mouse, Esc fecha uma por vez e não mexe no foco`, async ({ page }) => {
    await abrir(page);
    const antes = await page.evaluateHandle(() => document.activeElement);
    for (const nome of nomes) {
      await ir(page, palavra(page, nome));
      await expect(caixa(page, nome)).toBeVisible();
      await irAoTexto(page, caixa(page, nome));
    }
    await pararORelogio(page); // com o mouse longe, as de fora sumiriam sozinhas entre um Esc e outro
    await voltarComEsc(page, async () => expect(await page.evaluate((e) => document.activeElement === e, antes)).toBe(true));
    await page.clock.resume();
    await escDaJanela(page);
  });

  test(`${onde}, só com o teclado: três caixas, e o Esc devolve o foco a cada palavra`, async ({ page }) => {
    await abrir(page);
    await palavra(page, primeira).focus();
    for (const [i, nome] of nomes.entries()) {
      if (i > 0) await page.keyboard.press('Tab');
      await expect(palavra(page, nome)).toBeFocused();
      await page.keyboard.press(i === 1 ? 'Space' : 'Enter');
      await expect(caixa(page, nome)).toHaveAttribute('data-presa');
      await expect(caixa(page, nome).locator(':focus')).toHaveCount(1); // o foco entrou na caixa
    }
    await voltarComEsc(page, (nome) => expect(palavra(page, nome)).toBeFocused());
    await escDaJanela(page);
  });
}

test('o clique prende: a borda engrossa, sair com o mouse não fecha, e clicar fora fecha e devolve o foco', async ({ page }) => {
  const p = palavra(page, 'até quando vale');
  const c = caixa(page, 'até quando vale');
  await ir(page, p);
  await expect(c).toHaveCSS('box-shadow', /1px inset$/);
  await p.click();
  await expect(c).toHaveCSS('box-shadow', /2px inset$/);
  await sair(page);
  await page.waitForTimeout(700);
  await expect(c).toBeVisible();
  await page.mouse.click(1000, 300);
  await expect(c).toHaveCount(0);
  await expect(p).toBeFocused();
});

test('clicar num campo com a caixa presa fecha a caixa e deixa o foco no campo', async ({ page }) => {
  await palavra(page, 'até quando vale').click();
  await expect(caixa(page, 'até quando vale')).toBeVisible();
  await page.getByRole('textbox', { name: 'Campo' }).click();
  await expect(caixa(page, 'até quando vale')).toHaveCount(0);
  await expect(page.getByRole('textbox', { name: 'Campo' })).toBeFocused();
});

test('prender uma caixa de dentro prende também as de fora', async ({ page }) => {
  await ir(page, palavra(page, 'até quando vale'));
  await ir(page, palavra(caixa(page, 'até quando vale'), 'fase'));
  await palavra(page, 'fase').click();
  const c = caixa(page, 'fase');
  await expect(c.locator(':focus')).toHaveCount(1);
  await sair(page);
  await page.waitForTimeout(700);
  await expect(c).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(palavra(page, 'fase')).toBeFocused();
  await expect(caixa(page, 'até quando vale')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(palavra(page, 'até quando vale')).toBeFocused();
});

test('Tab passa pela palavra e não abre nada', async ({ page }) => {
  await page.getByRole('textbox', { name: 'Campo' }).focus();
  await page.keyboard.press('Tab');
  await expect(palavra(page, 'até quando vale')).toBeFocused();
  await page.waitForTimeout(700);
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('a caixa sem palavras dentro recebe o foco, segura o Tab e devolve o foco no Esc', async ({ page }) => {
  const p = palavra(page, 'data limite');
  const c = caixa(page, 'data limite');
  await p.focus();
  await page.keyboard.press('Enter');
  await expect(c.locator(':focus')).toHaveCount(1);
  await page.keyboard.press('Tab');
  await expect(c.locator(':focus')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(c).toHaveCount(0);
  await expect(p).toBeFocused();
});

test('na terceira caixa as palavras são texto comum, e a que já está na trilha também', async ({ page }) => {
  for (const nome of ['até quando vale', 'fase', 'reta final']) await palavra(page, nome).click();
  const terceira = caixa(page, 'reta final');
  await expect(terceira).toContainText('antes da data limite, só para simulados. Não entra assunto novo');
  await expect(terceira.getByRole('button')).toHaveCount(0);

  const naTrilha = page.locator('[data-na-trilha]');
  await expect(naTrilha).toHaveText('bloco e fila');
  await expect(naTrilha.getByRole('button')).toHaveText(['fila']);
});

test('a caixa da palavra no canto fica inteira na janela de 1280 × 720', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await palavra(page, 'data limite').click();
  const r = await caixa(page, 'data limite').boundingBox();
  if (!r) throw new Error('a caixa não abriu');
  expect(r.x).toBeGreaterThanOrEqual(0);
  expect(r.y).toBeGreaterThanOrEqual(0);
  expect(r.x + r.width).toBeLessThanOrEqual(1280);
  expect(r.y + r.height).toBeLessThanOrEqual(720);
  // e logo acima da palavra, sem descolar dela
  const p = await palavra(page, 'data limite').boundingBox();
  if (!p) throw new Error('a palavra não está na tela');
  expect(p.y - (r.y + r.height)).toBeCloseTo(6, 0);
  expect(r.x).toBeLessThan(p.x + p.width);
  expect(r.x + r.width).toBeGreaterThan(p.x);
});

test('a palavra some com a caixa aberta: o Esc seguinte chega à janela', async ({ page }) => {
  await page.getByRole('button', { name: 'Abrir a janela' }).click();
  await palavra(page, 'Até quando vale cada opção?').click();
  await expect(caixa(page, 'Até quando vale cada opção?')).toBeVisible();
  await page.getByRole('button', { name: 'Tirar a palavra' }).dispatchEvent('click'); // sem o mouse, que fecharia a caixa antes
  await expect(caixa(page, 'Até quando vale cada opção?')).toHaveCount(0);
  await expect(caixa(page, 'Aplicar a troca')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(caixa(page, 'Aplicar a troca')).toHaveCount(0);
});

test('com o sublinhado desligado, a palavra solta é texto comum, e a de dentro de uma caixa continua marcada', async ({ page }) => {
  await expect(palavra(page, 'até quando vale')).toHaveCSS('text-decoration-style', 'dotted');
  await page.evaluate(() => localStorage.setItem('bosco.sublinhar-palavras', 'false'));
  await page.reload();
  await expect(page.locator('[data-solta]')).toHaveText('Escolha até quando vale a troca.');
  await expect(page.locator('[data-solta]').getByRole('button')).toHaveCount(0);
  await expect(palavra(page, 'fila')).toBeVisible();
  await page.getByRole('textbox', { name: 'Campo' }).focus();
  await page.keyboard.press('Tab');
  await expect(palavra(page, 'fila')).toBeFocused();
});

test('com movimento reduzido, a caixa aparece sem transição', async ({ page }) => {
  await page.evaluate(() => {
    const animadas: string[] = [];
    Object.assign(window, { animadas });
    addEventListener('transitionrun', (e) => animadas.push(e.propertyName), true);
  });
  const animadas = () => page.evaluate(() => (window as unknown as { animadas: string[] }).animadas);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await palavra(page, 'até quando vale').click();
  await expect(caixa(page, 'até quando vale')).toBeVisible();
  await page.waitForTimeout(300); // o dobro da transição
  expect(await animadas()).toEqual([]);
  // o detector escuta: sem a preferência, a caixa anima
  await page.keyboard.press('Escape');
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await palavra(page, 'até quando vale').click();
  await expect.poll(animadas).toContain('opacity');
});

/** Prende as três da trilha, com cliques. */
async function prenderTres(page: Page) {
  for (const nome of ['até quando vale', 'fase', 'reta final']) await palavra(page, nome).click();
  await expect(page.getByRole('dialog')).toHaveCount(3);
}

test('com três caixas presas, clicar no texto da terceira mantém as três', async ({ page }) => {
  await prenderTres(page);
  await irAoTexto(page, caixa(page, 'reta final'));
  await page.mouse.down();
  await page.mouse.up();
  await page.waitForTimeout(400); // mais que a transição de fechar
  for (const nome of ['até quando vale', 'fase', 'reta final']) await aberta(palavra(page, nome), true);
});

test('com três caixas presas, clicar fora fecha todas e devolve o foco à primeira palavra', async ({ page }) => {
  await prenderTres(page);
  await page.mouse.click(1000, 300);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(palavra(page, 'até quando vale')).toBeFocused();
});

test('com caixas presas, o mouse não abre outra palavra da tela; o clique abre e fecha as de antes', async ({ page }) => {
  await prenderTres(page);
  const outra = palavra(page, 'data limite');
  await ir(page, outra);
  await page.waitForTimeout(800);
  await aberta(outra, false);
  await expect(page.getByRole('dialog')).toHaveCount(3);
  await outra.click();
  await aberta(outra, true);
  await expect(page.getByRole('dialog')).toHaveCount(1);
});

test('na mesma caixa, com uma palavra presa o mouse não abre a vizinha; o clique troca uma pela outra', async ({ page }) => {
  await palavra(page, 'Folga').click();
  const folga = caixa(page, 'Folga');
  const [fila, tempo] = [palavra(folga, 'fila'), palavra(folga, 'tempo livre planejado')];
  await tempo.click(); // a de baixo primeiro: a caixa dela não cobre a de cima
  await aberta(tempo, true);
  await ir(page, fila);
  await page.waitForTimeout(800);
  await aberta(fila, false);
  await fila.click();
  await aberta(fila, true);
  await aberta(tempo, false);
  await aberta(palavra(page, 'Folga'), true);
});

test('na mesma caixa, só com o mouse, ir à palavra vizinha abre a dela e fecha a de antes', async ({ page }) => {
  await ir(page, palavra(page, 'Folga'));
  const folga = caixa(page, 'Folga');
  const [fila, tempo] = [palavra(folga, 'fila'), palavra(folga, 'tempo livre planejado')];
  await ir(page, tempo);
  await aberta(tempo, true);
  await ir(page, fila);
  await aberta(fila, true);
  await aberta(tempo, false);
  await aberta(palavra(page, 'Folga'), true);
});

test('abrir uma palavra pelo teclado fecha a caixa que o mouse deixou aberta em outra', async ({ page }) => {
  await ir(page, palavra(page, 'até quando vale'));
  await aberta(palavra(page, 'até quando vale'), true);
  await palavra(page, 'data limite').focus();
  await page.keyboard.press('Enter');
  await aberta(palavra(page, 'data limite'), true);
  await aberta(palavra(page, 'até quando vale'), false);
});

test('abrir uma palavra com o mouse fecha a caixa que ficou aberta sem o aviso de saída', async ({ page }) => {
  const [antes, outra] = [palavra(page, 'até quando vale'), palavra(page, 'data limite')];
  await ir(page, antes);
  await aberta(antes, true);
  await outra.dispatchEvent('mouseover'); // chegou à outra, e a primeira não soube que ele saiu
  await aberta(outra, true);
  await aberta(antes, false);
});

test('depois do Esc, a caixa de fora some se o mouse não está nela, e fica se está', async ({ page }) => {
  const [fora, dentro] = [palavra(page, 'até quando vale'), palavra(page, 'fase')];
  const abrirAsDuas = async () => {
    await ir(page, fora);
    await aberta(fora, true);
    await ir(page, dentro);
    await aberta(dentro, true);
  };
  await abrirAsDuas();
  await irAoTexto(page, caixa(page, 'fase')); // o começo da caixa de dentro cobre a de fora
  await page.keyboard.press('Escape');
  await aberta(dentro, false);
  await page.waitForTimeout(700);
  await aberta(fora, true);

  await abrirAsDuas();
  const r = await caixa(page, 'fase').boundingBox();
  if (!r) throw new Error('a caixa não está na tela');
  await page.mouse.move(r.x + r.width - 20, r.y + r.height - 12, { steps: 10 }); // a ponta que passa da borda
  await page.keyboard.press('Escape');
  await aberta(fora, false);
});

test('clicar no texto de uma caixa aberta pelo mouse não perde o foco quando ela some', async ({ page }) => {
  const p = palavra(page, 'até quando vale');
  const c = caixa(page, 'até quando vale');
  await ir(page, p);
  await expect(c).toBeVisible();
  await irAoTexto(page, c);
  await page.mouse.down();
  await page.mouse.up();
  await expect(c.locator(':focus')).toHaveCount(1);
  await sair(page);
  await expect(c).toHaveCount(0);
  await expect(p).toBeFocused();
});

test('o Esc cancela a abertura que estava a caminho, e sem caixa aberta chega à página', async ({ page }) => {
  const p = palavra(page, 'até quando vale');
  await page.evaluate(() => {
    const escs: string[] = [];
    Object.assign(window, { escs });
    addEventListener('keydown', (e) => escs.push(e.key));
  });
  const escs = () => page.evaluate(() => (window as unknown as { escs: string[] }).escs);
  await pararORelogio(page);
  await ir(page, p);
  await page.clock.runFor(200);
  await page.keyboard.press('Escape');
  expect(await escs()).toEqual(['Escape']);
  await page.clock.runFor(1000);
  await aberta(p, false);

  // aberta, o mouse volta da caixa para a palavra e vem o Esc: fecha e não reabre
  await sair(page);
  await ir(page, p);
  await page.clock.runFor(600);
  await aberta(p, true);
  await page.clock.runFor(200); // a transição, que também anda por este relógio
  await irAoTexto(page, caixa(page, 'até quando vale'));
  await ir(page, p);
  await page.clock.runFor(200);
  await page.keyboard.press('Escape');
  await page.clock.runFor(1000);
  await aberta(p, false);
  expect(await escs()).toEqual(['Escape']); // este não passou da caixa
});

// Plano 11, tarefa 2: o "?" da tela. A página de exemplo mostra o painel do Calendário.
const ROTULO = 'O que dá para fazer aqui';
const DESFAZER = 'Errou? Desfazer fica embaixo, no menu.';
const SUBLINHAR = 'Sublinhar as palavras com explicação';
const interrogacao = (page: Page) => page.getByRole('button', { name: ROTULO, exact: true });
const painel = (page: Page) => caixa(page, ROTULO);

test('o "?" abre e fecha com clique, Enter e Esc, o foco vai para o painel e volta para ele', async ({ page }) => {
  const b = interrogacao(page);
  const r = await b.boundingBox();
  if (!r) throw new Error('o "?" não está na tela');
  expect(Math.min(r.width, r.height)).toBeGreaterThanOrEqual(24);

  for (const gesto of [() => b.click(), () => b.press('Enter')]) {
    await gesto();
    await aberta(b, true);
    await expect(painel(page)).toHaveAttribute('data-presa');
    // o foco vai para o texto do painel, e não para a primeira palavra nem para a caixinha
    await expect(painel(page).locator('[data-autofocus]')).toBeFocused();
    await expect(painel(page).getByRole('heading', { name: ROTULO })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(painel(page)).toHaveCount(0);
    await expect(b).toBeFocused();
  }

  // o segundo clique no "?" fecha, e não reabre
  await b.click();
  await aberta(b, true);
  await b.click();
  await aberta(b, false);
  await page.waitForTimeout(400);
  await expect(painel(page)).toHaveCount(0);
  await expect(b).toBeFocused();
});

test('o painel fecha no clique fora, que devolve o foco ao "?", menos quando o clique é num campo', async ({ page }) => {
  await interrogacao(page).click();
  await expect(painel(page)).toBeVisible();
  await page.mouse.click(1000, 300);
  await expect(painel(page)).toHaveCount(0);
  await expect(interrogacao(page)).toBeFocused();

  await interrogacao(page).click();
  await expect(painel(page)).toBeVisible();
  await page.getByRole('textbox', { name: 'Campo' }).click();
  await expect(painel(page)).toHaveCount(0);
  await expect(page.getByRole('textbox', { name: 'Campo' })).toBeFocused();

  // numa palavra da tela: o painel fecha, a dela abre presa, e o foco não volta para o "?"
  await interrogacao(page).click();
  await palavra(page, 'data limite').click();
  await expect(painel(page)).toHaveCount(0);
  await expect(caixa(page, 'data limite').locator(':focus')).toHaveCount(1);
  await expect(page.getByRole('dialog')).toHaveCount(1);
});

test('passar o mouse no "?" não o abre, e com ele aberto parar numa palavra da tela não abre nada', async ({ page }) => {
  await ir(page, interrogacao(page));
  await page.waitForTimeout(800);
  await expect(page.getByRole('dialog')).toHaveCount(0);

  await interrogacao(page).click();
  const daTela = palavra(page, 'data limite');
  await ir(page, daTela);
  await page.waitForTimeout(800);
  await aberta(daTela, false);
  await expect(page.getByRole('dialog')).toHaveCount(1);
});

test('com o painel aberto cabem mais duas caixas, e não três; o Esc volta uma por vez', async ({ page }) => {
  await interrogacao(page).click();
  const folga = palavra(painel(page), 'folga');
  await folga.click();
  const fila = palavra(caixa(page, 'folga'), 'fila');
  await fila.click();
  await expect(page.getByRole('dialog')).toHaveCount(3);
  await expect(caixa(page, 'fila')).toContainText('na ordem de estudo');
  await expect(caixa(page, 'fila').getByRole('button')).toHaveCount(0);

  await page.keyboard.press('Escape');
  await expect(fila).toBeFocused();
  await expect(page.getByRole('dialog')).toHaveCount(2);
  await page.keyboard.press('Escape');
  await expect(folga).toBeFocused();
  await expect(page.getByRole('dialog')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(interrogacao(page)).toBeFocused();
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('com o painel aberto, o mouse abre as caixas de dentro e elas não fecham o painel', async ({ page }) => {
  await interrogacao(page).click();
  await ir(page, palavra(painel(page), 'folga'));
  await ir(page, palavra(caixa(page, 'folga'), 'fila'));
  await irAoTexto(page, caixa(page, 'fila'));
  await page.waitForTimeout(500);
  await expect(page.getByRole('dialog')).toHaveCount(3);
  await sair(page);
  await expect(page.getByRole('dialog')).toHaveCount(1);
  await expect(painel(page)).toBeVisible();
});

test('o "?" pelo teclado fecha a caixa que o mouse deixou aberta, e a palavra de dentro dele abre sem fechá-lo', async ({ page }) => {
  const daTela = palavra(page, 'até quando vale');
  await ir(page, daTela);
  await aberta(daTela, true);
  await page.getByRole('textbox', { name: 'Campo' }).focus();
  await page.keyboard.press('Shift+Tab');
  await expect(interrogacao(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await aberta(daTela, false);
  await expect(page.getByRole('dialog')).toHaveCount(1);

  const folga = palavra(painel(page), 'folga');
  await folga.focus();
  await page.keyboard.press('Enter');
  await expect(caixa(page, 'folga').locator(':focus')).toHaveCount(1);
  await expect(painel(page)).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(2);
  await page.keyboard.press('Escape');
  await expect(folga).toBeFocused();
});

test('a linha do Desfazer só aparece onde há menu', async ({ page }) => {
  await interrogacao(page).click();
  await expect(painel(page)).toContainText(DESFAZER);
  await page.goto('/exemplo-dicas.html?painel=passo-4');
  await interrogacao(page).click();
  await expect(painel(page)).toContainText('Dias de estudo: marque os dias em que você estuda.');
  await expect(painel(page)).not.toContainText(DESFAZER);
});

test('desmarcar o sublinhado tira o das telas na hora, mantém o do painel e vale depois de recarregar', async ({ page }) => {
  const solta = page.locator('[data-solta]').getByRole('button');
  await interrogacao(page).click();
  const marcacao = painel(page).getByRole('checkbox', { name: SUBLINHAR });
  await expect(marcacao).toBeChecked();
  await expect(solta).toHaveCount(1);
  await marcacao.click();
  await expect(marcacao).not.toBeChecked();
  await expect(marcacao).toBeFocused(); // o painel não puxa o foco de volta
  await expect(solta).toHaveCount(0);
  await expect(palavra(painel(page), 'folga')).toHaveCSS('text-decoration-style', 'dotted');

  await page.reload();
  await expect(solta).toHaveCount(0);
  await interrogacao(page).click();
  await expect(marcacao).not.toBeChecked();
  await expect(palavra(painel(page), 'folga')).toBeVisible();
  await marcacao.click();
  await expect(solta).toHaveCount(1);
});

// Pedido do dono em 27/12: a explicação mora no "?" e nas palavras, não em frases soltas.
const SOLTOS = /reorganiza as matérias sozinho|Vale toda semana\.|você escolhe até quando vale|Quantos blocos o dia tem|A ordem da fila é|aparece nas saudações|Tudo pode ser desfeito|recalcula a previsão|Temas: em breve|Clique numa célula|As trocas que têm fim|o Bosco não enche|Clique num dia|calcula quanto tempo|ganha uma fila|quanto tempo cabe|formam a fila|já vêm marcadas|vêm sugeridos|semestres vêm prontos|A data limite é|Sem reta final:|sem assunto novo|encolhe para caber|dias que já passaram/;
const semSoltos = (page: Page) => expect(page.locator('body')).not.toContainText(SOLTOS);

test('no Calendário, no menu do dia, no do bloco e em Aplicar a troca, nenhuma frase solta explica a tela', async ({ page }) => {
  await page.goto('/exemplo-semana.html');
  const terca = page.getByRole('region', { name: 'Terça, 12 de janeiro' });
  await terca.getByRole('button', { name: /^Ter 12/ }).click();
  await expect(page.getByRole('button', { name: 'Folga', exact: true })).toBeVisible();
  await semSoltos(page);
  await page.keyboard.press('Escape');
  await terca.locator('[role="button"]:has([data-cartao])').first().click();
  await expect(page.getByText('sem nada neste bloco')).toBeVisible();
  await semSoltos(page);
  await page.goto('/exemplo.html?cena=semana-editar');
  await expect(page.getByRole('dialog')).toBeVisible();
  await semSoltos(page);
});

test('na Configuração, nenhuma frase solta explica a seção', async ({ page }) => {
  await page.goto('/exemplo-configuracao.html');
  await page.getByRole('link', { name: 'Configuração' }).click();
  for (const secao of ['Perfil', 'Plano', 'Blocos e dias', 'Grade semanal', 'Matérias e cores', 'Cursos e filas', 'Revisão', 'Histórico']) {
    const botao = page.getByRole('navigation', { name: 'Seções' }).getByRole('button', { name: secao, exact: true });
    await botao.click();
    await expect(botao).toHaveAttribute('aria-current', 'true');
    await semSoltos(page);
  }
});

for (const passo of [2, 3, 4, 5])
  test(`no passo ${passo} do assistente, que tem "?", nenhuma frase solta explica a tela`, async ({ page }) => {
    await page.goto(`/exemplo-assistente.html?passo=${passo}&nome=Fulana`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await semSoltos(page);
  });
