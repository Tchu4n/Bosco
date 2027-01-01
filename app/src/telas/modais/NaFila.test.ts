import { describe, expect, it } from 'vitest';

import { ateOLimite } from './NaFila';

describe('ateOLimite', () => {
  it('com o que entrou selecionado (texto arrastado para o campo), sai o fim do que entrou, e não o que já havia', () => {
    // "ab" já estava; "xyz" foi solto no meio e ficou selecionado
    const campo = { value: 'axyzb', selectionStart: 1, selectionEnd: 4, setSelectionRange: () => undefined } as unknown as HTMLInputElement;
    expect(ateOLimite(campo, 4)).toBe('axyb');
  });
});
