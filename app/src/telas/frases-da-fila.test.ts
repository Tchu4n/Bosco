import { describe, expect, it } from 'vitest';

import type { SituacaoNaFila } from '../bindings';
import { dataCurta, filaReordenada, fraseDaFalha, ONTEM, situacaoNaFila } from './frases-da-fila';

const hoje = '2027-01-11';
const frase = (situacao: SituacaoNaFila, blocos = 1) => situacaoNaFila({ situacao, blocos }, hoje);

describe('situacaoNaFila', () => {
  it('concluído, com o ano só quando não é o de hoje', () => {
    expect(frase({ Concluido: { dia: '2027-01-05' } })).toBe('concluído 5 jan');
    expect(frase({ Concluido: { dia: '2026-12-30' } })).toBe('concluído 30 dez 2026');
    expect(frase({ Concluido: { dia: '2027-09-01' } })).toBe('concluído 1º set');
  });

  it('marcado: o dia da semana e o número; o mês e o ano quando não são os de hoje', () => {
    expect(frase({ Marcado: { dia: '2027-01-26' } })).toBe('marcado para ter 26');
    expect(frase({ Marcado: { dia: '2027-01-16' } })).toBe('marcado para sáb 16');
    expect(frase({ Marcado: { dia: '2027-02-06' } })).toBe('marcado para sáb 6 fev');
    expect(frase({ Marcado: { dia: '2028-01-01' } })).toBe('marcado para sáb 1º jan 2028');
  });

  it('atual, próximo, em parte e na espera, no singular e no plural', () => {
    expect(frase({ Atual: { faltam: 1 } })).toBe('atual · 1 bloco');
    expect(frase({ Proximo: { faltam: 1 } })).toBe('próximo · 1 bloco');
    expect(frase({ Proximo: { faltam: 3 } }, 3)).toBe('próximo · 3 blocos');
    expect(frase({ EmParte: { feitos: 1 } }, 3)).toBe('1 de 3 blocos feitos');
    expect(frase('Espera', 2)).toBe('2 blocos');
    expect(frase('Espera', 1)).toBe('1 bloco');
  });
});

describe('dataCurta', () => {
  it('"4 jan" e, no primeiro dia do mês, "1º set"', () => {
    expect(dataCurta('2027-01-04', hoje)).toBe('4 jan');
    expect(dataCurta('2027-09-01', hoje)).toBe('1º set');
    expect(dataCurta('2027-09-11', hoje)).toBe('11 set');
  });
});

describe('fraseDaFalha', () => {
  it('o lote vazio não é falha', () => expect(fraseDaFalha('lote_vazio')).toBeUndefined());
  it('cada código da fila tem a sua frase', () => {
    expect(fraseDaFalha('ontem_sem_resposta')).toBe(ONTEM);
    expect(fraseDaFalha('assunto_com_parte_feita')).toBe('Já tem parte feita. Para encerrar, diminua os blocos.');
    expect(fraseDaFalha('blocos_abaixo_do_feito')).toBe('Não dá para ter menos blocos do que os já feitos.');
    expect(fraseDaFalha('nao_desfaz')).toBe('Essa mudança não pode mais ser desfeita sozinha: confira o Histórico.');
  });
  it('e os da rotina também', () => {
    expect(fraseDaFalha('ultima_materia')).toBe('O plano precisa de pelo menos uma matéria.');
    expect(fraseDaFalha('nome_de_atividade_invalido')).toBe('O nome da atividade precisa ter de 1 a 24 caracteres.');
    expect(fraseDaFalha('dia_nao_trocavel')).toBe('Esse dia não é mais de estudo.');
    expect(fraseDaFalha('bloco_inexistente')).toBe('Esse bloco não existe mais.');
  });
  it('o que não é código conhecido pede outra tentativa', () => {
    expect(fraseDaFalha('database is locked')).toBe('Não deu para gravar. Tente de novo.');
    expect(fraseDaFalha('toString')).toBe('Não deu para gravar. Tente de novo.'); // nome que todo objeto herda
  });
});

it('o aviso de quem reordenou diz a matéria', () => expect(filaReordenada('Química')).toBe('Fila de Química reordenada'));

it('cada recusa das janelas dos simulados tem a sua frase (plano 14)', () => {
  const codigos = ['simulado_mudou', 'categoria_de_simulado_mudou', 'nome_de_categoria_de_simulado_invalido', 'nome_de_categoria_de_simulado_repetido', 'areas_invalidas', 'area_em_uso', 'questoes_invalidas', 'meta_invalida', 'prova_invalida', 'data_do_simulado_invalida', 'acertos_invalidos', 'tempo_invalido'];
  for (const codigo of codigos) expect(fraseDaFalha(codigo), codigo).not.toBe(fraseDaFalha('outro_qualquer'));
});
