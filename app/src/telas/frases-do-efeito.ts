// O efeito de uma mudança na fila e as recusas em palavras (Plano 5). Os números vêm do núcleo
// (`efeito_na_fila`); aqui só viram frase. Na fila só conta a data em que a matéria termina.
import type { EfeitoNaFila_Serialize, EventoRelevante } from '../bindings';
import { diasEntre } from './assistente/formato-data';
import { data, tempo } from './modais/aplicar-a-troca';

const EVENTO: Record<EventoRelevante, string> = { RetaFinal: 'reta final', DataLimite: 'data limite' };

function frase(e: EfeitoNaFila_Serialize, hoje: string): string {
  if (e.vazia) return `A fila de ${e.nome} fica vazia`;
  if (!e.termina) return `${e.nome} não tem bloco na grade para terminar`;
  if (!e.antes) return `${e.nome} termina em ${data(e.termina, hoje)}`;
  const dias = diasEntre(e.antes, e.termina);
  // a data é a mesma, e o evento é que passou para antes dela
  if (dias === 0) return `${e.nome} termina em ${data(e.termina, hoje)}`;
  return `${e.nome} termina ${tempo(Math.abs(dias))} ${dias > 0 ? 'depois' : 'antes'} (${data(e.termina, hoje)})`;
}

/** Uma frase por matéria afetada (`hoje` AAAA-MM-DD diz quando mostrar o ano). */
export function frasesDaFila(efeitos: EfeitoNaFila_Serialize[], hoje: string): { texto: string; vermelha: boolean }[] {
  if (efeitos.length === 0) return [{ texto: 'Nenhuma matéria muda de data', vermelha: false }];
  return efeitos.map((e) => {
    const vermelha = e.vermelho && !e.vazia;
    // quem deixou de terminar fica vermelho sem data, e então não há evento "depois" do qual falar
    return { texto: vermelha && e.termina ? `${frase(e, hoje)}, depois da ${EVENTO[e.evento]}` : frase(e, hoje), vermelha };
  });
}

const RECUSAS: Record<string, string> = {
  ontem_sem_resposta: 'Primeiro responda o que ficou de ontem.',
  assunto_com_parte_feita: 'Já tem parte feita. Para encerrar, diminua os blocos.',
  blocos_abaixo_do_feito: 'Os blocos não podem ficar abaixo da última parte feita.',
  assunto_inexistente: 'Esse assunto não existe mais: feche a janela e escolha de novo.',
  ultima_materia: 'O plano precisa de pelo menos uma matéria.',
  materia_inexistente: 'Essa matéria não existe mais: feche a janela e escolha de novo.',
};

/** O código do núcleo em palavras; o que não é recusa conhecida (banco, trava) vira `falha`. */
export const recusaDaFila = (codigo: string, falha = 'Não deu para gravar. Tente de novo.') => (Object.hasOwn(RECUSAS, codigo) ? RECUSAS[codigo] : falha);
