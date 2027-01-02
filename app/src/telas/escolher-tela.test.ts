import { describe, expect, it } from 'vitest';

import { escolherTela, mostraHojeVazio } from './escolher-tela';

describe('escolherTela', () => {
  const lido = { carregado: true, rascunhoLido: true, assistenteAberto: false, aberta: 'Hoje' as const };

  it('espera a primeira leitura de hoje antes de mostrar qualquer coisa', () => {
    expect(escolherTela({ ...lido, carregado: false, situacao: 'SemPlano' })).toBe('espera');
  });

  it('erro na primeira leitura de hoje mostra só o aviso, sem convite para criar plano', () => {
    expect(escolherTela({ ...lido, carregado: false, erro: 'banco: Busy', situacao: 'SemPlano' })).toBe('so-aviso');
  });

  it('sem plano espera a primeira resposta de rascunho() antes de mostrar o cartão', () => {
    expect(escolherTela({ ...lido, rascunhoLido: false, situacao: 'SemPlano' })).toBe('espera');
    expect(escolherTela({ ...lido, situacao: 'SemPlano' })).toBe('hoje-vazio');
  });

  it('sem plano e com o assistente aberto mostra o assistente', () => {
    expect(escolherTela({ ...lido, assistenteAberto: true, situacao: 'SemPlano' })).toBe('assistente');
  });

  it('com plano mostra o Hoje, mesmo com assistente aberto ou erro depois da primeira leitura', () => {
    expect(escolherTela({ ...lido, assistenteAberto: true, situacao: 'DiaDeEstudo' })).toBe('hoje');
    expect(escolherTela({ ...lido, erro: 'falhou depois', situacao: 'AntesDoInicio' })).toBe('hoje');
  });

  it('com Calendário aberto mostra a Semana, com ou sem plano (sem plano ela mostra o estado vazio)', () => {
    expect(escolherTela({ ...lido, aberta: 'Calendário', situacao: 'DiaDeEstudo' })).toBe('semana');
    expect(escolherTela({ ...lido, aberta: 'Calendário', rascunhoLido: false, situacao: 'SemPlano' })).toBe('semana');
  });

  it('clicar em Hoje volta: com Hoje aberto, decide a situação como antes', () => {
    expect(escolherTela({ ...lido, aberta: 'Hoje', situacao: 'DiaDeEstudo' })).toBe('hoje');
    expect(escolherTela({ ...lido, aberta: 'Hoje', situacao: 'SemPlano' })).toBe('hoje-vazio');
  });

  it('com Configuração aberta mostra a tela; sem plano, o mesmo convite do Hoje vazio', () => {
    expect(escolherTela({ ...lido, aberta: 'Configuração', situacao: 'DiaDeEstudo' })).toBe('configuracao');
    expect(escolherTela({ ...lido, aberta: 'Configuração', situacao: 'SemPlano' })).toBe('hoje-vazio');
    expect(escolherTela({ ...lido, aberta: 'Configuração', assistenteAberto: true, situacao: 'SemPlano' })).toBe('assistente');
  });

  it('com Pendências aberta mostra a página, com ou sem plano', () => {
    expect(escolherTela({ ...lido, aberta: 'Pendências', situacao: 'DiaDeEstudo' })).toBe('pendencias');
    expect(escolherTela({ ...lido, aberta: 'Pendências', rascunhoLido: false, situacao: 'SemPlano' })).toBe('pendencias');
    expect(escolherTela({ ...lido, aberta: 'Pendências', carregado: false, situacao: 'SemPlano' })).toBe('espera');
  });

  it('antes da primeira leitura de hoje, nem a Semana aparece', () => {
    expect(escolherTela({ ...lido, aberta: 'Calendário', carregado: false, situacao: 'SemPlano' })).toBe('espera');
  });

  it('o rascunho que sobrou depois do Começar não reabre o assistente: decide a situação', () => {
    expect(mostraHojeVazio('SemPlano')).toBe(true);
    expect(mostraHojeVazio('DiaLivre')).toBe(false);
  });

  it('com Simulados aberto mostra a página, com ou sem plano (sem plano ela mostra o estado vazio)', () => {
    for (const situacao of ['SemPlano', 'DiaDeEstudo'] as const) expect(escolherTela({ ...lido, aberta: 'Simulados', situacao })).toBe('simulados');
  });
});
