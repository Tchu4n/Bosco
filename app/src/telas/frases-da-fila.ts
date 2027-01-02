// Os textos da fila: a situação de cada linha e a recusa de uma gravação. Só formato; quem decide é o núcleo.
import type { LinhaDaFila } from '../bindings';
import { rotuloCurto } from './assistente/formato-data';

const SEMANA = ['dom', 'seg', 'ter', 'qua', 'qui', 'sex', 'sáb'];

/** "4 jan", "1º set"; com o ano quando não é o de hoje. */
export const dataCurta = (iso: string, hoje: string) => rotuloCurto(iso, hoje).replace(/^1 /, '1º ');

/** "sáb". */
export function diaDaSemana(iso: string): string {
  const [a, m, d] = iso.split('-').map(Number);
  return SEMANA[new Date(a, m - 1, d).getDay()];
}

/** "sex 15 jan". */
export const diaComMes = (iso: string, hoje: string) => `${diaDaSemana(iso)} ${dataCurta(iso, hoje)}`;

/** "sáb 16"; com o mês quando não é o de hoje ("sáb 6 fev"), para o número não apontar para o mês errado. */
export function diaMarcado(iso: string, hoje: string): string {
  return iso.slice(0, 7) === hoje.slice(0, 7) ? `${diaDaSemana(iso)} ${Number(iso.slice(8))}` : diaComMes(iso, hoje);
}

const blocos = (n: number) => `${n} ${n === 1 ? 'bloco' : 'blocos'}`;

/** O texto à direita da linha; `hoje` é AAAA-MM-DD. */
export function situacaoNaFila({ situacao: s, blocos: total }: Pick<LinhaDaFila, 'situacao' | 'blocos'>, hoje: string): string {
  if (s === 'Espera') return blocos(total);
  if (s.Concluido) return `concluído ${dataCurta(s.Concluido.dia, hoje)}`;
  if (s.Marcado) return `marcado para ${diaMarcado(s.Marcado.dia, hoje)}`;
  if (s.Atual) return `atual · ${blocos(s.Atual.faltam)}`;
  if (s.Proximo) return `próximo · ${blocos(s.Proximo.faltam)}`;
  return `${s.EmParte.feitos} de ${total} blocos feitos`;
}

/** O aviso de quem reordenou. */
export const filaReordenada = (materia: string) => `Fila de ${materia} reordenada`;

export const ONTEM = 'Primeiro responda o que ficou de ontem.';

/** As recusas de nome, iguais no assistente e na Configuração. */
export const NOMES_DE_MATERIA = {
  nome_de_materia_invalido: 'O nome da matéria precisa ter de 1 a 24 caracteres.',
  nome_de_materia_repetido: 'Já existe uma matéria com esse nome.',
};

// os códigos (`Erro::tipo`) com que o núcleo recusa uma mudança na fila, na rotina, no Histórico ou num lembrete
const RECUSAS: Record<string, string> = {
  ontem_sem_resposta: ONTEM,
  assunto_com_parte_feita: 'Já tem parte feita. Para encerrar, diminua os blocos.',
  blocos_abaixo_do_feito: 'Não dá para ter menos blocos do que os já feitos.',
  assunto_inexistente: 'Esse assunto não existe mais.',
  materia_inexistente: 'Essa matéria não existe mais.',
  nao_desfaz: 'Essa mudança não pode mais ser desfeita sozinha: confira o Histórico.',
  ultima_materia: 'O plano precisa de pelo menos uma matéria.',
  ...NOMES_DE_MATERIA,
  nome_de_atividade_invalido: 'O nome da atividade precisa ter de 1 a 24 caracteres.',
  dia_nao_trocavel: 'Esse dia não é mais de estudo.',
  bloco_inexistente: 'Esse bloco não existe mais.',
  lembrete_mudou: 'Este lembrete mudou. Confira de novo.',
  revisao_mudou: 'Esta revisão mudou depois',
  simulado_mudou: 'Este simulado mudou depois',
  categoria_de_simulado_mudou: 'Esta categoria mudou depois',
  nome_de_categoria_de_simulado_invalido: 'O nome da categoria precisa ter de 1 a 40 caracteres.',
  nome_de_categoria_de_simulado_repetido: 'Já existe uma categoria com esse nome.',
  areas_invalidas: 'Confira as áreas: de 1 a 10, cada uma com um nome diferente.',
  area_em_uso: 'Esta categoria está em uso',
  questoes_invalidas: 'Confira as questões: de 1 a 1.000.',
  meta_invalida: 'Confira a meta de tempo: de 1 minuto a 24 horas.',
  prova_invalida: 'O nome da prova precisa ter de 1 a 60 caracteres.',
  data_do_simulado_invalida: 'Confira a data: de 1º/01/2000 até hoje.',
  acertos_invalidos: 'Confira os acertos: de 0 ao total de questões.',
  tempo_invalido: 'Confira o tempo: de 1 minuto a 24 horas.',
  prazo_ja_feito: 'Este lembrete já foi feito nessa data. Escolha outro prazo.',
  prazo_invalido: 'Confira as datas: o prazo vai de hoje a 31/12/2150, e o "Repetir até" não pode ser antes dele.',
  categoria_inexistente: 'Essa categoria não existe mais.',
  nome_de_categoria_invalido: 'O nome da categoria precisa ter de 1 a 24 caracteres.',
  nome_de_categoria_repetido: 'Já existe uma categoria com esse nome.',
  // os blocos e dias (Plano 7)
  hoje_nao_da: 'Não dá mais para valer a partir de hoje. Confira de novo.',
  plano_terminou: 'O plano já terminou.',
  rotinas_invalidas: 'Os blocos mudaram. Confira de novo.',
  intervalos_invalidos: 'Confira os intervalos: de 1 a 365 dias, cada um depois do anterior, até 6.',
};

/** A frase de uma gravação recusada; `undefined` quando não havia nada a fazer. */
export function fraseDaFalha(codigo: string, semFrase = 'Não deu para gravar. Tente de novo.'): string | undefined {
  if (codigo === 'lote_vazio') return undefined;
  return Object.hasOwn(RECUSAS, codigo) ? RECUSAS[codigo] : semFrase;
}
