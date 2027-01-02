// As ações do App que atravessam as telas: o menu, o dia escolhido no Mês e o histórico.
// Fora do React, para o teste dirigir sem montar nada; o App só as liga.
import type { ItemDoMenu } from './Casca';
import type { Pedido } from './configuracao-do-banco';
import type { LojaDaSemana } from './semana-do-banco';

type Dependencias = {
  loja: Pick<LojaDaSemana, 'estaSemana' | 'irPara' | 'voltar' | 'tirarCartao' | 'reorganizada'>;
  /** Relê o dia do Hoje (e a situação, que diz se há plano). */
  reler: () => Promise<unknown>;
  desfazer: () => Promise<void>;
  refazer: () => Promise<void>;
  setAberta: (item: ItemDoMenu) => void;
  /** Pede o foco no título da tela (Hoje, Hoje vazio ou Configuração), depois de ela aparecer. */
  focarHoje: () => void;
  /** Lê a Configuração do zero: a matéria da tarefa atual. Com `pedido`, ela abre a janela pedida. */
  abrirConfiguracao: (pedido?: Pedido) => unknown;
  /** Fecha o aviso da marcação no Hoje ou num lembrete. */
  fecharAviso: () => void;
  /** Diz à página Simulados se ela abre já com a janela de registrar. */
  pedirRegistro: (registrar: boolean) => void;
  /** Faz a próxima releitura consultar o "Ficou de ontem" de novo. */
  perguntarDeNovo: () => void;
};

export function criarNavegacao({ loja, reler, desfazer, refazer, setAberta, focarHoje, abrirConfiguracao, fecharAviso, pedirRegistro, perguntarDeNovo }: Dependencias) {
  // o aviso do Hoje fica para trás: na volta, o Desfazer dele desfaria o que foi gravado na Semana
  const mostrarSemana = () => {
    fecharAviso();
    setAberta('Calendário');
  };
  const abrirHoje = () => {
    setAberta('Hoje');
    focarHoje();
  };
  return {
    /** O menu. A gravação desta conexão não muda `versao_dados`: a tela que abre relê na hora.
     *  O Calendário abre na semana de hoje (D9); o foco vai para o título da tela nova. */
    navegar(item: ItemDoMenu, pedido?: Pedido | { registrar: true }) {
      if (item === 'Calendário') {
        mostrarSemana();
        void loja.estaSemana(true);
      } else if (item === 'Configuração') {
        fecharAviso();
        setAberta(item);
        void abrirConfiguracao(pedido && !('registrar' in pedido) ? pedido : undefined);
        focarHoje();
      } else if (item === 'Simulados') {
        const registrar = pedido !== undefined && 'registrar' in pedido;
        if (registrar) fecharAviso(); // o Desfazer dele agiria por baixo da janela
        pedirRegistro(registrar);
        setAberta(item);
        focarHoje();
      } else if (item === 'Pendências') {
        setAberta(item);
        focarHoje();
      } else {
        abrirHoje();
        // o "Ir para o Hoje" das janelas da fila: a IA pode ter desfeito a resposta do "Ficou de ontem"
        perguntarDeNovo();
        void reler();
      }
    },
    /** Um dia escolhido no Mês (do Hoje ou da Semana): a semana dele, com o foco no título. */
    abrirSemana(dia: string) {
      mostrarSemana();
      void loja.irPara(dia);
    },
    /** "Montar grade", na Semana sem plano, e "Montar o plano", em Pendências: o Hoje vazio, que tem o
     *  caminho para o assistente. */
    montarGrade: abrirHoje,
    /** Qualquer desfazer ou refazer tira o cartão da Semana, também o feito no Hoje (D8). */
    desfazerTudo() {
      loja.tirarCartao();
      return desfazer();
    },
    refazerTudo() {
      loja.tirarCartao();
      return refazer();
    },
    /** O desfazer e o refazer da Semana: relê também o Hoje, cuja situação diz se há plano; desfazer o
     *  "Ficou de ontem" traz a janela de volta, como no Hoje. */
    async voltarNaSemana(qual: 'desfazer' | 'refazer') {
      fecharAviso();
      await loja.voltar(qual);
      perguntarDeNovo();
      await reler();
    },
    /** Uma mudança aplicada na Semana: o cartão e a semana relida, e também o Hoje, pelo mesmo caminho do desfazer. */
    async reorganizada(...textos: Parameters<LojaDaSemana['reorganizada']>) {
      fecharAviso(); // o Desfazer do lembrete passaria a desfazer esta mudança
      await loja.reorganizada(...textos);
      perguntarDeNovo();
      await reler();
    },
  };
}
