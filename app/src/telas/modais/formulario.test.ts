import { describe, expect, it } from 'vitest';

import { blocosValidos, podeSalvarNovo, rotuloAssuntos, tiposDeAssunto, valoresIniciais } from './formulario';

const materias = [
  { id: 1, nome: 'Física' },
  { id: 2, nome: 'Química' },
];

describe('formulário do Novo assunto', () => {
  it('começa com a matéria da linha, tipo Aula e 1 bloco', () => {
    expect(valoresIniciais(materias, 2)).toEqual({ nome: '', materia: 2, tipo: 'Aula', blocos: 1 });
  });

  it('matéria que não está na lista cai na primeira', () => {
    expect(valoresIniciais(materias, 99).materia).toBe(1);
  });

  it('os tipos são Aula, Questões, Leitura e Projeto, com Aula primeiro', () => {
    expect(tiposDeAssunto.map((t) => t.rotulo)).toEqual(['Aula', 'Questões', 'Leitura', 'Projeto']);
    expect(tiposDeAssunto.map((t) => t.valor)).toEqual(['Aula', 'Questoes', 'Leitura', 'Projeto']);
  });

  it('nome vazio ou só com espaços desabilita Salvar', () => {
    expect(podeSalvarNovo('', 1)).toBe(false);
    expect(podeSalvarNovo('   ', 1)).toBe(false);
    expect(podeSalvarNovo('Equilíbrio químico', 1)).toBe(true);
  });

  it('blocos: de 1 a 255, inteiro', () => {
    expect(blocosValidos(0)).toBe(false);
    expect(blocosValidos(1)).toBe(true);
    expect(blocosValidos(255)).toBe(true);
    expect(blocosValidos(256)).toBe(false);
    expect(blocosValidos(1.5)).toBe(false);
    expect(blocosValidos(Number.NaN)).toBe(false);
    expect(podeSalvarNovo('x', 0)).toBe(false);
  });

  it('rótulo da contagem: singular e plural', () => {
    expect(rotuloAssuntos(0)).toBe('0 assuntos');
    expect(rotuloAssuntos(1)).toBe('1 assunto');
    expect(rotuloAssuntos(44)).toBe('44 assuntos');
  });
});
