import { expect, test } from '@playwright/test';

// DESIGN.md, Botão adesivo: "Desabilitado (50%, sem sombra)", na cor do estado normal.
test('botão adesivo desabilitado: 50%, sem sombra, mesma cor', async ({ page }) => {
  await page.goto('/exemplo.html');
  const botao = page.getByRole('button', { name: 'Mês' });
  const estilo = () =>
    botao.evaluate((e) => {
      const c = getComputedStyle(e);
      return { opacidade: c.opacity, fundo: c.backgroundColor, cor: c.color, sombra: c.boxShadow };
    });
  const normal = await estilo();

  // O mesmo que o Mantine põe no <button> com a prop `disabled`.
  await botao.evaluate((e) => {
    e.setAttribute('disabled', '');
    e.setAttribute('data-disabled', 'true');
  });
  const desabilitado = await estilo();

  expect(desabilitado.opacidade).toBe('0.5');
  expect(desabilitado.fundo).toBe(normal.fundo);
  expect(desabilitado.cor).toBe(normal.cor);
  // Fica só o contorno (sombra interna); a sombra de adesivo some.
  const externas = desabilitado.sombra.split(/,(?![^(]*\))/).filter((s) => !s.includes('inset'));
  expect(externas.every((s) => /0px 0px 0px 0px/.test(s))).toBe(true);
});
