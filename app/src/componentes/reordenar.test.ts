import { describe, expect, it } from 'vitest';

import { lugarEm } from './reordenar';

describe('lugarEm', () => {
  const abertos = [3, 4, 5, 6, 7];

  it('antes do primeiro aberto é o começo; o resto é depois do vizinho de cima', () => {
    expect(lugarEm(abertos, 7, 0)).toBe('Comeco');
    expect(lugarEm(abertos, 7, 3)).toEqual({ DepoisDe: 5 });
    expect(lugarEm(abertos, 3, 5)).toEqual({ DepoisDe: 7 });
  });

  it('o próprio lugar, por cima ou por baixo, não é mudança', () => {
    expect(lugarEm(abertos, 5, 2)).toBeUndefined();
    expect(lugarEm(abertos, 5, 3)).toBeUndefined();
    expect(lugarEm(abertos, 3, 0)).toBeUndefined();
    expect(lugarEm(abertos, 7, 5)).toBeUndefined();
  });
});
