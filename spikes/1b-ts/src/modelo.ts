// O plano em memória, com os nomes do glossário (docs/sistema/glossario.md).

/** Data civil 'YYYY-MM-DD' (sem fuso); a ordem lexicográfica é a cronológica. Escolha: sem lib de datas, só string ISO + 3 helpers. */
export type Data = string & { readonly __data: true };

export type MateriaId = number & { readonly __materia: true };
export type AssuntoId = number & { readonly __assunto: true };

/** Dia da semana ISO 8601: 1 = segunda ... 7 = domingo. */
export type DiaSemana = 1 | 2 | 3 | 4 | 5 | 6 | 7;

export function data(ano: number, mes: number, dia: number): Data {
  return new Date(Date.UTC(ano, mes - 1, dia)).toISOString().slice(0, 10) as Data;
}

export function somarDias(d: Data, dias: number): Data {
  const t = new Date(`${d}T00:00:00Z`);
  t.setUTCDate(t.getUTCDate() + dias);
  return t.toISOString().slice(0, 10) as Data;
}

export function diaDaSemana(d: Data): DiaSemana {
  return (new Date(`${d}T00:00:00Z`).getUTCDay() || 7) as DiaSemana;
}

/** Unidade de conteúdo da fila de uma matéria. */
export interface Assunto {
  readonly id: AssuntoId;
  readonly materia: MateriaId;
  readonly nome: string;
  /** Quantos blocos o assunto ocupa (regra 4). */
  readonly blocos: number;
  /** Vezes seguidas que foi adiado (regra 7). */
  adiamentos: number;
}

/** O que uma célula (dia × bloco) da grade semanal recebe. */
export type Conteudo =
  | { readonly tipo: 'Materia'; readonly materia: MateriaId }
  | { readonly tipo: 'Revisao' }
  | { readonly tipo: 'Simulado' }
  | { readonly tipo: 'AtividadeFixa'; readonly nome: string }
  | { readonly tipo: 'Livre' };

export interface Celula {
  readonly diaSemana: DiaSemana;
  /** Posição do bloco no dia, a partir de 0 (Manhã). */
  readonly bloco: number;
  readonly conteudo: Conteudo;
}

export type TipoFase = 'Conteudo' | 'SoSimulados' | 'Folga';

/** Trecho do plano. `grade: null` herda a grade da fase anterior. */
export interface Fase {
  readonly inicio: Data;
  readonly fim: Data;
  readonly tipo: TipoFase;
  readonly grade: readonly Celula[] | null;
}

/** Um assunto (ou uma parte dele) encaixado num bloco de um dia. */
export interface Tarefa {
  readonly dia: Data;
  readonly bloco: number;
  readonly assunto: AssuntoId;
  /** Parte do assunto, de 1 a `blocos`. */
  readonly parte: number;
}

export interface Plano {
  inicio: Data;
  /** Data limite: o evento que fecha o plano. */
  limite: Data;
  /** Em ordem de data, sem sobreposição. */
  fases: Fase[];
  filas: Map<MateriaId, Assunto[]>;
  /** Tarefas feitas; ficam na data em que foram feitas (regra 2). */
  feitas: Tarefa[];
  /** Tempo livre planejado: total de blocos por semana que o motor não enche. */
  tempoLivreBlocosSemana: number;
}

/** O estado que o motor recebe: as `feitas` já vivem no `Plano`. */
export type Estado = Plano;
