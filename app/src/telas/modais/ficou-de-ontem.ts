// O "Ficou de ontem": só apresentação. Os números (dias, data em que a matéria termina, o tempo
// livre) vêm do núcleo; aqui eles viram frase e a escolha da pessoa vira o destino do comando.
import type { Aberta, BlocosDesde, commands, Destino, Efeito_Serialize, UsoDoTempoLivre } from '../../bindings';
import { duracao } from '../hoje-do-banco';
import { rotuloCurto, tituloDoDia } from '../assistente/formato-data';

/** O que a pessoa marcou para uma tarefa; `dia` fica vazio até a data ser digitada, e `bloco`, depois de uma troca
 *  para um dia sem o bloco marcado. */
export type Escolha = { tipo: 'TempoLivre' | 'Dia' | 'FilaAnda'; dia?: string; bloco?: number };

export const escolhaDoPadrao = (d: Destino): Escolha => (typeof d === 'string' ? { tipo: d, bloco: 0 } : { tipo: 'Dia', dia: d.Dia.dia, bloco: d.Dia.bloco });

export const destinoDe = (e: Escolha): Destino | undefined => (e.tipo !== 'Dia' ? e.tipo : e.dia === undefined || e.bloco === undefined ? undefined : { Dia: { dia: e.dia, bloco: e.bloco } });

/** Os nomes dos blocos que valem em `dia`; sem dia (ou antes de hoje), os de hoje. */
export const nomesEm = (blocos: BlocosDesde[], dia = '') => blocos.reduce((nomes, b) => (b.desde <= dia ? b.nomes : nomes), blocos[0]?.nomes ?? []);

/** A escolha com a mudança. Num dia com outros blocos, o marcado segue o nome dele; se não existe lá, ou se há dois
 *  com o nome, é limpo. */
export function mudarEscolha(blocos: BlocosDesde[], antes: Escolha, parcial: Partial<Escolha>): Escolha {
  const e = { ...antes, ...parcial };
  if (parcial.dia === undefined || antes.bloco === undefined) return e;
  const [de, para] = [nomesEm(blocos, antes.dia), nomesEm(blocos, e.dia)];
  if (de === para) return e;
  const nome = de[antes.bloco];
  const unico = [de, para].every((nomes) => nomes.filter((x) => x === nome).length === 1);
  return { ...e, bloco: unico ? para.indexOf(nome) : undefined };
}

export const todasFilaAnda = (tarefas: Aberta[]): Escolha[] => tarefas.map(() => ({ tipo: 'FilaAnda', bloco: 0 }));

/** As escolhas no formato do comando; `undefined` se alguma ainda não tem data. */
export function paraComando(tarefas: Aberta[], escolhas: Escolha[]): [Aberta['tarefa'], Destino][] | undefined {
  const destinos = escolhas.map(destinoDe);
  return destinos.every((d) => d !== undefined) ? tarefas.map((t, i) => [t.tarefa, destinos[i] as Destino]) : undefined;
}

/** Grava as escolhas (um lote só, com `dia_resolvido`); falha se alguma não tem data. */
export async function resolver(c: Pick<typeof commands, 'resolverFicouDeOntem'>, tarefas: Aberta[], escolhas: Escolha[], agora: string): Promise<void> {
  const lote = paraComando(tarefas, escolhas);
  if (!lote) throw new Error('Falta o dia ou o bloco de uma tarefa.');
  await c.resolverFicouDeOntem(lote, agora);
}

const plural = (n: number) => (n === 1 ? 'dia' : 'dias');

/** `hoje` (AAAA-MM-DD), aqui e abaixo: a data que cai em outro ano aparece com o ano. */
export function fraseDoEfeito(e: Efeito_Serialize, hoje?: string): string {
  if (e.dias === 0) return `${e.nome} não atrasa`;
  const quando = e.termina ? ` (${rotuloCurto(e.termina, hoje)})` : '';
  return e.dias > 0 ? `${e.nome} termina ${e.dias} ${plural(e.dias)} depois${quando}` : `${e.nome} termina ${-e.dias} ${plural(-e.dias)} antes${quando}`;
}

/** O título do aviso Info: as matérias que mudam; se nenhuma muda, que não atrasa. */
export function tituloDoEfeito(efeitos: Efeito_Serialize[], tarefas: Aberta[], hoje?: string): string {
  const afetados = efeitos.filter((e) => e.dias !== 0);
  if (afetados.length > 0) return afetados.map((e) => fraseDoEfeito(e, hoje)).join(' · ');
  const materias = [...new Set(tarefas.map((t) => t.materia))];
  return materias.length === 1 ? `${materias[0]} não atrasa` : 'Nenhuma matéria atrasa';
}

// os códigos (`Erro::tipo`) com que o núcleo recusa uma escolha no `efeito`
const RECUSAS: Record<string, string> = {
  bloco_ja_acabou: 'Esse bloco de hoje já acabou: escolha outro bloco ou outro dia.',
  dia_fora_do_plano: 'Esse dia está fora do plano: escolha de hoje até a data limite.',
};

/** O comando `efeito` recusa a escolha com o código do núcleo (`Erro::tipo`, só letras e `_`);
 *  uma falha de leitura do banco vem como frase e não é recusa. */
export const ehRecusa = (erro: string) => /^[a-z_]+$/.test(erro);

/** Por que o núcleo recusou a escolha. */
export const fraseDaRecusa = (codigo: string) => RECUSAS[codigo] ?? 'Não dá para gravar essa escolha: tente outro dia ou bloco.';

/** O título do aviso Info: a recusa, ou o efeito; `undefined` sem nenhum dos dois. */
export const tituloDoAviso = (efeitos: Efeito_Serialize[] | undefined, recusa: string | undefined, tarefas: Aberta[], hoje?: string) => recusa ?? (efeitos && tituloDoEfeito(efeitos, tarefas, hoje));

/** A linha vermelha da matéria que, com as escolhas, termina depois da data limite (o núcleo diz). */
export const linhaDoLimite = (e: Efeito_Serialize, limite: string, hoje?: string) =>
  e.passa_do_limite && e.termina ? `${e.nome} passa da data limite: termina ${rotuloCurto(e.termina, hoje)}, a data limite é ${rotuloCurto(limite, hoje)}.` : undefined;

export const nomeDoBloco = (blocos: string[], n: number | undefined) => (n === undefined ? '' : (blocos[n] ?? ''));

/** "Sábado 16", a partir de AAAA-MM-DD. */
export function diaCurto(iso: string): string {
  const [semana, resto] = tituloDoDia(iso).split(', ');
  return `${semana} ${resto.split(' ')[0]}`;
}

export const AVISO_SEM_TEMPO_LIVRE = 'Não há tempo livre até a data limite: a tarefa volta para a fila.';

export function linhaTempoLivre(tempoLivre: [string, number] | null, materia: string, blocos: string[]): string {
  if (!tempoLivre) return AVISO_SEM_TEMPO_LIVRE;
  return `${diaCurto(tempoLivre[0])}, ${nomeDoBloco(blocos, tempoLivre[1]).toLowerCase()}: o tempo livre da semana. A fila de ${materia} não muda.`;
}

export function linhaFilaAnda(e: Efeito_Serialize | undefined, materia: string, hoje?: string): string {
  const inicio = `Volta para o início da fila de ${materia}`;
  if (!e) return `${inicio}.`;
  const quando = e.termina ? ` (${rotuloCurto(e.termina, hoje)})` : '';
  return e.dias === 0 ? `${inicio}, que não atrasa.` : `${inicio}, que termina ${Math.abs(e.dias)} ${plural(Math.abs(e.dias))} ${e.dias > 0 ? 'depois' : 'antes'}${quando}.`;
}

export const TITULO_SEM_TEMPO = 'O tempo livre da semana não dá para tudo';

const usados = (u: UsoDoTempoLivre) => u.escolhidos + u.ja_ocupados;
/** O núcleo diz que alguma escolha não cabe nos blocos livres da semana (aviso, não bloqueia). */
export const passaDoTempoLivre = (u: UsoDoTempoLivre | null | undefined) => !!u && u.passa;

/** O corpo do aviso Info: os minutos do núcleo, sem somar regra; só o `passa` decide o tom. */
export function linhaUsoDoTempoLivre(u: UsoDoTempoLivre): string {
  const total = usados(u);
  const base = `Usa ${duracao(total)} das ${duracao(u.total)} livres da semana${u.ja_ocupados > 0 ? ` (${duracao(u.ja_ocupados)} já estavam marcadas)` : ''}`;
  if (!u.passa) return total <= u.total ? `${base}. Sobram ${duracao(u.total - total)}.` : `${base}.`;
  return total > u.total ? `${base}. Passa ${duracao(total - u.total)}.` : `${base}, mas não cabe tudo nos blocos livres.`;
}
