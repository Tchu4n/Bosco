// O que a moldura (o sino), a página Pendências e o Hoje dividem: a leitura dos lembretes, as gravações
// e o aviso delas. Mora no App, por cima de qualquer tela (D17 do plano 12).
import { CaretRightIcon } from '@phosphor-icons/react';
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

import { commands, type LinhaDePendencia_Serialize as Linha, type LinhaDeRevisao_Serialize as LinhaDeRevisao, type Pendencias_Serialize, type RespostaDaRevisao } from '../bindings';
import { Aviso, type DadosAviso } from '../componentes/Aviso';
import { agoraLocal, type usarHoje } from './hoje-do-banco';
import { Categorias, type SalvarCategoria } from './modais/Categorias';
import { NovoLembrete, type Inicial, type SalvarLembrete } from './modais/NovoLembrete';
import { fraseDoSino } from './pendencias-do-banco';

const RESPONDIDA: Record<RespostaDaRevisao, string> = { Revisou: 'Revisada', VaiRever: 'Volta na semana seguinte', Dispensou: 'Revisão dispensada' };

export type Pendente = {
  /** `undefined` até a primeira leitura dar certo. */
  pendencias?: Pendencias_Serialize;
  /** O dia (AAAA-MM-DD) da leitura. */
  hoje: string;
  /** O painel do sino. */
  aberto: boolean;
  abrir: () => void;
  fechar: () => void;
  /** Conclui a vez que a linha mostra ou, com `errou`, grava o "Errei de novo". Devolve se gravou. */
  marcar: (linha: Linha, errou: boolean) => Promise<boolean>;
  desmarcar: (linha: Linha) => Promise<boolean>;
  apagar: (linha: Linha) => Promise<boolean>;
  /** Responde à revisão que a tela mostra. Devolve se gravou. */
  responder: (linha: LinhaDeRevisao, resposta: RespostaDaRevisao) => Promise<boolean>;
  desmarcarRevisao: (linha: LinhaDeRevisao) => Promise<boolean>;
  /** Abre a janela Novo lembrete; com `materia`, em "Refazer questão"; com `linha`, a edição dela. Sem a
   *  função, os botões que a abrem não aparecem. */
  abrirLembrete?: (inicial?: Inicial) => void;
  /** Abre a janela Categorias. */
  abrirCategorias?: () => void;
  /** Uma das duas está aberta. */
  janelaAberta?: boolean;
  /** Abre a página Pendências. Sem ela, os botões que a abrem não aparecem. */
  abrirPagina?: () => void;
  /** O aviso da última marcação (do Hoje ou de um lembrete) ou da recusa dela. */
  aviso?: DadosAviso;
  fecharAviso: () => void;
  /** O aviso do que há para hoje, ao abrir o app e quando o dia vira. */
  doDia?: DadosAviso;
  fecharDoDia: () => void;
};

export const PendenciasContexto = createContext<Pendente | undefined>(undefined);

type Props = {
  estado: ReturnType<typeof usarHoje>;
  /** O Desfazer da marcação de uma tarefa. */
  desfazer: () => Promise<void>;
  /** O resto do app que a gravação num lembrete atinge. */
  aoGravar: () => Promise<unknown>;
  abrirPagina?: () => void;
  children: ReactNode;
};

export function ProvedorDePendencias({ estado, desfazer, aoGravar, abrirPagina, children }: Props) {
  const { pendencias, diaDasPendencias, dia, aviso, fecharAviso, doDia, fecharDoDia, gravarLembrete } = estado;
  const [aberto, setAberto] = useState(false);

  const abrir = useCallback(() => {
    fecharDoDia(); // o painel já mostra o que o aviso diria
    setAberto(true);
  }, [fecharDoDia]);
  const fechar = useCallback(() => setAberto(false), []);

  // o que está na fila de cada linha: o segundo toque pega a resposta do primeiro
  const naFila = useRef(new Map<string, Promise<boolean>>());
  const acoes = useMemo(() => {
    // no painel não há aviso com Desfazer: o próprio círculo desmarca (D18)
    const gravar = (chave: string, comando: () => Promise<unknown>, texto: string) => {
      let gravacao = naFila.current.get(chave);
      if (!gravacao) {
        gravacao = gravarLembrete(comando, aberto ? undefined : texto, aoGravar).finally(() => naFila.current.delete(chave));
        naFila.current.set(chave, gravacao);
      }
      return gravacao;
    };
    return {
      // concluir e "Errei de novo" são o mesmo toque na linha
      marcar: (l: Linha, errou: boolean) => gravar(`marcar ${l.id}`, () => commands.marcarLembrete(l.id, l.vez, errou, agoraLocal()), `${errou ? 'Volta na semana seguinte' : 'Feita'}: ${l.lembrete.texto}`),
      desmarcar: (l: Linha) => gravar(`desmarcar ${l.id}`, () => commands.desmarcarLembrete(l.id, l.vez, agoraLocal()), `Desmarcada: ${l.lembrete.texto}`),
      apagar: (l: Linha) => gravar(`apagar ${l.id}`, () => commands.apagarLembrete(l.id, agoraLocal()), `Apagada: ${l.lembrete.texto}`),
      // o `visto` do núcleo é o dia em que a lista foi lida: a meia-noite pode passar antes do clique, e a leitura nova, falhar
      responder: (l: LinhaDeRevisao, resposta: RespostaDaRevisao) => gravar(`responder ${l.assunto}`, () => commands.responderRevisao(l.assunto, resposta, diaDasPendencias, agoraLocal()), `${RESPONDIDA[resposta]}: ${l.nome}`),
      desmarcarRevisao: (l: LinhaDeRevisao) => gravar(`desmarcar revisao ${l.assunto}`, () => commands.desmarcarRevisao(l.assunto, l.resposta?.dia ?? diaDasPendencias, agoraLocal()), `Desmarcada: ${l.nome}`),
    };
  }, [aberto, diaDasPendencias, gravarLembrete, aoGravar]);

  // as janelas moram aqui, por cima de qualquer tela; `vez` recomeça o formulário a cada abertura
  const [janela, setJanela] = useState<{ qual?: 'lembrete' | 'categorias'; vez: number; inicial?: Inicial }>({ vez: 0 });
  const abrirJanela = useCallback(
    (qual: 'lembrete' | 'categorias', inicial?: Inicial) => {
      fecharAviso(); // o Desfazer dele agiria por baixo da janela
      setJanela((j) => ({ qual, vez: j.vez + 1, inicial }));
    },
    [fecharAviso],
  );
  const abrirLembrete = useCallback((inicial?: Inicial) => abrirJanela('lembrete', inicial), [abrirJanela]);
  const abrirCategorias = useCallback(() => abrirJanela('categorias'), [abrirJanela]);
  const fecharJanela = useCallback(() => setJanela((j) => ({ ...j, qual: undefined })), []);
  const janelaAberta = janela.qual !== undefined;
  const salvar = useCallback<SalvarLembrete>((mostrado, dados, texto, aoRecusar) => gravarLembrete(() => commands.salvarLembrete(mostrado, dados, agoraLocal()), texto, aoGravar, aoRecusar), [gravarLembrete, aoGravar]);
  // sem aviso: a janela continua aberta, com a lista à vista
  const salvarCategoria = useCallback<SalvarCategoria>((id, categoria, aoRecusar) => gravarLembrete(() => commands.salvarCategoria(id, categoria), undefined, aoGravar, aoRecusar), [gravarLembrete, aoGravar]);

  // estáveis entre renders: um objeto novo reiniciaria o prazo do aviso
  const dadosDoAviso = useMemo<DadosAviso | undefined>(() => {
    if (!aviso) return undefined;
    if (aviso.de === 'falha') return { texto: aviso.texto, falha: true };
    // o do lembrete não passa pelo Desfazer do Hoje, que tira o cartão "Semana reorganizada"
    return { texto: aviso.texto, aoDesfazer: aviso.de === 'dia' ? () => void desfazer() : () => void gravarLembrete(commands.desfazer, undefined, aoGravar) };
  }, [aviso, desfazer, gravarLembrete, aoGravar]);
  const paraHoje = doDia && !aberto && !janela.qual && pendencias && pendencias.sino.numero > 0 ? fraseDoSino(pendencias.sino) : undefined;
  const dadosDoDia = useMemo<DadosAviso | undefined>(() => (paraHoje ? { texto: paraHoje, acao: { rotulo: 'Ver', Icone: CaretRightIcon, aoClicar: abrir } } : undefined), [paraHoje, abrir]);

  const valor = useMemo<Pendente>(
    () => ({ pendencias, hoje: dia, aberto, abrir, fechar, ...acoes, abrirLembrete, abrirCategorias, abrirPagina, janelaAberta, aviso: dadosDoAviso, fecharAviso, doDia: dadosDoDia, fecharDoDia }),
    [pendencias, dia, aberto, abrir, fechar, acoes, abrirLembrete, abrirCategorias, abrirPagina, janelaAberta, dadosDoAviso, fecharAviso, dadosDoDia, fecharDoDia],
  );
  return (
    <PendenciasContexto value={valor}>
      {children}
      <NovoLembrete aberto={janela.qual === 'lembrete'} vez={janela.vez} inicial={janela.inicial} pendencias={pendencias} hoje={dia} aoFechar={fecharJanela} salvar={salvar} />
      <Categorias aberto={janela.qual === 'categorias'} aoFechar={fecharJanela} categorias={pendencias?.categorias ?? []} salvar={salvarCategoria} />
    </PendenciasContexto>
  );
}

type PropsDoAviso = {
  /** O aviso da própria tela. */
  aviso?: DadosAviso;
  aoFechar: () => void;
  /** Uma janela da tela está na frente: o aviso do dia espera. */
  espera?: boolean;
  /** A janela da tela grava e mostra a própria recusa: todos os avisos esperam, como nas do contexto. */
  segura?: boolean;
};

/** O lugar único dos avisos de uma tela: o da última marcação, o da própria tela e, sem eles, o do dia. */
export function AvisoDaTela({ aviso, aoFechar, espera, segura }: PropsDoAviso) {
  const p = useContext(PendenciasContexto);
  // a região entra na tela vazia, e só depois o aviso: o que já nasce dentro dela o leitor de tela pode não ler.
  // Com prazo, porque o efeito sozinho pode rodar no mesmo passo em que a tela entra
  const [montada, setMontada] = useState(false);
  useEffect(() => {
    const id = setTimeout(() => setMontada(true), 100);
    return () => clearTimeout(id);
  }, []);
  // com uma das duas janelas aberta, o Desfazer agiria por baixo dela: o aviso espera, e o prazo dele não corre
  if (!montada || p?.janelaAberta || segura) return <Aviso aoFechar={aoFechar} />;
  if (p?.aviso) return <Aviso aviso={p.aviso} aoFechar={p.fecharAviso} />;
  if (aviso || !p) return <Aviso aviso={aviso} aoFechar={aoFechar} />;
  return <Aviso aviso={espera ? undefined : p.doDia} aoFechar={p.fecharDoDia} />;
}
