import { PersonSimpleRunIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it } from 'vitest';

import type { DadosTarefa } from '../telas/tipos';
import { Tarefa } from './Tarefa';

// Sem jsdom (nenhuma dependência nova): o componente é função pura; o teste desce pela árvore.
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const texto = (no: ReactNode): string =>
  Array.isArray(no) ? no.map((n) => texto(n as ReactNode)).join('') : isValidElement<{ children?: ReactNode }>(no) ? texto(no.props.children) : typeof no === 'string' || typeof no === 'number' ? String(no) : '';

const base: DadosTarefa = { titulo: 'Cálculo mental', detalhe: 'Arrastada de Manhã · 4h50', materia: { nome: 'Matemática', cor: 'var(--materia-mat)', corTexto: 'var(--materia-mat-texto)', Icone: PersonSimpleRunIcon }, duracao: '', estado: 'atrasada' };

describe('Tarefa', () => {
  it('a Atrasada tem o contorno laranja (estado), o selo do bonequinho correndo e a linha "Arrastada de..."', () => {
    const arvore = Tarefa(base);
    expect(arvore.props['data-estado']).toBe('atrasada');
    expect(achar(arvore, (e) => e.props.Icone === PersonSimpleRunIcon && e.props.cor === 'var(--atrasada-selo)')).toHaveLength(1);
    expect(texto(arvore)).toContain('Arrastada de Manhã · 4h50');
  });

  it('a pendente não tem o selo do bonequinho', () => {
    const arvore = Tarefa({ ...base, estado: 'pendente', materia: { ...base.materia, Icone: base.materia.Icone } });
    expect(achar(arvore, (e) => e.props.cor === 'var(--atrasada-selo)')).toHaveLength(0);
  });

  it('a Atual mostra "ATUAL · 0:05 de 2h30"', () => {
    const t = texto(Tarefa({ ...base, estado: 'atual', cronometro: '0:05 de 2h30' }));
    expect(t).toContain('ATUAL');
    expect(t).toContain('0:05 de 2h30');
  });
});
