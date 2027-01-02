// O cartão "Histórico de alterações": uma linha por mudança, com o Desfazer em cada uma. Só desenha.
import { Paper, Text, Tooltip, VisuallyHidden } from '@mantine/core';
import {
  ArrowsDownUpIcon,
  ArrowsLeftRightIcon,
  ArrowUUpLeftIcon,
  CalendarBlankIcon,
  CalendarPlusIcon,
  CalendarXIcon,
  ChatIcon,
  CheckIcon,
  ClockCounterClockwiseIcon,
  FlagBannerIcon,
  PencilSimpleIcon,
  PlusIcon,
  PushPinIcon,
  TrashIcon,
  TrayArrowDownIcon,
  UserIcon,
  XIcon,
  type Icon,
} from '@phosphor-icons/react';
import { useEffect, useId, useRef, type Ref } from 'react';

import type { Acao, Historico, LinhaDoHistorico } from '../bindings';
import { Palavra } from '../dicas/Palavra';
import { fraseDaAcao, fraseDoImpedimento, quemEQuando } from '../telas/frases-do-historico';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import c from './HistoricoDeAlteracoes.module.css';
import { Selo } from './Selo';

type Variante = Extract<Acao, string> | keyof Extract<Acao, object>;

const ICONE: Record<Variante, Icon> = {
  CriouPlano: FlagBannerIcon,
  CriouAssunto: PlusIcon,
  ImportouAssuntos: TrayArrowDownIcon,
  ReordenouFila: ArrowsDownUpIcon,
  EditouAssunto: PencilSimpleIcon,
  MudouDeMateria: ArrowsLeftRightIcon,
  ApagouAssunto: TrashIcon,
  Concluiu: CheckIcon,
  Desmarcou: XIcon,
  FezAtividade: CheckIcon,
  DesmarcouAtividade: XIcon,
  MudouGrade: CalendarBlankIcon,
  MudouDia: CalendarXIcon,
  RespondeuOntem: ChatIcon,
  PlanejouDia: CalendarPlusIcon,
  PrendeuTarefa: PushPinIcon,
  MudouPerfil: UserIcon,
  CriouMateria: PlusIcon,
  EditouMateria: PencilSimpleIcon,
  ApagouMateria: TrashIcon,
  MudouRotina: CalendarBlankIcon,
  PosNaGrade: CalendarBlankIcon,
  MudouNomeDoPlano: PencilSimpleIcon,
  MudouDatas: CalendarBlankIcon,
  MudouBlocos: CalendarBlankIcon,
  CriouLembrete: PlusIcon,
  EditouLembrete: PencilSimpleIcon,
  ApagouLembrete: TrashIcon,
  ConcluiuLembrete: CheckIcon,
  DesmarcouLembrete: XIcon,
  CriouCategoria: PlusIcon,
  EditouCategoria: PencilSimpleIcon,
  RespondeuRevisao: CheckIcon,
  DesmarcouRevisao: XIcon,
  MudouIntervalos: CalendarBlankIcon,
  RegistrouSimulado: PlusIcon,
  EditouSimulado: PencilSimpleIcon,
  ApagouSimulado: TrashIcon,
  CriouCategoriaDeSimulado: PlusIcon,
  EditouCategoriaDeSimulado: PencilSimpleIcon,
  ApagouCategoriaDeSimulado: TrashIcon,
  CriouCategoriasDoEnem: PlusIcon,
  Desfez: ArrowUUpLeftIcon,
  Outra: ClockCounterClockwiseIcon,
};

/** Uma mudança: o que foi, quem e quando, e o Desfazer (apagado, com o motivo como dica, quando não dá). */
export function Linha({ linha, frase, hoje, aoDesfazer }: { linha: LinhaDoHistorico; frase: string; hoje: string; aoDesfazer: () => void }) {
  const motivo = linha.impedimento ? fraseDoImpedimento(linha.impedimento) : undefined;
  const idDoMotivo = motivo ? `historico-motivo-${linha.lote}` : undefined;
  const variante = (typeof linha.acao === 'string' ? linha.acao : Object.keys(linha.acao)[0]) as Variante;
  const acao = typeof linha.acao === 'object' ? linha.acao : undefined;
  const semCheck = acao?.ConcluiuLembrete?.errou || (acao?.RespondeuRevisao && acao.RespondeuRevisao.resposta !== 'Revisou');
  return (
    <li className={c.linha}>
      <Selo Icone={semCheck ? XIcon : ICONE[variante]} cor="var(--fundo-superficie)" tamanho={28} />
      <div className={c.texto}>
        <Text className={c.frase}>{frase}</Text>
        <Text className={c.quem}>{quemEQuando(linha.autor, linha.quando, hoje)}</Text>
      </div>
      {/* `aria-disabled` e não `disabled`: o botão fica no Tab, e a dica abre também com o foco */}
      <Tooltip label={motivo} disabled={!motivo} events={{ hover: true, focus: true, touch: false }}>
        <BotaoAdesivo
          type="button"
          className={c.desfazer}
          Icone={ArrowUUpLeftIcon}
          tamanhoSelo={22}
          aria-label={`Desfazer: ${frase}`}
          data-disabled={motivo ? true : undefined}
          aria-disabled={motivo ? true : undefined}
          aria-describedby={idDoMotivo}
          // `detail` 2 ou mais é o resto de um clique duplo: a linha de baixo já subiu para debaixo do cursor
          onClick={motivo ? undefined : (e) => e.detail <= 1 && aoDesfazer()}
        >
          Desfazer
        </BotaoAdesivo>
      </Tooltip>
      {/* a dica só existe aberta: o leitor de tela lê o motivo daqui */}
      {motivo && <VisuallyHidden id={idDoMotivo}>{motivo}</VisuallyHidden>}
    </li>
  );
}

type Props = {
  /** Sem ele (antes da primeira leitura), só o título. */
  historico?: Historico;
  /** Hoje (AAAA-MM-DD), para as datas dizerem o mês ou o ano quando não são os de agora. */
  hoje: string;
  aoDesfazer: (lote: number) => Promise<void>;
  aoMostrarMais: () => Promise<void>;
  /** O título, que recebe o foco pelo item Histórico das Seções. */
  refDoTitulo?: Ref<HTMLHeadingElement>;
  /** Só a página de exemplo: os textos do PNG, que dizem o efeito e o curso (os dados não os têm). */
  frase?: (acao: Acao, hoje: string) => string;
};

export function HistoricoDeAlteracoes({ historico, hoje, aoDesfazer, aoMostrarMais, refDoTitulo, frase = fraseDaAcao }: Props) {
  const titulo = useId();
  const lista = useRef<HTMLUListElement>(null);
  // a posição e o lote da linha do botão clicado (ou a primeira das novas, no "Mostrar mais")
  const foco = useRef<{ i: number; lote?: number }>(undefined);
  // o pedido acaba com a promessa: a linha que ficou (a do meio, ou a recusada) não puxa o foco mais tarde
  const pedir = (pedido: { i: number; lote?: number }, feito: Promise<void>) => {
    // o segundo Enter no mesmo Desfazer (a loja o ignora) não toma o lugar do primeiro pedido
    if (pedido.lote !== undefined && foco.current?.lote === pedido.lote) return;
    foco.current = pedido;
    // sem `setTimeout`, que atrasa numa máquina lenta: a loja avisa o React antes de a promessa acabar,
    // e ele redesenha com o que foi relido numa microtarefa que vem antes desta
    void feito.finally(() => {
      if (foco.current === pedido) foco.current = undefined;
    });
  };
  // a linha (ou o "Mostrar mais") saiu da tela na releitura: o foco não se perde, vai para quem tomou o lugar
  useEffect(() => {
    const alvo = foco.current;
    if (!alvo) return;
    // releitura no meio da gravação: a linha ainda está lá (talvez mais abaixo), o foco espera ela sair
    const i = historico?.linhas.findIndex((l) => l.lote === alvo.lote) ?? -1;
    if (i >= 0) return void (alvo.i = i);
    foco.current = undefined;
    if (document.activeElement !== document.body) return;
    const botoes = lista.current?.querySelectorAll<HTMLElement>('button');
    botoes?.[Math.min(alvo.i, botoes.length - 1)]?.focus();
  }, [historico]);
  return (
    <Paper
      component="section"
      className={`${blocoCss.bloco} ${c.cartao}`}
      aria-labelledby={titulo}
      // Enter segurado: o foco passa para a linha que subiu, e a repetição desfaria essa também
      onKeyDown={(e) => {
        if (e.repeat && e.key === 'Enter') e.preventDefault();
      }}
    >
      <h2 id={titulo} ref={refDoTitulo} tabIndex={-1} className={`${blocoCss.etiqueta} ${c.etiqueta} foco`}>
        <Selo Icone={ClockCounterClockwiseIcon} cor="var(--ligado)" />
        <Palavra id="historico">Histórico de alterações</Palavra>
      </h2>
      <div className={c.rolagem}>
        {historico && (
          <ul ref={lista} className={c.lista}>
            {historico.linhas.map((l, i) => (
              <Linha
                key={l.lote}
                linha={l}
                frase={frase(l.acao, hoje)}
                hoje={hoje}
                aoDesfazer={() => pedir({ i, lote: l.lote }, aoDesfazer(l.lote))}
              />
            ))}
          </ul>
        )}
        {historico?.tem_mais && (
          <BotaoAdesivo
            type="button"
            className={c.mais}
            onClick={() => pedir({ i: historico.linhas.length }, aoMostrarMais())}
          >
            Mostrar mais
          </BotaoAdesivo>
        )}
      </div>
    </Paper>
  );
}
