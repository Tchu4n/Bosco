import { describe, expect, it } from 'vitest';

import { afastarRotulos, textoDoPonto } from './rotulos-do-grafico';

/** Nenhum par a menos de `minimo`, e nenhum fora de 0 a `limite`. */
function conferir(alturas: number[], minimo: number, limite: number) {
  const saida = afastarRotulos(alturas, minimo, limite);
  expect(saida).toHaveLength(alturas.length);
  const ordem = [...saida].sort((a, b) => a - b);
  ordem.slice(1).forEach((y, i) => expect(y - ordem[i]).toBeGreaterThanOrEqual(minimo - 1e-9));
  expect(Math.min(...saida)).toBeGreaterThanOrEqual(0);
  expect(Math.max(...saida)).toBeLessThanOrEqual(limite + 1e-9);
  return saida;
}

describe('afastarRotulos', () => {
  it('quatro iguais, em 0 e no limite', () => {
    for (const y of [100, 0, 240]) conferir([y, y, y, y], 18, 240);
  });

  it('dez juntos, e um só', () => {
    conferir([120, 121, 119, 120, 122, 118, 120, 120, 121, 119], 18, 240);
    expect(conferir([7], 18, 240)).toEqual([7]);
    expect(afastarRotulos([], 18, 240)).toEqual([]);
  });

  it('já separados ficam onde estão, na ordem da entrada', () => {
    expect(conferir([200, 0, 100, 240], 18, 240)).toEqual([200, 0, 100, 240]);
  });

  it('a saída segue a ordem da entrada, e não troca quem está em cima', () => {
    expect(conferir([101, 100, 10], 18, 240)).toEqual([118, 100, 10]);
  });

  it('se não cabem todos com a folga, divide a altura por igual', () => {
    expect(afastarRotulos([5, 5, 5], 18, 20)).toEqual([0, 10, 20]);
  });
});

describe('textoDoPonto', () => {
  const ponto = { posicao: 0, prova: 'ENEM 2011 Regular', vez: 1, placar: { certas: 20, questoes: 25, por_cento: 80 } };

  it('diz a prova, a área, os acertos e a porcentagem do núcleo', () => {
    expect(textoDoPonto(ponto, 'Matemática')).toBe('ENEM 2011 Regular · Matemática: 20 de 25 (80%)');
    expect(textoDoPonto({ ...ponto, vez: 2 }, 'Acertos')).toBe('ENEM 2011 Regular · 2ª vez · Acertos: 20 de 25 (80%)');
  });
});
