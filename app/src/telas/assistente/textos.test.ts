import { describe, expect, it } from 'vitest';

import type { FimDoPlano_Serialize } from '../../bindings';
import { frasesDoFim, mensagemDoErro, passoDoErro } from './textos';

describe('mensagens de erro', () => {
  it('traduz cada código fixo para uma frase', () => {
    expect(mensagemDoErro('sem_materia')).toBe('Escolha pelo menos uma matéria.');
    expect(mensagemDoErro('limite_antes_do_inicio')).toBe('A data limite precisa ser depois do início.');
    expect(mensagemDoErro('limite_longe_demais')).toBe('A data limite pode ir até 31 de dezembro de 2150.');
    expect(mensagemDoErro('nome_de_materia_invalido')).toBe('O nome da matéria precisa ter de 1 a 24 caracteres.');
  });

  it('código desconhecido vira uma frase genérica, sem mostrar o código', () => {
    // os códigos que os comandos do assistente devolvem (`Erro::tipo`), que antes caíam na frase padrão
    expect(mensagemDoErro('ja_tem_plano')).toBe('Já existe um plano criado.');
    expect(mensagemDoErro('io')).toBe('Não deu para guardar suas respostas neste computador.');
    expect(mensagemDoErro('algo_novo')).toBe('Não deu para conferir esta etapa.');
  });
});

describe('passo de cada erro', () => {
  it('leva o Ajustar do Resumo ao passo certo', () => {
    expect(passoDoErro('nome_longo')).toBe(1);
    expect(passoDoErro('aniversario_invalido')).toBe(1);
    expect(passoDoErro('sem_data_limite')).toBe(2);
    expect(passoDoErro('limite_antes_do_inicio')).toBe(2);
    expect(passoDoErro('limite_longe_demais')).toBe(2);
    expect(passoDoErro('sem_materia')).toBe(3);
    expect(passoDoErro('nome_de_materia_repetido')).toBe(3);
    expect(passoDoErro('blocos_sobrepostos')).toBe(4);
    expect(passoDoErro('sem_dia')).toBe(4);
    expect(passoDoErro('algo_novo')).toBeUndefined();
  });
});

describe('aviso de que não cabe', () => {
  const fim = (mais: Partial<FimDoPlano_Serialize>): FimDoPlano_Serialize => ({ evento: 'RetaFinal', ultimo_dia: '2027-09-04', termina: null, dias: 0, passam: [], nao_terminam: [], ...mais });
  const plano = { modelo: 'Enem' as const, inicio: '2027-01-04', limite: '2027-11-07' };
  const CONSELHO = 'Divida os blocos ou diminua o tempo livre.';
  const TROCAR = 'Se ainda faltar, depois do Começar troque um bloco em Configuração > Grade semanal.';

  it('um, dois e três nomes que passam, com a concordância', () => {
    expect(frasesDoFim(fim({ passam: ['Física'] }), plano)).toEqual(['Física passa de 4 de setembro, véspera da reta final.', CONSELHO]);
    expect(frasesDoFim(fim({ passam: ['Física', 'Química'] }), plano)).toEqual(['Física e Química passam de 4 de setembro, véspera da reta final.', CONSELHO]);
    expect(frasesDoFim(fim({ passam: ['Física', 'Química', 'Biologia'] }), plano)[0]).toBe('Física, Química e Biologia passam de 4 de setembro, véspera da reta final.');
  });

  it('quem não termina ganha o conselho da grade semanal', () => {
    expect(frasesDoFim(fim({ nao_terminam: ['Humanas'] }), plano)).toEqual(['Humanas não termina: faltam blocos na grade.', `${CONSELHO} ${TROCAR}`]);
    expect(frasesDoFim(fim({ nao_terminam: ['Biologia', 'Humanas'] }), plano)[0]).toBe('Biologia e Humanas não terminam: faltam blocos na grade.');
  });

  it('do zero, mais dias também resolvem; no ENEM não, porque o domingo fica livre na grade', () => {
    expect(frasesDoFim(fim({ passam: ['Física'] }), { ...plano, modelo: 'DoZero' })[1]).toBe('Divida os blocos, estude em mais dias ou diminua o tempo livre.');
  });

  it('os dois tipos juntos: uma frase cada e um conselho só', () => {
    expect(frasesDoFim(fim({ passam: ['Física'], nao_terminam: ['Humanas'] }), plano)).toEqual([
      'Física passa de 4 de setembro, véspera da reta final.',
      'Humanas não termina: faltam blocos na grade.',
      `${CONSELHO} ${TROCAR}`,
    ]);
  });

  it('sem reta final, a data é a limite', () => {
    expect(frasesDoFim(fim({ evento: 'DataLimite', ultimo_dia: '2027-11-07', passam: ['Física'] }), plano)[0]).toBe('Física passa de 7 de novembro, a data limite.');
  });

  it('plano que atravessa o ano leva o ano na data; o dia 1 é 1º', () => {
    const doisAnos = { ...plano, inicio: '2026-08-03', limite: '2027-11-07' };
    expect(frasesDoFim(fim({ ultimo_dia: '2027-09-01', passam: ['Física'] }), doisAnos)[0]).toBe('Física passa de 1º de setembro de 2027, véspera da reta final.');
  });

  it('nada a avisar: sem fim, ou com as duas listas vazias', () => {
    expect(frasesDoFim(null, plano)).toEqual([]);
    expect(frasesDoFim(undefined, plano)).toEqual([]);
    expect(frasesDoFim(fim({}), plano)).toEqual([]);
  });
});
