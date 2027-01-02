import { Alert, Title, Tooltip } from '@mantine/core';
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
import { useCallback, useEffect, useRef, useState, type Ref, type RefObject } from 'react';
import { flushSync } from 'react-dom';

import { usarAtalhosDeHistorico } from '../atalhos';
import { commands, type Acao, type AssuntoId, type Configuracao_Serialize, type DadosDoPlano_Serialize, type Historico, type Horarios_Serialize, type PedidoDeHorarios_Deserialize, type LinhaDaFila, type Lugar, type MateriaDaRotina_Serialize, type MateriaId, type MudancaNaRotina_Deserialize, type MudancaNoPlano, type Perfil_Serialize, type Rotina_Serialize } from '../bindings';
import a from '../componentes/adesivo.module.css';
import blocoCss from '../componentes/Bloco.module.css';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { CartaoBlocos } from '../componentes/CartaoBlocos';
import { CartaoGrade } from '../componentes/CartaoGrade';
import { CartaoMaterias } from '../componentes/CartaoMaterias';
import { CartaoPerfil } from '../componentes/CartaoPerfil';
import { CartaoPlano } from '../componentes/CartaoPlano';
import { CartaoRevisao } from '../componentes/CartaoRevisao';
import { FilaDaMateria } from '../componentes/FilaDaMateria';
import { HistoricoDeAlteracoes } from '../componentes/HistoricoDeAlteracoes';
import { MarcaDoItem } from '../componentes/MarcaDoItem';
import m from '../componentes/MarcaDoItem.module.css';
import { usarReordenar } from '../componentes/reordenar';
import { Selo } from '../componentes/Selo';
import { AjudaDaTela } from '../dicas/AjudaDaTela';
import d from '../dicas/dicas.module.css';
import type { IdDoPainel } from '../dicas/textos';
import { Casca, type ItemDoMenu } from './Casca';
import c from './Configuracao.module.css';
import { usarConfiguracao, type LojaDaConfiguracao } from './configuracao-do-banco';
import { dataCurta, ONTEM } from './frases-da-fila';
import { materiaCriada } from './frases-da-rotina';
import { dataLocal } from './hoje-do-banco';
import v from './HojeVazio.module.css';
import { AvisoDaTela } from './PendenciasContexto';
import { AtividadeFixa, type OndeDaAtividade } from './modais/AtividadeFixa';
import { ColarLista } from './modais/ColarLista';
import { JanelaDaMateria, type DadosDaMateria } from './modais/JanelaDaMateria';
import { gravarIntervalos, gravarNaRotina, gravarNoPlano, gravarNosHorarios } from './modais/NaFila';
import { NovoAssunto } from './modais/NovoAssunto';

type Secao = 'Perfil' | 'Plano' | 'Blocos e dias' | 'Grade semanal' | 'Matérias e cores' | 'Cursos e filas' | 'Revisão' | 'Histórico';

/** O "?" segue a seção aberta. */
const PAINEL_DA_SECAO: Record<Secao, IdDoPainel> = {
  Perfil: 'perfil-e-plano',
  Plano: 'perfil-e-plano',
  'Blocos e dias': 'rotina',
  'Grade semanal': 'rotina',
  'Matérias e cores': 'rotina',
  'Cursos e filas': 'filas',
  Revisão: 'revisao',
  Histórico: 'filas',
};

// na ordem do mapa das telas; só as com `abre` existem, as outras chegam na parte C
const SECOES: [string, Icon, Secao?][] = [
  ['Perfil', StarIcon, 'Perfil'],
  ['Plano', FlagBannerIcon, 'Plano'],
  ['Blocos e dias', SunIcon, 'Blocos e dias'],
  ['Grade semanal', CalendarBlankIcon, 'Grade semanal'],
  ['Matérias e cores', PaletteIcon, 'Matérias e cores'],
  ['Cursos e filas', ListIcon, 'Cursos e filas'],
  ['Revisão', ArrowsClockwiseIcon, 'Revisão'],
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
  /** Antes da primeira leitura, os grupos Perfil e Grade e matérias não têm o que mostrar. */
  rotina?: Rotina_Serialize | null;
  /** Grava o perfil e devolve o código da recusa. */
  aoSalvarPerfil?: (p: Perfil_Serialize) => Promise<string | undefined>;
  /** O cartão Plano; antes da primeira leitura, ou sem plano, não há. */
  plano?: DadosDoPlano_Serialize | null;
  /** Grava o nome ou as datas do plano e devolve o código da recusa. */
  aoGravarPlano?: (m: MudancaNoPlano) => Promise<string | undefined>;
  aoAvisarPlano?: (frase: string | undefined) => void;
  /** O que o Perfil ou o Plano não gravaram: vai ao `erro` da página quando o cartão não está à vista. */
  recusaDoPerfil?: string;
  aoAvisarPerfil?: (frase: string | undefined) => void;
  aoMudarDeSecao?: () => void;
  aoNovaMateria?: () => void;
  aoEditarMateria?: (m: MateriaDaRotina_Serialize) => void;
  /** O cartão "Matérias e cores", que recebe o foco quando a matéria dele é apagada. */
  refDasMaterias?: RefObject<HTMLElement | null>;
  /** Grava uma célula da grade e devolve o código da recusa. */
  aoTrocarNaGrade?: (m: MudancaNaRotina_Deserialize, aviso: string) => Promise<string | undefined>;
  /** "Nova matéria" pelo menu da célula: o id da criada. */
  aoNovaNaGrade?: () => Promise<MateriaId | undefined>;
  /** "Nova atividade fixa", pelo botão do cartão ou pela célula. */
  aoNovaAtividade?: (onde?: OndeDaAtividade) => Promise<void>;
  /** O Calendário pediu uma janela: a página abre na Grade semanal. */
  naGrade?: boolean;
  aoRelerRotina?: () => Promise<Rotina_Serialize | undefined>;
  aoFalharNaGrade?: (frase: string | undefined) => void;
  versaoDosDados?: string;
  /** O cartão "Blocos e dias"; `null` sem plano. */
  horarios?: Horarios_Serialize | null;
  /** Grava os blocos, os dias e o tempo livre e devolve o código da recusa. */
  aoSalvarHorarios?: (pedido: PedidoDeHorarios_Deserialize, aviso: string) => Promise<string | undefined>;
  /** Grava os intervalos das revisões e devolve o código da recusa. */
  aoSalvarIntervalos?: (dias: number[]) => Promise<string | undefined>;
};

/** Tela Configuração (docs/design/telas/Configuração — filas e histórico.png). Só mostra o que recebe. */
export function Configuracao({ config, hoje, erro, aoNavegar, aoDesfazer, aoRefazer, aoEscolherMateria, aoImportar, aoNovoAssunto, aoEditar, aoMover, historico, aoDesfazerLote, aoMostrarMais, fraseComo, tipoComo, refDoTitulo, refDaFila, rotina, aoSalvarPerfil, aoNovaMateria, aoEditarMateria, refDasMaterias, recusaDoPerfil, aoAvisarPerfil, aoMudarDeSecao, aoTrocarNaGrade, aoNovaNaGrade, aoRelerRotina, aoFalharNaGrade, versaoDosDados, aoNovaAtividade, naGrade, horarios, aoSalvarHorarios, plano, aoGravarPlano, aoAvisarPlano, aoSalvarIntervalos }: Props) {
  const [secao, setSecao] = useState<Secao>(naGrade ? 'Grade semanal' : 'Cursos e filas');
  const ondeEstaAMarca = useRef<number | undefined>(undefined);
  const daFila = useRef<HTMLElement>(null);
  const daGrade = useRef<HTMLElement>(null);
  const dosBlocos = useRef<HTMLElement>(null);
  const [descartes, setDescartes] = useState(0); // sair de "Blocos e dias" descarta o que não foi salvo
  const salvando = useRef(false); // menos o que está sendo gravado
  const dasMaterias = useRef<HTMLElement>(null);
  const doHistorico = useRef<HTMLHeadingElement>(null);
  const cartoes: Record<Secao, RefObject<HTMLElement | null>> = {
    Perfil: useRef<HTMLElement>(null),
    Plano: useRef<HTMLElement>(null),
    'Blocos e dias': dosBlocos,
    'Grade semanal': daGrade,
    'Matérias e cores': refDasMaterias ?? dasMaterias,
    'Cursos e filas': refDaFila ?? daFila,
    Revisão: useRef<HTMLElement>(null),
    Histórico: doHistorico,
  };
  const abrir = (s: Secao) => {
    // o grupo da seção precisa estar na tela para receber o foco
    flushSync(() => {
      setSecao(s);
      if (secao === 'Blocos e dias' && s !== secao && !salvando.current) setDescartes((n) => n + 1);
    });
    // na mesma seção, a recusa à vista ainda vale
    if (s !== secao) aoMudarDeSecao?.();
    cartoes[s].current?.focus();
  };
  const salvarHorarios: Props['aoSalvarHorarios'] =
    aoSalvarHorarios &&
    (async (pedido, aviso) => {
      salvando.current = true;
      return aoSalvarHorarios(pedido, aviso).finally(() => (salvando.current = false));
    });
  const noPerfil = secao === 'Perfil' || secao === 'Plano';
  const semResposta = erro === ONTEM;
  return (
    <Casca
      larga
      ativo="Configuração"
      atalhos={false}
      pilulas={config ? pilulasDoPlano(config, hoje) : []}
      aoNavegar={aoNavegar}
      aoDesfazer={aoDesfazer}
      aoRefazer={aoRefazer}
      aviso={semResposta ? undefined : (erro ?? (noPerfil ? undefined : recusaDoPerfil))}
    >
      <div className={d.comTitulo}>
        <Title order={1} className={`${v.titulo} foco`} ref={refDoTitulo} tabIndex={-1}>
          Configuração
        </Title>
        {/* a `key` fecha o painel que ficaria aberto ao trocar de seção */}
        <AjudaDaTela key={secao} painel={PAINEL_DA_SECAO[secao]} />
      </div>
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
                    className={[c.secao, m.item, 'foco', abre === secao ? a.adesivo : `${a.adesivo} ${a.liso}`].join(' ')}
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
          </div>
        </section>
        {/* sempre montado: o que foi digitado e recusado fica ao voltar */}
        <div className={c.grupo} hidden={!noPerfil}>
          {rotina && aoSalvarPerfil && <CartaoPerfil perfil={rotina.perfil} aoSalvar={aoSalvarPerfil} aoAvisar={aoAvisarPerfil} ref={cartoes.Perfil} />}
          {plano && rotina && aoGravarPlano && <CartaoPlano plano={plano} hoje={hoje} versao={versaoDosDados} rotina={rotina} aoGravar={aoGravarPlano} aoAvisar={aoAvisarPlano} aoIrParaOHoje={() => aoNavegar('Hoje')} ref={cartoes.Plano} />}
        </div>
        {noPerfil ? null : secao === 'Blocos e dias' || secao === 'Grade semanal' || secao === 'Matérias e cores' ? (
          <div className={c.grupo}>
            {rotina && horarios && salvarHorarios && aoFalharNaGrade && <CartaoBlocos key={descartes} horarios={horarios} hoje={hoje} versao={versaoDosDados} rotina={rotina} aoSalvar={salvarHorarios} aoFalharFora={aoFalharNaGrade} aoIrParaOHoje={() => aoNavegar('Hoje')} ref={dosBlocos} />}
            {rotina && aoTrocarNaGrade && aoNovaNaGrade && aoNovaAtividade && aoRelerRotina && aoFalharNaGrade && <CartaoGrade rotina={rotina} hoje={hoje} versao={versaoDosDados} aoTrocar={aoTrocarNaGrade} aoNovaMateria={aoNovaNaGrade} aoNovaAtividade={aoNovaAtividade} aoReler={aoRelerRotina} aoFalharFora={aoFalharNaGrade} aoIrParaOHoje={() => aoNavegar('Hoje')} ref={cartoes['Grade semanal']} />}
            {rotina && aoNovaMateria && aoEditarMateria && <CartaoMaterias materias={rotina.materias} aoNova={aoNovaMateria} aoEditar={aoEditarMateria} ref={cartoes['Matérias e cores']} />}
          </div>
        ) : secao === 'Revisão' ? (
          <div className={c.grupo}>
            {config && aoSalvarIntervalos && aoFalharNaGrade && <CartaoRevisao intervalos={config.intervalos} aoSalvar={aoSalvarIntervalos} aoFalharFora={aoFalharNaGrade} ref={cartoes.Revisão} />}
          </div>
        ) : (
          <>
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
              refDoTitulo={doHistorico}
              frase={fraseComo}
            />
          </div>
          </>
        )}
      </div>
    </Casca>
  );
}

type PropsDoBanco = Pick<Props, 'aoNavegar' | 'refDoTitulo' | 'recusaDoPerfil' | 'aoAvisarPerfil'> & { loja: LojaDaConfiguracao };

/** A Configuração de verdade: lida do núcleo, relida quando os dados mudam, com Desfazer e Refazer. */
export function ConfiguracaoDoBanco({ loja, aoNavegar, refDoTitulo, recusaDoPerfil, aoAvisarPerfil }: PropsDoBanco) {
  const estado = usarConfiguracao(loja);
  const { config, historico, rotina, horarios, plano, erro, leitura, pedido } = estado;
  const { mover, avisar, aviso, fecharAviso } = usarReordenar(loja, estado);
  const [janela, setJanela] = useState<'assunto' | 'lista' | 'materia' | 'atividade'>();
  // como o assunto em edição: a matéria da janela segue a de agora, e fica a última se ela sumir
  const [daJanela, setDaJanela] = useState<DadosDaMateria & { id?: MateriaId; pode_apagar?: boolean }>({ nome: '', icone: '', cor: '' });
  const materiaAtual = rotina?.materias.find((m) => m.id === daJanela.id);
  if (materiaAtual && materiaAtual !== daJanela) setDaJanela(materiaAtual);
  const dasMaterias = useRef<HTMLElement>(null);
  // o que falhou fora de um cartão à vista (a sugestão de ícone e cor, a grade); some ao trocar de seção
  const [falhaFora, setFalhaFora] = useState<string>();
  const relerRotina = useCallback(async () => {
    await loja.reler();
    return loja.estado().rotina ?? undefined;
  }, [loja]);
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
  // fica a da abertura: se a IA a apaga, a fila à vista passa a ser a de outra
  const [daLista, setDaLista] = useState(materia);
  const abrirAssunto = (linha?: LinhaDaFila) => {
    setEditar(linha && config ? { linha, materia: config.materia } : undefined);
    setJanela('assunto');
  };
  const abrirMateria = (m: MateriaDaRotina_Serialize) => {
    setDaJanela(m);
    setJanela('materia');
  };
  // "Nova matéria" aberta pelo menu de uma célula: quem espera o id é o cartão da Grade
  const daCelula = useRef<(id?: MateriaId) => void>(undefined);
  const criada = useRef<MateriaId>(undefined);
  const novaNaGrade = () =>
    new Promise<MateriaId | undefined>((responder) => {
      daCelula.current = responder;
      criada.current = undefined;
      novaMateria();
    });
  const novaMateria = () => {
    if (!rotina) return;
    // a sugestão de cor e ícone vem do núcleo
    commands.sugestaoDeMateria(rotina.materias.length).then(
      (s) => {
        setFalhaFora(undefined);
        setDaJanela({ ...s, nome: '' });
        setJanela('materia');
      },
      () => {
        daCelula.current?.();
        daCelula.current = undefined;
        setFalhaFora('Não deu para sugerir ícone e cor para a matéria nova. Tente de novo.');
      },
    );
  };
  const salvarHorarios = (p: PedidoDeHorarios_Deserialize, texto: string) => avisar(texto, () => gravarNosHorarios(p, loja.reler));
  const salvarIntervalos = (dias: number[]) => avisar('Intervalos das revisões salvos', () => gravarIntervalos(dias, loja.reler));
  const salvarPerfil = (perfil: Perfil_Serialize) => avisar('Perfil salvo', () => gravarNaRotina({ Perfil: perfil }, loja.reler));
  const gravarPlano = (m: MudancaNoPlano) => avisar(m.Nome !== undefined ? 'Nome do plano salvo' : 'Datas do plano mudadas', () => gravarNoPlano(m, loja.reler));
  // fora dos cartões há uma frase só: a do que o Perfil ou o Plano não gravaram
  const porGravar = useRef<{ perfil?: string; plano?: string }>({});
  const avisarPerfil = useCallback(
    (frase: string | undefined) => {
      porGravar.current.perfil = frase;
      aoAvisarPerfil?.(frase ?? porGravar.current.plano);
    },
    [aoAvisarPerfil],
  );
  const avisarPlano = useCallback(
    (frase: string | undefined) => {
      porGravar.current.plano = frase;
      aoAvisarPerfil?.(porGravar.current.perfil ?? frase);
    },
    [aoAvisarPerfil],
  );
  const gravarMateria = (m: MudancaNaRotina_Deserialize) => {
    const gravar = () => gravarNaRotina(m, loja.reler, (p) => p.then((id) => (criada.current = id ?? undefined)));
    return m.CriarMateria ? avisar(materiaCriada(m.CriarMateria.nome), gravar) : gravar();
  };
  const trocarNaGrade = async (m: MudancaNaRotina_Deserialize, texto: string) => {
    let nada: string | undefined;
    const gravar = () =>
      gravarNaRotina(m, loja.reler, (p) =>
        p.catch((e: unknown) => {
          if (e === 'lote_vazio') nada = e;
          throw e;
        }),
      );
    return (await avisar(texto, gravar)) ?? nada;
  };
  // como a "Nova matéria" da célula: quem abriu espera fechar, para pôr o foco de volta
  const [onde, setOnde] = useState<OndeDaAtividade>({});
  const fechouAtividade = useRef<() => void>(undefined);
  const novaAtividade = (o: OndeDaAtividade = {}) =>
    new Promise<void>((responder) => {
      fechouAtividade.current = responder;
      setOnde(o);
      setJanela('atividade');
    });
  // o que o Calendário pediu abre quando a rotina chega
  useEffect(() => {
    const p = loja.estado().pedido;
    if (!rotina || !p) return;
    loja.atender();
    if (p.nova === 'materia') novaMateria();
    else void novaAtividade(p);
  }, [rotina, loja]);
  const fechar = () => {
    setJanela(undefined);
    fechouAtividade.current?.();
    fechouAtividade.current = undefined;
    daCelula.current?.(criada.current);
    daCelula.current = undefined;
    if (janela === 'materia' && daJanela.id !== undefined) {
      const { id } = daJanela;
      // apagada, a pílula que receberia o foco não existe mais: ele vai para o cartão
      requestAnimationFrame(() => {
        if (!dasMaterias.current?.querySelector(`[data-materia="${id}"]`)) dasMaterias.current?.focus();
      });
    }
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
        erro={erro ?? falhaFora}
        aoNavegar={aoNavegar}
        aoDesfazer={desfazer}
        aoRefazer={refazer}
        aoEscolherMateria={(id) => void loja.escolherMateria(id)}
        aoImportar={() => {
          setDaLista(materia);
          setJanela('lista');
        }}
        aoNovoAssunto={() => abrirAssunto()}
        aoEditar={abrirAssunto}
        aoMover={mover}
        historico={historico}
        aoDesfazerLote={loja.desfazerLote}
        aoMostrarMais={loja.mostrarMais}
        refDoTitulo={refDoTitulo}
        refDaFila={refDaFila}
        rotina={rotina}
        aoSalvarPerfil={salvarPerfil}
        recusaDoPerfil={recusaDoPerfil}
        aoAvisarPerfil={avisarPerfil}
        plano={plano}
        aoGravarPlano={gravarPlano}
        aoAvisarPlano={avisarPlano}
        aoMudarDeSecao={() => {
          setFalhaFora(undefined);
          loja.atender();
        }}
        aoNovaMateria={novaMateria}
        aoEditarMateria={abrirMateria}
        refDasMaterias={dasMaterias}
        aoTrocarNaGrade={trocarNaGrade}
        aoNovaNaGrade={novaNaGrade}
        aoNovaAtividade={novaAtividade}
        naGrade={pedido !== undefined}
        aoRelerRotina={relerRotina}
        aoFalharNaGrade={setFalhaFora}
        versaoDosDados={leitura}
        horarios={horarios}
        aoSalvarHorarios={salvarHorarios}
        aoSalvarIntervalos={salvarIntervalos}
      />
      <AvisoDaTela aviso={aviso} aoFechar={fecharAviso} />
      {/* montada antes de abrir: é na abertura que o Mantine guarda o foco a devolver */}
      {rotina && (
        <JanelaDaMateria
          aberto={janela === 'materia'}
          nova={daJanela.id === undefined}
          inicial={daJanela}
          editar={daJanela.id === undefined ? undefined : { id: daJanela.id, podeApagar: daJanela.pode_apagar === true }}
          saiu={daJanela.id !== undefined && !materiaAtual}
          versao={leitura}
          gravar={gravarMateria}
          aoFechar={fechar}
          aoIrParaOHoje={irParaOHoje}
        />
      )}
      {rotina && (
        <AtividadeFixa aberto={janela === 'atividade'} onde={onde} rotina={rotina} hoje={dataLocal()} versao={leitura} gravar={trocarNaGrade} aoFechar={fechar} aoIrParaOHoje={irParaOHoje} />
      )}
      {config && materia && (
        <>
          <NovoAssunto aberto={janela === 'assunto'} materias={config.materias} materia={editar?.materia ?? materia.id} editar={editar?.linha} saiu={mesmaFila ? !atual : editar !== undefined && !config.materias.some((m) => m.id === editar.materia)} naFila leitura={leitura} aoFechar={fechar} aoGravado={loja.reler} aoIrParaOHoje={irParaOHoje} />
          <ColarLista aberto={janela === 'lista'} materia={daLista ?? materia} saiu={daLista !== undefined && !config.materias.some((m) => m.id === daLista.id)} naFila leitura={leitura} aoFechar={fechar} aoGravado={loja.reler} aoIrParaOHoje={irParaOHoje} />
        </>
      )}
    </>
  );
}
