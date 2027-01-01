import { BookmarkSimpleIcon, FileTextIcon, WarningIcon } from '@phosphor-icons/react';
import { describe, expect, it } from 'vitest';

import type { LinhaDePendencia_Serialize, Repeticao } from '../bindings';
import { detalhesDaLinha, fraseDaVolta, fraseDoSino, iconeDaLinha, linhasDoPainel, opcoesDeRepetir, questoesParaRefazer } from './pendencias-do-banco';

const HOJE = '2027-01-11'; // segunda
const categorias = [{ id: 1, nome: 'Isolada', icone: 'file-text', abertas: 1, feitas_hoje: false }];
const tarefa = (vez: string, extra: Partial<LinhaDePendencia_Serialize> = {}, repete: Repeticao = 'Nao', referencia = '', desde = vez): LinhaDePendencia_Serialize => ({
  id: 1,
  lembrete: { texto: 'Lista 3', referencia, materia: null, criado: '2027-01-02', tipo: { Tarefa: { categoria: 1, desde, repete, ate: null } }, apagado: null },
  materia: null,
  vez,
  estado: 'Aberta',
  aberta_ha: 9,
  ...extra,
});

describe('fraseDoSino', () => {
  it('lembretes e questões, no singular e no plural', () => {
    expect(fraseDoSino({ lembretes: 1, questoes: 0 })).toBe('1 lembrete para hoje');
    expect(fraseDoSino({ lembretes: 0, questoes: 3 })).toBe('3 questões para hoje');
    expect(fraseDoSino({ lembretes: 2, questoes: 1 })).toBe('2 lembretes e 1 questão para hoje');
    expect(fraseDoSino({ lembretes: 0, questoes: 0 })).toBe('nada para hoje');
  });

  it('a linha das questões no painel', () => {
    expect(questoesParaRefazer(1)).toBe('1 questão para refazer');
    expect(questoesParaRefazer(3)).toBe('3 questões para refazer');
  });
});

describe('detalhesDaLinha (D19)', () => {
  const detalhes = (l: LinhaDePendencia_Serialize) => detalhesDaLinha(l, categorias, HOJE);

  it('categoria, referência, prazo e há quanto tempo está aberta', () => {
    expect(detalhes(tarefa(HOJE, {}, 'Nao', 'PDF, página 4'))).toBe('Isolada · PDF, página 4 · vence hoje · aberta há 9 dias');
    expect(detalhes(tarefa('2027-01-09', { estado: 'Venceu', aberta_ha: 1 }))).toBe('Isolada · venceu sáb 9 · aberta há 1 dia');
    expect(detalhes(tarefa('2027-01-15', { aberta_ha: 0 }))).toBe('Isolada · até sex 15 · aberta hoje');
    expect(detalhes(tarefa('2026-12-31', { estado: 'Venceu' }))).toBe('Isolada · venceu qui 31 dez 2026 · aberta há 9 dias');
  });

  it('a repetição toma o lugar da idade, e vem do primeiro dia da série', () => {
    expect(detalhes(tarefa('2027-01-15', {}, 'TodaSemana'))).toBe('Isolada · até sex 15 · toda sexta');
    expect(detalhes(tarefa('2027-01-16', {}, 'TodaSemana'))).toBe('Isolada · até sáb 16 · todo sábado');
    expect(detalhes(tarefa(HOJE, {}, 'TodoDia'))).toBe('Isolada · vence hoje · todo dia');
    expect(detalhes(tarefa('2027-02-28', {}, 'TodoMes', '', '2027-01-31'))).toBe('Isolada · até dom 28 fev · todo dia 31 do mês');
  });

  it('a questão não tem prazo', () => {
    const l = tarefa(HOJE, { aberta_ha: 3 }, 'Nao', 'PDF, página 4');
    expect(detalhes({ ...l, lembrete: { ...l.lembrete, tipo: 'Questao' } })).toBe('Questão · PDF, página 4 · aberta há 3 dias');
  });
});

describe('a questão errada de novo hoje', () => {
  const questao = (estado: 'Aberta' | 'Feita' | 'ErrouDeNovo', referencia: string) =>
    tarefa(HOJE, { estado, aberta_ha: 3, lembrete: { ...tarefa(HOJE).lembrete, tipo: 'Questao', referencia } });

  it('diz isso nos detalhes, depois da referência, para não parecer refeita', () => {
    expect(detalhesDaLinha(questao('ErrouDeNovo', ''), categorias, HOJE)).toBe('Questão · errei de novo · aberta há 3 dias');
    expect(detalhesDaLinha(questao('ErrouDeNovo', 'PDF, página 4'), categorias, HOJE)).toBe('Questão · PDF, página 4 · errei de novo · aberta há 3 dias');
    expect(detalhesDaLinha(questao('Feita', ''), categorias, HOJE)).toBe('Questão · aberta há 3 dias');
  });
});

describe('iconeDaLinha', () => {
  it('o da categoria; o marcador na questão; o triângulo no que venceu, para não depender só da cor', () => {
    expect(iconeDaLinha(tarefa(HOJE), categorias)).toBe(FileTextIcon);
    expect(iconeDaLinha(tarefa('2027-01-09', { estado: 'Venceu' }), categorias)).toBe(WarningIcon);
    expect(iconeDaLinha(tarefa(HOJE, { lembrete: { ...tarefa(HOJE).lembrete, tipo: 'Questao' } }), categorias)).toBe(BookmarkSimpleIcon);
  });
});

describe('linhasDoPainel (D18)', () => {
  const venceu = tarefa('2027-01-09', { id: 5, estado: 'Venceu' });
  const deHoje = tarefa(HOJE, { id: 2 });
  const jaFeita = tarefa(HOJE, { id: 3, estado: 'Feita' });

  it('o que já estava feito antes de abrir não aparece', () => {
    expect(linhasDoPainel([venceu, deHoje, jaFeita], []).map((l) => l.id)).toEqual([5, 2]);
  });

  it('o concluído aqui fica no lugar, com o estado da leitura', () => {
    const lidas = [{ ...venceu, estado: 'Feita' as const }, deHoje];
    expect(linhasDoPainel(lidas, [venceu]).map((l) => [l.id, l.estado])).toEqual([[5, 'Feita'], [2, 'Aberta']]);
    // desfeito por fora, volta a abrir
    expect(linhasDoPainel([venceu, deHoje], [venceu]).map((l) => [l.id, l.estado])).toEqual([[5, 'Venceu'], [2, 'Aberta']]);
  });

  it('a vez que a leitura já não traz (a meia-noite passou) continua riscada, ao lado da nova', () => {
    const nova = tarefa(HOJE, { id: 5 });
    expect(linhasDoPainel([deHoje, nova], [venceu]).map((l) => [l.id, l.vez, l.estado])).toEqual([[5, '2027-01-09', 'Feita'], [2, HOJE, 'Aberta'], [5, HOJE, 'Aberta']]);
  });
});

describe('opcoesDeRepetir: as frases da data do Prazo', () => {
  const frases = (prazo: string, dia?: number) => opcoesDeRepetir(prazo, dia).map((o) => o.label);

  it('o dia da semana e o número do mês do Prazo', () => {
    expect(frases('2027-01-08')).toEqual(['Não repete', 'Todo dia', 'Toda sexta', 'Todo dia 8 do mês']);
    expect(opcoesDeRepetir('2027-01-08').map((o) => o.value)).toEqual(['Nao', 'TodoDia', 'TodaSemana', 'TodoMes']);
    expect(frases('2027-01-09')).toContain('Todo sábado');
    expect(frases('2027-01-10')).toContain('Todo domingo');
  });

  it('a série mensal num mês curto diz o dia dela', () => {
    expect(frases('2027-02-28', 31)).toContain('Todo dia 31 do mês');
  });
});

describe('fraseDaVolta', () => {
  it('o dia, sempre com o mês, e o bloco', () => {
    expect(fraseDaVolta({ dia: '2027-01-15', bloco: 'Noite' }, '2027-01-06')).toBe('Volta na Revisão: sex 15 jan, Noite.');
    expect(fraseDaVolta({ dia: '2028-01-07', bloco: 'Tarde' }, '2027-12-29')).toBe('Volta na Revisão: sex 7 jan 2028, Tarde.');
  });

  it('sem bloco à frente (D7)', () => {
    expect(fraseDaVolta(null, '2027-01-06')).toBe('Fica em Pendências: não há bloco de Revisão daqui até o fim do plano.');
  });
});
