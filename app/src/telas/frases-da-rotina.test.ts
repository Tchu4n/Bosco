import { describe, expect, it } from 'vitest';

import { continuaNoCalendario, fraseDoQueSai, planoTermina, valeDesde } from './frases-da-rotina';

describe('fraseDoQueSai', () => {
  it('diz o que sai e o que fica', () => {
    expect(fraseDoQueSai({ assuntos: 12, blocos: 3, feitas: 5 })).toBe('12 assuntos saem da fila e 3 blocos por semana ficam livres. As 5 tarefas que você já fez continuam guardadas.');
    expect(fraseDoQueSai({ assuntos: 1, blocos: 1, feitas: 1 })).toBe('1 assunto sai da fila e 1 bloco por semana fica livre. A tarefa que você já fez continua guardada.');
  });

  it('sem nada feito, não fala das tarefas; o que é zero vira "nenhum"', () => {
    expect(fraseDoQueSai({ assuntos: 0, blocos: 0, feitas: 0 })).toBe('Nenhum assunto sai da fila e nenhum bloco por semana fica livre.');
  });
});

describe('a confirmação da grade', () => {
  it('diz desde quando vale, com o ano quando é outro', () => {
    expect(valeDesde('2026-12-29', '2026-12-24')).toBe('Vale toda semana, a partir de ter 29 dez.');
    expect(valeDesde('2027-01-02', '2026-12-24')).toBe('Vale toda semana, a partir de sáb 2 jan 2027.');
  });

  it('avisa a troca com fim que continua', () => {
    const t = { conteudo: { Materia: 4 }, materia: 'Biologia', desde: '2027-01-05' };
    expect(continuaNoCalendario({ ...t, ate: { Dia: '2027-01-05' } }, '2027-01-04')).toBe('Em ter 5 jan continua Biologia, como você trocou no Calendário.');
    expect(continuaNoCalendario({ ...t, ate: { FimDaFase: { inicio: '2027-01-04', fim: '2027-06-30' } } }, '2027-01-04')).toBe('Até 30 jun continua Biologia, como você trocou no Calendário.');
    expect(continuaNoCalendario({ conteudo: 'Livre', materia: null, desde: '2027-01-05', ate: { Dia: '2027-01-05' } }, '2027-01-04')).toBe('Em ter 5 jan continua Livre, como você trocou no Calendário.');
  });

  const efeito = { materia: 3, nome: 'Química', antes: '2027-08-12', termina: '2027-08-19', vazia: false, evento: 'RetaFinal' as const, vermelho: false };

  it('diz a data do plano antes e depois, só quando muda', () => {
    const e = { efeitos: [efeito], termina_antes: '2027-08-12', termina: '2027-08-19' };
    expect(planoTermina(e, '2027-01-04')).toBe('O plano termina em 19 ago, em vez de 12 ago.');
    expect(planoTermina({ ...e, termina: '2027-08-12' }, '2027-01-04')).toBeUndefined();
    expect(planoTermina({ ...e, termina: null }, '2027-01-04')).toBeUndefined();
  });

  it('com uma matéria que deixa de terminar, não diz que o plano termina', () => {
    const e = { efeitos: [{ ...efeito, termina: null }], termina_antes: '2027-08-19', termina: '2027-08-12' };
    expect(planoTermina(e, '2027-01-04')).toBeUndefined();
  });
});
