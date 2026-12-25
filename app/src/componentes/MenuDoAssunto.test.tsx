import { Menu } from '@mantine/core';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { MenuDoAssunto } from './MenuDoAssunto';

// Sem jsdom: o menu é uma função pura; o teste desce pela árvore, como em MenuDoDia.test.tsx.
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const abertos = [3, 4, 5, 6];
const montar = (assunto: number) => {
  const aoMover = vi.fn();
  const arvore = MenuDoAssunto({ assunto, nome: 'Estequiometria', abertos, alca: {} as HTMLElement, aberto: true, aoFechar: vi.fn(), aoMover });
  return { aoMover, itens: achar(arvore, (e) => e.type === Menu.Item) };
};

describe('MenuDoAssunto', () => {
  it('o menu manda o lugar entre os abertos', () => {
    const { itens, aoMover } = montar(5);
    expect(itens.map((i) => i.props.children)).toEqual(['Uma acima', 'Uma abaixo', 'Para o começo', 'Para o fim']);
    expect(itens.map((i) => i.props.disabled)).toEqual([false, false, false, false]);
    itens.forEach((i) => (i.props.onClick as () => void)());
    expect(aoMover.mock.calls).toEqual([
      [5, { DepoisDe: 3 }],
      [5, { DepoisDe: 6 }],
      [5, 'Comeco'],
      [5, 'Fim'],
    ]);
  });

  it('a segunda sobe para o começo', () => {
    const { itens, aoMover } = montar(4);
    (itens[0].props.onClick as () => void)();
    expect(aoMover).toHaveBeenCalledWith(4, 'Comeco');
  });

  it('nas pontas, o que não muda nada fica desabilitado', () => {
    expect(montar(3).itens.map((i) => i.props.disabled)).toEqual([true, false, true, false]);
    expect(montar(6).itens.map((i) => i.props.disabled)).toEqual([false, true, false, true]);
  });
});
