// A tela Semana lida do banco: a semana vem do comando `semana`, relida quando `versao_dados` muda
// (outra conexão gravou) e quando o minuto (e a data) vira. Nada é calculado aqui além do formato.
import { useEffect, useSyncExternalStore } from 'react';

import { type commands, type Conteudo, type MateriaDaSemana, type Semana_Serialize, type TipoDia, type Troca } from '../bindings';
import { agoraLocal, chaveDeLeitura, dataLocal } from './hoje-do-banco';
import { cartaoDoTipo } from './modais/aplicar-a-troca';
import type { Pilula } from './modais/AplicarATroca';

// os códigos (`Erro::tipo`) com que o núcleo recusa uma mudança na Semana (também na janela "Aplicar a troca")
export const RECUSAS: Record<string, string> = {
  dia_passado: 'Esse dia já passou: o passado não muda.',
  bloco_ja_comecou: 'Esse bloco já começou: escolha um bloco que ainda não começou.',
  dia_nao_trocavel: 'Esse dia não pode ser trocado.',
  materia_inexistente: 'Essa matéria não existe mais: feche a janela e escolha de novo.',
  bloco_inexistente: 'Esse bloco não existe mais na grade: feche a janela e escolha de novo.',
  dia_fora_do_plano: 'Esse dia está fora do plano.',
};

/** Por que o núcleo recusou a mudança; a falha de banco ou de trava chega como texto e pede outra tentativa. */
export const fraseDaRecusa = (codigo: string) => (Object.hasOwn(RECUSAS, codigo) ? RECUSAS[codigo] : 'Não deu para gravar. Tente de novo.');

const MESES = ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'];
const data = (iso: string) => {
  const [ano, mes, dia] = iso.split('-').map(Number);
  return new Date(ano, mes - 1, dia);
};
/** AAAA-MM-DD `dias` depois de `iso` (antes, se negativo). */
export const somarDias = (iso: string, dias: number) => {
  const d = data(iso);
  d.setDate(d.getDate() + dias);
  return dataLocal(d);
};

/** As pílulas da barra: "Semana N de M", "11 a 17 de janeiro" e "K semanas até <evento da semana mostrada>". */
export function pilulasDaSemana(s: Semana_Serialize): [string, string, string] {
  const seg = data(s.segunda);
  const dom = data(somarDias(s.segunda, 6));
  const mesmoMes = seg.getMonth() === dom.getMonth();
  const de = mesmoMes ? `${seg.getDate()}` : `${seg.getDate()} de ${MESES[seg.getMonth()]}`;
  const k = s.semanas_ate_evento;
  return [
    `Semana ${s.numero} de ${s.total}`,
    `${de} a ${dom.getDate()} de ${MESES[dom.getMonth()]}`,
    `${k} ${k === 1 ? 'semana' : 'semanas'} até a ${s.evento === 'RetaFinal' ? 'reta final' : 'data limite'}`,
  ];
}

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

const NOMES = { Revisao: 'Revisão', Simulado: 'Simulado', Livre: 'Livre' } as const;
/** A pílula do conteúdo na janela: a matéria com o ícone e a cor dela; o resto, neutra. */
export function pilulaDo(conteudo: Conteudo, materias: MateriaDaSemana[]): Pilula {
  if (typeof conteudo === 'string') return { nome: NOMES[conteudo], icone: '', cor: '' };
  if (conteudo.AtividadeFixa !== undefined) return { nome: conteudo.AtividadeFixa, icone: '', cor: '' };
  const m = materias.find((x) => x.id === conteudo.Materia);
  return { nome: m?.nome ?? '', icone: m?.icone ?? '', cor: m?.cor ?? '' };
}

/** Uma célula da semana: o dia (AAAA-MM-DD) e o bloco. */
export type Celula = { dia: string; bloco: number };
/** O menu aberto, um de cada vez: o de uma célula, o do tipo do dia (no nome) ou o da troca (na alça). */
export type MenuAberto = (Celula & { doDia?: undefined }) | { dia: string; bloco?: undefined; doDia: 'tipo' | 'troca' };
/** A troca pedida (de uma célula, com as pílulas e o bloco; ou de dois dias), com o que a janela "Aplicar a troca" mostra.
 *  A `chave` é de quem recebe o foco quando ela fecha: `dia:bloco` da célula ou `dia:troca` da alça. */
export type TrocaAberta = { chave: string; troca: Troca; de?: Pilula; para?: Pilula; bloco?: string; deTempoLivre?: boolean };

/** Quem recebe o foco quando a janela fecha: a célula, a alça ou o nome do dia, ou o título "Semana N" se ela não está mais na tela. */
export const alvoDoFoco = (chave: string, titulo: HTMLElement | null, raiz: Pick<Document, 'querySelector'> = document) => raiz.querySelector<HTMLElement>(`[data-celula="${chave}"]`) ?? titulo;

type Comandos = Pick<typeof commands, 'semana' | 'versaoDados' | 'desfazer' | 'refazer' | 'mudarSemana'>;
export type EstadoDaSemana = {
  /** O dia (AAAA-MM-DD) cuja semana está na tela. */
  dia: string;
  semana?: Semana_Serialize;
  /** O lado para onde a pessoa andou na tela aberta; quem chega de outra tela ou pelo Mês não tem. */
  sentido?: 'antes' | 'depois';
  /** O texto do cartão "Semana reorganizada": a última mudança feita nesta sessão. */
  cartao?: string;
  /** O toast com Desfazer da última mudança; sai com o cartão, no prazo, ou quando o Desfazer já não seria dela. */
  toast?: string;
  erro?: string;
  /** A semana veio de um dia escolhido no Mês: o foco vai para o título "Semana N". */
  focar?: boolean;
  /** A `versao_dados` da última leitura: a janela "Aplicar a troca" relê as opções quando muda. */
  versao?: string;
  menu?: MenuAberto;
  /** A janela "Aplicar a troca" aberta: a célula, ou os dois dias, ficam com o lápis. */
  troca?: TrocaAberta;
  /** O dia (AAAA-MM-DD) com a janela "Estudar neste dia" aberta. */
  estudando?: string;
  /** A `chave` da troca (a célula ou a alça) ou `dia:tipo` (o nome do dia) que recebe o foco depois de a janela fechar. */
  focarCelula?: string;
};

/** A Semana fora do React, para o teste dirigir sem montar nada: o hook só a assina. */
export function criarSemana(c: Comandos, relogio: () => Date = () => new Date()) {
  let estado: EstadoDaSemana = { dia: dataLocal(relogio()) };
  // o dia da última leitura pedida: a resposta de um pedido mais antigo, que chegue depois, é descartada
  let alvo = estado.dia;
  let chave: string | undefined; // a última chave de leitura (versão + minuto)
  let consultando = false;
  let lendo = 0; // leituras a caminho
  // a `versao_dados` logo depois da nossa gravação; se mudar, outra conexão gravou e o cartão perde o sentido
  let versaoDoCartao: string | undefined;
  // da gravação do tipo do dia (ou do fim da de "Aplicar a troca") até o cartão e o toast entrarem: nesse
  // meio-tempo, desfazer ou abrir outra mudança deixaria o toast desfazendo o lote errado
  let gravando = false;
  const ouvintes = new Set<() => void>();
  const mudar = (parcial: Partial<EstadoDaSemana>) => {
    estado = { ...estado, ...parcial };
    ouvintes.forEach((o) => o());
  };
  const tirarCartao = () => {
    versaoDoCartao = undefined;
    if (estado.cartao !== undefined) mudar({ cartao: undefined, toast: undefined });
  };

  async function ler(dia = alvo, focar = false) {
    alvo = dia;
    // desliga antes de ler: cada pedido de foco liga de novo, e a tela vê a mudança
    if (estado.focar) mudar({ focar: false });
    // já, e não com a resposta: a tela monta com a semana de antes, que deslizaria ao abrir
    if (focar && estado.sentido) mudar({ sentido: undefined });
    // quem chega pelo menu ou pelo Mês pode ter gravado outra coisa no Hoje: o Desfazer do toast seria dela
    if (focar && estado.toast !== undefined) mudar({ toast: undefined });
    lendo++;
    try {
      // a versão antes da semana: uma gravação depois dela muda a chave, e a consulta relê
      const versao = await c.versaoDados();
      const agora = agoraLocal(relogio());
      chave = chaveDeLeitura(versao, agora);
      const semana = await c.semana(dia, agora);
      // o menu e o pedido de foco são da semana que estava na tela; a releitura da mesma semana os mantém
      const antes = estado.semana?.segunda;
      const outra = semana.segunda !== antes;
      const sentido = focar || !antes ? undefined : semana.segunda > antes ? 'depois' : 'antes';
      if (dia === alvo) mudar({ dia, semana, versao, erro: undefined, focar, ...(outra && { sentido, menu: undefined, focarCelula: undefined }) });
    } catch (e) {
      chave = undefined; // a próxima consulta tenta de novo
      if (dia === alvo) mudar({ erro: mensagem(e) });
    } finally {
      lendo--;
    }
  }

  return {
    estado: () => estado,
    assinar: (o: () => void) => {
      ouvintes.add(o);
      return () => void ouvintes.delete(o);
    },
    /** O passo do relógio de 500 ms: relê se a versão ou o minuto mudou. */
    async consultar() {
      // com uma leitura a caminho (a do menu, ao abrir a tela), ela já traz a versão atual
      if (consultando || lendo > 0) return;
      consultando = true;
      try {
        const versao = await c.versaoDados();
        if (versaoDoCartao !== undefined && versao !== versaoDoCartao) tirarCartao();
        if (chaveDeLeitura(versao, agoraLocal(relogio())) !== chave) await ler();
      } catch (e) {
        mudar({ erro: mensagem(e) });
      } finally {
        consultando = false;
      }
    },
    /** As setas: a semana anterior (-1) ou a seguinte (1), se ainda tem dias no plano. */
    async ir(passo: -1 | 1) {
      const s = estado.semana;
      if (!s) return;
      // com uma leitura das setas a caminho, anda a partir dela: o clique duplo anda duas semanas
      const pendente = alvo !== estado.dia;
      // o núcleo traz a semana da ponta para um dia fora do plano: o clique a mais relê a última semana
      if (!pendente && !(passo < 0 ? s.anterior : s.seguinte)) return;
      await ler(somarDias(pendente ? alvo : s.segunda, 7 * passo));
    },
    /** A semana de hoje: o botão "Esta semana", ou o item Calendário do menu, que pede o foco no título. */
    estaSemana: (focar = false) => ler(dataLocal(relogio()), focar),
    /** Um dia escolhido no Mês (do Hoje ou da Semana): a semana dele, com o foco no título. */
    irPara: (dia: string) => ler(dia, true),
    /** Um desfazer ou refazer feito em outra tela (o Hoje): o cartão sai e não volta. */
    tirarCartao,
    /** Desfazer ou refazer (menu ou Ctrl+Z): o cartão sai e não volta; a semana é relida. Com a janela aberta ou gravando, nada. */
    async voltar(qual: 'desfazer' | 'refazer') {
      if (estado.troca || estado.estudando || gravando) return;
      tirarCartao();
      let falha: string | undefined;
      try {
        await c[qual]();
      } catch (e) {
        falha = `Não deu para desfazer ou refazer: ${mensagem(e)}`;
      }
      await ler();
      if (falha) mudar({ erro: falha });
    },
    /** Clicar numa célula editável: o menu dela abre. */
    abrirMenu: (dia: string, bloco: number) => mudar({ menu: { dia, bloco }, focarCelula: undefined }),
    /** Clicar no nome do dia ou na alça dele. */
    abrirMenuDoDia: (dia: string, doDia: 'tipo' | 'troca') => mudar({ menu: { dia, doDia }, focarCelula: undefined }),
    fecharMenu: () => mudar({ menu: undefined }),
    fecharToast: () => mudar({ toast: undefined }),
    /** Escolher o tipo do dia: grava na hora, sem janela (D3), e devolve os textos para `reorganizada`,
     *  que quem chama tem de chamar: é ela que libera o Desfazer. O clique duplo grava uma vez só.
     *  O tipo que o dia já tem só fecha o menu; a recusa e a falha vão para o aviso. Não rejeita. */
    async mudarTipo(tipo: TipoDia) {
      const { menu, semana } = estado;
      if (gravando || !menu || !semana) return undefined;
      gravando = true;
      mudar({ menu: undefined, toast: undefined });
      try {
        return cartaoDoTipo(menu.dia, tipo, semana, await c.mudarSemana({ TipoDoDia: { dia: menu.dia, tipo } }, agoraLocal(relogio())), dataLocal(relogio()));
      } catch (e) {
        gravando = false;
        if (mensagem(e) !== 'lote_vazio') mudar({ erro: fraseDaRecusa(mensagem(e)) });
        return undefined;
      }
    },
    /** Soltar o dia `a` sobre o `b`, ou escolher `b` no menu da alça de `a`: abre "Aplicar a troca". */
    trocarDias(a: string, b: string) {
      if (a !== b && !gravando) mudar({ menu: undefined, toast: undefined, troca: { chave: `${a}:troca`, troca: { Dias: { a, b } } } });
    },
    /** Escolher no menu: fecha o menu e abre "Aplicar a troca", também com o que a célula já tem (dá para ampliar o alcance). */
    escolher(conteudo: Conteudo) {
      if (gravando) return;
      const m = estado.menu;
      const s = estado.semana;
      const d = s?.dias.find((y) => y.dia === m?.dia);
      const x = d?.celulas.find((y) => y.bloco === m?.bloco);
      if (!m || m.bloco === undefined || !s || !d || !x) return mudar({ menu: undefined });
      const troca: TrocaAberta = {
        chave: `${m.dia}:${m.bloco}`,
        troca: { Celula: { dia: m.dia, bloco: m.bloco, conteudo } },
        de: pilulaDo(x.conteudo, s.materias),
        para: pilulaDo(conteudo, s.materias),
        bloco: d.blocos[m.bloco]?.nome ?? '',
        deTempoLivre: x.tempo_livre,
      };
      mudar({ menu: undefined, toast: undefined, troca });
    },
    /** Cancelar, Esc ou o X: a janela fecha sem gravar, o lápis sai e o foco volta à célula ou à alça. */
    fecharTroca: () => mudar({ troca: undefined, focarCelula: estado.troca?.chave }),
    /** "Estudar neste dia…", no menu do nome do dia. Com uma gravação a caminho, nada. */
    abrirEstudar(dia: string) {
      if (!gravando) mudar({ menu: undefined, toast: undefined, focarCelula: undefined, estudando: dia });
    },
    /** Cancelar, Esc ou o X: fecha sem gravar, e o foco volta ao nome do dia. */
    fecharEstudar: () => mudar({ estudando: undefined, focarCelula: estado.estudando && `${estado.estudando}:tipo` }),
    /** A tela já pôs o foco pedido em `focarCelula`. */
    focou: () => mudar({ focarCelula: undefined }),
    /** Uma mudança desta sessão foi gravada: a janela fecha, o cartão mostra o efeito dela e a
     *  semana é relida (a gravação desta conexão não muda `versao_dados`). Não rejeita: a falha vai para o aviso. */
    async reorganizada(texto: string, toast?: string) {
      gravando = true;
      if (estado.troca) mudar({ troca: undefined, focarCelula: estado.troca.chave });
      if (estado.estudando) mudar({ estudando: undefined, focarCelula: `${estado.estudando}:tipo` });
      let falha: string | undefined;
      try {
        versaoDoCartao = await c.versaoDados();
      } catch (e) {
        falha = mensagem(e);
        versaoDoCartao = estado.versao; // a da última leitura: a nossa gravação não a muda
      }
      gravando = false;
      mudar({ cartao: texto, toast });
      await ler();
      if (falha) mudar({ erro: falha });
    },
  };
}

export type LojaDaSemana = ReturnType<typeof criarSemana>;

/** A Semana de agora, sempre atual: consulta `versao_dados` a cada 500 ms enquanto a tela está montada.
 *  A loja vem do App, para o cartão durar enquanto o app está aberto (D8). */
export function usarSemana(loja: LojaDaSemana) {
  const estado = useSyncExternalStore(loja.assinar, loja.estado);
  useEffect(() => {
    void loja.consultar();
    const id = setInterval(() => void loja.consultar(), 500);
    return () => clearInterval(id);
  }, [loja]);
  return { ...estado, loja };
}
