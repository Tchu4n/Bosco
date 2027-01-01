// Os textos da rotina (perfil, matérias e grade). Só formato; os números vêm do núcleo.
import type { EfeitoNaRotina_Serialize, OQueSai, TrocaQueContinua_Serialize } from '../bindings';
import { tituloDoDia } from './assistente/formato-data';
import { data } from './modais/aplicar-a-troca';
import { pilulaDo } from './semana-do-banco';

/** A confirmação de apagar uma matéria: o que sai e o que fica. */
export function fraseDoQueSai({ assuntos, blocos, feitas }: OQueSai): string {
  const fila = assuntos === 0 ? 'Nenhum assunto sai da fila' : assuntos === 1 ? '1 assunto sai da fila' : `${assuntos} assuntos saem da fila`;
  const grade = blocos === 0 ? 'nenhum bloco por semana fica livre' : blocos === 1 ? '1 bloco por semana fica livre' : `${blocos} blocos por semana ficam livres`;
  const guardadas = feitas === 0 ? '' : feitas === 1 ? ' A tarefa que você já fez continua guardada.' : ` As ${feitas} tarefas que você já fez continuam guardadas.`;
  return `${fila} e ${grade}.${guardadas}`;
}

export const materiaCriada = (nome: string) => `${nome} criada. Escolha um bloco para ela na Grade semanal.`;

/** "Segunda" para 1, como em `Celula`: 1º de janeiro de 2024 foi segunda. */
export const nomeDoDia = (dia: number) => tituloDoDia(`2024-01-0${dia}`).split(',')[0];

/** "ter 29 dez", com o ano quando não é o de hoje. */
export const diaComData = (iso: string, hoje: string) => `${tituloDoDia(iso).slice(0, 3).toLowerCase()} ${data(iso, hoje)}`;

export const valeDesde = (desde: string, hoje: string) => `Vale toda semana, a partir de ${diaComData(desde, hoje)}.`;

/** A troca com fim, feita no Calendário, que continua por cima da grade nova. */
export function continuaNoCalendario(t: TrocaQueContinua_Serialize, hoje: string): string {
  // shortcut: o `fim` gravado; se uma tela passar a mudar as datas da fase, o núcleo precisa mandar o fim de agora
  const fim = typeof t.ate === 'object' ? t.ate.FimDaFase?.fim : undefined;
  const quando = fim ? `Até ${data(fim, hoje)}` : `Em ${diaComData(t.desde, hoje)}`;
  return `${quando} continua ${t.materia ?? pilulaDo(t.conteudo, []).nome}, como você trocou no Calendário.`;
}

/** A data do plano antes e depois. Se a mudança deixa uma matéria sem terminar, a frase dela já diz. */
export function planoTermina({ efeitos, termina_antes: antes, termina }: Pick<EfeitoNaRotina_Serialize, 'efeitos' | 'termina_antes' | 'termina'>, hoje: string): string | undefined {
  if (!antes || !termina || antes === termina || efeitos.some((e) => !e.termina && !e.vazia)) return undefined;
  return `O plano termina em ${data(termina, hoje)}, em vez de ${data(antes, hoje)}.`;
}
