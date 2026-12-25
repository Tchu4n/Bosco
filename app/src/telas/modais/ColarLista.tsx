import { Modal, NumberInput, Select, Text, Textarea } from '@mantine/core';
import { useMediaQuery } from '@mantine/hooks';
import { CheckIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import { commands, type LinhaDaFila, type MudancaNaFila_Deserialize } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { blocosValidos, maxBlocos, type OpcaoMateria, opcoesDeLugar, paraLugar, rotuloAssuntos } from './formulario';
import c from './Modais.module.css';
import { AvisoDoEfeito, gravarNaFila, propsDaJanela, Recusa, usarEfeito, usarFila, usarGravando } from './NaFila';

type Props = {
  aberto: boolean;
  materia: OpcaoMateria;
  aoFechar: () => void;
  /** Modo rascunho (assistente, antes do Começar): devolve as linhas já limpas e os blocos e
   *  não grava nada. Sem ele, grava pelo comando `mudar_fila`. */
  aoSalvar?: (linhas: string[], blocos: number) => void;
  /** Depois de gravar pelo núcleo: o Hoje e a Configuração releem na hora. */
  aoGravado?: () => void | Promise<void>;
  /** Na Configuração: "Importar cronograma", com "Onde entra" e o efeito antes de importar. */
  naFila?: boolean;
  /** A matéria saiu do plano com a janela aberta: nada grava. */
  saiu?: boolean;
  /** A leitura da Configuração: se ela muda, a fila e o efeito são lidos de novo. */
  leitura?: string;
  /** O botão de `ontem_sem_resposta`. */
  aoIrParaOHoje?: () => void;
};

/** Colar lista (docs/design/telas/Configuração — importar cronograma.png, só a lista colada).
 *  Quem limpa a lista é o núcleo (`linhas_da_lista`, a mesma regra da importação). */
export function ColarLista({ aberto, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  // a pílula da matéria vem da Configuração; a fila, das opções de "Onde entra"
  const { fila, erro: erroDaFila } = usarFila(props.materia.id, aberto && !!props.naFila, props.leitura);
  const atual = fila?.materias.find((m) => m.id === props.materia.id);
  // se a matéria sai do plano, a pílula continua a dizer de qual era a lista
  const [pilula, setPilula] = useState(atual);
  if (atual && atual !== pilula) setPilula(atual);
  const titulo = props.naFila ? (
    <span className={c.ontemTitulo}>
      Importar cronograma
      {pilula?.id === props.materia.id && <PilulaMateria {...pilula} />}
    </span>
  ) : (
    'Colar lista'
  );
  return (
    <Modal {...propsDaJanela(!!props.naFila, gravando, props.aoFechar)} opened={aberto} title={titulo} size={props.naFila ? 596 : undefined}>
      <Formulario {...props} linhasDaFila={fila?.linhas} erroDaFila={props.saiu ? undefined : erroDaFila} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

type PropsDoFormulario = Omit<Props, 'aberto'> & { linhasDaFila?: LinhaDaFila[]; erroDaFila?: string; gravando: boolean; setGravando: (g: boolean) => void };

function Formulario({ materia, aoFechar, aoSalvar, aoGravado, naFila = false, saiu: foraDoPlano = false, leitura, aoIrParaOHoje, linhasDaFila, erroDaFila, gravando, setGravando }: PropsDoFormulario) {
  const [texto, setTexto] = useState('');
  const [blocos, setBlocos] = useState(1);
  const [linhas, setLinhas] = useState<string[]>([]);
  const [erro, setErro] = useState<string | null>(null);
  const [erroLista, setErroLista] = useState(false);
  const [lugar, setLugar] = useState('fim');
  useEffect(() => setErro(null), [texto, blocos, lugar]); // a recusa era do que estava nos campos
  // em janela baixa (1280 × 720) a prévia encolhe: senão o rodapé fixo cobre o efeito
  const baixa = useMediaQuery('(max-height: 800px)');
  const naPrevia = naFila && baixa ? 3 : 6;

  useEffect(() => {
    let atual = true; // resposta de uma digitação antiga não vale
    commands.linhasDaLista(texto).then(
      (r) => {
        if (!atual) return;
        setLinhas(r);
        setErroLista(false);
      },
      () => {
        if (!atual) return;
        setLinhas([]);
        setErroLista(true);
      },
    );
    return () => {
      atual = false;
    };
  }, [texto]);

  // gravando, quem mudou o plano pode ter sido a própria janela
  const saiu = foraDoPlano && !gravando;
  const valido = linhas.length > 0 && blocosValidos(blocos) && !erroLista;
  const mudanca: MudancaNaFila_Deserialize = { Importar: { materia: materia.id, texto, blocos, lugar: paraLugar(lugar) } };
  const efeito = usarEfeito(naFila && valido && !saiu ? mudanca : null, leitura);
  const pode = valido && !gravando && !saiu && efeito.atual?.erro !== 'ontem_sem_resposta';
  const irParaOHoje =
    aoIrParaOHoje && !gravando
      ? () => {
          aoFechar();
          aoIrParaOHoje();
        }
      : undefined;

  async function salvar() {
    if (!pode) return;
    setGravando(true);
    try {
      if (aoSalvar) {
        // `linhas` pode estar um ciclo atrás do texto: pede as do texto de agora.
        const agora = await commands.linhasDaLista(texto);
        if (agora.length === 0) return setGravando(false);
        aoSalvar(agora, blocos);
        aoFechar();
        return;
      }
      const recusa = await gravarNaFila(mudanca, aoGravado);
      if (recusa !== undefined) {
        setGravando(false);
        return setErro(recusa);
      }
      aoFechar();
    } catch {
      // só o rascunho chega aqui: não deu para reler as linhas
      setErroLista(true);
      setGravando(false);
    }
  }

  return (
    <div className={c.campos}>
      {!naFila && <Text className={c.rotulo}>{materia.nome}</Text>}
      <Textarea
        aria-label="Lista de assuntos"
        data-autofocus
        autosize
        minRows={4}
        maxRows={naFila ? 5 : 8}
        placeholder={'Um assunto por linha\nFundamentos da termologia\nEscalas termométricas'}
        value={texto}
        onChange={(e) => setTexto(e.currentTarget.value)}
      />
      <Text className={c.dica}>A contagem do começo ("Semana 1 —", "1.") sai do nome.</Text>
      <div className={c.contagem}>
        <span className={c.rotulo}>Prévia</span>
        <span>
          {rotuloAssuntos(linhas.length)}
          {naFila && (linhas.length === 1 ? ' encontrado' : ' encontrados')}
        </span>
      </div>
      {linhas.length > 0 && (
        <ol className={c.previa} aria-label="Prévia">
          {linhas.slice(0, naPrevia).map((nome, i) => (
            <li key={i} className={c.previaLinha}>
              <span className={c.previaNumero}>{String(i + 1).padStart(2, '0')}</span>
              {nome}
              {naFila && blocosValidos(blocos) && <span className={c.previaBlocos}>{blocos === 1 ? '1 bloco' : `${blocos} blocos`}</span>}
            </li>
          ))}
        </ol>
      )}
      {linhas.length > naPrevia && <Text className={c.dica}>… e mais {linhas.length - naPrevia}</Text>}
      {!aoSalvar && (
        <div className={naFila ? c.duas : undefined}>
          <NumberInput label="Blocos por assunto" min={1} max={maxBlocos} allowDecimal={false} allowNegative={false} clampBehavior="strict" value={blocos} onChange={(n) => setBlocos(typeof n === 'number' ? n : Number.NaN)} />
          {naFila && <Select label="Onde entra" searchable allowDeselect={false} nothingFoundMessage="Nenhum assunto com esse nome" disabled={!linhasDaFila} error={erroDaFila} data={opcoesDeLugar(linhasDaFila ?? [])} value={lugar} onChange={(x) => x !== null && setLugar(x)} />}
        </div>
      )}
      {naFila && <AvisoDoEfeito efeito={efeito} nota="Dá para desfazer a importação no Histórico." semRecusa={erro !== null || saiu} aoIrParaOHoje={irParaOHoje} />}
      {(saiu || erro !== null) && <Recusa codigo={saiu ? 'materia_inexistente' : (erro ?? '')} aoIrParaOHoje={irParaOHoje} />}
      {erroLista && (
        <Text className={c.erro} role="alert">
          Não deu para ler a lista. Tente de novo.
        </Text>
      )}
      <div className={naFila ? `${c.rodape} ${c.rodapeFixo}` : c.rodape}>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} disabled={!pode} onClick={() => void salvar()}>
          {linhas.length > 0 ? `Importar ${rotuloAssuntos(linhas.length)}` : 'Importar'}
        </BotaoAdesivo>
      </div>
    </div>
  );
}
