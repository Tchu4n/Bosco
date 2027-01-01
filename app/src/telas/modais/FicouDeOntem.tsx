import { Alert, Modal, Paper, Radio, ScrollArea, Text } from '@mantine/core';
import { ArrowsClockwiseIcon, CalendarBlankIcon, CheckIcon, InfoIcon, LeafIcon, PersonSimpleRunIcon, WarningIcon, type Icon } from '@phosphor-icons/react';
import { useCallback, useEffect, useState } from 'react';

import { EscolherNoCalendario } from '../../componentes/CalendarioDoMes';
import { commands, type Efeito_Serialize, type FicouDeOntem_Serialize, type Mes, type UsoDoTempoLivre } from '../../bindings';
import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { Selo } from '../../componentes/Selo';
import { Palavra } from '../../dicas/Palavra';
import { CampoData } from '../assistente/Campos';
import { textoDaData, tituloDoDia } from '../assistente/formato-data';
import { agoraLocal, dataLocal, duracao } from '../hoje-do-banco';
import { diaCurto, ehRecusa, escolhaDoPadrao, fraseDaRecusa, linhaDoLimite, linhaFilaAnda, linhaTempoLivre, linhaUsoDoTempoLivre, mudarEscolha, nomeDoBloco, nomesEm, paraComando, passaDoTempoLivre, resolver, TITULO_SEM_TEMPO, tituloDoAviso, todasFilaAnda, type Escolha } from './ficou-de-ontem';
import c from './Modais.module.css';

type Tipo = Escolha['tipo'];

type Props = {
  dados: FicouDeOntem_Serialize;
  /** Uma escolha por tarefa, na ordem de `dados.tarefas`. */
  escolhas: Escolha[];
  /** O efeito das escolhas de agora (o aviso Info); sem ele (calculando, ou escolha sem data), nada de aviso. */
  efeitos?: Efeito_Serialize[];
  /** Quanto do tempo livre da semana as escolhas gastam (o corpo do aviso Info); `null` sem escolha no tempo livre. */
  tempoLivre?: UsoDoTempoLivre | null;
  /** Por que o núcleo recusou as escolhas de agora; toma o lugar do efeito no aviso Info. */
  recusa?: string;
  /** A data de hoje (AAAA-MM-DD): nela, os `blocos_acabados` não podem ser escolhidos, e a data de outro ano aparece com o ano. */
  hoje?: string;
  /** Carrega o mês do calendário do campo Dia (o comando `mes`); sem isto, o botão de calendário não aparece. */
  carregarMes?: (ano: number, mes: number, hoje: string) => Promise<Mes>;
  /** O título do último aviso Info: enquanto o núcleo recalcula, guarda a altura da caixa, invisível. */
  reserva?: string;
  /** O efeito de "A fila anda" (a linha da 3ª opção, na janela de uma tarefa). */
  efeitoFila?: Efeito_Serialize;
  /** Por tarefa: o bloco escolhido já tem tarefa (aviso vermelho). */
  cheios: boolean[];
  podeAplicar: boolean;
  aplicando?: boolean;
  /** Erro do núcleo ao aplicar, dentro da janela. */
  erro?: string;
  /** O banco não pôde ser lido para calcular o efeito (nada foi aplicado). */
  falha?: string;
  marcar: (id: string, ruim: boolean) => void;
  aoEscolher: (i: number, escolha: Partial<Escolha>) => void;
  aoParaTodas: (tipo: Tipo) => void;
  aoAplicar: () => void;
  /** O X e o Esc: o mesmo que "A fila anda" para todas. */
  aoFechar: () => void;
};

const DESTINOS: [Tipo, string, Icon][] = [
  ['TempoLivre', 'Tempo livre', LeafIcon],
  ['Dia', 'Escolher dia', CalendarBlankIcon],
  ['FilaAnda', 'Fila anda', ArrowsClockwiseIcon],
];

/** "Ficou de ontem" (docs/design/telas/Hoje — ficou de ontem*.png). Só desenha o que recebe. */
export function JanelaFicouDeOntem(p: Props) {
  const { dados, escolhas } = p;
  const unica = dados.tarefas.length === 1;
  const n = dados.tarefas.length;
  const excede = p.efeitos !== undefined && passaDoTempoLivre(p.tempoLivre);
  const aviso = excede ? TITULO_SEM_TEMPO : tituloDoAviso(p.efeitos, p.recusa, dados.tarefas, p.hoje);

  const cartao = (i: number) => {
    const t = dados.tarefas[i];
    return (
      <Paper className={[c.ontemCartao, a.adesivo].join(' ')}>
        <span className={c.ontemBolinha} aria-hidden />
        <div className={c.ontemCartaoTextos}>
          <Text className={c.ontemCartaoTitulo}>{t.nome}</Text>
        </div>
        <PilulaMateria nome={t.materia} icone="" cor={t.materia_cor} />
        <Text className={c.ontemDuracao}>{duracao(t.minutos)}</Text>
      </Paper>
    );
  };

  const camposDoDia = (i: number) => {
    const nomes = nomesEm(dados.blocos, escolhas[i].dia);
    return (
      <div className={c.ontemDia}>
        <div className={c.ontemDiaLinha}>
          <CampoData id={`dia-${i}`} rotulo="Dia" placeholder="dia / mês / ano" valor={textoDaData(escolhas[i].dia)} marcar={p.marcar} aoLer={(dia) => dia && p.aoEscolher(i, { dia })} />
          {p.carregarMes && p.hoje && <EscolherNoCalendario hoje={p.hoje} limite={dados.limite} carregar={p.carregarMes} aoEscolher={(dia) => p.aoEscolher(i, { dia })} />}
        </div>
        <div className={c.ontemBlocos} role="group" aria-label="Bloco">
          {nomes.map((nome, b) => (
            <BotaoAdesivo
              key={b}
              type="button"
              tipo={escolhas[i].bloco === b ? 'ligado' : 'normal'}
              aria-pressed={escolhas[i].bloco === b}
              disabled={escolhas[i].dia !== undefined && escolhas[i].dia === p.hoje && dados.blocos_acabados.includes(b)}
              onClick={() => p.aoEscolher(i, { bloco: b })}
            >
              {nome}
            </BotaoAdesivo>
          ))}
        </div>
        <Text role="status" className={c.ontemFalta}>
          {escolhas[i].bloco === undefined ? 'Escolha o bloco deste dia.' : ''}
        </Text>
        {p.cheios[i] && escolhas[i].dia && escolhas[i].bloco !== undefined && (
          <Alert className={c.ontemCheio} data-tipo="cheio" role="status" icon={<WarningIcon size={18} />} title={`${diaCurto(escolhas[i].dia)}, ${nomeDoBloco(nomes, escolhas[i].bloco).toLowerCase()}: o bloco já tem tarefa`}>
            Dá para aplicar mesmo assim; se passar do tempo do bloco, o rodapé fica vermelho.
          </Alert>
        )}
      </div>
    );
  };

  const botoesDeDestino = (marcado: Tipo | undefined, aoClicar: (tipo: Tipo) => void) =>
    DESTINOS.map(([tipo, rotulo, Icone]) => (
      <BotaoAdesivo key={tipo} type="button" tipo={marcado === tipo ? 'ligado' : 'normal'} Icone={Icone} aria-pressed={marcado === tipo} onClick={() => aoClicar(tipo)}>
        {rotulo}
      </BotaoAdesivo>
    ));

  const opcoesDeUma = () => {
    const t = dados.tarefas[0];
    const opcoes: [Tipo, string, string][] = [
      ['TempoLivre', 'No próximo tempo livre', linhaTempoLivre(t.tempo_livre, t.materia, nomesEm(dados.blocos, t.tempo_livre?.[0]))],
      ['Dia', 'Num dia que eu escolher', 'Você escolhe o dia e o bloco.'],
      ['FilaAnda', 'A fila anda', linhaFilaAnda(p.efeitoFila, t.materia, p.hoje)],
    ];
    return opcoes.map(([tipo, rotulo, descricao]) => (
      <div key={tipo} className={c.ontemOpcaoCaixa}>
        <div className={`${c.ontemOpcao} ${a.adesivo} ${a.rente}`} data-marcada={escolhas[0].tipo === tipo || undefined}>
          <Radio name="destino" value={tipo} checked={escolhas[0].tipo === tipo} onChange={() => p.aoEscolher(0, { tipo })} label={rotulo} description={descricao} />
        </div>
        {tipo === 'Dia' && escolhas[0].tipo === 'Dia' && camposDoDia(0)}
      </div>
    ));
  };

  const linhasDeVarias = () =>
    dados.tarefas.map((t, i) => (
      <div key={`${t.tarefa.dia}-${t.tarefa.bloco}-${t.tarefa.assunto}-${t.tarefa.parte}`} className={c.ontemLinha}>
        {cartao(i)}
        <div className={c.ontemDestinos}>{botoesDeDestino(escolhas[i].tipo, (tipo) => p.aoEscolher(i, { tipo }))}</div>
        {escolhas[i].tipo === 'Dia' && camposDoDia(i)}
      </div>
    ));

  return (
    <Modal
      opened
      onClose={p.aoFechar}
      centered
      closeOnClickOutside={false}
      overlayProps={{ color: 'var(--sobreposicao)', backgroundOpacity: 1 }}
      scrollAreaComponent={ScrollArea.Autosize}
      size={unica ? 580 : 640}
      // sem isto, o foco inicial iria para a palavra do título, que vem antes do X
      closeButtonProps={{ 'data-autofocus': true } as object}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={PersonSimpleRunIcon} cor="var(--fundo-superficie)" tamanho={28} />
          <Palavra id="ontem">Ficou de ontem</Palavra>
        </span>
      }
      classNames={{ title: c.ontemTituloCaixa, content: c.ontemJanela, header: c.ontemTopo, body: c.ontemCorpoJanela, close: c.ontemFechar }}
    >
      <div className={c.ontemCorpo} data-janela-por-cima>
        <div className={c.ontemSub} data-varias={!unica || undefined}>
          <Text className={c.dica}>
            {tituloDoDia(dados.dia).split(',')[0]} terminou com {n} {n === 1 ? 'tarefa aberta' : 'tarefas abertas'}.{unica && ' Para onde ela vai?'}
          </Text>
          {!unica && (
            <div className={c.ontemParaTodas}>
              <Text className={c.dica}>Para todas</Text>
              {botoesDeDestino(undefined, p.aoParaTodas)}
            </div>
          )}
        </div>
        {unica ? (
          <>
            {cartao(0)}
            {opcoesDeUma()}
          </>
        ) : (
          linhasDeVarias()
        )}
        {aviso !== undefined ? (
          <Alert
            className={excede ? [c.ontemInfo, c.ontemCheio].join(' ') : c.ontemInfo}
            data-tipo={excede ? undefined : 'info'}
            data-excede={excede || undefined}
            role="status"
            icon={excede ? <WarningIcon size={18} /> : <InfoIcon size={18} />}
            title={aviso}
          >
            {p.tempoLivre && linhaUsoDoTempoLivre(p.tempoLivre)}
          </Alert>
        ) : (
          p.reserva !== undefined && <Alert className={c.ontemInfo} data-tipo="info" aria-hidden style={{ visibility: 'hidden' }} icon={<InfoIcon size={18} />} title={p.reserva}>
              {p.tempoLivre && linhaUsoDoTempoLivre(p.tempoLivre)}
            </Alert>
        )}
        {(p.efeitos ?? []).map((e) => {
          const linha = linhaDoLimite(e, dados.limite, p.hoje);
          return (
            linha && (
              <Alert key={e.materia} className={c.ontemCheio} data-tipo="limite" role="status" icon={<WarningIcon size={18} />} title={linha} />
            )
          );
        })}
        {p.falha && (
          <Alert className={c.ontemCheio} data-tipo="falha" role="alert" icon={<WarningIcon size={18} />} title="Não deu para calcular o efeito">
            {p.falha}
          </Alert>
        )}
        {p.erro && (
          <Alert className={c.ontemCheio} data-tipo="erro" role="alert" icon={<WarningIcon size={18} />} title="Não deu para aplicar">
            {p.erro}
          </Alert>
        )}
        <div className={c.rodape}>
          <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} disabled={!p.podeAplicar || p.aplicando} onClick={p.aoAplicar}>
            Aplicar
          </BotaoAdesivo>
        </div>
      </div>
    </Modal>
  );
}

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

type ContainerProps = {
  dados: FicouDeOntem_Serialize;
  /** Gravou: quem abriu fecha a janela e relê o dia. */
  aoResolvido: () => void;
};

/** A janela com o estado das escolhas; efeito, bloco cheio e gravação vêm do núcleo. */
export function FicouDeOntem({ dados, aoResolvido }: ContainerProps) {
  const [escolhas, setEscolhas] = useState<Escolha[]>(() => dados.tarefas.map((t) => escolhaDoPadrao(t.padrao)));
  const [ruins, setRuins] = useState<ReadonlySet<string>>(new Set());
  const [efeitos, setEfeitos] = useState<Efeito_Serialize[]>();
  const [tempoLivre, setTempoLivre] = useState<UsoDoTempoLivre | null>();
  const [recusa, setRecusa] = useState<string>();
  const [reserva, setReserva] = useState<string>(); // o título do último aviso Info mostrado
  const [efeitoFila, setEfeitoFila] = useState<Efeito_Serialize>();
  const [cheios, setCheios] = useState<boolean[]>(() => dados.tarefas.map(() => false));
  const [erro, setErro] = useState<string>();
  const [falha, setFalha] = useState<string>(); // a leitura do banco para o efeito falhou
  const [aplicando, setAplicando] = useState(false);

  // a janela é desmontada ao fechar, sem o `returnFocus` do Mantine: se abriu por cima de outra, o foco volta para dentro dela
  useEffect(() => {
    const antes = document.activeElement;
    return () =>
      void setTimeout(() => {
        if (!document.querySelector('[data-janela-por-cima]') && antes instanceof HTMLElement && antes.closest('[aria-modal="true"]')) antes.focus();
      });
  }, []);

  const marcar = useCallback(
    (id: string, ruim: boolean) =>
      setRuins((s) => {
        if (s.has(id) === ruim) return s;
        const n = new Set(s);
        if (ruim) n.add(id);
        else n.delete(id);
        return n;
      }),
    [],
  );

  // o efeito somado das escolhas de agora (ou por que o núcleo as recusa), e o de "A fila anda"
  // (a linha da 3ª opção); enquanto o núcleo não responde, o aviso Info não diz nada
  useEffect(() => {
    setEfeitos(undefined);
    setTempoLivre(undefined);
    setRecusa(undefined);
    const lote = paraComando(dados.tarefas, escolhas);
    if (!lote) return;
    let valido = true;
    commands.efeito(lote, agoraLocal()).then(
      (e) => {
        if (!valido) return;
        setEfeitos(e.efeitos);
        setTempoLivre(e.tempo_livre);
        setFalha(undefined);
        setReserva(tituloDoAviso(e.efeitos, undefined, dados.tarefas, dataLocal()));
      },
      (e) => {
        if (!valido) return;
        const m = mensagem(e);
        if (!ehRecusa(m)) return setFalha(m); // falha ao ler o banco: não é recusa
        setFalha(undefined);
        setTempoLivre(undefined);
        setRecusa(fraseDaRecusa(m));
        setReserva(fraseDaRecusa(m));
      },
    );
    return () => void (valido = false);
  }, [dados, escolhas]);
  useEffect(() => {
    if (dados.tarefas.length !== 1) return;
    let valido = true;
    commands.efeito([[dados.tarefas[0].tarefa, 'FilaAnda']], agoraLocal()).then(
      (e) => valido && setEfeitoFila(e.efeitos[0]),
      () => undefined, // sem a linha de efeito, a opção continua possível
    );
    return () => void (valido = false);
  }, [dados]);
  // o bloco escolhido já tem tarefa?
  useEffect(() => {
    let valido = true;
    Promise.all(escolhas.map((e) => (e.tipo === 'Dia' && e.dia && e.bloco !== undefined ? commands.blocoCheio(e.dia, e.bloco) : Promise.resolve(false)))).then(
      (r) => {
        if (!valido) return;
        setCheios(r);
        setErro(undefined);
      },
      (e) => valido && setErro(mensagem(e)),
    );
    return () => void (valido = false);
  }, [escolhas]);

  const gravar = async (lote: Escolha[]) => {
    if (aplicando) return;
    setAplicando(true);
    try {
      await resolver(commands, dados.tarefas, lote, agoraLocal());
      aoResolvido();
    } catch (e) {
      setErro(mensagem(e));
      setAplicando(false);
    }
  };

  return (
    <JanelaFicouDeOntem
      dados={dados}
      escolhas={escolhas}
      efeitos={efeitos}
      tempoLivre={tempoLivre}
      recusa={recusa}
      reserva={reserva}
      hoje={dataLocal()}
      carregarMes={commands.mes}
      efeitoFila={efeitoFila}
      cheios={cheios}
      podeAplicar={ruins.size === 0 && recusa === undefined && paraComando(dados.tarefas, escolhas) !== undefined}
      aplicando={aplicando}
      erro={erro}
      falha={falha}
      marcar={marcar}
      aoEscolher={(i, parcial) => setEscolhas((es) => es.map((e, k) => (k === i ? mudarEscolha(dados.blocos, e, parcial) : e)))}
      aoParaTodas={(tipo) => setEscolhas((es) => es.map((e) => ({ ...e, tipo })))}
      aoAplicar={() => void gravar(escolhas)}
      aoFechar={() => void gravar(todasFilaAnda(dados.tarefas))}
    />
  );
}
