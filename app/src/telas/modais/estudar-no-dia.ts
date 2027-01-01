// "Estudar neste dia" (Plano 8): as opções, as frases e o estado da janela, sem React. O que cabe no
// dia, o que sai e o efeito vêm do núcleo (`dia_livre` e `planejar_dia`); aqui nada é decidido.
import type { commands, DiaLivre_Serialize, Escolha_Deserialize, ParteDoAssunto_Serialize } from '../../bindings';
import { tituloDoDia } from '../assistente/formato-data';
import { frasesDaFila } from '../frases-do-efeito';
import { agoraLocal, dataLocal } from '../hoje-do-banco';
import { comBloco, data } from './aplicar-a-troca';

/** "Sábado" e "26 de dezembro"; `em` é "no" no fim de semana e "na" nos outros dias. */
const partesDoDia = (iso: string) => {
  const [semana, resto] = tituloDoDia(iso).split(', ');
  return { semana: semana.toLowerCase(), resto, em: /^(Sábado|Domingo)$/.test(semana) ? 'no' : 'na' };
};

export function tituloDaJanela(dia: string): string {
  const { semana, resto, em } = partesDoDia(dia);
  return `Estudar ${em} ${semana}${em === 'na' ? '-feira' : ''}, ${resto}`;
}

export function toastDoDia(dia: string, quantas: number): string {
  const { semana, resto, em } = partesDoDia(dia);
  return `${quantas === 0 ? 'Nenhuma tarefa' : `${quantas} ${quantas === 1 ? 'tarefa' : 'tarefas'}`} ${em} ${semana} ${resto.split(' ')[0]}`;
}

export type Materia = { id: number; nome: string };
export type Opcao = {
  value: string;
  /** O que o seletor fechado mostra: "Física: Leis de Newton · parte 2 de 2". */
  label: string;
  nome: string;
  /** Onde a busca procura: a matéria e o nome, sem o "parte N de M". */
  procura: string;
  /** Na lista, embaixo do nome: a data e a parte. */
  detalhe: string;
  atrasada: boolean;
  /** O assunto que está no próprio bloco: não entra na conta dos 10. */
  doBloco: boolean;
};
export type Grupo = { group: string; items: Opcao[] };

const parteDe = (p: ParteDoAssunto_Serialize) => (p.partes > 1 ? `parte ${p.parte} de ${p.partes}` : '');
export const rotuloDoAssunto = (p: ParteDoAssunto_Serialize, materia: string) => [`${materia}: ${p.nome}`, parteDe(p)].filter(Boolean).join(' · ');

const EVENTO = { RetaFinal: 'reta final', DataLimite: 'data limite' };

/** Tudo o que o seletor do bloco conhece, por matéria, na ordem do núcleo. O assunto do próprio bloco
 *  entra uma vez só, em primeiro, com a parte dele (o `Select` não aceita valor repetido). */
export function gruposDoBloco(lido: DiaLivre_Serialize, bloco: number, materias: Materia[], hoje: string): Grupo[] {
  const dele = lido.blocos[bloco]?.tarefas[0];
  const opcao = (p: ParteDoAssunto_Serialize, materia: string, atrasada: boolean): Opcao => ({
    value: String(p.assunto),
    label: rotuloDoAssunto(p, materia),
    nome: p.nome,
    procura: `${materia}: ${p.nome}`,
    detalhe: [p.quando ? data(p.quando, hoje) : '', parteDe(p)].filter(Boolean).join(' · '),
    atrasada,
    doBloco: p.assunto === dele?.assunto,
  });
  const grupos = lido.materias.map((m) => {
    const termina = m.termina ? `termina ${data(m.termina, hoje)}, depois da ${EVENTO[lido.evento]}` : 'não termina: faltam blocos na grade';
    const resto = m.assuntos.filter((a) => a.assunto !== dele?.assunto);
    const primeiro = dele?.materia === m.materia ? [opcao(dele, m.nome, m.atrasada)] : [];
    return { group: m.atrasada ? `${m.nome} · ${termina}` : m.nome, items: [...primeiro, ...resto.map((a) => opcao(a, m.nome, m.atrasada))] };
  });
  // a matéria dele não tem mais nada a oferecer: o núcleo não a manda, e o nome vem da semana
  if (dele && !lido.materias.some((m) => m.materia === dele.materia)) {
    const nome = materias.find((m) => m.id === dele.materia)?.nome ?? '';
    grupos.unshift({ group: nome, items: [opcao(dele, nome, false)] });
  }
  return grupos;
}

export const QUANTOS_SEM_BUSCA = 10;
const semAcento = (s: string) => s.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();

/** D4: sem busca, os 10 primeiros de cada matéria; a busca procura em todos. */
export function filtrar(grupos: Grupo[], busca: string): Grupo[] {
  const q = semAcento(busca.trim());
  return grupos
    .map((g) => {
      if (q) return { ...g, items: g.items.filter((i) => semAcento(i.procura).includes(q)) };
      const dele = g.items.filter((i) => i.doBloco);
      return { ...g, items: [...dele, ...g.items.filter((i) => !i.doBloco).slice(0, QUANTOS_SEM_BUSCA)] };
    })
    .filter((g) => g.items.length > 0);
}

export const opcoesDoBloco = (lido: DiaLivre_Serialize, bloco: number, busca: string, materias: Materia[] = [], hoje: string = dataLocal()) => filtrar(gruposDoBloco(lido, bloco, materias, hoje), busca);

const PLANO_MUDOU = 'O plano mudou. Confira de novo.';
const DIA_FECHADO = 'Este dia não pode mais receber tarefas.';
/** Os códigos (`Erro::tipo`) com que a gravação diz que o plano já não é o que a janela mostra. */
const MUDOU = ['escolha_nao_vale', 'bloco_ja_acabou', 'bloco_inexistente'];
const fecha = (codigo: string) => codigo === 'dia_passado' || codigo === 'dia_nao_trocavel';
const codigoDe = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** "A manhã já acabou."; o nome que não é do período fica "O bloco Plantão já acabou.". */
const jaAcabou = (nome: string) => `${['manhã', 'tarde', 'noite'].includes(nome.toLowerCase()) ? `A ${nome.toLowerCase()}` : `O ${comBloco(nome)}`} já acabou.`;

export type EstadoDaJanela = {
  lido?: DiaLivre_Serialize;
  escolhas: Escolha_Deserialize[];
  /** A leitura das escolhas de agora ainda não chegou: o que está na tela é o efeito de antes. */
  pendente: boolean;
  gravando: boolean;
  /** A escolha que caiu (D5) ou a gravação que falhou: fica até a próxima escolha. */
  aviso?: string;
  /** A última leitura falhou. */
  semLeitura?: string;
  /** O dia não abre mais: só resta fechar. */
  fechado?: string;
};

export const podeAplicar = (e: EstadoDaJanela) => !!e.lido?.muda && !e.lido.ontem_sem_resposta && !e.pendente && !e.gravando && !e.semLeitura && !e.fechado;

type Comandos = Pick<typeof commands, 'diaLivre' | 'planejarDia' | 'versaoDados'>;

/** A janela fora do React: o componente só a assina e desenha. */
export function criarDiaLivre(c: Comandos, dia: string, agora: () => string = agoraLocal) {
  let estado: EstadoDaJanela = { escolhas: [], pendente: false, gravando: false };
  let pedido = 0; // só a resposta do último pedido vale
  let daPessoa = false; // há uma escolha ainda sem resposta
  let versaoLida: string | undefined;
  const ouvintes = new Set<() => void>();
  const mudar = (parcial: Partial<EstadoDaJanela>) => {
    estado = { ...estado, ...parcial };
    ouvintes.forEach((o) => o());
  };

  /** Por que as escolhas de `cairam` saíram, sem repetir a frase. "Saiu" só quando dá para afirmar: o
   *  bloco segue aberto, o assunto não está em bloco nenhum e ninguém gravou desde a leitura anterior. */
  function motivos(lido: DiaLivre_Serialize, mesmoPlano: boolean): string {
    const antes = estado.lido;
    const conhecidas = antes ? [...antes.materias.flatMap((m) => m.assuntos), ...antes.blocos.flatMap((b) => b.tarefas)] : [];
    const frases = lido.cairam.map((b) => {
      const bloco = lido.blocos[b];
      if (bloco?.estado === 'JaAcabou') return jaAcabou(bloco.bloco.nome);
      const assunto = estado.escolhas.find((e) => e.bloco === b)?.assunto;
      const nome = conhecidas.find((p) => p.assunto === assunto)?.nome;
      const saiu = bloco?.estado === 'Aberto' && !lido.blocos.some((x) => x.tarefas.some((t) => t.assunto === assunto));
      return daPessoa && mesmoPlano && saiu && nome ? `${nome} saiu: agora está planejado para antes deste dia.` : PLANO_MUDOU;
    });
    return [...new Set(frases)].join(' ');
  }

  async function ler() {
    const este = ++pedido;
    const { escolhas } = estado;
    try {
      const versao = await c.versaoDados();
      const lido = await c.diaLivre(dia, escolhas, agora());
      if (este !== pedido) return;
      // o `planejar_dia` é estrito: o que caiu sai da lista antes de qualquer Aplicar
      const caiu = lido.cairam.length > 0;
      let aviso = estado.aviso;
      if (caiu) {
        // gravaram enquanto o dia era lido? Então a queda pode não ser da escolha
        const depois = await c.versaoDados();
        if (este !== pedido) return;
        aviso = motivos(lido, versao === versaoLida && depois === versao);
      }
      versaoLida = versao; // a de antes da leitura: o que for gravado no meio aparece na próxima
      daPessoa = false;
      mudar({ lido, aviso, escolhas: caiu ? escolhas.filter((e) => !lido.cairam.includes(e.bloco)) : escolhas, pendente: false, semLeitura: undefined, fechado: undefined });
    } catch (e) {
      if (este !== pedido) return;
      if (fecha(codigoDe(e))) mudar({ fechado: DIA_FECHADO, pendente: false });
      else mudar({ semLeitura: 'Não deu para ler o dia. Tente de novo.', pendente: false });
    }
  }

  return {
    estado: () => estado,
    assinar: (o: () => void) => {
      ouvintes.add(o);
      return () => void ouvintes.delete(o);
    },
    /** Na abertura, e quando a `versao_dados` ou o minuto mudam. */
    ler,
    /** Pôr um assunto no bloco, ou esvaziá-lo: relê com todas as escolhas. */
    escolher(bloco: number, assunto: number | null): Promise<void> {
      if (estado.gravando) return Promise.resolve();
      daPessoa = true;
      mudar({ escolhas: [...estado.escolhas.filter((e) => e.bloco !== bloco), { bloco, assunto }], pendente: true, aviso: undefined });
      return ler();
    },
    /** Grava as escolhas; devolve os textos do cartão e do toast. Sem o que gravar (o segundo clique
     *  de um duplo) ou recusado, nada. Depois de gravar, `gravando` fica ligado até a janela sair. */
    async aplicar(): Promise<{ cartao: string; toast: string } | undefined> {
      const { lido, escolhas } = estado;
      if (!lido || !podeAplicar(estado)) return undefined;
      mudar({ gravando: true, aviso: undefined });
      try {
        const hora = agora();
        const efeitos = await c.planejarDia(dia, escolhas, hora);
        const cartao = frasesDaFila(efeitos, hora.slice(0, 10))
          .map((f) => `${f.texto}.`)
          .join(' ');
        return { cartao, toast: toastDoDia(dia, lido.blocos.reduce((n, b) => n + b.tarefas.length, 0)) };
      } catch (e) {
        const codigo = codigoDe(e);
        if (fecha(codigo)) mudar({ gravando: false, fechado: DIA_FECHADO });
        else if (MUDOU.includes(codigo) || codigo === 'lote_vazio' || codigo === 'ontem_sem_resposta') {
          mudar({ gravando: false, pendente: true, aviso: MUDOU.includes(codigo) ? PLANO_MUDOU : undefined });
          await ler();
        } else mudar({ gravando: false, aviso: 'Não deu para gravar. Tente de novo.' });
        return undefined;
      }
    },
  };
}
