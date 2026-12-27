import { describe, expect, it } from 'vitest';

import type { Previa_Serialize, Rascunho_Serialize } from '../../bindings';
import { resumoDosBlocos, resumoDaSemana, resumoDasFases, rotuloDias } from './itens-do-resumo';

const blocos = [
  { nome: 'Manhã', inicio: '06:00:00', fim: '10:50:00' },
  { nome: 'Tarde', inicio: '14:00:00', fim: '18:00:00' },
];
const m = (nome: string) => ({ nome, icone: 'atom', cor: 'materia/fis', marcada: true, modelo: null, assuntos: [] });
const previa: Previa_Serialize = {
  escolhe_uso: false,
  saudacao: 'Bom dia',
  fases: [
    { nome: '1º semestre', inicio: '2027-01-04', fim: '2027-06-30', tipo: 'Conteudo', grade: null },
    { nome: 'Reta final', inicio: '2027-09-01', fim: '2027-11-07', tipo: 'SoSimulados', grade: null },
  ],
  materias: [m('Matemática'), m('Física'), m('Química')],
  semana: [
    { dia_semana: 1, bloco: 0, conteudo: { Materia: 1 } },
    { dia_semana: 2, bloco: 0, conteudo: { Materia: 1 } },
    { dia_semana: 1, bloco: 1, conteudo: { Materia: 2 } },
    { dia_semana: 2, bloco: 1, conteudo: { Materia: 3 } },
    { dia_semana: 3, bloco: 1, conteudo: 'Revisao' },
    { dia_semana: 6, bloco: 0, conteudo: 'Simulado' },
  ],
  assuntos_por_materia: [],
  meses: 10,
  plano_longo: true,
  semanas_da_reta_final: 9,
  fim: null,
};

describe('textos do Resumo', () => {
  it('a semana lista as matérias de cada bloco, na ordem, sem repetir', () => {
    expect(resumoDaSemana(previa, blocos)).toBe('Manhã: Matemática; Tarde: Física e Química; com revisão e simulado');
  });

  it('as fases, com a de só simulados explicada', () => {
    expect(resumoDasFases(previa)).toBe('1º semestre e Reta final (só simulados, desde 1 set)');
    expect(resumoDasFases({ ...previa, fases: [] })).toBe('ainda sem datas válidas');
  });

  it('os blocos, os dias e o tempo livre', () => {
    const r = { blocos, dias_ativos: [1, 2, 3, 4, 5, 6], tempo_livre_minutos_semana: 240 } as Rascunho_Serialize;
    expect(resumoDosBlocos(r)).toBe('Manhã 06:00–10:50 · Tarde 14:00–18:00 · seg a sáb · 4 h livres por semana');
    expect(resumoDosBlocos({ ...r, tempo_livre_minutos_semana: 0 })).toBe('Manhã 06:00–10:50 · Tarde 14:00–18:00 · seg a sáb');
    expect(resumoDosBlocos({ ...r, tempo_livre_minutos_semana: 90 })).toContain('1,5 h livres');
  });

  it('dias seguidos viram "a", os outros ficam em lista', () => {
    expect(rotuloDias([1, 2, 3])).toBe('seg a qua');
    expect(rotuloDias([1, 3, 5])).toBe('seg, qua e sex');
    expect(rotuloDias([2])).toBe('ter');
    expect(rotuloDias([])).toBe('nenhum dia');
  });
});
