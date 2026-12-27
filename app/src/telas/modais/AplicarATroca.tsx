import { Alert, Modal, Radio, ScrollArea, Text } from '@mantine/core';
import { CaretRightIcon, CheckIcon, InfoIcon, PencilSimpleIcon, WarningIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useMemo, useState } from 'react';

import { commands, type Alcance, type Efeito_Serialize, type OpcaoDeAlcance_Serialize, type Troca } from '../../bindings';
import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { Selo } from '../../componentes/Selo';
import { Palavra, usarSublinhado } from '../../dicas/Palavra';
import { agoraLocal, dataLocal } from '../hoje-do-banco';
import { aplicar, avisoDaOpcao, cabecalho, cartaoDaTroca, criarAlcances, linhaDaOpcao, marcarOutra, rotuloDaOpcao, umaVez, type Aviso } from './aplicar-a-troca';
import c from './Modais.module.css';

/** O que a pílula do topo desenha (nome, ícone e token de cor da matéria). */
export type Pilula = { nome: string; icone: string; cor: string };

type Comum = {
  /** A troca pedida, ainda sem alcance: a célula (menu da célula) ou os dois dias (arrastar). */
  troca: Troca;
  /** Célula: o conteúdo de agora e o novo, como pílulas ("Química › Física"); nos dias, nada. */
  de?: Pilula;
  para?: Pilula;
  /** Célula: o nome do bloco, como a pessoa escreveu ("Tarde"). */
  bloco?: string;
  /** Célula: o bloco era tempo livre (o efeito diz que continua sem assunto novo). */
  deTempoLivre?: boolean;
  /** O X, o Esc e Cancelar: fecha sem gravar nada (desabilitados enquanto grava). A tela desmonta
   *  a janela e devolve o foco à célula: o `returnFocus` do Mantine aponta para o item do menu, que já sumiu. */
  aoFechar: () => void;
};

type Props = Comum & {
  /** As opções de `alcances`; sem elas (calculando, ou recusa), Aplicar fica desabilitado. */
  opcoes?: OpcaoDeAlcance_Serialize[];
  marcado: Alcance;
  aoMarcar: (a: Alcance) => void;
  aplicando?: boolean;
  /** A recusa do núcleo ou a falha do banco; "nada a fazer" não é erro. */
  aviso?: Aviso;
  /** A data de hoje (AAAA-MM-DD): a data que cai em outro ano aparece com o ano. */
  hoje?: string;
  aoAplicar: () => void;
};

/** Só com o sublinhado: sem a explicação, a pergunta ficaria sem resposta. */
function PerguntaDoAlcance() {
  const [sublinhado] = usarSublinhado();
  return (
    sublinhado && (
      <Text className={[c.dica, c.trocaNota].join(' ')}>
        <Palavra id="alcance">Até quando vale cada opção?</Palavra>
      </Text>
    )
  );
}

/** "Aplicar a troca" (docs/design/telas/Semana — editar, aplicar mudança.png). Só desenha o que recebe. */
export function JanelaAplicarATroca(p: Props) {
  const rotulos = { bloco: p.bloco, para: p.para?.nome, deTempoLivre: p.deTempoLivre, hoje: p.hoje };
  const marcada = p.opcoes?.find((o) => o.alcance === p.marcado) ?? p.opcoes?.[0];
  const info = marcada && avisoDaOpcao(marcada, rotulos);
  return (
    <Modal
      opened
      onClose={p.aoFechar}
      closeOnClickOutside={false}
      closeOnEscape={!p.aplicando}
      closeButtonProps={{ 'aria-label': 'Fechar', disabled: p.aplicando }}
      overlayProps={{ color: 'var(--sobreposicao)', backgroundOpacity: 1 }}
      scrollAreaComponent={ScrollArea.Autosize}
      size={500}
      centered
      xOffset={64}
      styles={{ inner: { justifyContent: 'flex-end' } }}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={PencilSimpleIcon} cor="var(--ligado-claro)" tamanho={28} />
          Aplicar a troca
        </span>
      }
      classNames={{ title: c.ontemTituloCaixa, content: c.ontemJanela, header: c.ontemTopo, body: c.ontemCorpoJanela, close: c.ontemFechar }}
    >
      <div className={c.ontemCorpo}>
        <div className={[c.ontemParaTodas, c.trocaPilulas].join(' ')}>
          {p.de && <PilulaMateria {...p.de} />}
          {p.de && p.para && <CaretRightIcon size={24} aria-label="vira" />}
          {p.para && <PilulaMateria {...p.para} />}
          <Text className={[c.dica, c.trocaTopo].join(' ')}>{cabecalho(p.troca, p.bloco)}</Text>
        </div>
        <div className={[c.ontemCorpo, c.trocaOpcoes].join(' ')} role="radiogroup" aria-label="Até quando vale">
          {p.opcoes?.map((o) => {
            const linha = linhaDaOpcao(o, p.troca, rotulos);
            const ligada = o.alcance === marcada?.alcance;
            return (
              <div key={o.alcance} className={[c.ontemOpcao, c.trocaOpcao, a.adesivo, a.rente].join(' ')} data-marcada={ligada || undefined}>
                <Radio
                  name="alcance"
                  value={o.alcance}
                  checked={ligada}
                  onChange={() => p.aoMarcar(o.alcance)}
                  label={rotuloDaOpcao(o)}
                  description={linha.texto}
                  data-vermelha={linha.vermelha || undefined}
                  styles={linha.vermelha ? { description: { color: 'var(--alerta-cor)', fontWeight: 900 } } : undefined}
                />
              </div>
            );
          })}
        </div>
        {info && (
          <Alert className={[c.ontemInfo, c.trocaInfo].join(' ')} data-tipo="info" role="status" icon={<InfoIcon size={20} />} title={info.titulo}>
            {info.corpo}
          </Alert>
        )}
        {p.aviso?.tipo === 'nada' && (
          <Text className={c.dica} role="status">
            {p.aviso.frase}
          </Text>
        )}
        {p.aviso && p.aviso.tipo !== 'nada' && (
          <Alert className={c.ontemCheio} data-tipo="erro" role="alert" icon={<WarningIcon size={18} />} title="Não deu para aplicar">
            {p.aviso.frase}
          </Alert>
        )}
        <Text className={[c.dica, c.trocaNota].join(' ')}>Os dias que já passaram não mudam. Dá para desfazer depois.</Text>
        <div className={[c.rodape, c.trocaRodape].join(' ')}>
          <PerguntaDoAlcance />
          <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} tamanhoSelo={22} disabled={p.aplicando} onClick={p.aoFechar}>
            Cancelar
          </BotaoAdesivo>
          <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} tamanhoSelo={22} disabled={!marcada || p.aplicando} onClick={p.aoAplicar}>
            Aplicar
          </BotaoAdesivo>
        </div>
      </div>
    </Modal>
  );
}

type ContainerProps = Comum & {
  /** A versão dos dados da tela (a loja da Semana já consulta `versao_dados`): mudou, as opções são relidas. */
  versao: number | string;
  /** Gravou: a tela desmonta a janela (senão ela segue aberta, com Aplicar desabilitado), tira o
   *  lápis, devolve o foco à célula e mostra o cartão "Semana reorganizada" com o texto `cartao`. */
  aoAplicado: (efeitos: Efeito_Serialize[], alcance: Alcance, cartao: string) => void;
};

/** A janela com o estado: as opções vêm de `alcances` (de novo quando `versao` muda) e Aplicar chama `mudar_semana` uma vez só. */
export function AplicarATroca({ aoAplicado, versao, ...props }: ContainerProps) {
  const [opcoes, setOpcoes] = useState<OpcaoDeAlcance_Serialize[]>();
  const [marcado, setMarcado] = useState<Alcance>('SoEstaSemana');
  const [aviso, setAviso] = useState<Aviso>();
  const [aplicando, setAplicando] = useState(false);
  const [gravar] = useState(() => umaVez((troca: Troca, alcance: Alcance) => aplicar(commands, troca, alcance, agoraLocal())));
  const chave = JSON.stringify(props.troca); // a tela pode passar um objeto novo a cada render
  const carregar = useMemo(() => criarAlcances(commands, JSON.parse(chave) as Troca), [chave]);

  useEffect(() => {
    let valido = true;
    void carregar(versao).then((lido) => {
      if (!valido) return;
      if ('opcoes' in lido) {
        setOpcoes(lido.opcoes);
        setAviso(undefined); // a recusa ou a falha de antes perdeu o sentido
      } else {
        setOpcoes(undefined);
        setAviso(lido.aviso);
      }
    });
    return () => void (valido = false);
  }, [carregar, versao]);

  // se a opção marcada sumiu (a fase mudou lá fora), vale a primeira, como a janela mostra
  const opcao = opcoes?.find((o) => o.alcance === marcado) ?? opcoes?.[0];

  const aoAplicar = async (o: OpcaoDeAlcance_Serialize) => {
    const r = await gravar(props.troca, o.alcance);
    if (r === undefined) return; // clique duplo: a primeira gravação ainda corre
    // o efeito do cartão é o que o `mudar_semana` devolveu (o mesmo cálculo do `alcances`)
    if (r.tipo === 'ok') return aoAplicado(r.efeitos, o.alcance, cartaoDaTroca(props.troca, { ...o, efeitos: r.efeitos }, { bloco: props.bloco, para: props.para?.nome, deTempoLivre: props.deTempoLivre, hoje: dataLocal() }));
    setAviso(r);
    setAplicando(false);
  };

  return (
    <JanelaAplicarATroca
      {...props}
      opcoes={opcoes}
      marcado={marcado}
      aoMarcar={marcarOutra(setMarcado, setAviso)}
      aplicando={aplicando}
      aviso={aviso}
      hoje={dataLocal()}
      aoAplicar={() => {
        if (!opcao) return;
        setAplicando(true);
        void aoAplicar(opcao);
      }}
    />
  );
}
