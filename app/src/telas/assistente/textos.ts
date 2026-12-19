import type { MateriaDoRascunho } from '../../bindings';

// Apresentação, não regra: cada código fixo de `Conferencia.erros` (e de erro de comando) vira uma frase.
const MENSAGENS: Record<string, string> = {
  sem_data_limite: 'Escolha a data limite do plano.',
  limite_antes_do_inicio: 'A data limite precisa ser depois do início.',
  nome_longo: 'O nome pode ter até 40 caracteres.',
  aniversario_invalido: 'Esse dia não existe. Confira o dia e o mês.',
  sem_materia: 'Escolha pelo menos uma matéria.',
  nome_de_materia_invalido: 'O nome da matéria precisa ter de 1 a 24 caracteres.',
  nome_de_materia_repetido: 'Já existe uma matéria com esse nome.',
  blocos_sobrepostos: 'Os horários dos blocos não podem se sobrepor.',
  sem_bloco: 'Inclua pelo menos um bloco.',
  sem_dia: 'Escolha pelo menos um dia de estudo.',
  bloco_invalido: 'Cada bloco precisa terminar depois de começar.',
  ja_tem_plano: 'Já existe um plano criado.',
  io: 'Não deu para guardar suas respostas neste computador.',
};

export const mensagemDoErro = (codigo: string) => MENSAGENS[codigo] ?? 'Não deu para conferir esta etapa.';

/** O que há de errado com a matéria `i`: nome fora de 1 a 24, ou igual ao de uma marcada antes. */
export function erroDaMateria(materias: MateriaDoRascunho[], i: number): 'invalido' | 'repetido' | undefined {
  const m = materias[i];
  if (!m?.marcada) return undefined;
  const nome = m.nome.trim();
  if (nome === '' || [...nome].length > 24) return 'invalido';
  return materias.slice(0, i).some((outra) => outra.marcada && outra.nome.trim() === nome) ? 'repetido' : undefined;
}
