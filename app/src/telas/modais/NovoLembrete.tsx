import { Modal, Select, Text, TextInput } from '@mantine/core';
import { BellIcon, BookmarkSimpleIcon, CheckIcon, XIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useState } from 'react';

import { commands, type DadosDoLembrete_Deserialize, type LinhaDePendencia_Serialize as Linha, type MateriaDaFila, type MateriaId, type Mostrado_Deserialize, type Pendencias_Serialize, type Repeticao, type VoltaNaRevisao } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { EscolherNoCalendario } from '../../componentes/CalendarioDoMes';
import { Chave } from '../../componentes/Chave';
import { CampoData } from '../assistente/Campos';
import { textoDaData } from '../assistente/formato-data';
import { diaDaSemana, fraseDaFalha } from '../frases-da-fila';
import { agoraLocal } from '../hoje-do-banco';
import { fraseDaVolta, opcoesDeRepetir } from '../pendencias-do-banco';
import { umaVez } from './aplicar-a-troca';
import j from './JanelaDaMateria.module.css';
import c from './Modais.module.css';
import { ateOLimite, propsDaJanela, usarGravando } from './NaFila';

/** Sem nada: um lembrete. Com a matéria: "Refazer questão". Com a linha: a edição dela. */
export type Inicial = { materia: MateriaId } | { linha: Linha };

export type SalvarLembrete = (mostrado: Mostrado_Deserialize | null, dados: DadosDoLembrete_Deserialize, aviso: string, aoRecusar: (codigo: string) => void) => Promise<boolean>;

type Props = {
  aberto: boolean;
  /** Muda a cada abertura: o formulário recomeça, mesmo antes de a janela anterior sair. */
  vez: number;
  inicial?: Inicial;
  pendencias?: Pendencias_Serialize;
  /** Hoje, AAAA-MM-DD. */
  hoje: string;
  aoFechar: () => void;
  salvar: SalvarLembrete;
};

/** "Novo lembrete" (docs/design/telas/Pendências — novo lembrete.png). Só desenha; o núcleo decide. */
export function NovoLembrete({ aberto, vez, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  const editado = props.inicial && 'linha' in props.inicial ? props.inicial.linha.lembrete : undefined;
  return (
    <Modal
      {...propsDaJanela(true, gravando, props.aoFechar)}
      opened={aberto}
      // o segundo clique de um duplo no botão que abre cairia fora e a fecharia
      closeOnClickOutside={false}
      title={<span className={c.ontemTitulo}>{!editado ? 'Novo lembrete' : editado.tipo === 'Questao' ? 'Editar questão' : 'Editar lembrete'}</span>}
      size={518}
    >
      {/* O conteúdo só existe com o modal aberto: o formulário recomeça a cada abertura. */}
      <Formulario key={vez} {...props} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

type Campos = { questao: boolean; texto: string; referencia: string; materia: MateriaId | null; categoria: number | null; prazo: string; repete: Repeticao; ate: string | null; naoVale: boolean };

function camposDaLinha({ lembrete: { texto, referencia, materia, tipo }, vez }: Linha): Campos {
  const comum = { texto, referencia, materia, prazo: vez };
  if (tipo === 'Questao') return { ...comum, questao: true, categoria: null, repete: 'Nao', ate: null, naoVale: false };
  const { categoria, repete, ate } = tipo.Tarefa;
  return { ...comum, questao: false, categoria, repete, ate: repete === 'Nao' ? null : ate, naoVale: repete === 'Nao' && ate !== null };
}

const linhasDe = (p?: Pendencias_Serialize) => (p ? [p.hoje, p.questoes, p.esta_semana, p.longo, p.encerrados].flat() : []);

type PropsDoFormulario = Omit<Props, 'aberto' | 'vez'> & {
  gravando: boolean;
  setGravando: (g: boolean) => void;
};

function Formulario({ inicial, pendencias, hoje, aoFechar, salvar, gravando, setGravando }: PropsDoFormulario) {
  // o que a janela mostra do lembrete em edição: é o que ela devolve ao gravar (D15 do plano 12)
  const [linha, setLinha] = useState(inicial && 'linha' in inicial ? inicial.linha : undefined);
  const categorias = pendencias?.categorias ?? [];
  // a inicial é a primeira que se leu, e não troca calada se sumir
  const [primeira, setPrimeira] = useState(categorias[0]?.id);
  if (primeira === undefined && categorias[0]) setPrimeira(categorias[0].id);
  const base: Campos = linha
    ? camposDaLinha(linha)
    : { questao: inicial !== undefined, texto: '', referencia: '', materia: inicial && 'materia' in inicial ? inicial.materia : null, categoria: primeira ?? null, prazo: hoje, repete: 'Nao', ate: null, naoVale: false };
  // o campo em que a pessoa não mexeu segue o lembrete lido
  const [tocado, setTocado] = useState<Partial<Campos>>({});
  const v: Campos = { ...base, ...tocado };
  const tocar = (campo: Partial<Campos>) => setTocado((antes) => ({ ...antes, ...campo }));
  const [recusada, setRecusada] = useState<{ codigo: string; prazo: string }>();
  useEffect(() => setRecusada(undefined), [tocado]); // a recusa era do que estava nos campos
  // a do prazo é do prazo enviado: o mostrado também muda sozinho, até antes de ela chegar
  const recusa = recusada?.codigo.startsWith('prazo') && recusada.prazo !== v.prazo ? undefined : recusada?.codigo;

  // as matérias de agora, lidas ao abrir e depois de uma recusa: se a escolhida sumir, o núcleo diz antes
  const [materias, setMaterias] = useState<MateriaDaFila[]>();
  const [leitura, setLeitura] = useState(0);
  const [semMaterias, setSemMaterias] = useState(false); // nenhuma leitura deu certo ainda
  useEffect(() => {
    let atual = true;
    commands.configuracao(null, agoraLocal()).then(
      (r) => {
        if (!atual) return;
        setMaterias(r?.materias ?? []);
        setSemMaterias(false);
      },
      () => atual && setSemMaterias(true), // a releitura que falha não tira a escolhida
    );
    return () => void (atual = false);
  }, [leitura]);
  // a apagada continua no lembrete que já a tem
  const daLinha = linha?.materia;
  const opcoes = daLinha && !materias?.some((m) => m.id === daLinha.id) ? [...(materias ?? []), daLinha] : (materias ?? []);
  const materia = opcoes.find((m) => m.id === v.materia)?.id ?? null;

  // o lembrete mudou com a janela aberta: passa a mostrar o de agora, para a pessoa conferir
  useEffect(() => {
    if (recusa !== 'lembrete_mudou' || !linha) return;
    const nova = linhasDe(pendencias).find((l) => l.id === linha.id);
    if (nova && JSON.stringify(nova) !== JSON.stringify(linha)) setLinha(nova);
  }, [recusa, pendencias, linha]);

  const criandoQuestao = v.questao && !linha;
  const [volta, setVolta] = useState<VoltaNaRevisao | null>(); // `undefined`: ainda lendo
  useEffect(() => {
    if (!criandoQuestao) return;
    let atual = true;
    commands.voltaNaRevisao(agoraLocal()).then(
      (x) => atual && setVolta(x),
      () => atual && setVolta(undefined),
    );
    return () => void (atual = false);
  }, [criandoQuestao, pendencias]);

  const [ruins, setRuins] = useState<ReadonlySet<string>>(new Set());
  const marcar = useCallback((id: string, ruim: boolean) => {
    setRuins((antes) => {
      if (antes.has(id) === ruim) return antes;
      const depois = new Set(antes);
      if (ruim) depois.add(id);
      else depois.delete(id);
      return depois;
    });
  }, []);

  const categoriaSumiu = !v.questao && v.categoria !== null && !categorias.some((x) => x.id === v.categoria);
  const datasRuins = ruins.has('lembrete-prazo') || (v.repete !== 'Nao' && ruins.has('lembrete-ate'));
  const pode = v.texto.trim() !== '' && (v.questao ? materia !== null : v.categoria !== null && !categoriaSumiu && !datasRuins);
  const tipo = linha?.lembrete.tipo;
  // a série mensal que não muda diz o dia dela, e não o da vez num mês curto
  const diaDaSerie = tipo && tipo !== 'Questao' && tipo.Tarefa.repete === 'TodoMes' && v.prazo === linha?.vez ? Number(tipo.Tarefa.desde.slice(8)) : undefined;

  // criando, mexer no que se diz a partir do Prazo fixa o Prazo mostrado: a meia-noite não muda a escolha
  const fixo = linha ? {} : { prazo: v.prazo };
  // o calendário escreve por cima também quando o dia é o mesmo: o campo recomeça
  const [doCalendario, setDoCalendario] = useState(0);

  // a recusa aparece no campo dela; sem campo, no rodapé
  const noAte = v.repete !== 'Nao' && v.ate !== null && (v.ate < v.prazo || v.ate > '2150-12-31');
  const campoDaRecusa = recusa === 'materia_inexistente' ? 'materia' : recusa === 'categoria_inexistente' ? 'categoria' : recusa?.startsWith('prazo') ? (recusa === 'prazo_invalido' && noAte ? 'ate' : 'prazo') : undefined;
  const alerta = (codigo: string) => <span role="alert">{fraseDaFalha(codigo)}</span>;
  const erroDe = (campo: string) => (recusa && campo === campoDaRecusa ? alerta(recusa) : undefined);
  // shortcut: um feito antes de hoje também sai das listas e seria dito apagado; trocar se o núcleo passar a ler um só
  const apagado = recusa === 'lembrete_mudou' && pendencias !== undefined && !linhasDe(pendencias).some((l) => l.id === linha?.id);

  const [uma] = useState(() => umaVez((f: () => Promise<void>) => f()));
  function enviar() {
    if (!pode || gravando) return;
    const dados: DadosDoLembrete_Deserialize = {
      texto: v.texto,
      referencia: v.referencia,
      materia,
      tipo: v.questao ? 'Questao' : { Tarefa: { categoria: v.categoria ?? 0, desde: v.prazo, repete: v.repete, ate: v.repete !== 'Nao' ? v.ate : v.naoVale ? v.prazo : null } },
    };
    void uma(async () => {
      setGravando(true);
      setRecusada(undefined);
      let codigo: string | undefined;
      const gravou = await salvar(linha ? { id: linha.id, lembrete: linha.lembrete, vez: linha.vez } : null, dados, !v.questao ? 'Lembrete salvo' : linha ? 'Questão salva' : 'Questão anotada', (r) => (codigo = r));
      if (gravou || codigo === 'lote_vazio') return aoFechar();
      setGravando(false);
      setRecusada(codigo === undefined ? undefined : { codigo, prazo: v.prazo });
      setLeitura((n) => n + 1);
    });
  }

  const contador = (texto: string, limite: number) => (
    <span className={c.contador}>
      {[...texto].length}/{limite}
    </span>
  );
  const referencia = (
    <TextInput
      label="Link ou referência (opcional)"
      value={v.referencia}
      readOnly={gravando}
      inputWrapperOrder={['label', 'input', 'description', 'error']}
      description={contador(v.referencia, 200)}
      onChange={(e) => tocar({ referencia: ateOLimite(e.currentTarget, 200) })}
    />
  );
  const escolhaDaMateria = (
    <Select
      label={v.questao ? 'Matéria' : 'Matéria (opcional)'}
      placeholder="Escolha a matéria"
      error={erroDe('materia')}
      allowDeselect={false}
      readOnly={gravando}
      data={[...(v.questao ? [] : [{ value: '0', label: 'Nenhuma' }]), ...opcoes.map((m) => ({ value: String(m.id), label: m.nome }))]}
      value={materia !== null ? String(materia) : v.questao ? null : '0'}
      onChange={(x) => x !== null && tocar({ materia: Number(x) || null })}
    />
  );

  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        enviar();
      }}
    >
      <div className={c.tipos} role="group" aria-label="Tipo">
        {(
          [
            [false, 'Lembrete', BellIcon],
            [true, 'Refazer questão', BookmarkSimpleIcon],
          ] as const
        ).map(([questao, rotulo, Icone]) => (
          // o tipo não muda na edição (D9 do plano 12)
          <BotaoAdesivo key={rotulo} type="button" Icone={Icone} tamanhoSelo={22} tipo={v.questao === questao ? 'ligado' : 'normal'} aria-pressed={v.questao === questao} disabled={linha !== undefined || gravando} onClick={() => tocar({ questao })}>
            {rotulo}
          </BotaoAdesivo>
        ))}
      </div>
      <TextInput
        label={v.questao ? 'Qual questão?' : 'O que precisa fazer?'}
        data-autofocus
        value={v.texto}
        readOnly={gravando}
        inputWrapperOrder={['label', 'input', 'description', 'error']}
        description={contador(v.texto, 120)}
        onChange={(e) => tocar({ texto: ateOLimite(e.currentTarget, 120) })}
      />
      {v.questao && (
        <>
          {escolhaDaMateria}
          {referencia}
          {criandoQuestao && <Text className={c.dica}>{volta === undefined ? '\u00a0' : fraseDaVolta(volta, hoje)}</Text>}
        </>
      )}
      {/* na questão, escondidos e não desmontados: a data pela metade volta como estava */}
      <div style={{ display: v.questao ? 'none' : 'contents' }}>
        <div className={c.duas}>
          <Select
            label="Categoria"
            allowDeselect={false}
            readOnly={gravando}
            data={categorias.map((x) => ({ value: String(x.id), label: x.nome }))}
            value={categoriaSumiu || v.categoria === null ? null : String(v.categoria)}
            error={categoriaSumiu ? alerta('categoria_inexistente') : erroDe('categoria')}
            onChange={(x) => x !== null && tocar({ categoria: Number(x) })}
          />
          {!v.questao && escolhaDaMateria}
        </div>
        <div className={c.duas}>
          <div className={c.prazoLinha}>
            <CampoData key={doCalendario} id="lembrete-prazo" rotulo="Prazo" placeholder="dia / mês / ano" antes={ruins.has('lembrete-prazo') ? ' ' : `${diaDaSemana(v.prazo)},`} erro={erroDe('prazo')} valor={textoDaData(v.prazo)} marcar={marcar} aoLer={(prazo) => prazo && tocar({ prazo })} />
            {/* shortcut: o calendário só anda até a data limite do plano (comando `mes`); depois dela, a data se digita */}
            <EscolherNoCalendario
              hoje={hoje}
              limite="2150-12-31"
              carregar={commands.mes}
              aoEscolher={(prazo) => {
                tocar({ prazo });
                setDoCalendario((n) => n + 1);
              }}
            />
          </div>
          <Select label="Repetir" allowDeselect={false} readOnly={gravando} data={opcoesDeRepetir(v.prazo, diaDaSerie)} value={v.repete} onChange={(x) => x !== null && tocar({ repete: x as Repeticao, ...fixo })} />
        </div>
        <div className={c.duas}>
          {v.repete === 'Nao' && (
            <div className={c.chaveDoPrazo}>
              <div className={c.rotulo} data-rotulo>
                Depois do prazo, não vale mais
              </div>
              <Chave rotulo="Depois do prazo, não vale mais" ligada={v.naoVale} onClick={() => !gravando && tocar({ naoVale: !v.naoVale, ...fixo })} />
            </div>
          )}
          {/* idem, ao passar por "Não repete" */}
          <div style={{ display: v.repete === 'Nao' ? 'none' : 'contents' }}>
            <CampoData id="lembrete-ate" rotulo="Repetir até (opcional)" placeholder="dia / mês / ano" opcional antes={v.ate && !ruins.has('lembrete-ate') ? `${diaDaSemana(v.ate)},` : ' '} erro={erroDe('ate')} valor={textoDaData(v.ate)} marcar={marcar} aoLer={(ate) => tocar({ ate })} />
          </div>
          {!v.questao && referencia}
        </div>
      </div>
      <div className={`${c.rodape} ${c.rodapeFixo} ${j.rodape}`}>
        <div className={j.avisos}>
          {semMaterias && materias === undefined && (
            <>
              <div className={c.erro} role="alert">
                Não deu para ler as matérias. Tente de novo.
              </div>
              <BotaoAdesivo
                type="button"
                onClick={(e) => {
                  // o botão some quando a leitura dá certo: o foco vai antes para o texto
                  e.currentTarget.form?.querySelector<HTMLElement>('[data-autofocus]')?.focus();
                  setLeitura((x) => x + 1);
                }}
              >
                Tentar de novo
              </BotaoAdesivo>
            </>
          )}
          {recusa && !campoDaRecusa && (
            <div className={c.erro} role="alert">
              {apagado ? 'Este lembrete foi apagado.' : fraseDaFalha(recusa)}
            </div>
          )}
        </div>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        {/* desligado sem `disabled`: o foco não cai no vazio enquanto grava */}
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || gravando || undefined} data-disabled={!pode || gravando || undefined}>
          {v.questao ? 'Salvar questão' : 'Salvar lembrete'}
        </BotaoAdesivo>
      </div>
    </form>
  );
}
