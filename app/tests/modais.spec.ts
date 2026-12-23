import { expect, test, type Page } from '@playwright/test';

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

  test('modo Hoje: Salvar chama criar_assunto uma vez e fecha', async ({ page }) => {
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
    expect(await chamadas(page)).toEqual([{ cmd: 'criar_assunto', args: { materia: 1, nome: 'Equilíbrio químico', tipo: 'Questoes', blocos: 3, agora: expect.any(String) } }]);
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

  test('conta só as linhas não vazias; Salvar chama colar_assuntos uma vez só', async ({ page }) => {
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
    const gravacoes = (await chamadas(page)).filter((c) => c.cmd === 'colar_assuntos');
    expect(gravacoes).toEqual([{ cmd: 'colar_assuntos', args: { materia: 1, texto: lista, tipo: 'Aula', blocos: 1, agora: expect.any(String) } }]);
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
    expect((await chamadas(page)).filter((c) => c.cmd === 'colar_assuntos' || c.cmd === 'criar_assunto')).toEqual([]);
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
