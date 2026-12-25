import { Alert, Modal, Text, TextInput } from '@mantine/core';
import { CheckIcon, InfoIcon, TrashIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState } from 'react';

import { commands, type EfeitoNaRotina_Serialize, type MateriaId, type MudancaNaRotina_Deserialize } from '../../bindings';
import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { CAMPOS_DE_ICONES, CORES, coresDaMateria } from '../../componentes/materia';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { fraseDaFalha, NOMES_DE_MATERIA } from '../frases-da-fila';
import { fraseDoQueSai } from '../frases-da-rotina';
import { frasesDaFila } from '../frases-do-efeito';
import { agoraLocal, dataLocal } from '../hoje-do-banco';
import j from './JanelaDaMateria.module.css';
import c from './Modais.module.css';
import { propsDaJanela, Recusa, usarGravando } from './NaFila';

export type DadosDaMateria = { nome: string; icone: string; cor: string };

type Props = {
  aberto: boolean;
  nova: boolean;
  /** A matéria de agora: o campo em que a pessoa não mexeu segue-a (a IA pode mudá-la). */
  inicial: DadosDaMateria;
  aoFechar: () => void;
  /** Modo rascunho (assistente, antes do Começar): devolve a matéria e não grava nada. */
  aoSalvar?: (m: DadosDaMateria) => void;
  /** Sem `aoSalvar`: grava pelo núcleo e devolve o código da recusa. */
  gravar?: (m: MudancaNaRotina_Deserialize) => Promise<string | undefined>;
  /** A matéria gravada em edição, que tem o "Apagar matéria". */
  editar?: { id: MateriaId; podeApagar: boolean };
  /** Ela saiu do plano com a janela aberta: nada grava. */
  saiu?: boolean;
  /** A leitura da Configuração: quando outra conexão grava ou o minuto vira, o efeito de apagar é pedido de novo. */
  versao?: string;
  aoIrParaOHoje?: () => void;
};

/** Nova matéria e Editar matéria (docs/design/telas/Configuração — nova matéria.png), no assistente e
 *  na Configuração. Só desenha; o núcleo confere o nome e diz o que apagar faz. */
export function JanelaDaMateria({ aberto, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  return (
    <Modal
      {...propsDaJanela(true, gravando, props.aoFechar)}
      opened={aberto}
      // editando, a janela encolhe ao pedir para apagar: o segundo clique de um duplo cairia fora e a fecharia
      closeOnClickOutside={!props.editar}
      title={<span className={c.ontemTitulo}>{props.nova ? 'Nova matéria' : 'Editar matéria'}</span>}
      size={818}
    >
      {/* O conteúdo só existe com o modal aberto: o formulário recomeça a cada abertura. */}
      <Formulario key={props.editar?.id ?? 'nova'} {...props} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

/** Sem acento e em minúsculas, para "musica" achar "Música". */
const simples = (t: string) => t.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();

type PropsDoFormulario = Omit<Props, 'aberto'> & { gravando: boolean; setGravando: (g: boolean) => void };

function Formulario({ nova, inicial, aoFechar, aoSalvar, gravar, editar, saiu: foraDoPlano = false, versao, aoIrParaOHoje, gravando, setGravando }: PropsDoFormulario) {
  const [tocado, setTocado] = useState<Partial<DadosDaMateria>>({});
  const v: DadosDaMateria = { nome: inicial.nome, icone: inicial.icone, cor: inicial.cor, ...tocado };
  const tocar = (campo: Partial<DadosDaMateria>) => setTocado((antes) => ({ ...antes, ...campo }));
  const [busca, setBusca] = useState('');
  const [apagando, setApagando] = useState<boolean>(); // `false`: desistiu de apagar, o foco volta ao botão
  const [erro, setErro] = useState<string>();
  useEffect(() => setErro(undefined), [tocado]); // a recusa era do que estava nos campos
  const [lido, setLido] = useState<{ efeito?: EfeitoNaRotina_Serialize; erro?: string }>();
  const id = editar?.id;
  useEffect(() => {
    if (!apagando || id === undefined) return;
    let atual = true;
    setLido(undefined); // o efeito de antes não vale: "Apagar" espera a resposta nova
    commands.efeitoNaRotina({ ApagarMateria: { id } }, agoraLocal()).then(
      (efeito) => atual && setLido({ efeito }),
      (e: unknown) => atual && setLido({ erro: String(e) }),
    );
    return () => void (atual = false);
  }, [apagando, id, versao]);

  // gravando, quem tirou a matéria foi a própria janela
  const saiu = foraDoPlano && !gravando;
  const dados = { ...v, nome: v.nome.trim() };
  const pode = dados.nome !== '' && !saiu;
  const irParaOHoje =
    aoIrParaOHoje && !gravando
      ? () => {
          aoFechar();
          aoIrParaOHoje();
        }
      : undefined;
  const recusaDe = (codigo: string, falha = fraseDaFalha(codigo)) => <Recusa codigo={codigo} falha={falha} aoIrParaOHoje={irParaOHoje} />;
  // a recusa de nome vai no campo; as outras, no rodapé fixo, que está sempre à vista
  const erroDoNome = !saiu && erro !== undefined && Object.hasOwn(NOMES_DE_MATERIA, erro) ? fraseDaFalha(erro) : undefined;
  const recusa = saiu ? recusaDe('materia_inexistente') : erro !== undefined && !erroDoNome && recusaDe(erro);
  const campoDoNome = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!erroDoNome) return;
    campoDoNome.current?.focus();
    campoDoNome.current?.scrollIntoView({ block: 'center' });
  }, [erroDoNome]);

  async function enviar(m: MudancaNaRotina_Deserialize) {
    setGravando(true);
    setErro(undefined);
    const codigo = await gravar?.(m);
    if (codigo !== undefined) {
      setGravando(false);
      return setErro(codigo);
    }
    aoFechar();
  }

  function salvar() {
    if (!pode || gravando) return;
    if (aoSalvar) {
      setGravando(true);
      aoSalvar(dados);
      aoFechar();
      return;
    }
    void enviar(id === undefined ? { CriarMateria: dados } : { EditarMateria: { id, ...dados } });
  }

  if (apagando && id !== undefined) {
    const saem = lido?.efeito?.saem;
    const efeitos = lido?.efeito?.efeitos ?? [];
    return (
      <div className={c.campos}>
        <Text className={c.rotulo} id="pergunta-apagar">
          Apagar “{inicial.nome}”?
        </Text>
        <div className={c.efeito} role="status">
          {saem && (
            <Alert role="none" className={c.ontemInfo} data-tipo="info" icon={<InfoIcon size={18} />}>
              <div className={c.efeitoFrase} id="o-que-sai">
                {fraseDoQueSai(saem)}
              </div>
              {efeitos.length > 0 &&
                frasesDaFila(efeitos, dataLocal()).map((f) => (
                  <div key={f.texto} className={c.efeitoFrase} data-vermelha={f.vermelha || undefined}>
                    {f.texto}
                  </div>
                ))}
            </Alert>
          )}
        </div>
        {recusa || (lido?.erro !== undefined && recusaDe(lido.erro, 'Não deu para calcular o efeito.'))}
        <div className={c.rodape}>
          <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} autoFocus aria-describedby="pergunta-apagar" disabled={gravando} onClick={() => (setErro(undefined), setApagando(false))}>
            Cancelar
          </BotaoAdesivo>
          {/* só com o efeito à vista */}
          <BotaoAdesivo type="button" tipo="perigo" Icone={TrashIcon} aria-describedby="pergunta-apagar o-que-sai" disabled={gravando || saiu || !saem || lido?.erro !== undefined} onClick={() => void enviar({ ApagarMateria: { id } })}>
            Apagar
          </BotaoAdesivo>
        </div>
      </div>
    );
  }

  const { fundo, texto } = coresDaMateria(v.cor);
  const procurado = simples(busca.trim());
  const campos = CAMPOS_DE_ICONES.map(([campo, icones]) => [campo, icones.filter(([, , rotulo, palavras = '']) => simples(`${campo} ${rotulo} ${palavras}`).includes(procurado))] as const).filter(([, icones]) => icones.length > 0);
  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        salvar();
      }}
    >
      <TextInput
        label="Nome"
        data-autofocus
        ref={campoDoNome}
        error={erroDoNome && <span role="alert">{erroDoNome}</span>}
        value={v.nome}
        maxLength={24}
        inputWrapperOrder={['label', 'input', 'description', 'error']}
        description={
          <span className={c.contagem}>
            <span>Nome livre; nas telas estreitas ele é cortado com “…”.</span>
            <span>{[...v.nome].length}/24</span>
          </span>
        }
        onChange={(e) => tocar({ nome: e.currentTarget.value })}
      />
      <div className={j.escolhas}>
        <div className={j.grupo} role="group" aria-labelledby="rotulo-icone">
          <div className={c.rotulo} id="rotulo-icone">
            Ícone
          </div>
          <TextInput
            label="Buscar ícone"
            placeholder="química, código, música…"
            value={busca}
            onChange={(e) => setBusca(e.currentTarget.value)}
            // o Enter da busca não salva a matéria
            onKeyDown={(e) => e.key === 'Enter' && e.preventDefault()}
          />
          {campos.map(([campo, icones]) => (
            <div key={campo} className={j.campo} role="group" aria-label={campo}>
              <span className={j.nomeDoCampo} aria-hidden>
                {campo}
              </span>
              {icones.map(([nome, Icone, rotulo]) => (
                <button key={nome} type="button" className={`${a.adesivo} ${j.icone} foco`} aria-label={rotulo} title={rotulo} aria-pressed={v.icone === nome} style={v.icone === nome ? { background: fundo, color: texto } : undefined} onClick={() => tocar({ icone: nome })}>
                  <Icone size={20} />
                </button>
              ))}
            </div>
          ))}
          <div className={c.dica} role="status">
            {campos.length === 0 && 'Nenhum ícone com esse nome.'}
          </div>
        </div>
        <div className={j.grupo} role="group" aria-labelledby="rotulo-cor">
          <div className={c.rotulo} id="rotulo-cor">
            Cor
          </div>
          {CORES.map(([grupo, cores]) => (
            <div key={grupo} className={j.grupo} role="group" aria-label={grupo}>
              <div className={c.dica} aria-hidden>
                {grupo}
              </div>
              <div className={j.amostras}>
                {cores.map(([token, nome]) => (
                  <button key={token} type="button" className={`${a.adesivo} ${j.amostra} foco`} aria-label={nome} title={nome} aria-pressed={v.cor === token} style={{ background: coresDaMateria(token).fundo, color: coresDaMateria(token).texto }} onClick={() => tocar({ cor: token })}>
                    {v.cor === token && <CheckIcon size={16} />}
                  </button>
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>
      <div className={j.previa} data-testid="previa">
        <span className={c.dica}>Prévia</span>
        <PilulaMateria nome={dados.nome || 'Matéria'} icone={v.icone} cor={v.cor} />
      </div>
      <div className={`${c.rodape} ${c.rodapeFixo} ${j.rodape}`}>
        <div className={j.avisos}>
          {recusa}
          {editar && !editar.podeApagar && (
            <Text className={c.dica} id="porque-nao">
              {fraseDaFalha('ultima_materia')}
            </Text>
          )}
        </div>
        {editar && (
          <BotaoAdesivo type="button" Icone={TrashIcon} className={c.apagar} autoFocus={apagando === false} disabled={!editar.podeApagar || gravando || saiu} aria-describedby={editar.podeApagar ? undefined : 'porque-nao'} onClick={() => (setErro(undefined), setLido(undefined), setApagando(true))}>
            Apagar matéria
          </BotaoAdesivo>
        )}
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} disabled={!pode || gravando}>
          {nova ? 'Criar matéria' : 'Salvar'}
        </BotaoAdesivo>
      </div>
    </form>
  );
}
