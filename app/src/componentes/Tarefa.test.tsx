import { Badge, Checkbox } from '@mantine/core';
import { PersonSimpleRunIcon, TimerIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { DadosTarefa } from '../telas/tipos';
import { BotaoRedondo } from './BotaoRedondo';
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

const base: DadosTarefa = { titulo: 'Cálculo mental', detalhe: 'Atrasada de Manhã · 4h50', materia: { nome: 'Matemática', cor: 'var(--materia-mat)', corTexto: 'var(--materia-mat-texto)', Icone: PersonSimpleRunIcon }, duracao: '', estado: 'atrasada' };

describe('Tarefa', () => {
  it('a Atrasada tem o contorno laranja (estado), o selo do bonequinho correndo e a linha "Atrasada de..."', () => {
    const arvore = Tarefa(base);
    expect(arvore.props['data-estado']).toBe('atrasada');
    expect(achar(arvore, (e) => e.props.Icone === PersonSimpleRunIcon && e.props.cor === 'var(--atrasada-selo)')).toHaveLength(1);
    expect(texto(arvore)).toContain('Atrasada de Manhã · 4h50');
  });

  it('a pendente não tem o selo do bonequinho', () => {
    const arvore = Tarefa({ ...base, estado: 'pendente' });
    expect(achar(arvore, (e) => e.props.cor === 'var(--atrasada-selo)')).toHaveLength(0);
  });

  it('a atividade fixa (sem matéria) tem o cronômetro no lugar da pílula, e a caixa se chama "Treino, atividade fixa"', () => {
    const arvore = Tarefa({ titulo: 'Treino', detalhe: 'Atividade fixa', duracao: '2h00', estado: 'pendente' });
    expect(achar(arvore, (e) => e.type === Checkbox)[0].props['aria-label']).toBe('Treino, atividade fixa');
    expect(achar(arvore, (e) => e.props.Icone === TimerIcon)).toHaveLength(1);
    expect(achar(arvore, (e) => e.type === Badge)).toHaveLength(0);
    expect(texto(arvore)).toContain('2h00');
  });

  it('tem o botão "Anotar questão errada em <assunto>", também na concluída; a atividade fixa não', () => {
    const aoClicar = vi.fn();
    const botoes = (t: DadosTarefa) => achar(Tarefa(t), (e) => e.type === BotaoRedondo);
    for (const estado of ['pendente', 'atual', 'feita', 'atrasada'] as const) {
      const [botao] = botoes({ ...base, estado, anotar: { assunto: 'Cálculo mental', aoClicar } });
      expect(botao.props.rotulo).toBe('Anotar questão errada em Cálculo mental');
      expect(botao.props.aoClicar).toBe(aoClicar);
    }
    expect(botoes(base)).toHaveLength(0);
    expect(botoes({ titulo: 'Treino', detalhe: 'Atividade fixa', duracao: '2h00', estado: 'pendente', anotar: { assunto: 'Treino', aoClicar } })).toHaveLength(0);
  });

  it('a Atual mostra "ATUAL · 0:05 de 2h30"', () => {
    const t = texto(Tarefa({ ...base, estado: 'atual', cronometro: '0:05 de 2h30' }));
    expect(t).toContain('ATUAL');
    expect(t).toContain('0:05 de 2h30');
  });
});
