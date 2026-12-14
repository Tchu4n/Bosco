import { describe, expect, it } from 'vitest';
import { type Encaixe, encaixar } from '../src/encaixe';
import {
  type Assunto,
  type AssuntoId,
  type Celula,
  type Data,
  type DiaSemana,
  type MateriaId,
  type Plano,
  type Tarefa,
  data as d,
} from '../src/modelo';

const MAT = 1 as MateriaId;
const QUI = 2 as MateriaId;
const BIO = 3 as MateriaId;
const MANHA = 0;
const TARDE = 1;
const SEMANA_UTIL: DiaSemana[] = [1, 2, 3, 4, 5];

function assunto(id: number, materia: MateriaId, blocos: number): Assunto {
  return { id: id as AssuntoId, materia, nome: `assunto ${String(id)}`, blocos, adiamentos: 0 };
}

function fila(materia: MateriaId, de: number, ate: number): Assunto[] {
  return Array.from({ length: ate - de + 1 }, (_, i) => assunto(de + i, materia, 1));
}

/** Seg–sex: Manhã = Mat, Tarde = Quí. */
function grade(): Celula[] {
  return SEMANA_UTIL.flatMap((diaSemana) => [
    { diaSemana, bloco: MANHA, conteudo: { tipo: 'Materia' as const, materia: MAT } },
    { diaSemana, bloco: TARDE, conteudo: { tipo: 'Materia' as const, materia: QUI } },
  ]);
}

/** Plano de 2 semanas a partir de seg 2027-01-04; Mat `[A1(1), A2(2), A3(1)]`, Quí `[Q1(1), Q2(1)]`. */
function planoBase(): Plano {
  return {
    inicio: d(2027, 1, 4),
    limite: d(2027, 1, 17),
    fases: [{ inicio: d(2027, 1, 4), fim: d(2027, 1, 17), tipo: 'Conteudo', grade: grade() }],
    filas: new Map([
      [MAT, [assunto(1, MAT, 1), assunto(2, MAT, 2), assunto(3, MAT, 1)]],
      [QUI, [assunto(11, QUI, 1), assunto(12, QUI, 1)]],
    ]),
    feitas: [],
    tempoLivreBlocosSemana: 0,
  };
}

/** Dia e bloco da parte de um assunto, se encaixada. */
function onde(enc: Encaixe, id: number, parte: number): [Data, number] | undefined {
  const t = enc.tarefas.find((x) => x.assunto === id && x.parte === parte);
  return t && [t.dia, t.bloco];
}

function tarefasDe(enc: Encaixe, ids: number[]): Tarefa[] {
  return enc.tarefas.filter((t) => ids.includes(t.assunto));
}

/** Ordem de (dia, bloco), como a comparação de tuplas. */
function antes(a: [Data, number], b: [Data, number]): boolean {
  return a[0] < b[0] || (a[0] === b[0] && a[1] < b[1]);
}

describe('regras do motor', () => {
  it('r1_so_a_fila_afetada_se_move', () => {
    const antesEnc = encaixar(planoBase(), d(2027, 1, 4));
    const plano = planoBase();
    plano.filas.set(QUI, [...(plano.filas.get(QUI) ?? []), assunto(13, QUI, 1)]);
    const depois = encaixar(plano, d(2027, 1, 4));
    expect(tarefasDe(antesEnc, [1, 2, 3])).toEqual(tarefasDe(depois, [1, 2, 3]));
    expect(onde(depois, 13, 1)).toBeDefined();
  });

  it('r2_passado_nao_muda', () => {
    const plano = planoBase();
    plano.feitas.push({ dia: d(2027, 1, 4), bloco: MANHA, assunto: 1 as AssuntoId, parte: 1 });
    const enc = encaixar(plano, d(2027, 1, 6));
    expect(onde(enc, 1, 1)).toEqual([d(2027, 1, 4), MANHA]);
    expect(tarefasDe(enc, [1])).toHaveLength(1);
  });

  it('r3_ordem_da_fila', () => {
    const enc = encaixar(planoBase(), d(2027, 1, 4));
    const a1 = onde(enc, 1, 1);
    const a2 = onde(enc, 2, 1);
    const a3 = onde(enc, 3, 1);
    expect(a1 && a2 && a3).toBeTruthy();
    if (a1 && a2 && a3) {
      expect(antes(a1, a2) && antes(a2, a3)).toBe(true);
    }
  });

  it('r4_assunto_de_dois_blocos', () => {
    const enc = encaixar(planoBase(), d(2027, 1, 4));
    expect(onde(enc, 2, 1)).toEqual([d(2027, 1, 5), MANHA]);
    expect(onde(enc, 2, 2)).toEqual([d(2027, 1, 6), MANHA]);
  });

  it('previsao_mat', () => {
    const enc = encaixar(planoBase(), d(2027, 1, 4));
    expect(enc.previsao.get(MAT)).toBe(d(2027, 1, 7));
  });

  it('r7_adiado_tres_vezes', () => {
    const plano = planoBase();
    const a3 = plano.filas.get(MAT)?.[2];
    if (a3) a3.adiamentos = 3;
    const enc = encaixar(plano, d(2027, 1, 4));
    expect(enc.avisos).toContainEqual({ tipo: 'AssuntoAdiado', assunto: 3 });
    expect(enc.avisos).not.toContainEqual({ tipo: 'AssuntoAdiado', assunto: 1 });
  });

  it('passa_do_limite_avisa_e_nao_trava', () => {
    const plano = planoBase();
    plano.limite = d(2027, 1, 6);
    const enc = encaixar(plano, d(2027, 1, 4));
    expect(enc.previsao.get(MAT)).toBe(d(2027, 1, 7));
    expect(enc.avisos).toContainEqual({ tipo: 'PassaDoLimite', materia: MAT, termina: d(2027, 1, 7) });
    expect(onde(enc, 3, 1)).toEqual([d(2027, 1, 7), MANHA]);
  });

  it('so_simulados_nao_recebe_assunto', () => {
    const plano = planoBase();
    plano.fases = [
      { inicio: d(2027, 1, 4), fim: d(2027, 1, 10), tipo: 'Conteudo', grade: grade() },
      { inicio: d(2027, 1, 11), fim: d(2027, 1, 15), tipo: 'SoSimulados', grade: null },
    ];
    plano.filas.set(MAT, fila(MAT, 21, 28));
    const enc = encaixar(plano, d(2027, 1, 4));
    expect(enc.tarefas.every((t) => t.dia < d(2027, 1, 11) || t.dia > d(2027, 1, 15))).toBe(true);
    // A fila não para: segue depois da fase.
    expect(onde(enc, 26, 1)).toEqual([d(2027, 1, 18), MANHA]);
  });

  it('tempo_livre_fica_nos_ultimos_blocos', () => {
    const plano = planoBase();
    plano.tempoLivreBlocosSemana = 1;
    plano.filas.set(MAT, fila(MAT, 21, 26));
    plano.filas.set(QUI, fila(QUI, 31, 36));
    const enc = encaixar(plano, d(2027, 1, 4));
    for (let i = 0; i < 5; i++) {
      expect(onde(enc, 21 + i, 1)).toEqual([d(2027, 1, 4 + i), MANHA]);
    }
    expect(enc.tarefas.some((t) => t.dia === d(2027, 1, 8) && t.bloco === TARDE)).toBe(false);
    expect(onde(enc, 26, 1)).toEqual([d(2027, 1, 11), MANHA]);
  });

  it('previsao_depois_do_fim', () => {
    const plano = planoBase();
    plano.filas.set(MAT, fila(MAT, 41, 52));
    plano.filas.set(BIO, [assunto(60, BIO, 1)]);
    const enc = encaixar(plano, d(2027, 1, 4));
    // 10 manhãs no plano; as 2 que sobram repetem a grade da última fase de Conteúdo.
    expect(onde(enc, 52, 1)).toEqual([d(2027, 1, 19), MANHA]);
    expect(enc.previsao.get(MAT)).toBe(d(2027, 1, 19));
    expect(enc.avisos).toContainEqual({ tipo: 'PassaDoLimite', materia: MAT, termina: d(2027, 1, 19) });
    // Bio não tem bloco na grade: aviso sem data e sem previsão.
    expect(enc.previsao.has(BIO)).toBe(false);
    expect(enc.avisos).toContainEqual({ tipo: 'PassaDoLimite', materia: BIO, termina: null });
    expect(onde(enc, 60, 1)).toBeUndefined();
  });
});
