import { describe, expect, it } from 'vitest';

import { nomeDaLinha, textoDoTempo } from './simulados-do-banco';

describe('as frases de Simulados', () => {
  it('o tempo como nas outras telas', () => {
    expect([45, 60, 312].map(textoDoTempo)).toEqual(['45 min', '1h00', '5h12']);
  });

  it('a partir da segunda, a linha diz a vez', () => {
    expect(nomeDaLinha('ENEM 2012 Regular', 1)).toBe('ENEM 2012 Regular');
    expect(nomeDaLinha('ENEM 2012 Regular', 2)).toBe('ENEM 2012 Regular · 2ª vez');
  });
});
