import type { AssuntoId, Data, MateriaId, Plano, Tarefa } from './modelo';

export interface Encaixe {
  /** As feitas, nas suas datas, e as encaixadas de `hoje` em diante, em ordem de data e bloco. */
  tarefas: Tarefa[];
  /** Dia da última tarefa de cada matéria; ausente se a fila não termina. */
  previsao: Map<MateriaId, Data>;
  avisos: Aviso[];
}

export type Aviso =
  /** A matéria termina depois da data limite; `termina: null` quando não termina nunca
   * (sem bloco na grade que se repete depois da última fase). */
  | { tipo: 'PassaDoLimite'; materia: MateriaId; termina: Data | null }
  /** Adiado 3 vezes seguidas (regra 7). */
  | { tipo: 'AssuntoAdiado'; assunto: AssuntoId };

/** Encaixa o próximo assunto de cada fila nos blocos da sua matéria, de `hoje` em diante. */
// eslint-disable-next-line @typescript-eslint/no-unused-vars -- molde: remova ao implementar
export function encaixar(plano: Plano, hoje: Data): Encaixe {
  throw new Error('não implementado');
}
