import { describe, expect, it, test } from 'vitest';

import type { DadosDoPlano_Serialize, EfeitoNoPlano_Serialize, EfeitoNosHorarios_Serialize } from '../bindings';
import { avisoDosHorarios, fraseDaRecusaDoPlano, fraseDeHojeNaoDa, frasesDasDatas, frasesDosHorarios } from './frases-do-plano';
import { noBloco } from './modais/aplicar-a-troca';

const antes: DadosDoPlano_Serialize = { nome: 'ENEM', inicio: '2027-01-04', limite: '2027-11-07', reta_final: '2027-09-05', inicio_abre: false, limite_abre: true, reta_abre: true };
const efeito: EfeitoNoPlano_Serialize = {
  reta_antes: '2027-09-05',
  reta: '2027-09-19',
  ultimo_dia: '2027-09-18',
  efeitos: [],
  termina_antes: '2027-08-12',
  termina: '2027-08-12',
  fases_que_saem: [],
  trocas_que_param: [],
  soltas: 0,
  dias_que_saem: 0,
  so_reta_final: false,
  semanas: null,
};
const datas = { inicio: antes.inicio, limite: '2027-11-21', reta_final: 'Junto' as const };
const textos = (e: Partial<EfeitoNoPlano_Serialize> = {}, d: Parameters<typeof frasesDasDatas>[1] = datas, naoTerminam = false) =>
  frasesDasDatas(antes, d, { ...efeito, ...e }, '2027-01-11', naoTerminam).map((f) => f.texto);

describe('frasesDasDatas', () => {
  it('o exemplo da spec: a data, a reta final que vai junto e até quando entram assuntos', () => {
    expect(textos()).toEqual([
      'Data limite: 7 nov → 21 nov',
      'A reta final vai junto: começa em 19 set, em vez de 5 set.',
      'O plano recebe assuntos até 18 set. No ritmo atual, termina em 12 ago.',
      'Nenhuma matéria muda de data',
    ]);
  });

  it('a reta final escolhida, ou tirada, tem a linha dela', () => {
    expect(textos({ reta: null }, { inicio: '2027-01-11', limite: antes.limite, reta_final: 'Sem' }).slice(0, 2)).toEqual(['Início: 4 jan → 11 jan', 'Reta final: 5 set → Sem']);
    expect(textos({ reta: '2027-10-03' }, { inicio: antes.inicio, limite: antes.limite, reta_final: { Em: '2027-10-03' } })[0]).toBe('Reta final: 5 set → 3 out');
  });

  it('a data de outro ano leva o ano', () => {
    expect(textos({}, { ...datas, limite: '2028-11-05' })[0]).toBe('Data limite: 7 nov → 5 nov 2028');
  });

  it('o que sai, o que volta para a fila e os avisos', () => {
    const t = textos({
      so_reta_final: true,
      fases_que_saem: ['2º semestre'],
      soltas: 2,
      dias_que_saem: 1,
      trocas_que_param: [['2027-01-13', '2027-01-15']],
      reta: '2027-01-14',
      semanas: 3,
    });
    expect(t).toContain('As semanas novas são de reta final. Para voltar a receber assuntos, mude a data dela.');
    expect(t).toContain('A fase 2º semestre sai do plano.');
    expect(t).toContain('2 tarefas com dia marcado voltam para a fila.');
    expect(t).toContain('1 dia de folga, simulado ou revisão deixa de estar marcado.');
    expect(t).toContain('A troca de qua 13 com sex 15 deixa de valer: a reta final entra nessa semana.');
    expect(t).toContain('De 4 jan a 21 nov são 3 semanas. Dá para seguir; o Bosco avisa quando uma matéria não couber.');
  });

  it('no singular e no plural', () => {
    const t = textos({ fases_que_saem: ['A', 'B'], soltas: 1, dias_que_saem: 2, semanas: 1 });
    expect(t).toContain('As fases A e B saem do plano.');
    expect(t).toContain('1 tarefa com dia marcado volta para a fila.');
    expect(t).toContain('2 dias de folga, simulado ou revisão deixam de estar marcados.');
    expect(t.at(-1)).toContain('é 1 semana.');
  });

  it('a troca que para sem reta final na semana não culpa a reta final', () => {
    expect(textos({ reta: null, trocas_que_param: [['2027-01-13', '2027-01-15']] })).toContain('A troca de qua 13 com sex 15 deixa de valer: o plano muda nessa semana.');
  });

  it('o que termina depois do último dia sai em vermelho; com matéria que não termina, não há data do plano', () => {
    const tarde = frasesDasDatas(antes, datas, { ...efeito, termina: '2027-10-01' }, '2027-01-11', false);
    expect(tarde.find((f) => f.texto.startsWith('O plano recebe'))?.vermelha).toBe(true);
    expect(textos({}, datas, true)).toContain('O plano recebe assuntos até 18 set.');
    expect(textos({ termina: null })).toContain('O plano recebe assuntos até 18 set.');
  });
});

describe('fraseDaRecusaDoPlano', () => {
  it('cada código tem a sua frase; o resto é o da fila', () => {
    expect(fraseDaRecusaDoPlano('sem_tempo_antes_da_reta_final')).toBe('Não sobra tempo antes da reta final. Escolha outra data para ela ou desligue.');
    expect(fraseDaRecusaDoPlano('nome_do_plano_invalido')).toBe('O nome do plano precisa ter de 1 a 40 caracteres.');
    expect(fraseDaRecusaDoPlano('plano_ja_comecou')).toBe('O plano já começou.');
    expect(fraseDaRecusaDoPlano('reta_final_invalida')).toBe('A reta final precisa começar de amanhã até a véspera da data limite, depois do início.');
    expect(fraseDaRecusaDoPlano('limite_longe_demais')).toBe('A data limite pode ir até 31 de dezembro de 2150.');
    expect(fraseDaRecusaDoPlano('io')).toBe('Não deu para gravar. Tente de novo.');
  });
});

const efeitoDosHorarios: EfeitoNosHorarios_Serialize = { desde: '2027-01-12', pergunta: true, hoje_nao_da: null, efeitos: [], termina_antes: null, termina: null, pulam: [], voltam: [], tempo_livre_desde: null, sem_materia: [] };

describe('as datas do plano: o que o efeito não pode afirmar', () => {
  it('com a reta final em curso, não diz até quando o plano recebe assuntos', () => {
    expect(textos({ ultimo_dia: null, reta: '2027-01-04', reta_antes: '2027-01-04' }).join(' ')).not.toContain('recebe assuntos');
  });

  it('a mudança que deixa uma matéria sem terminar cala a data do plano', () => {
    const quimica = { materia: 3, nome: 'Química', antes: '2027-10-01', termina: null, vazia: false, evento: 'RetaFinal' as const, vermelho: true };
    expect(textos({ efeitos: [quimica] }).join(' ')).not.toContain('No ritmo atual');
  });

  it('menos de uma semana', () => {
    expect(textos({ semanas: 0 }).at(-1)).toContain('não chega a 1 semana.');
  });
});

describe('os blocos e dias em palavras', () => {
  test('o bloco que não é manhã, tarde nem noite, o singular e a tarefa sem outro bloco', () => {
    const e = { ...efeitoDosHorarios, pulam: [{ nome: 'Funções', de: 'Redação', para: null }, { nome: 'Óptica', de: 'Tarde 2', para: 'Plantão' }], voltam: [{ bloco: 'Plantão', quantas: 1 }] };
    expect(frasesDosHorarios(e, '2027-01-11', false).map((f) => f.texto)).toEqual([
      'Os dias que já passaram ficam como estão.',
      'Nenhuma matéria muda de data',
      'Funções fica sem outro bloco hoje e aparece no "Ficou de ontem" de amanhã.',
      'Óptica passa da Tarde 2 para o bloco Plantão.',
      '1 tarefa marcada para o bloco Plantão volta para a fila.',
    ]);
    expect(fraseDeHojeNaoDa({ ComFeito: 'Plantão' })).toBe('O bloco Plantão de hoje já tem tarefa feita.');
  });

  test('antes de o plano começar, nenhum dia passou: diz desde quando vale', () => {
    const e = { ...efeitoDosHorarios, desde: '2027-01-04', pergunta: false };
    expect(frasesDosHorarios(e, '2026-12-26', false)[0].texto).toBe('Vale desde o começo do plano, seg 4 jan 2027.');
    expect(frasesDosHorarios({ ...e, desde: '2026-12-27' }, '2026-12-26', false)[0].texto).toBe('Os dias que já passaram ficam como estão.');
  });

  test('o aviso com mais de um bloco criado', () => {
    expect(avisoDosHorarios(['Tarde 2', 'Noite 2'])).toBe('Blocos Tarde 2 e Noite 2 criados, ainda sem matéria. Escolha na Grade semanal.');
  });

  test('o nome que já diz "Bloco" não repete a palavra', () => {
    expect(avisoDosHorarios(['Bloco 4'])).toBe('Bloco 4 criado, ainda sem matéria. Escolha na Grade semanal.');
    expect(noBloco('Bloco 4')).toBe('no Bloco 4');
    const e = { desde: '2027-01-12', efeitos: [], pulam: [{ nome: 'Óptica', de: 'Tarde', para: 'Bloco 4' }], voltam: [], tempo_livre_desde: null, sem_materia: [], pergunta: true, hoje_nao_da: null, termina: null, termina_antes: null };
    expect(frasesDosHorarios(e, '2027-01-11', false).map((f) => f.texto)).toContain('Óptica passa da Tarde para o Bloco 4.');
  });

  test('dois blocos de mesmo nome que devolvem tarefas dizem as duas', () => {
    const volta = { bloco: 'Estudo', quantas: 2 };
    const e = { desde: '2027-01-12', efeitos: [], pulam: [], voltam: [volta, volta], tempo_livre_desde: null, sem_materia: [], pergunta: true, hoje_nao_da: null, termina: null, termina_antes: null };
    expect(frasesDosHorarios(e, '2027-01-11', false).filter((f) => f.texto.startsWith('2 tarefas'))).toHaveLength(2);
  });
});
