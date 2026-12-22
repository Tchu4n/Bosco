import { Alert, Modal, Paper, Radio, ScrollArea, Text } from '@mantine/core';
import { ArrowsClockwiseIcon, CalendarBlankIcon, CheckIcon, InfoIcon, LeafIcon, PersonSimpleRunIcon, WarningIcon, type Icon } from '@phosphor-icons/react';
import { useCallback, useEffect, useState } from 'react';

import { commands, type Efeito_Serialize, type FicouDeOntem_Serialize } from '../../bindings';
import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { Selo } from '../../componentes/Selo';
import { CampoData } from '../assistente/Campos';
import { textoDaData, tituloDoDia } from '../assistente/formato-data';
import { agoraLocal, duracao } from '../hoje-do-banco';
import { diaCurto, escolhaDoPadrao, linhaFilaAnda, linhaTempoLivre, nomeDoBloco, paraComando, resolver, todasFilaAnda, tituloDoEfeito, type Escolha } from './ficou-de-ontem';
import c from './Modais.module.css';

type Tipo = Escolha['tipo'];

type Props = {
  dados: FicouDeOntem_Serialize;
  /** Os nomes dos blocos do plano, na ordem do bloco. */
  blocos: string[];
  /** Uma escolha por tarefa, na ordem de `dados.tarefas`. */
  escolhas: Escolha[];
  /** O efeito das escolhas de agora (o aviso Info). */
  efeitos: Efeito_Serialize[];
  /** O efeito de "A fila anda" (a linha da 3ª opção, na janela de uma tarefa). */
  efeitoFila?: Efeito_Serialize;
  /** Por tarefa: o bloco escolhido já tem tarefa (aviso vermelho). */
  cheios: boolean[];
  podeAplicar: boolean;
  aplicando?: boolean;
  /** Erro do núcleo ao aplicar, dentro da janela. */
  erro?: string;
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
  // blocos do plano; sem a lista (dia livre hoje), os números do bloco
  const nomes = p.blocos.length > 0 ? p.blocos : [0, 1, 2].map((i) => nomeDoBloco([], i));

  const cartao = (i: number) => {
    const t = dados.tarefas[i];
    return (
      <Paper className={[c.ontemCartao, a.adesivo].join(' ')}>
        <div className={c.ontemCartaoTextos}>
          <Text className={c.ontemCartaoTitulo}>{t.nome}</Text>
          <Text className={c.dica}>{duracao(t.minutos)}</Text>
        </div>
        <PilulaMateria nome={t.materia} icone="" cor={t.materia_cor} />
      </Paper>
    );
  };

  const camposDoDia = (i: number) => (
    <div className={c.ontemDia}>
      <CampoData id={`dia-${i}`} rotulo="Dia" placeholder="dia / mês / ano" valor={textoDaData(escolhas[i].dia)} marcar={p.marcar} aoLer={(dia) => dia && p.aoEscolher(i, { dia })} />
      <div className={c.ontemBlocos} role="group" aria-label="Bloco">
        {nomes.map((nome, b) => (
          <BotaoAdesivo key={nome} type="button" tipo={escolhas[i].bloco === b ? 'ligado' : 'normal'} aria-pressed={escolhas[i].bloco === b} onClick={() => p.aoEscolher(i, { bloco: b })}>
            {nome}
          </BotaoAdesivo>
        ))}
      </div>
      {p.cheios[i] && escolhas[i].dia && (
        <Alert className={c.ontemCheio} data-tipo="cheio" role="status" icon={<WarningIcon size={18} />} title={`${diaCurto(escolhas[i].dia)}, ${nomeDoBloco(p.blocos, escolhas[i].bloco).toLowerCase()}: o bloco já tem tarefa`}>
          Dá para aplicar mesmo assim; se passar do tempo do bloco, o rodapé fica vermelho.
        </Alert>
      )}
    </div>
  );

  const botoesDeDestino = (marcado: Tipo | undefined, aoClicar: (tipo: Tipo) => void) =>
    DESTINOS.map(([tipo, rotulo, Icone]) => (
      <BotaoAdesivo key={tipo} type="button" tipo={marcado === tipo ? 'ligado' : 'normal'} Icone={Icone} aria-pressed={marcado === tipo} onClick={() => aoClicar(tipo)}>
        {rotulo}
      </BotaoAdesivo>
    ));

  const opcoesDeUma = () => {
    const t = dados.tarefas[0];
    const opcoes: [Tipo, string, string][] = [
      ['TempoLivre', 'No próximo tempo livre', linhaTempoLivre(dados.tempo_livre, t.materia, p.blocos)],
      ['Dia', 'Num dia que eu escolher', 'Você escolhe o dia e o bloco.'],
      ['FilaAnda', 'A fila anda', linhaFilaAnda(p.efeitoFila, t.materia)],
    ];
    return opcoes.map(([tipo, rotulo, descricao]) => (
      <div key={tipo}>
        <Radio
          className={c.ontemOpcao}
          data-marcada={escolhas[0].tipo === tipo || undefined}
          name="destino"
          value={tipo}
          checked={escolhas[0].tipo === tipo}
          onChange={() => p.aoEscolher(0, { tipo })}
          label={rotulo}
          description={descricao}
        />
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
      scrollAreaComponent={ScrollArea.Autosize}
      size={unica ? 580 : 640}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={PersonSimpleRunIcon} cor="var(--fundo-superficie)" tamanho={28} />
          Ficou de ontem
        </span>
      }
      classNames={{ title: c.ontemTituloCaixa }}
    >
      <div className={c.ontemCorpo}>
        <div className={c.ontemSub}>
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
        <Alert className={c.ontemInfo} data-tipo="info" role="status" icon={<InfoIcon size={18} />} title={tituloDoEfeito(p.efeitos, dados.tarefas)} />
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
  blocos: string[];
  /** Gravou: quem abriu fecha a janela e relê o dia. */
  aoResolvido: () => void;
};

/** A janela com o estado das escolhas; efeito, bloco cheio e gravação vêm do núcleo. */
export function FicouDeOntem({ dados, blocos, aoResolvido }: ContainerProps) {
  const [escolhas, setEscolhas] = useState<Escolha[]>(() => dados.tarefas.map((t) => escolhaDoPadrao(t.padrao)));
  const [ruins, setRuins] = useState<ReadonlySet<string>>(new Set());
  const [efeitos, setEfeitos] = useState<Efeito_Serialize[]>([]);
  const [efeitoFila, setEfeitoFila] = useState<Efeito_Serialize>();
  const [cheios, setCheios] = useState<boolean[]>(() => dados.tarefas.map(() => false));
  const [erro, setErro] = useState<string>();
  const [aplicando, setAplicando] = useState(false);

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

  // o efeito somado das escolhas de agora, e o de "A fila anda" (a linha da 3ª opção)
  useEffect(() => {
    const lote = paraComando(dados.tarefas, escolhas);
    if (!lote) return;
    let valido = true;
    commands.efeito(lote, agoraLocal()).then(
      (e) => valido && (setEfeitos(e), setErro(undefined)),
      (e) => valido && setErro(mensagem(e)),
    );
    return () => void (valido = false);
  }, [dados, escolhas]);
  useEffect(() => {
    if (dados.tarefas.length !== 1) return;
    let valido = true;
    commands.efeito([[dados.tarefas[0].tarefa, 'FilaAnda']], agoraLocal()).then(
      (e) => valido && setEfeitoFila(e[0]),
      () => undefined, // sem a linha de efeito, a opção continua possível
    );
    return () => void (valido = false);
  }, [dados]);
  // o bloco escolhido já tem tarefa?
  useEffect(() => {
    let valido = true;
    Promise.all(escolhas.map((e) => (e.tipo === 'Dia' && e.dia ? commands.blocoCheio(e.dia, e.bloco) : Promise.resolve(false)))).then(
      (r) => valido && setCheios(r),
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
      blocos={blocos}
      escolhas={escolhas}
      efeitos={efeitos}
      efeitoFila={efeitoFila}
      cheios={cheios}
      podeAplicar={ruins.size === 0 && paraComando(dados.tarefas, escolhas) !== undefined}
      aplicando={aplicando}
      erro={erro}
      marcar={marcar}
      aoEscolher={(i, parcial) => setEscolhas((es) => es.map((e, k) => (k === i ? { ...e, ...parcial } : e)))}
      aoParaTodas={(tipo) => setEscolhas((es) => es.map((e) => ({ ...e, tipo })))}
      aoAplicar={() => void gravar(escolhas)}
      aoFechar={() => void gravar(todasFilaAnda(dados.tarefas))}
    />
  );
}
