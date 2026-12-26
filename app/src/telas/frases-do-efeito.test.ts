import { describe, expect, it } from 'vitest';

import type { EfeitoNaFila_Serialize } from '../bindings';
import { frasesDaFila, recusaDaFila } from './frases-do-efeito';

const hoje = '2026-12-24';
const efeito = (e: Partial<EfeitoNaFila_Serialize>): EfeitoNaFila_Serialize => ({ materia: 1, nome: 'Química', antes: '2027-08-25', termina: '2027-09-01', vazia: false, evento: 'RetaFinal', vermelho: false, ...e });
const uma = (e: Partial<EfeitoNaFila_Serialize>, dia = hoje) => frasesDaFila([efeito(e)], dia)[0];

describe('frases do efeito na fila', () => {
  it('termina mais tarde, com o ano quando não é o de hoje', () => {
    expect(uma({})).toEqual({ texto: 'Química termina 1 semana depois (1º set 2027)', vermelha: false });
    expect(uma({}, '2027-01-09').texto).toBe('Química termina 1 semana depois (1º set)');
  });

  it('a mesma data que passou a não caber diz a data, e não "0 semanas antes"', () => {
    expect(frasesDaFila([{ materia: 1, nome: 'Matemática', antes: '2027-02-23', termina: '2027-02-23', vazia: false, evento: 'DataLimite', vermelho: true }], '2027-01-11')).toEqual([
      { texto: 'Matemática termina em 23 fev, depois da data limite', vermelha: true },
    ]);
  });

  it('termina mais cedo', () => {
    expect(uma({ antes: '2027-09-01', termina: '2027-08-30' }, '2027-01-09').texto).toBe('Química termina 2 dias antes (30 ago)');
  });

  it('não tinha previsão e passa a ter', () => {
    expect(uma({ nome: 'Física', antes: null, termina: '2027-08-12' }, '2027-01-09').texto).toBe('Física termina em 12 ago');
    expect(uma({ nome: 'Física', antes: null, termina: '2027-08-12' }).texto).toBe('Física termina em 12 ago 2027');
  });

  it('fila sem nada aberto, sem bloco na grade e nada muda', () => {
    expect(uma({ vazia: true, termina: null }).texto).toBe('A fila de Química fica vazia');
    expect(uma({ termina: null }).texto).toBe('Química não tem bloco na grade para terminar');
    expect(frasesDaFila([], hoje)).toEqual([{ texto: 'Nenhuma matéria muda de data', vermelha: false }]);
  });

  it('vermelho diz o evento que passou', () => {
    expect(uma({ vermelho: true }, '2027-01-09')).toEqual({ texto: 'Química termina 1 semana depois (1º set), depois da reta final', vermelha: true });
    expect(uma({ vermelho: true, evento: 'DataLimite' }, '2027-01-09').texto).toBe('Química termina 1 semana depois (1º set), depois da data limite');
  });

  it('vermelho sem data: a matéria deixou de terminar, sem "depois da ..."', () => {
    expect(uma({ vermelho: true, termina: null })).toEqual({ texto: 'Química não tem bloco na grade para terminar', vermelha: true });
  });

  it('vermelho com data e sem data antes: diz o evento', () => {
    expect(uma({ nome: 'Física', antes: null, termina: '2027-08-12', vermelho: true }, '2027-01-09')).toEqual({ texto: 'Física termina em 12 ago, depois da reta final', vermelha: true });
  });

  it('trocar de matéria: uma frase para cada uma', () => {
    const f = frasesDaFila([efeito({ antes: '2027-09-01', termina: '2027-08-30' }), efeito({ materia: 2, nome: 'Física' })], '2027-01-09');
    expect(f.map((x) => x.texto)).toEqual(['Química termina 2 dias antes (30 ago)', 'Física termina 1 semana depois (1º set)']);
  });

  it('as recusas do núcleo viram frase; o resto pede outra tentativa', () => {
    expect(recusaDaFila('ontem_sem_resposta')).toBe('Primeiro responda o que ficou de ontem.');
    expect(recusaDaFila('assunto_com_parte_feita')).toBe('Já tem parte feita. Para encerrar, diminua os blocos.');
    expect(recusaDaFila('sqlite')).toBe('Não deu para gravar. Tente de novo.');
    expect(recusaDaFila('constructor', 'x')).toBe('x');
  });
});
