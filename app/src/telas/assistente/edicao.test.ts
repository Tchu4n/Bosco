import { describe, expect, it } from 'vitest';

import type { MateriaDoRascunho_Serialize as MateriaDoRascunho, Rascunho_Serialize } from '../../bindings';
import { acrescentarAssuntos, acrescentarBloco, acrescentarMateria, alternarDia, limparAssuntos, mudarBloco, tirarBloco } from './edicao';

const mat = (nome: string): MateriaDoRascunho => ({ nome, icone: 'atom', cor: 'materia/fis', marcada: true, modelo: null, assuntos: [] });
const base: Rascunho_Serialize = {
  versao: 1,
  modelo: 'DoZero',
  passo: 3,
  perfil: { nome: '', aniversario: null },
  nome_plano: '',
  inicio: '2027-01-04',
  limite: '2027-11-07',
  reta_final: 'Sem',
  materias: [mat('A'), mat('B')],
  blocos: [
    { nome: 'Manhã', inicio: '06:00:00', fim: '10:50:00' },
    { nome: 'Tarde', inicio: '14:00:00', fim: '18:00:00' },
  ],
  dias_ativos: [1, 2, 3],
  tempo_livre_minutos_semana: 0,
  uso_do_periodo: 'Variado',
};

describe('edição do rascunho', () => {
  it('acrescenta a matéria no fim, marcada e sem assuntos', () => {
    const r = acrescentarMateria(base, { nome: 'C', icone: 'flask', cor: 'materia/qui' });
    expect(r.materias.map((m) => m.nome)).toEqual(['A', 'B', 'C']);
    expect(r.materias[2]).toMatchObject({ marcada: true, modelo: null, assuntos: [] });
  });

  it('acrescenta assuntos sem mexer nos que já estavam, e limpa', () => {
    const r = acrescentarAssuntos(acrescentarAssuntos(base, 1, ['x']), 1, ['y', 'z']);
    expect(r.materias[1].assuntos).toEqual(['x', 'y', 'z']);
    expect(r.materias[0].assuntos).toEqual([]);
    expect(limparAssuntos(r, 1).materias[1].assuntos).toEqual([]);
  });

  it('liga e desliga o dia', () => {
    expect(alternarDia(base, 4).dias_ativos).toEqual([1, 2, 3, 4]);
    expect(alternarDia(base, 2).dias_ativos).toEqual([1, 3]);
    expect(alternarDia(base, 7).dias_ativos).toEqual([1, 2, 3, 7]);
  });

  it('tirar e mudar bloco', () => {
    expect(tirarBloco(base, 0).blocos.map((b) => b.nome)).toEqual(['Tarde']);
    expect(mudarBloco(base, 1, { nome: 'Almoço' }).blocos[1]).toMatchObject({ nome: 'Almoço', inicio: '14:00:00' });
  });

  // o cartão da Configuração usa os mesmos campos, e lá cada bloco leva a linha dele na grade
  it('o que o bloco tem a mais (a linha) acompanha o bloco', () => {
    const v = { blocos: base.blocos.map((b, i) => ({ ...b, linha: i as number | null })), dias_ativos: [1], tempo_livre_minutos_semana: 0 };
    const novo = { nome: 'Noite', inicio: '19:00:00', fim: '21:00:00', linha: null };
    const fim = mudarBloco(acrescentarBloco(tirarBloco(v, 0), novo), 0, { nome: 'Almoço' });
    expect(fim.blocos.map((b) => [b.nome, b.linha])).toEqual([['Almoço', 1], ['Noite', null]]);
  });
});
