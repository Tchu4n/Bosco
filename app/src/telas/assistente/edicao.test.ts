import { describe, expect, it } from 'vitest';

import type { MateriaDoRascunho, Rascunho_Serialize } from '../../bindings';
import { acrescentarAssuntos, acrescentarMateria, alternarDia, blocoNovo, limparAssuntos, mudarBloco, sugerirMateria, tirarBloco, trocarReta } from './edicao';

const mat = (nome: string): MateriaDoRascunho => ({ nome, icone: 'atom', cor: 'materia/fis', marcada: true, assuntos: [] });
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
};

describe('edição do rascunho', () => {
  it('sugere cor e ícone pela posição, sem repetir enquanto há opção', () => {
    const a = sugerirMateria(base);
    expect(a.cor).toBe('materia/qui');
    expect(sugerirMateria({ ...base, materias: [] }).cor).toBe('materia/mat');
  });

  it('acrescenta a matéria no fim, marcada e sem assuntos', () => {
    const r = acrescentarMateria(base, { nome: 'C', icone: 'flask', cor: 'materia/qui' });
    expect(r.materias.map((m) => m.nome)).toEqual(['A', 'B', 'C']);
    expect(r.materias[2]).toMatchObject({ marcada: true, assuntos: [] });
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

  it('bloco novo começa onde o último termina; tirar e mudar bloco', () => {
    expect(blocoNovo(base).blocos[2]).toEqual({ nome: 'Bloco 3', inicio: '18:00:00', fim: '19:00:00' });
    expect(tirarBloco(base, 0).blocos.map((b) => b.nome)).toEqual(['Tarde']);
    expect(mudarBloco(base, 1, { nome: 'Almoço' }).blocos[1]).toMatchObject({ nome: 'Almoço', inicio: '14:00:00' });
  });

  it('reta final: Personalizada abre 9 semanas antes da data limite; trocar de volta guarda só o tipo', () => {
    expect(trocarReta(base, 'Personalizada').reta_final).toEqual({ Personalizada: '2027-09-05' });
    expect(trocarReta(base, 'Padrao').reta_final).toBe('Padrao');
    expect(trocarReta({ ...base, limite: null }, 'Personalizada').reta_final).toEqual({ Personalizada: '2027-01-04' });
  });
});
