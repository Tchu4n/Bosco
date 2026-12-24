import { Alert, Text, Title, Tooltip } from '@mantine/core';
import {
  ArrowRightIcon,
  ArrowsClockwiseIcon,
  CalendarBlankIcon,
  CalendarCheckIcon,
  ClockCounterClockwiseIcon,
  ExamIcon,
  FlagBannerIcon,
  GearIcon,
  ListIcon,
  PaletteIcon,
  SlidersHorizontalIcon,
  SparkleIcon,
  StarIcon,
  SunIcon,
  TimerIcon,
  type Icon,
} from '@phosphor-icons/react';
import { useCallback, useRef, useState, type Ref, type RefObject } from 'react';

import { usarAtalhosDeHistorico } from '../atalhos';
import type { Acao, AssuntoId, Configuracao_Serialize, Historico, LinhaDaFila, Lugar, MateriaId } from '../bindings';
import a from '../componentes/adesivo.module.css';
import { Aviso } from '../componentes/Aviso';
import blocoCss from '../componentes/Bloco.module.css';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { FilaDaMateria } from '../componentes/FilaDaMateria';
import { HistoricoDeAlteracoes } from '../componentes/HistoricoDeAlteracoes';
import { MarcaDoItem } from '../componentes/MarcaDoItem';
import m from '../componentes/MarcaDoItem.module.css';
import { usarReordenar } from '../componentes/reordenar';
import { Selo } from '../componentes/Selo';
import { Casca, type ItemDoMenu } from './Casca';
import c from './Configuracao.module.css';
import { usarConfiguracao, type LojaDaConfiguracao } from './configuracao-do-banco';
import { dataCurta, ONTEM } from './frases-da-fila';
import { dataLocal } from './hoje-do-banco';
import v from './HojeVazio.module.css';
import { ColarLista } from './modais/ColarLista';
import { NovoAssunto } from './modais/NovoAssunto';

type Secao = 'Cursos e filas' | 'Histórico';

// na ordem do mapa das telas; só as duas com `abre` existem, as outras chegam nas partes B e C
const SECOES: [string, Icon, Secao?][] = [
  ['Perfil', StarIcon],
  ['Plano', FlagBannerIcon],
  ['Blocos e dias', SunIcon],
  ['Grade semanal', CalendarBlankIcon],
  ['Matérias e cores', PaletteIcon],
  ['Cursos e filas', ListIcon, 'Cursos e filas'],
  ['Revisão', ArrowsClockwiseIcon],
  ['Histórico', ClockCounterClockwiseIcon, 'Histórico'],
  ['IA', SparkleIcon],
  ['Temas', SlidersHorizontalIcon],
];

/** As pílulas da barra: plano, início, reta final (se houver) e data limite. */
function pilulasDoPlano(p: Configuracao_Serialize, hoje: string): [string, Icon][] {
  const pilulas: [string, Icon][] = [
    [`Plano ${p.nome}`.trim(), ExamIcon],
    [`Início ${dataCurta(p.inicio, hoje)}`, CalendarCheckIcon],
  ];
  if (p.reta_final) pilulas.push([`Reta final ${dataCurta(p.reta_final, hoje)}`, TimerIcon]);
  pilulas.push([`Data limite ${dataCurta(p.limite, hoje)}`, StarIcon]);
  return pilulas;
}

type Props = {
  /** O que o núcleo calculou; antes da primeira leitura, só o título e as seções. */
  config?: Configuracao_Serialize | null;
  /** Hoje (AAAA-MM-DD): as datas levam o ano quando não é o deste. */
  hoje: string;
  naoLidas: number;
  erro?: string;
  aoNavegar: (item: ItemDoMenu) => void;
  aoDesfazer?: () => void;
  aoRefazer?: () => void;
  aoEscolherMateria: (id: MateriaId) => void;
  aoImportar: () => void;
  aoNovoAssunto: () => void;
  /** Clicar numa linha da fila. */
  aoEditar?: (linha: LinhaDaFila) => void;
  /** Mover um assunto na fila. */
  aoMover?: (assunto: AssuntoId, lugar: Lugar) => Promise<void>;
  /** Antes da primeira leitura, o cartão do Histórico só tem o título. */
  historico?: Historico;
  aoDesfazerLote: (lote: number) => Promise<void>;
  aoMostrarMais: () => Promise<void>;
  /** Só a página de exemplo: os textos do PNG, com o efeito e o curso (D8). */
  fraseComo?: (acao: Acao, hoje: string) => string;
  /** Só a página de exemplo: o PNG mostra o curso ("Ferretto"), que não existe nos dados (D8). */
  tipoComo?: string;
  /** O título "Configuração", que recebe o foco quando a pessoa chega pelo menu. */
  refDoTitulo?: Ref<HTMLHeadingElement>;
  /** O cartão da fila, para quem precisa devolver o foco a ele ou achar uma linha. */
  refDaFila?: RefObject<HTMLElement | null>;
};

/** Tela Configuração (docs/design/telas/Configuração — filas e histórico.png). Só mostra o que recebe. */
export function Configuracao({ config, hoje, naoLidas, erro, aoNavegar, aoDesfazer, aoRefazer, aoEscolherMateria, aoImportar, aoNovoAssunto, aoEditar, aoMover, historico, aoDesfazerLote, aoMostrarMais, fraseComo, tipoComo, refDoTitulo, refDaFila }: Props) {
  const [secao, setSecao] = useState<Secao>('Cursos e filas');
  const ondeEstaAMarca = useRef<number | undefined>(undefined);
  const daFila = useRef<HTMLElement>(null);
  const cartoes = { 'Cursos e filas': refDaFila ?? daFila, Histórico: useRef<HTMLHeadingElement>(null) };
  const abrir = (s: Secao) => {
    setSecao(s);
    cartoes[s].current?.focus();
  };
  const semResposta = erro === ONTEM;
  return (
    <Casca
      larga
      ativo="Configuração"
      atalhos={false}
      pilulas={config ? pilulasDoPlano(config, hoje) : []}
      naoLidas={naoLidas}
      aoNavegar={aoNavegar}
      aoDesfazer={aoDesfazer}
      aoRefazer={aoRefazer}
      aviso={semResposta ? undefined : erro}
    >
      <Title order={1} className={`${v.titulo} foco`} ref={refDoTitulo} tabIndex={-1}>
        Configuração
      </Title>
      {semResposta && (
        <Alert className={c.ontem} title={ONTEM}>
          <BotaoAdesivo type="button" Icone={ArrowRightIcon} onClick={() => aoNavegar('Hoje')}>
            Ir para o Hoje
          </BotaoAdesivo>
        </Alert>
      )}
      <div className={c.grade}>
        <section className={`${blocoCss.bloco} ${c.cartao}`} aria-labelledby="titulo-secoes">
          <h2 className={blocoCss.etiqueta} id="titulo-secoes">
            <Selo Icone={GearIcon} cor="var(--ligado)" />
            Seções
          </h2>
          <div className={c.rola}>
            <nav className={c.secoes} aria-label="Seções">
              {SECOES.map(([nome, Icone, abre]) => {
                const botao = (
                  <button
                    key={nome}
                    type="button"
                    className={[c.secao, m.item, 'foco', abre === secao ? a.adesivo : ''].join(' ')}
                    aria-current={abre === secao ? 'true' : undefined}
                    aria-disabled={abre ? undefined : true}
                    aria-describedby={abre ? undefined : 'em-breve'}
                    onClick={abre && (() => abrir(abre))}
                  >
                    {abre === secao && <MarcaDoItem onde={ondeEstaAMarca} />}
                    <Icone size={20} />
                    {nome}
                  </button>
                );
                return abre ? (
                  botao
                ) : (
                  <Tooltip key={nome} label="Em breve" position="right" events={{ hover: true, focus: true, touch: false }}>
                    {botao}
                  </Tooltip>
                );
              })}
            </nav>
            {/* escondido, mas descreve as seções apagadas com a dica fechada */}
            <span id="em-breve" hidden>
              Em breve
            </span>
            <Text className={c.nota}>Temas: em breve — crie e edite temas e cores.</Text>
          </div>
        </section>
        {config ? (
          <FilaDaMateria
            config={config}
            hoje={hoje}
            tipoComo={tipoComo}
            aoEscolherMateria={aoEscolherMateria}
            aoImportar={aoImportar}
            aoNovoAssunto={aoNovoAssunto}
            aoEditar={aoEditar}
            aoMover={aoMover}
            ref={cartoes['Cursos e filas']}
          />
        ) : (
          <div />
        )}
        <div className={c.historico}>
          <HistoricoDeAlteracoes
            historico={historico}
            hoje={hoje}
            aoDesfazer={aoDesfazerLote}
            aoMostrarMais={aoMostrarMais}
            refDoTitulo={cartoes['Histórico']}
            frase={fraseComo}
          />
        </div>
      </div>
    </Casca>
  );
}

type PropsDoBanco = Pick<Props, 'aoNavegar' | 'refDoTitulo'> & { loja: LojaDaConfiguracao };

/** A Configuração de verdade: lida do núcleo, relida quando os dados mudam, com Desfazer e Refazer. */
export function ConfiguracaoDoBanco({ loja, aoNavegar, refDoTitulo }: PropsDoBanco) {
  const estado = usarConfiguracao(loja);
  const { config, historico, erro } = estado;
  const { mover, aviso, fecharAviso } = usarReordenar(loja, estado);
  const [janela, setJanela] = useState<'assunto' | 'lista'>();
  // não é limpo ao fechar: a janela não troca de título na saída e o Esc devolve o foco à linha.
  // A matéria vai junto: a linha é a da fila lida no clique, que pode não ser mais a escolhida
  const [editar, setEditar] = useState<{ linha: LinhaDaFila; materia: MateriaId }>();
  // a janela segue a linha de agora (a IA pode mudá-la); se ela sumiu, fica a última conhecida
  const mesmaFila = editar !== undefined && config?.materia === editar.materia;
  const atual = mesmaFila ? config?.linhas.find((l) => l.assunto === editar.linha.assunto) : undefined;
  if (editar && atual && atual !== editar.linha) setEditar({ ...editar, linha: atual });
  const refDaFila = useRef<HTMLElement>(null);
  const desfazer = useCallback(() => void loja.voltar('desfazer'), [loja]);
  const refazer = useCallback(() => void loja.voltar('refazer'), [loja]);
  usarAtalhosDeHistorico(desfazer, refazer);
  const materia = config?.materias.find((m) => m.id === config.materia);
  const abrirAssunto = (linha?: LinhaDaFila) => {
    setEditar(linha && config ? { linha, materia: config.materia } : undefined);
    setJanela('assunto');
  };
  const fechar = () => {
    setJanela(undefined);
    if (janela !== 'assunto' || !editar) return;
    // no quadro seguinte, com a fila já redesenhada: o Mantine devolve o foco à linha sem rolar até ela;
    // se ela saiu (apagada ou em outra matéria), o foco vai para o cartão
    requestAnimationFrame(() => {
      const linha = refDaFila.current?.querySelector(`[data-assunto="${editar.linha.assunto}"]`);
      if (linha) linha.scrollIntoView({ block: 'nearest' });
      else refDaFila.current?.focus();
    });
  };
  const irParaOHoje = () => aoNavegar('Hoje');
  return (
    <>
      <Configuracao
        config={config}
        hoje={dataLocal()}
        naoLidas={0}
        erro={erro}
        aoNavegar={aoNavegar}
        aoDesfazer={desfazer}
        aoRefazer={refazer}
        aoEscolherMateria={(id) => void loja.escolherMateria(id)}
        aoImportar={() => setJanela('lista')}
        aoNovoAssunto={() => abrirAssunto()}
        aoEditar={abrirAssunto}
        aoMover={mover}
        historico={historico}
        aoDesfazerLote={loja.desfazerLote}
        aoMostrarMais={loja.mostrarMais}
        refDoTitulo={refDoTitulo}
        refDaFila={refDaFila}
      />
      <Aviso aviso={aviso} aoFechar={fecharAviso} />
      {config && materia && (
        <>
          <NovoAssunto aberto={janela === 'assunto'} materias={config.materias} materia={editar?.materia ?? materia.id} editar={editar?.linha} saiu={mesmaFila && !atual} naFila aoFechar={fechar} aoGravado={loja.reler} aoIrParaOHoje={irParaOHoje} />
          <ColarLista aberto={janela === 'lista'} materia={materia} naFila aoFechar={fechar} aoGravado={loja.reler} aoIrParaOHoje={irParaOHoje} />
        </>
      )}
    </>
  );
}
