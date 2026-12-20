import { describe, expect, it } from 'vitest';

import { acaoDoAtalho } from './atalhos';

const tecla = (key: string, extra: Record<string, unknown> = {}) => ({ key, ctrlKey: true, metaKey: false, shiftKey: false, emCampo: false, ...extra });

describe('acaoDoAtalho', () => {
  it('Ctrl+Z desfaz e Ctrl+Shift+Z refaz', () => {
    expect(acaoDoAtalho(tecla('z'))).toBe('desfazer');
    expect(acaoDoAtalho(tecla('Z', { shiftKey: true }))).toBe('refazer');
  });
  it('Cmd também vale; sem Ctrl ou Cmd, nada', () => {
    expect(acaoDoAtalho(tecla('z', { ctrlKey: false, metaKey: true }))).toBe('desfazer');
    expect(acaoDoAtalho(tecla('z', { ctrlKey: false }))).toBeUndefined();
    expect(acaoDoAtalho(tecla('y'))).toBeUndefined();
  });
  it('dentro de um campo de texto não dispara (o campo tem o desfazer dele)', () => {
    expect(acaoDoAtalho(tecla('z', { emCampo: true }))).toBeUndefined();
  });
});
