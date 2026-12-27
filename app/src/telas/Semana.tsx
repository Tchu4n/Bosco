import { Alert, Text, Title, Tooltip } from '@mantine/core';
import { CalendarBlankIcon, CalendarCheckIcon, CalendarDotsIcon, CaretLeftIcon, CaretRightIcon, CheckIcon, InfoIcon, TimerIcon, type Icon } from '@phosphor-icons/react';
import { useCallback, useEffect, useMemo, useRef, type ReactNode, type Ref } from 'react';

import { usarAtalhosDeHistorico } from '../atalhos';
import { commands, type Mes, type Semana_Serialize, type TipoDia } from '../bindings';
import { Aviso } from '../componentes/Aviso';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { BotaoRedondo } from '../componentes/BotaoRedondo';
import { CalendarioDoMes } from '../componentes/CalendarioDoMes';
import deslize from '../componentes/deslize.module.css';
import { DiaDaSemana, type AcoesDaSemana } from '../componentes/DiaDaSemana';
import { Selo } from '../componentes/Selo';
import { AjudaDaTela } from '../dicas/AjudaDaTela';
import d from '../dicas/dicas.module.css';
import { Palavra } from '../dicas/Palavra';
import { Casca, type ItemDoMenu } from './Casca';
import type { Pedido } from './configuracao-do-banco';
import { agoraLocal, chaveDeLeitura, dataLocal } from './hoje-do-banco';
import v from './HojeVazio.module.css';
import { toastDaTroca } from './modais/aplicar-a-troca';
import { AplicarATroca } from './modais/AplicarATroca';
import { EstudarNoDia } from './modais/EstudarNoDia';
import c from './Semana.module.css';
import { alvoDoFoco, pilulasDaSemana, usarSemana, type LojaDaSemana } from './semana-do-banco';

const ICONES_DAS_PILULAS: Icon[] = [CalendarBlankIcon, CalendarDotsIcon, TimerIcon];
const selo = (Icone: Icon) => <Selo Icone={Icone} cor="var(--fundo-superficie)" tamanho={22} />;

type Props = {
  /** O plano ainda não existe (`hoje` diz `SemPlano`): o estado vazio. */
  semPlano: boolean;
  /** A semana do núcleo; antes da primeira leitura, só a barra e o título. */
  semana?: Semana_Serialize;
  /** O lado para onde a pessoa andou: os dias entram deslizando dele. */
  sentido?: 'antes' | 'depois';
  /** O texto do cartão "Semana reorganizada"; sem ele, o cartão não existe. */
  cartao?: string;
  naoLidas: number;
  /** Hoje (AAAA-MM-DD), para o calendário do Mês. */
  hoje: string;
  carregarMes: (ano: number, mes: number, hoje: string) => Promise<Mes>;
  /** As setas: a semana anterior (-1) ou a seguinte (1). */
  aoIr: (passo: -1 | 1) => void;
  aoEstaSemana: () => void;
  /** "Montar grade", no vazio: volta ao Hoje vazio, que tem o caminho para o assistente. */
  aoMontarGrade: () => void;
  /** O menu: Hoje ou Calendário. */
  aoNavegar: (item: ItemDoMenu) => void;
  /** Um dia escolhido no Mês: a semana dele. */
  aoEscolherDia: (dia: string) => void;
  /** O título "Semana N", que recebe o foco quando a semana vem do Mês. */
  refDoTitulo?: Ref<HTMLHeadingElement>;
  aoDesfazer?: () => void;
  aoRefazer?: () => void;
  aviso?: string;
  /** Só a página de exemplo: o app não desenha as Metas da semana até elas existirem (D8). */
  metas?: ReactNode;
  /** Trocar a matéria de uma célula, o tipo do dia e dois dias (D2 a D7); sem isto, nada nos dias é clicável. */
  edicao?: AcoesDaSemana;
};

/** Tela Semana (docs/design/telas/Semana*.png). Só mostra o que recebe; nada é calculado aqui. */
export function Semana({ semPlano, semana: s, sentido, cartao, naoLidas, hoje, carregarMes, aoIr, aoEstaSemana, aoMontarGrade, aoNavegar, aoEscolherDia, refDoTitulo, aoDesfazer, aoRefazer, aviso, metas, edicao }: Props) {
  if (semPlano)
    return (
      <Casca larga ativo="Calendário" aoNavegar={aoNavegar} pilulas={[['Plano ainda não criado', InfoIcon]]} naoLidas={0} atalhos={false} aoDesfazer={aoDesfazer} aoRefazer={aoRefazer} aviso={aviso}>
        <Title order={1} className={v.titulo}>
          Semana
        </Title>
        <section className={v.cartao}>
          <div className={v.icone}>
            <CalendarBlankIcon size={44} />
          </div>
          <Title order={2} className={v.chamada}>
            Sem grade semanal
          </Title>
          <Text className={v.frase}>Diga que matéria vai em cada bloco e o Bosco distribui os assuntos da fila.</Text>
          <div className={v.botoes}>
            <BotaoAdesivo tipo="aceitar" Icone={CheckIcon} onClick={aoMontarGrade}>
              Montar grade
            </BotaoAdesivo>
          </div>
        </section>
      </Casca>
    );

  const pilulas: [string, Icon][] = s ? pilulasDaSemana(s).map((t, i) => [t, ICONES_DAS_PILULAS[i]]) : [];
  const acoes = (
    <>
      <div className={c.grupo}>
        <BotaoAdesivo type="button" tipo="ligado" aria-pressed selo={selo(CalendarBlankIcon)}>
          Semana
        </BotaoAdesivo>
        <CalendarioDoMes hoje={hoje} carregar={carregarMes} selo={selo(CalendarDotsIcon)} aoEscolherDia={aoEscolherDia} />
        {/* desabilitado no padrão do Mantine para Tooltip: fica no Tab, e a dica "Em breve" abre também com o foco (o padrão do Tooltip é só o hover) */}
        <Tooltip label="Em breve" events={{ hover: true, focus: true, touch: false }}>
          <BotaoAdesivo type="button" data-disabled aria-disabled onClick={() => undefined} selo={selo(CalendarCheckIcon)}>
            Ano
          </BotaoAdesivo>
        </Tooltip>
      </div>
      <div className={c.grupo}>
        <BotaoRedondo rotulo="Semana anterior" Icone={CaretLeftIcon} cor="var(--selo-seta)" tamanho={26} icone={16} desabilitado={!s?.anterior} aoClicar={() => aoIr(-1)} />
        <BotaoAdesivo type="button" selo={selo(CalendarBlankIcon)} onClick={aoEstaSemana}>
          Esta semana
        </BotaoAdesivo>
        <BotaoRedondo rotulo="Semana seguinte" Icone={CaretRightIcon} cor="var(--selo-seta)" tamanho={26} icone={16} desabilitado={!s?.seguinte} aoClicar={() => aoIr(1)} />
      </div>
    </>
  );

  return (
    <Casca larga ativo="Calendário" aoNavegar={aoNavegar} pilulas={pilulas} acoes={acoes} naoLidas={naoLidas} aoDesfazer={aoDesfazer} aoRefazer={aoRefazer} aviso={aviso}>
      <div className={d.comTitulo}>
        <Title order={1} className={`${c.titulo} foco`} ref={refDoTitulo} tabIndex={-1}>
          {s ? `Semana ${s.numero}` : 'Semana'}
        </Title>
        <AjudaDaTela painel="calendario" />
      </div>
      <Text className={c.subtitulo}>Clique num dia para marcar <Palavra id="simulado" paraCima>simulado</Palavra> ou <Palavra id="folga" paraCima>folga</Palavra>. Arraste um dia sobre outro para trocar os dois.</Text>
      {(metas || cartao) && (
        <div className={c.resumo}>
          {metas}
          {cartao && (
            <Alert
              className={c.reorganizada}
              classNames={{ body: c.reorganizadaCorpo, title: c.reorganizadaTitulo, icon: c.reorganizadaIcone, message: c.reorganizadaTexto }}
              role="status"
              icon={<InfoIcon size={18} />}
              title="Semana reorganizada"
            >
              {cartao}
            </Alert>
          )}
        </div>
      )}
      {s && (
        <div key={s.segunda} className={`${c.grade} ${deslize.deslize}`} data-dias="" data-sentido={sentido}>
          {s.dias.map((dia) => (
            <DiaDaSemana key={dia.dia} dia={dia} materias={s.materias} atividades={s.atividades_fixas} trocaveis={s.dias.filter((x) => x.trocavel).map((x) => x.dia)} edicao={edicao} />
          ))}
        </div>
      )}
    </Casca>
  );
}

type PropsDoBanco = Pick<Props, 'semPlano' | 'aoMontarGrade' | 'aoEscolherDia'> & {
  /** O menu e, com `pedido`, as portas da célula para a Configuração. */
  aoNavegar: (item: ItemDoMenu, pedido?: Pedido) => void;
  /** A loja do App: a semana e o cartão sobrevivem à ida ao Hoje. */
  loja: LojaDaSemana;
  /** Desfazer ou refazer (menu ou Ctrl+Z): a loja volta, e o App relê o Hoje. */
  voltar: (qual: 'desfazer' | 'refazer') => Promise<void>;
  /** Uma mudança aplicada: o cartão, o toast (se houver), a semana relida e o Hoje relido. */
  reorganizada: (texto: string, toast?: string) => Promise<void>;
  /** O que outra tela deixou por gravar (o Perfil). */
  aviso?: string;
};

/** A Semana de verdade: lida do núcleo, relida quando os dados mudam, com Desfazer e Refazer. */
export function SemanaDoBanco({ loja, voltar, reorganizada, semPlano, aoMontarGrade, aoNavegar, aoEscolherDia, aviso }: PropsDoBanco) {
  const { semana, sentido, cartao, toast, erro, focar, versao, menu, troca, estudando, focarCelula } = usarSemana(loja);
  const titulo = useRef<HTMLHeadingElement>(null);
  // a semana do dia escolhido no Mês chegou: o foco vai para o título "Semana N"
  useEffect(() => {
    if (focar) titulo.current?.focus();
  }, [focar]);
  // a janela fechou: o foco volta à célula ou à alça (o `returnFocus` do Mantine apontaria para o item do menu, que sumiu)
  useEffect(() => {
    if (!focarCelula) return;
    alvoDoFoco(focarCelula, titulo.current)?.focus();
    loja.focou();
  }, [focarCelula, loja]);
  const desfazer = useCallback(() => void voltar('desfazer'), [voltar]);
  const refazer = useCallback(() => void voltar('refazer'), [voltar]);
  usarAtalhosDeHistorico(desfazer, refazer);
  // estável entre renders: um objeto novo reiniciaria o prazo do toast
  const dadosDoToast = useMemo(() => (toast === undefined ? undefined : { texto: toast, aoDesfazer: desfazer }), [toast, desfazer]);
  const pedir = (pedido: Pedido) => {
    loja.fecharMenu(); // na volta, a Semana não reabre com ele
    aoNavegar('Configuração', pedido);
  };
  const mudarTipo = (tipo: TipoDia) => void loja.mudarTipo(tipo).then((textos) => textos && reorganizada(textos.cartao, textos.toast));
  return (
    <>
      <Semana
        semPlano={semPlano}
        semana={semana}
        sentido={sentido}
        cartao={cartao}
        naoLidas={0}
        hoje={dataLocal()}
        carregarMes={commands.mes}
        aoIr={(passo) => void loja.ir(passo)}
        aoEstaSemana={() => void loja.estaSemana()}
        aoMontarGrade={aoMontarGrade}
        aoNavegar={aoNavegar}
        aoEscolherDia={aoEscolherDia}
        refDoTitulo={titulo}
        aoDesfazer={desfazer}
        aoRefazer={refazer}
        aviso={erro ?? aviso}
        edicao={{
          menu,
          editando: troca?.chave,
          escolhido: troca?.troca.Celula?.conteudo,
          trocando: troca?.troca.Dias,
          aoAbrir: loja.abrirMenu,
          aoFechar: loja.fecharMenu,
          aoEscolher: loja.escolher,
          aoNovaMateria: () => pedir({ nova: 'materia' }),
          // o dia da semana como no núcleo (1 = segunda): a data é lida à meia-noite UTC
          aoNovaAtividade: (dia, bloco) => pedir({ nova: 'atividade', dia: new Date(dia).getUTCDay() || 7, bloco }),
          aoAbrirDoDia: loja.abrirMenuDoDia,
          aoEscolherTipo: mudarTipo,
          aoTrocar: loja.trocarDias,
          estudando,
          aoEstudar: loja.abrirEstudar,
        }}
      />
      <Aviso aviso={dadosDoToast} aoFechar={loja.fecharToast} />
      {troca && (
        <AplicarATroca
          troca={troca.troca}
          de={troca.de}
          para={troca.para}
          bloco={troca.bloco}
          deTempoLivre={troca.deTempoLivre}
          versao={versao ?? ''}
          aoFechar={loja.fecharTroca}
          aoAplicado={(_efeitos, _alcance, texto) => void reorganizada(texto, toastDaTroca(troca.troca))}
        />
      )}
      {estudando && (
        <EstudarNoDia
          dia={estudando}
          materias={semana?.materias ?? []}
          versao={chaveDeLeitura(versao ?? '', agoraLocal())}
          aoFechar={loja.fecharEstudar}
          aoIrParaOHoje={() => {
            loja.fecharEstudar(); // na volta, a Semana não reabre com ela
            aoNavegar('Hoje');
          }}
          aoAplicado={(texto, aviso) => void reorganizada(texto, aviso)}
        />
      )}
    </>
  );
}
