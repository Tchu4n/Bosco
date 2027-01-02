// "Aplicar a troca" (D7 do Plano 4): só apresentação. As opções e o efeito de cada uma vêm do
// núcleo (`alcances`); aqui os números viram frase, e a escolha vira o pedido do `mudar_semana`.
import type { Alcance, commands, Efeito_Serialize, EventoRelevante, OpcaoDeAlcance_Serialize, Semana_Serialize, TipoDia, Troca } from '../../bindings';
import { rotuloCurto, tituloDoDia } from '../assistente/formato-data';
import { agoraLocal } from '../hoje-do-banco';
import { RECUSAS } from '../semana-do-banco';
import { diaCurto } from './ficou-de-ontem';

/** Os nomes que a tela passa para os textos: o bloco e o novo conteúdo da célula, se o bloco era tempo livre, e hoje (AAAA-MM-DD), para dizer o ano das datas de outro ano. */
export type Rotulos = { bloco?: string; para?: string; deTempoLivre?: boolean; hoje?: string };

const EVENTO: Record<EventoRelevante, string> = { RetaFinal: 'reta final', DataLimite: 'data limite' };
const plural = (n: number, um: string, varios: string) => `${n} ${n === 1 ? um : varios}`;

/** "1 semana" quando os dias são múltiplo de 7, senão "2 dias". */
export const tempo = (dias: number) => (dias % 7 === 0 ? plural(dias / 7, 'semana', 'semanas') : plural(dias, 'dia', 'dias'));

/** "1º set", "3 nov"; "14 jan 2028" se o ano não é o de hoje. */
export const data = (iso: string, hoje?: string) => rotuloCurto(iso, hoje).replace(/^1 /, '1º ');

/** A matéria perde e passa do próximo evento: a linha fica vermelha (avisa, não bloqueia). */
export const vermelho = (e: Efeito_Serialize) => e.perde && e.passa_do_evento;

export function fraseDoEfeito(e: Efeito_Serialize, evento: EventoRelevante, hoje?: string): string {
  if (e.perde) {
    if (!e.termina) return `${e.nome} não termina antes da ${EVENTO[evento]}`;
    if (e.passa_do_evento) return `${e.nome} termina ${data(e.termina, hoje)}, depois da ${EVENTO[evento]}`;
    return e.dias > 0 ? `${e.nome} é adiada ${tempo(e.dias)}` : `${e.nome} perde ${plural(-e.blocos, 'bloco', 'blocos')}`;
  }
  return e.blocos > 0 ? `${e.nome} adianta ${plural(e.blocos, 'bloco', 'blocos')}` : `${e.nome} termina ${tempo(-e.dias)} antes`;
}

/** Quem mais perde: primeiro quem não termina, depois o maior `dias` e, no empate, o menor `blocos`. */
export function quemMaisPerde(efeitos: Efeito_Serialize[]): Efeito_Serialize | undefined {
  const pior = (e: Efeito_Serialize) => [e.termina ? 0 : 1, e.dias, -e.blocos];
  return efeitos.filter((e) => e.perde).reduce<Efeito_Serialize | undefined>((m, e) => {
    if (!m) return e;
    const [a, b] = [pior(e), pior(m)];
    const i = a.findIndex((x, k) => x !== b[k]);
    return i >= 0 && a[i] > b[i] ? e : m;
  }, undefined);
}

const semana = (iso: string) => tituloDoDia(iso).split(',')[0];
const minusculo = (s: string) => s.charAt(0).toLowerCase() + s.slice(1);
const masculino = (iso: string) => /^(Sábado|Domingo)/.test(semana(iso));
const toda = (iso: string) => `${masculino(iso) ? 'Todo' : 'Toda'} ${minusculo(semana(iso))}`;
const artigo = (iso: string) => `${masculino(iso) ? 'o' : 'a'} ${minusculo(semana(iso))}`;
/** "bloco Plantão"; o nome que já diz ("Bloco 4", o que o app sugere) fica como está. */
export const comBloco = (nome: string) => (/^bloco(\s|$)/i.test(nome) ? nome : `bloco ${nome}`);
// shortcut: só manhã, tarde e noite viram locução; outro nome de bloco fica "no bloco <nome>"
export const noBloco = (bloco: string) => ({ manhã: 'de manhã', tarde: 'à tarde', noite: 'à noite' })[bloco.toLowerCase()] ?? `no ${comBloco(bloco)}`;

/** O topo: "terça 12 · tarde" (célula) ou "terça 12 ⇄ quinta 14" (dias). */
export const cabecalho = (troca: Troca, bloco = '') =>
  troca.Celula ? `${minusculo(diaCurto(troca.Celula.dia))} · ${bloco.toLowerCase()}` : troca.Dias ? `${minusculo(diaCurto(troca.Dias.a))} ⇄ ${minusculo(diaCurto(troca.Dias.b))}` : '';

export const rotuloDaOpcao = (o: OpcaoDeAlcance_Serialize) =>
  o.alcance === 'SoEstaSemana' ? 'Só esta semana' : o.alcance === 'DaquiPraFrente' ? 'Daqui pra frente' : o.fase ? `Até o fim da fase "${o.fase}"` : 'Até o fim da fase';

/** A frase que abre a linha da opção (D4, D7); vazia em "Só esta semana" de uma célula. */
function abertura(o: OpcaoDeAlcance_Serialize, troca: Troca, r: Rotulos): string {
  if (troca.Celula) {
    const { dia } = troca.Celula;
    if (o.alcance === 'SoEstaSemana') return '';
    return o.alcance === 'DaquiPraFrente' ? `${toda(dia)} ${noBloco(r.bloco ?? '')} vira ${r.para ?? ''}.` : `Vale até ${data(o.ate, r.hoje)}.`;
  }
  if (!troca.Dias) return '';
  const { a, b } = troca.Dias;
  return o.alcance === 'SoEstaSemana' ? `${diaCurto(a)} e ${minusculo(diaCurto(b))} trocam de lugar.` : `${toda(a)} troca com ${artigo(b)}, até ${data(o.ate, r.hoje)}.`;
}

const nenhuma = (r: Rotulos) => (r.deTempoLivre ? 'Esse bloco é tempo livre: continua sem assunto novo.' : 'Nenhuma matéria muda de data.');

/** A linha da opção: a abertura e quem perde (ou, sem quem perde, quem ganha); vermelha se quem perde passa do evento. */
export function linhaDaOpcao(o: OpcaoDeAlcance_Serialize, troca: Troca, r: Rotulos): { texto: string; vermelha: boolean } {
  const perdem = o.efeitos.filter((e) => e.perde);
  const frases = (perdem.length > 0 ? perdem : o.efeitos).map((e) => fraseDoEfeito(e, o.evento, r.hoje));
  const inicio = abertura(o, troca, r);
  const vermelha = perdem.some(vermelho);
  if (frases.length === 0) return { texto: [inicio, nenhuma(r)].filter(Boolean).join(' '), vermelha };
  // um efeito sozinho vai sem ponto, como na tela ("Química é adiada 1 semana")
  if (!inicio && frases.length === 1) return { texto: frases[0], vermelha };
  return { texto: [inicio, ...frases.map((f) => `${f}.`)].filter(Boolean).join(' '), vermelha };
}

/** O aviso Info da opção marcada: o título de quem mais perde; no corpo, se ainda cabe, e quem ganha. */
export function avisoDaOpcao(o: OpcaoDeAlcance_Serialize, r: Rotulos): { titulo: string; corpo: string } {
  const pior = quemMaisPerde(o.efeitos);
  const ganham = o.efeitos.filter((e) => !e.perde).map((e) => `${fraseDoEfeito(e, o.evento, r.hoje)}.`);
  if (!pior) return ganham.length > 0 ? { titulo: ganham[0].slice(0, -1), corpo: ganham.slice(1).join(' ') } : { titulo: nenhuma(r), corpo: '' };
  const limite = o.evento === 'RetaFinal' ? ', no limite da reta final' : ', em cima da data limite';
  const cabe = pior.termina && !pior.passa_do_evento ? `Ainda cabe: termina em ${data(pior.termina, r.hoje)}${pior.apertada ? limite : ''}.` : '';
  return { titulo: fraseDoEfeito(pior, o.evento, r.hoje), corpo: [cabe, ...ganham].filter(Boolean).join(' ') };
}

/** O toast da troca de dias (D4); a de uma célula não tem. */
export const toastDaTroca = ({ Dias: d }: Troca) => (d ? `${semana(d.a)} e ${minusculo(semana(d.b))} trocaram de lugar` : undefined);

/** O efeito no cartão: quem perde primeiro, no passado para quem foi adiada. */
function efeitoNoCartao(efeitos: Efeito_Serialize[], evento: EventoRelevante, hoje?: string): string {
  const ordem = [...efeitos.filter((e) => e.perde), ...efeitos.filter((e) => !e.perde)];
  return ordem.length > 0 ? `${ordem.map((e) => fraseDoEfeito(e, evento, hoje).replace(' é adiada ', ' foi adiada ')).join('; ')}.` : 'Nenhuma matéria mudou de data.';
}

/** O que a troca fez, no passado e sem o efeito; o Histórico usa a mesma frase. */
export function oQueMudou(troca: Troca, o: { alcance: Alcance; fase?: string | null }, r: Rotulos): string {
  const ate = o.alcance === 'SoEstaSemana' ? ' só nesta semana' : o.alcance === 'AteOFimDaFase' ? (o.fase ? ` até o fim da fase "${o.fase}"` : ' até o fim da fase') : '';
  if (troca.Celula) {
    const { dia } = troca.Celula;
    const quando = `${noBloco(r.bloco ?? '')} virou ${r.para ?? ''}`;
    return o.alcance === 'DaquiPraFrente' ? `${toda(dia)} ${quando}` : `${semana(dia)} ${quando}${ate}`;
  }
  if (!troca.Dias) return '';
  const { a, b } = troca.Dias;
  return o.alcance === 'DaquiPraFrente' ? `${toda(a)} troca com ${artigo(b)}` : `${toastDaTroca(troca)}${ate}`;
}

/** O cartão "Semana reorganizada" (D8): o que mudou, até quando, e o efeito no passado para quem foi adiada. */
export function cartaoDaTroca(troca: Troca, o: OpcaoDeAlcance_Serialize, r: Rotulos): string {
  return `${oQueMudou(troca, o, r)}: ${efeitoNoCartao(o.efeitos, o.evento, r.hoje)}`;
}

/** `livre`: sem tipo, o dia não é de estudo. */
export const virouTipo = (tipo: TipoDia, livre = false) => (tipo === 'Normal' ? `voltou a ser dia ${livre ? 'livre' : 'normal'}` : `virou ${tipo === 'Revisao' ? 'dia de revisão' : tipo.toLowerCase()}`);

/** O cartão e o toast do dia que mudou de tipo (D8), com o número da semana mostrada. */
export function cartaoDoTipo(dia: string, tipo: TipoDia, s: Pick<Semana_Serialize, 'numero' | 'evento'> & { dias: { dia: string; de_estudo: boolean }[] }, efeitos: Efeito_Serialize[], hoje?: string): { cartao: string; toast: string } {
  const virou = `${semana(dia)} ${virouTipo(tipo, s.dias.some((d) => d.dia === dia && !d.de_estudo))}`;
  // "Sábado 16": o dia de revisão vale só naquela data
  const toast = tipo === 'Revisao' ? `${semana(dia)} ${data(dia).split(' ')[0]} é dia de revisão` : virou;
  // `mudar_semana` não diz o evento do efeito (o de hoje), e o da semana mostrada pode já ser a data
  // limite; quem passa do evento sem passar do limite mostra que ele é a reta final
  const evento = efeitos.some((e) => e.termina && e.passa_do_evento && !e.passa_do_limite) ? 'RetaFinal' : s.evento;
  return { cartao: `${virou} na semana ${s.numero}: ${efeitoNoCartao(efeitos, evento, hoje)}`, toast };
}

/** O que a janela mostra depois de uma recusa: "nada a fazer" não é erro. */
export type Aviso = { tipo: 'nada' | 'recusa' | 'falha'; frase: string };

/** Marcar outra opção: o aviso era da anterior, então sai. */
export const marcarOutra = (marcar: (a: Alcance) => void, avisar: (a: Aviso | undefined) => void) => (alcance: Alcance) => {
  marcar(alcance);
  avisar(undefined);
};

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** O erro do núcleo vira aviso. Só as recusas conhecidas são recusa: o `mudar_semana` devolve
 *  todo erro como código, e uma falha do banco (`sqlite`, `io`, `json`…) não diz nada à pessoa. */
export function respostaDoErro(erro: unknown): Aviso {
  const m = mensagem(erro);
  if (m === 'lote_vazio') return { tipo: 'nada', frase: 'Nada a fazer: a semana já está assim.' };
  if (Object.hasOwn(RECUSAS, m)) return { tipo: 'recusa', frase: RECUSAS[m] };
  return { tipo: 'falha', frase: 'Não deu para gravar. Tente de novo.' };
}

export type Lido = { opcoes: OpcaoDeAlcance_Serialize[] } | { aviso: Aviso };

/** Lê as opções de `alcances` para uma versão dos dados; a mesma versão devolve a mesma leitura
 *  (o efeito repetido do React não pergunta de novo), uma versão nova pergunta de novo. */
export function criarAlcances(c: Pick<typeof commands, 'alcances'>, troca: Troca, agora: () => string = agoraLocal) {
  let ultima: { versao: number | string; lido: Promise<Lido> } | undefined;
  const ler = async (): Promise<Lido> => {
    try {
      return { opcoes: await c.alcances(troca, agora()) };
    } catch (e) {
      const aviso = respostaDoErro(e);
      // ler as opções não grava nada: a falha diz que não deu para ler
      return { aviso: aviso.tipo === 'falha' ? { ...aviso, frase: 'Não deu para ler as opções. Tente de novo.' } : aviso };
    }
  };
  return (versao: number | string): Promise<Lido> => {
    if (ultima?.versao !== versao) ultima = { versao, lido: ler() };
    return ultima.lido;
  };
}

/** Grava a troca no alcance marcado (um `mudar_semana`); a recusa volta como aviso, sem lançar. */
export async function aplicar(c: Pick<typeof commands, 'mudarSemana'>, troca: Troca, alcance: Alcance, agora: string): Promise<{ tipo: 'ok'; efeitos: Efeito_Serialize[] } | Aviso> {
  try {
    return { tipo: 'ok', efeitos: await c.mudarSemana({ Troca: { troca, alcance } }, agora) };
  } catch (e) {
    return respostaDoErro(e);
  }
}

/** Ignora as chamadas enquanto a anterior não terminou (o clique duplo em Aplicar). */
export function umaVez<A extends unknown[], T>(fn: (...args: A) => Promise<T>): (...args: A) => Promise<T | undefined> {
  let ocupado = false;
  return async (...args) => {
    if (ocupado) return undefined;
    ocupado = true;
    try {
      return await fn(...args);
    } finally {
      ocupado = false;
    }
  };
}
