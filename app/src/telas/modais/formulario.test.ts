import { describe, expect, it } from 'vitest';

import type { LinhaDaFila } from '../../bindings';
import { blocosValidos, lugarAtual, opcoesDeLugar, paraLugar, podeSalvarNovo, rotuloAssuntos, tiposDeAssunto, valoresIniciais } from './formulario';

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

const linha = (assunto: number, nome: string, situacao: LinhaDaFila['situacao'] = 'Espera'): LinhaDaFila => ({ assunto, nome, tipo: 'Aula', blocos: 1, situacao, minimo_de_blocos: 1, solto: true });
const fila = [linha(1, 'Mol', { Concluido: { dia: '2027-01-05' } }), linha(2, 'Gases', { Proximo: { faltam: 1 } }), linha(3, 'Soluções'), linha(4, 'Estequiometria')];

describe('onde entra na fila', () => {
  it('No fim, No começo e "Depois de" para cada aberto, menos o próprio', () => {
    expect(opcoesDeLugar(fila, 3).map((o) => o.label)).toEqual(['No fim', 'No começo', 'Depois de Gases', 'Depois de Estequiometria']);
    expect(opcoesDeLugar([]).map((o) => o.value)).toEqual(['fim', 'comeco']);
  });

  it('o lugar de agora entre os abertos; concluído não tem lugar', () => {
    expect(lugarAtual(fila, 2)).toBe('comeco');
    expect(lugarAtual(fila, 3)).toBe('2');
    expect(lugarAtual(fila, 4)).toBe('fim');
    expect(lugarAtual(fila, 1)).toBeNull();
  });

  it('o valor da caixa vira o Lugar do núcleo', () => {
    expect([paraLugar('fim'), paraLugar('comeco'), paraLugar('7')]).toEqual(['Fim', 'Comeco', { DepoisDe: 7 }]);
  });
});
