import type { FimDoPlano_Serialize, Rascunho_Serialize } from '../../bindings';
import { NOMES_DE_MATERIA } from '../frases-da-fila';
import { diaPorExtenso } from './formato-data';
import { lista } from './itens-do-resumo';

// Apresentação, não regra: cada código fixo de `Conferencia.erros` (e de erro de comando) vira uma frase.
const MENSAGENS: Record<string, string> = {
  sem_data_limite: 'Escolha a data limite do plano.',
  limite_antes_do_inicio: 'A data limite precisa ser depois do início.',
  limite_longe_demais: 'A data limite pode ir até 31 de dezembro de 2150.',
  nome_longo: 'O nome pode ter até 40 caracteres.',
  aniversario_invalido: 'Esse dia não existe. Confira o dia e o mês.',
  sem_materia: 'Escolha pelo menos uma matéria.',
  ...NOMES_DE_MATERIA,
  blocos_sobrepostos: 'Os horários dos blocos não podem se sobrepor.',
  sem_bloco: 'Inclua pelo menos um bloco.',
  sem_dia: 'Escolha pelo menos um dia de estudo.',
  bloco_invalido: 'Cada bloco precisa terminar depois de começar.',
  ja_tem_plano: 'Já existe um plano criado.',
  io: 'Não deu para guardar suas respostas neste computador.',
};

export const mensagemDoErro = (codigo: string) => MENSAGENS[codigo] ?? 'Não deu para conferir esta etapa.';

/** O passo do assistente onde se conserta cada erro (o Ajustar do Resumo). */
export function passoDoErro(codigo: string): number | undefined {
  if (['nome_longo', 'aniversario_invalido'].includes(codigo)) return 1;
  if (['sem_data_limite', 'limite_antes_do_inicio', 'limite_longe_demais'].includes(codigo)) return 2;
  if (['sem_materia', 'nome_de_materia_invalido', 'nome_de_materia_repetido'].includes(codigo)) return 3;
  if (['sem_bloco', 'sem_dia', 'bloco_invalido', 'blocos_sobrepostos'].includes(codigo)) return 4;
  return undefined;
}

/** O aviso de que o plano não cabe, uma frase por item e o conselho no fim; vazio se cabe. */
export function frasesDoFim(fim: FimDoPlano_Serialize | null | undefined, r: Pick<Rascunho_Serialize, 'modelo' | 'inicio' | 'limite'>): string[] {
  if (!fim || (fim.passam.length === 0 && fim.nao_terminam.length === 0)) return [];
  const { passam, nao_terminam } = fim;
  const frases: string[] = [];
  if (passam.length > 0) {
    const dia = diaPorExtenso(fim.ultimo_dia, r.inicio.slice(0, 4) !== r.limite?.slice(0, 4));
    frases.push(`${lista(passam)} ${passam.length > 1 ? 'passam' : 'passa'} de ${dia}, ${fim.evento === 'RetaFinal' ? 'véspera da reta final' : 'a data limite'}.`);
  }
  if (nao_terminam.length > 0) frases.push(`${lista(nao_terminam)} não ${nao_terminam.length > 1 ? 'terminam' : 'termina'}: faltam blocos na grade.`);
  // no ENEM só o domingo costuma sobrar, e a grade o deixa livre: mais dias não resolvem
  const conselho = r.modelo === 'Enem' ? 'Divida os blocos ou diminua o tempo livre.' : 'Divida os blocos, estude em mais dias ou diminua o tempo livre.';
  // quem não termina pode nem ter bloco: aí o caminho é trocar um na grade, depois do Começar
  return [...frases, nao_terminam.length > 0 ? `${conselho} Se ainda faltar, depois do Começar troque um bloco em Configuração > Grade semanal.` : conselho];
}
