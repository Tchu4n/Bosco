// A tela Configuração lida do banco: a fila de uma matéria, o Histórico, a rotina, os blocos e o plano, relidos quando `versao_dados`
// muda (outra conexão gravou), quando o minuto vira e depois de cada gravação daqui.
import { useEffect, useSyncExternalStore } from 'react';

import type { commands, Configuracao_Serialize, DadosDoPlano_Serialize, EfeitoNaFila_Serialize, Historico_Serialize, Horarios_Serialize, MateriaId, MudancaNaFila_Deserialize, Rotina_Serialize } from '../bindings';
import { fraseDaFalha } from './frases-da-fila';
import { agoraLocal, chaveDeLeitura } from './hoje-do-banco';

const PAGINA = 50;

/** A janela que o Calendário pediu à Configuração. */
export type Pedido = { nova: 'materia' } | { nova: 'atividade'; dia: number; bloco: number };

type Comandos = Pick<typeof commands, 'configuracao' | 'historico' | 'rotina' | 'horarios' | 'dadosDoPlano' | 'versaoDados' | 'mudarFila' | 'desfazerLote' | 'desfazer' | 'refazer'>;
export type EstadoDaConfiguracao = {
  /** `undefined` antes da primeira leitura; `null` sem plano. */
  config?: Configuracao_Serialize | null;
  historico?: Historico_Serialize;
  /** O que os cartões Perfil e Matérias mostram; `null` sem plano. */
  rotina?: Rotina_Serialize | null;
  /** O cartão Blocos e dias; `null` sem plano. */
  horarios?: Horarios_Serialize | null;
  /** O cartão Plano; `null` sem plano. */
  plano?: DadosDoPlano_Serialize | null;
  /** A recusa de uma gravação ou, sem ela, a falha da última leitura. */
  erro?: string;
  /** A `versao_dados` da última leitura: muda quando outra conexão grava. */
  versao?: string;
  /** A versão e o minuto da última leitura: o efeito na grade muda também com o relógio. */
  leitura?: string;
  /** A janela a abrir quando a rotina chegar. */
  pedido?: Pedido;
};

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** A Configuração fora do React, como `criarSemana`. `aoGravar` é o resto do app que a gravação
 *  atinge (o Hoje e o cartão da Semana): a gravação desta conexão não muda `versao_dados`. */
export function criarConfiguracao(c: Comandos, aoGravar: () => Promise<unknown> = async () => undefined, relogio: () => Date = () => new Date()) {
  let estado: EstadoDaConfiguracao = {};
  let materia: MateriaId | null = null; // a da tela; `null` deixa o núcleo escolher
  let quantas = PAGINA;
  let chave: string | undefined; // a última chave de leitura (versão + minuto)
  let pedido = 0; // a resposta de um pedido mais antigo, que chegue depois, é descartada
  let lendo = 0;
  let consultando = false;
  let gravando = false; // um `mudar` ou um `desfazerLote` em curso
  // separadas: a releitura automática limpa a falha de leitura, nunca a recusa
  let recusa: string | undefined;
  let falha: string | undefined;
  const ouvintes = new Set<() => void>();
  const mudar = (parcial: Partial<EstadoDaConfiguracao> = {}) => {
    estado = { ...estado, ...parcial, erro: recusa ?? falha };
    ouvintes.forEach((o) => o());
  };

  async function ler() {
    const meu = ++pedido;
    lendo++;
    try {
      // a versão antes da leitura: uma gravação depois dela muda a chave, e a consulta relê
      const versao = await c.versaoDados();
      const agora = agoraLocal(relogio());
      const leitura = chaveDeLeitura(versao, agora);
      chave = leitura;
      // separadas: a falha do Histórico não esconde a fila
      const [fila, historico, rotina, horarios, plano] = await Promise.allSettled([
        c.configuracao(materia, agora),
        c.historico(quantas, agora),
        c.rotina(agora),
        c.horarios(agora),
        c.dadosDoPlano(agora),
      ]);
      if (meu !== pedido) return;
      const rejeitada = [fila, historico, rotina, horarios, plano].find((r) => r.status === 'rejected');
      falha = rejeitada && mensagem(rejeitada.reason);
      if (rejeitada) chave = undefined; // a próxima consulta tenta de novo
      if (fila.status === 'fulfilled') materia = fila.value?.materia ?? null;
      mudar({
        versao,
        leitura,
        ...(fila.status === 'fulfilled' && { config: fila.value }),
        ...(historico.status === 'fulfilled' && { historico: historico.value }),
        ...(rotina.status === 'fulfilled' && { rotina: rotina.value }),
        ...(horarios.status === 'fulfilled' && { horarios: horarios.value }),
        ...(plano.status === 'fulfilled' && { plano: plano.value }),
      });
    } catch (e) {
      if (meu !== pedido) return;
      chave = undefined;
      falha = mensagem(e);
      mudar();
    } finally {
      lendo--;
    }
  }

  const reler = async () => {
    await aoGravar();
    await ler();
  };

  /** Grava e relê tudo, com ou sem recusa (a IA pode ter gravado no meio). */
  async function gravar<T>(comando: () => Promise<T>, frase: (codigo: string) => string | undefined): Promise<T | undefined> {
    recusa = undefined;
    let resultado: T | undefined;
    let motivo: string | undefined;
    try {
      resultado = await comando();
    } catch (e) {
      motivo = frase(mensagem(e));
    }
    await reler();
    if (motivo) {
      recusa = motivo;
      mudar();
    }
    return resultado;
  }

  /** `gravar` com trava: o clique duplo grava uma vez só. */
  async function comTrava<T>(comando: () => Promise<T>): Promise<T | undefined> {
    if (gravando) return undefined;
    gravando = true;
    try {
      return await gravar(comando, fraseDaFalha);
    } finally {
      gravando = false;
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
      if (consultando || lendo > 0) return;
      consultando = true;
      try {
        // sem fila na tela, lê de novo: o Refazer no Hoje vazio não muda a versão nem o minuto
        if (chaveDeLeitura(await c.versaoDados(), agoraLocal(relogio())) !== chave || estado.config == null) await ler();
      } catch (e) {
        chave = undefined;
        falha = mensagem(e);
        mudar();
      } finally {
        consultando = false;
      }
    },
    /** A tela aberta pelo menu: a matéria da tarefa atual e as primeiras linhas do Histórico. */
    abrir(pedido?: Pedido) {
      materia = null;
      quantas = PAGINA;
      recusa = falha = undefined;
      mudar({ config: undefined, rotina: undefined, horarios: undefined, plano: undefined, pedido });
      return ler();
    },
    /** O pedido foi aberto, ou a pessoa já foi para outra seção: a recusa era da anterior. */
    atender() {
      recusa = undefined;
      mudar({ pedido: undefined });
    },
    escolherMateria(id: MateriaId) {
      materia = id;
      recusa = undefined;
      mudar();
      return ler();
    },
    /** `undefined` quando nada foi gravado; o motivo, se houve, fica em `erro`. */
    mudar: (mudanca: MudancaNaFila_Deserialize): Promise<EfeitoNaFila_Serialize[] | undefined> => comTrava(() => c.mudarFila(mudanca, agoraLocal(relogio()))),
    async desfazerLote(lote: number) {
      await comTrava(() => c.desfazerLote(lote, agoraLocal(relogio())));
    },
    /** Desfazer ou refazer (menu ou Ctrl+Z): cada toque vale; só espera um `mudar` ou `desfazerLote`. */
    async voltar(qual: 'desfazer' | 'refazer') {
      if (gravando) return;
      await gravar(
        () => c[qual](),
        (m) => `Não deu para desfazer ou refazer: ${m}`,
      );
    },
    mostrarMais() {
      quantas += PAGINA;
      return ler();
    },
    /** Depois de gravar num lembrete: só o que está nesta tela; o cartão da Semana e o Hoje não são daqui. */
    atualizar: () => ler(),
    /** Depois de uma gravação feita fora da loja (as janelas): o Hoje, a fila e o Histórico. */
    reler() {
      recusa = undefined;
      return reler();
    },
  };
}

export type LojaDaConfiguracao = ReturnType<typeof criarConfiguracao>;

/** A Configuração de agora: consulta `versao_dados` a cada 500 ms enquanto a tela está montada. */
export function usarConfiguracao(loja: LojaDaConfiguracao) {
  const estado = useSyncExternalStore(loja.assinar, loja.estado);
  useEffect(() => {
    void loja.consultar();
    const id = setInterval(() => void loja.consultar(), 500);
    return () => clearInterval(id);
  }, [loja]);
  return estado;
}
