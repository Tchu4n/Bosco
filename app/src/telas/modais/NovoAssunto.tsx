import { Modal, NumberInput, Select, Text, TextInput } from '@mantine/core';
import { BookOpenTextIcon, BookOpenIcon, CheckIcon, CodeIcon, PencilSimpleIcon, TrashIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import type { LinhaDaFila, MateriaId, MudancaNaFila_Deserialize, TipoAssunto } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { type AssuntoNovo, lugarAtual, maxBlocos, type OpcaoMateria, opcoesDeLugar, paraLugar, podeSalvarNovo, tiposDeAssunto, valoresIniciais } from './formulario';
import c from './Modais.module.css';
import { AvisoDoEfeito, gravarNaFila, propsDaJanela, Recusa, usarEfeito, usarFila, usarGravando } from './NaFila';

type Props = {
  aberto: boolean;
  materias: OpcaoMateria[];
  /** A matéria da linha de onde a pessoa abriu. */
  materia: MateriaId;
  aoFechar: () => void;
  /** Modo rascunho (assistente, antes do Começar): devolve o assunto e não grava nada.
   *  Sem ele, grava pelo comando `mudar_fila`. */
  aoSalvar?: (assunto: AssuntoNovo) => void;
  /** Depois de gravar pelo núcleo: o Hoje e a Configuração releem na hora. */
  aoGravado?: () => void | Promise<void>;
  /** A linha da fila que está sendo editada: vira "Editar assunto". */
  editar?: LinhaDaFila;
  /** A linha em edição saiu da fila: nada grava e a janela diz para escolher de novo. */
  saiu?: boolean;
  /** Na Configuração: mostra "Onde entra na fila" e o efeito antes de salvar. */
  naFila?: boolean;
  /** A leitura da Configuração: se ela muda, a fila e o efeito são lidos de novo. */
  leitura?: string;
  /** O botão de `ontem_sem_resposta`. */
  aoIrParaOHoje?: () => void;
};

const iconeDoTipo: Record<TipoAssunto, typeof CheckIcon> = { Aula: BookOpenIcon, Questoes: PencilSimpleIcon, Leitura: BookOpenTextIcon, Projeto: CodeIcon };

/** Novo assunto e Editar assunto (docs/design/telas/Configuração — novo assunto.png). Só desenha; o núcleo grava. */
export function NovoAssunto({ aberto, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  const titulo = props.editar ? 'Editar assunto' : 'Novo assunto';
  return (
    <Modal
      {...propsDaJanela(!!props.naFila, gravando, props.aoFechar)}
      opened={aberto}
      // editando, a janela encolhe ao pedir para apagar: o segundo clique de um duplo cairia fora e a fecharia
      closeOnClickOutside={!props.editar}
      title={props.naFila ? <span className={c.ontemTitulo}>{titulo}</span> : titulo}
      size={props.naFila ? 556 : undefined}
    >
      {/* O conteúdo só existe com o modal aberto: o formulário recomeça limpo a cada abertura. */}
      {/* a chave: reaberta em outra linha antes de fechar, não leva o que estava nos campos */}
      <Formulario key={props.editar?.assunto ?? 'novo'} {...props} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

type PropsDoFormulario = Omit<Props, 'aberto'> & { gravando: boolean; setGravando: (g: boolean) => void };

function Formulario({ materias, materia, aoFechar, aoSalvar, aoGravado, editar, saiu: foraDaFila, naFila = false, leitura, aoIrParaOHoje, gravando, setGravando }: PropsDoFormulario) {
  // editando, só os campos que a pessoa tocou ficam aqui: o resto segue a linha atual, que a IA pode
  // mudar com a janela aberta, para o Salvar não desfazer o que ela fez
  const [tocado, setTocado] = useState<Partial<AssuntoNovo>>({});
  const [novo] = useState(() => valoresIniciais(materias, materia));
  // ganhou parte feita ou foi concluído com a janela aberta: a matéria e o lugar escolhidos não valem mais
  const solto = editar?.solto ?? true;
  const v: AssuntoNovo = { ...(editar ? { nome: editar.nome, materia, tipo: editar.tipo, blocos: editar.blocos } : novo), ...tocado, ...(solto ? {} : { materia }) };
  const tocar = (campo: Partial<AssuntoNovo>) => setTocado((antes) => ({ ...antes, ...campo }));
  // o lugar que a pessoa escolheu; `null` deixa o de agora (ou o fim, no novo e na matéria trocada)
  const [lugar, setLugar] = useState<string | null>(null);
  const [apagando, setApagando] = useState<boolean>(); // `false`: desistiu de apagar, o foco volta ao botão
  const [erro, setErro] = useState<string | null>(null);
  useEffect(() => setErro(null), [tocado, lugar]); // a recusa era do que estava nos campos
  const { fila, erro: erroDaFila } = usarFila(v.materia, naFila, leitura);

  const concluido = editar !== undefined && typeof editar.situacao !== 'string' && 'Concluido' in editar.situacao;
  const porque = solto ? null : concluido ? 'Assunto concluído: não muda de matéria nem de lugar e não pode ser apagado. Os blocos só aumentam.' : 'Já tem parte feita. Para encerrar, diminua os blocos.';
  const minimo = editar?.minimo_de_blocos ?? 1;
  // gravando, quem tirou a linha foi a própria janela
  const saiu = foraDaFila && !gravando;
  const pode = podeSalvarNovo(v.nome, v.blocos) && v.blocos >= minimo && !saiu;
  const escolhido = solto ? lugar : null;
  const valorDoLugar = escolhido ?? (editar && v.materia === materia ? lugarAtual(fila?.linhas ?? [], editar.assunto) : 'fim');

  const dados = { ...v, nome: v.nome.trim() };
  const mudanca: MudancaNaFila_Deserialize = editar
    ? { Editar: { assunto: editar.assunto, dados, lugar: escolhido === null ? null : paraLugar(escolhido) } }
    : { Criar: { dados, lugar: paraLugar(escolhido ?? 'fim') } };
  // um pedido para cada tela da janela: a confirmação não mostra, esmaecido, o efeito do formulário
  const efeito = usarEfeito(naFila && !apagando && pode ? mudanca : null, leitura);
  const efeitoDeApagar = usarEfeito(naFila && apagando && editar && !saiu ? { Apagar: { assunto: editar.assunto } } : null, leitura);
  const esperaOntem = (apagando ? efeitoDeApagar : efeito).atual?.erro === 'ontem_sem_resposta';

  const irParaOHoje =
    aoIrParaOHoje && !gravando
      ? () => {
          aoFechar();
          aoIrParaOHoje();
        }
      : undefined;

  async function gravar(m: MudancaNaFila_Deserialize) {
    setGravando(true);
    setErro(null);
    const recusa = await gravarNaFila(m, aoGravado);
    if (recusa !== undefined) {
      setGravando(false);
      return setErro(recusa);
    }
    aoFechar();
  }

  function salvar() {
    if (!pode || gravando || esperaOntem) return;
    if (aoSalvar) {
      setGravando(true);
      aoSalvar(dados);
      aoFechar();
      return;
    }
    void gravar(mudanca);
  }

  const recusa = saiu ? (
    <div className={c.erro} role="alert">
      Esse assunto saiu desta fila. Feche e escolha de novo.
    </div>
  ) : (
    erro !== null && <Recusa codigo={erro} aoIrParaOHoje={irParaOHoje} />
  );

  if (apagando && editar) {
    return (
      <div className={c.campos}>
        <Text className={c.rotulo} id="pergunta-apagar">
          Apagar “{editar.nome}”?
        </Text>
        <AvisoDoEfeito efeito={efeitoDeApagar} semRecusa={erro !== null} aoIrParaOHoje={irParaOHoje} />
        {recusa}
        <div className={c.rodape}>
          <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} autoFocus aria-describedby="pergunta-apagar" disabled={gravando} onClick={() => (setErro(null), setApagando(false))}>
            Cancelar
          </BotaoAdesivo>
          <BotaoAdesivo type="button" tipo="perigo" Icone={TrashIcon} aria-describedby="pergunta-apagar" disabled={gravando || esperaOntem || saiu} onClick={() => void gravar({ Apagar: { assunto: editar.assunto } })}>
            Apagar
          </BotaoAdesivo>
        </div>
      </div>
    );
  }

  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        salvar();
      }}
    >
      <TextInput label="Assunto" data-autofocus value={v.nome} onChange={(e) => tocar({ nome: e.currentTarget.value })} />
      <div className={c.linha}>
        <Select
          label="Matéria"
          allowDeselect={false}
          disabled={!solto}
          data={materias.map((m) => ({ value: String(m.id), label: m.nome }))}
          value={String(v.materia)}
          onChange={(x) => {
            if (x === null) return;
            tocar({ materia: Number(x) });
            setLugar(null); // o lugar escolhido era da outra fila
          }}
        />
        {porque !== null ? (
          <Text className={c.dica} id="porque-nao">
            {porque}
          </Text>
        ) : (
          !editar && <Text className={c.dica}>Vem da fila de onde você abriu. Troque se o assunto é de outra matéria.</Text>
        )}
      </div>
      {/* No modo rascunho o assistente só guarda o nome do assunto: tipo e blocos ficam escondidos. */}
      {!aoSalvar && (
        <>
          <div>
            <div className={c.rotulo} id="rotulo-tipo">
              Tipo
            </div>
            <div className={c.tipos} role="group" aria-labelledby="rotulo-tipo">
              {tiposDeAssunto.map((t) => (
                <BotaoAdesivo key={t.valor} type="button" Icone={naFila ? iconeDoTipo[t.valor] : undefined} tamanhoSelo={22} tipo={v.tipo === t.valor ? 'ligado' : 'normal'} aria-pressed={v.tipo === t.valor} onClick={() => tocar({ tipo: t.valor })}>
                  {t.rotulo}
                </BotaoAdesivo>
              ))}
            </div>
          </div>
          <div className={naFila ? c.duas : undefined}>
            <NumberInput
              label="Quantos blocos"
              // o mínimo embaixo: o campo fica na altura do "Onde entra na fila"
              inputWrapperOrder={['label', 'input', 'description', 'error']}
              description={minimo > 1 ? `No mínimo ${minimo}: a parte ${minimo} já foi feita.` : undefined}
              min={minimo}
              max={maxBlocos}
              allowDecimal={false}
              allowNegative={false}
              // com mínimo acima de 1, "strict" não deixaria digitar "12" (o "1" sozinho já é menor)
              clampBehavior={minimo > 1 ? 'blur' : 'strict'}
              value={v.blocos}
              onChange={(n) => tocar({ blocos: typeof n === 'number' ? n : Number.NaN })}
            />
            {naFila && (
              <Select
                label="Onde entra na fila"
                searchable
                allowDeselect={false}
                nothingFoundMessage="Nenhum assunto com esse nome"
                disabled={!solto || !fila}
                error={erroDaFila}
                data={opcoesDeLugar(fila?.linhas ?? [], editar?.assunto)}
                // o concluído não está entre os abertos
                value={concluido ? null : valorDoLugar}
                placeholder={concluido ? 'Já concluído' : undefined}
                onChange={(x) => x !== null && setLugar(x)}
              />
            )}
          </div>
        </>
      )}
      {naFila && <AvisoDoEfeito efeito={efeito} reserva={editar && v.materia !== materia ? 2 : 1} semRecusa={erro !== null} aoIrParaOHoje={irParaOHoje} />}
      {recusa}
      <div className={naFila ? `${c.rodape} ${c.rodapeFixo}` : c.rodape}>
        {editar && (
          <BotaoAdesivo type="button" Icone={TrashIcon} className={c.apagar} autoFocus={apagando === false} disabled={!solto || gravando} aria-describedby={solto ? undefined : 'porque-nao'} onClick={() => (setErro(null), setApagando(true))}>
            Apagar assunto
          </BotaoAdesivo>
        )}
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} disabled={!pode || gravando || esperaOntem}>
          {editar ? 'Salvar' : 'Adicionar assunto'}
        </BotaoAdesivo>
      </div>
    </form>
  );
}
