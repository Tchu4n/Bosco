import { Modal } from '@mantine/core';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { DiaCompleto } from './DiaCompleto';

// Sem jsdom: o componente é função pura; o teste desce pela árvore (inclusive pelo `title`).
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.title as ReactNode, aceita, achados);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const texto = (no: ReactNode): string =>
  Array.isArray(no)
    ? no.map((n) => texto(n as ReactNode)).join('')
    : isValidElement<{ children?: ReactNode; title?: ReactNode }>(no)
      ? texto(no.props.title) + texto(no.props.children)
      : typeof no === 'string' || typeof no === 'number'
        ? String(no)
        : '';

const props = { aberto: true, nome: 'Fulana', frase: { texto: 'Nada na vida deve ser temido, somente compreendido.', autor: 'Marie Curie' }, dia: 'Segunda, 11 de janeiro' };

describe('DiaCompleto', () => {
  it('diz "Dia completo!", o nome, a frase do dia e que o dia ficou dourado', () => {
    const t = texto(DiaCompleto({ ...props, aoFechar: vi.fn() }));
    expect(t).toContain('Dia completo!');
    expect(t).toContain('Parabéns, Fulana. Você fez tudo o que estava planejado para hoje.');
    expect(t).toContain('Nada na vida deve ser temido, somente compreendido.');
    expect(t).toContain('Marie Curie');
    expect(t).toContain('Segunda, 11 de janeiro ficou dourado no calendário.');
  });

  it('sem nome, parabeniza sem nome', () => {
    expect(texto(DiaCompleto({ ...props, nome: '', aoFechar: vi.fn() }))).toContain('Parabéns. Você fez tudo');
  });

  it('Fechar e Esc fecham; o foco volta para quem abriu (Modal do Mantine)', () => {
    const aoFechar = vi.fn();
    const arvore = DiaCompleto({ ...props, aoFechar });
    const [modal] = achar(arvore, (e) => e.type === Modal);
    expect(modal.props.opened).toBe(true);
    expect(modal.props.onClose).toBe(aoFechar); // o Esc e o clique fora chamam onClose
    expect(modal.props.closeOnEscape).not.toBe(false);
    expect(modal.props.returnFocus).not.toBe(false);
    const [fechar] = achar(arvore, (e) => typeof e.props.onClick === 'function' && texto(e) === 'Fechar');
    (fechar.props.onClick as () => void)();
    expect(aoFechar).toHaveBeenCalledOnce();
  });
});
