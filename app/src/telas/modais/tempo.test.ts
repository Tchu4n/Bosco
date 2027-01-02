import { describe, expect, it } from 'vitest';

import { lerTempo } from './tempo';

describe('lerTempo', () => {
  it.each([
    ['5h12', 312],
    ['5:12', 312],
    ['5h', 300],
    ['5 h 12', 312],
    ['5h7', 307],
    ['5H12', 312],
    ['45 min', 45],
    ['45min', 45],
    ['45', 45],
    ['24h', 1440],
  ])('"%s" são %i minutos', (texto, minutos) => expect(lerTempo(texto)).toBe(minutos));

  it('vazio é sem tempo', () => {
    expect(lerTempo('')).toBeNull();
    expect(lerTempo('  ')).toBeNull();
  });

  it.each(['0', '24h01', '1441', '5h60', '4,5', 'abc', '5:', '-5'])('"%s" não vale', (texto) => expect(lerTempo(texto)).toBeUndefined());
});
