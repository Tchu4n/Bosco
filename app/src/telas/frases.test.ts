import { describe, expect, it } from 'vitest';

import { fraseDoDia, frases } from './frases';

describe('fraseDoDia', () => {
  it('devolve a mesma frase o dia todo e outra no dia seguinte', () => {
    expect(fraseDoDia('2027-01-11')).toEqual(fraseDoDia('2027-01-11'));
    expect(fraseDoDia('2027-01-12')).not.toEqual(fraseDoDia('2027-01-11'));
  });

  it('percorre a lista toda e vira na virada do ano', () => {
    const dias = Array.from({ length: frases.length }, (_, i) => fraseDoDia(`2027-01-${String(i + 1).padStart(2, '0')}`));
    expect(new Set(dias.map((f) => f.texto)).size).toBe(frases.length);
    expect(fraseDoDia('2027-01-01')).not.toEqual(fraseDoDia('2026-12-31'));
  });
});
