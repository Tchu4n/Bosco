import { Modal, Popover, TextInput } from '@mantine/core';
import { CheckIcon, ExamIcon, PlusIcon, TrashIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState } from 'react';

import { commands, type CategoriaDeSimulado_Deserialize as Categoria, type CategoriaDeSimuladoId, type CategoriaLida_Serialize as Lida } from '../../bindings';
import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { BotaoRedondo } from '../../componentes/BotaoRedondo';
import { CORES, coresDaMateria } from '../../componentes/materia';
import { Selo } from '../../componentes/Selo';
import { fraseDaFalha } from '../frases-da-fila';
import { agoraLocal } from '../hoje-do-banco';
import { semDiferenca, textoDoTempo } from '../simulados-do-banco';
import { umaVez } from './aplicar-a-troca';
import j from './JanelaDaMateria.module.css';
import c from './Modais.module.css';
import { ateOLimite, propsDaJanela, usarGravando } from './NaFila';
import type { Gravar } from './RegistrarSimulado';
import { lerTempo } from './tempo';

type Props = {
  aberto: boolean;
  /** Muda a cada abertura: o formulário recomeça. */
  vez: number;
  /** Em edição, a categoria como foi lida. */
  inicial?: Lida;
  categorias: Lida[];
  aoFechar: () => void;
  /** Depois de a janela sair da tela. */
  aoSair: () => void;
  gravar: Gravar;
  /** A que acabou de ser salva: a página a abre. */
  aoSalvar: (id: CategoriaDeSimuladoId) => void;
};

/** "Nova categoria de simulado" e a edição dela (docs/specs/2027-01-01-simulados-design.md). */
export function CategoriaDeSimulado({ aberto, vez, ...props }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  return (
    <Modal
      {...propsDaJanela(true, gravando, props.aoFechar)}
      opened={aberto}
      onExitTransitionEnd={props.aoSair}
      closeOnClickOutside={false}
      size={558}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={ExamIcon} cor="var(--fundo-superficie)" tamanho={28} />
          {props.inicial ? 'Editar categoria de simulado' : 'Nova categoria de simulado'}
        </span>
      }
    >
      <Formulario key={vez} {...props} gravando={gravando} setGravando={setGravando} />
    </Modal>
  );
}

const MAXIMO_DE_AREAS = 10;
const CORES_DAS_AREAS = CORES.flatMap(([, cores]) => cores);

const erroDasQuestoes = (texto: string, apagado: boolean) => {
  if (texto.trim() === '') return apagado ? 'De 1 a 1.000.' : undefined;
  if (!/^\s*\d+\s*$/.test(texto)) return 'Use só números inteiros.';
  return Number(texto) >= 1 && Number(texto) <= 1000 ? undefined : 'De 1 a 1.000.';
};
const questoesValem = (texto: string) => texto.trim() !== '' && !erroDasQuestoes(texto, false);

/** Uma área na janela. `chave` é a da linha; `id` 0 é a nova; `mexida`, se o total já foi escrito. */
type AreaNaTela = { chave: number; id: number; nome: string; cor: string; questoes: string; mexida: boolean };

/** As áreas da janela quando a categoria mudou por fora: fica o que a pessoa mexeu desde `antes`, e o
 *  resto passa a ser o de `agora`. A que ela tirou volta se ganhou resultado (`emUso`). */
function juntarAreas(antes: AreaNaTela[], minhas: AreaNaTela[], agora: AreaNaTela[], emUso: number[]): AreaNaTela[] {
  const dela = (lista: AreaNaTela[], id: number) => (id === 0 ? undefined : lista.find((x) => x.id === id));
  const ficam = minhas.flatMap((x) => {
    const [a, n] = [dela(antes, x.id), dela(agora, x.id)];
    if (!a) return x; // a que a pessoa criou
    if (!n) return []; // tirada por fora
    return { ...x, nome: x.nome === a.nome ? n.nome : x.nome, cor: x.cor === a.cor ? n.cor : x.cor, questoes: x.questoes === a.questoes ? n.questoes : x.questoes };
  });
  return [...ficam, ...agora.filter((x) => x.id > 0 && !dela(minhas, x.id) && (!dela(antes, x.id) || emUso.includes(x.id)))];
}

type Campos = { nome: string; comAreas: boolean; areas: AreaNaTela[]; questoes?: string; meta: string };

function camposDe(lida?: Lida): Campos {
  const formato = lida?.categoria.formato;
  const meta = formato?.Inteira?.meta;
  return {
    nome: lida?.categoria.nome ?? '',
    comAreas: !formato?.Inteira,
    areas: formato?.Areas?.map((x) => ({ chave: x.id, id: x.id, nome: x.nome, cor: x.cor, questoes: String(x.questoes), mexida: true })) ?? [{ chave: -1, id: 0, nome: '', cor: CORES_DAS_AREAS[0][0], questoes: '', mexida: false }],
    questoes: formato?.Inteira ? String(formato.Inteira.questoes) : undefined,
    meta: meta ? textoDoTempo(meta) : '',
  };
}

type PropsDoFormulario = Omit<Props, 'aberto' | 'vez'> & { gravando: boolean; setGravando: (g: boolean) => void };

function Formulario({ inicial, categorias, aoFechar, gravar, aoSalvar, gravando, setGravando }: PropsDoFormulario) {
  // o que a janela leu: é o que ela devolve ao gravar
  const [mostrada, setMostrada] = useState(inicial);
  const viva = categorias.find((x) => x.id === mostrada?.id);
  const [tocado, setTocado] = useState<Partial<Campos>>({});
  const v: Campos = { ...camposDe(mostrada), ...tocado };
  const [recusa, setRecusa] = useState<string>();
  const tocar = (campo: Partial<Campos>) => {
    setRecusa(undefined); // a recusa era do que estava nos campos
    setTocado((antes) => ({ ...antes, ...campo }));
  };
  const tocarArea = (chave: number, campo: Partial<AreaNaTela>) => tocar({ areas: v.areas.map((x) => (x.chave === chave ? { ...x, ...campo } : x)) });

  // mudou com a janela aberta: passa a ler a de agora, para a pessoa conferir
  useEffect(() => {
    if ((recusa !== 'categoria_de_simulado_mudou' && recusa !== 'area_em_uso') || !viva || viva === mostrada) return;
    setTocado(({ comAreas, areas, ...resto }) => ({
      ...resto,
      // com registro, o formato não muda mais
      ...(comAreas !== undefined && !viva.tem_registro && { comAreas }),
      ...(areas && { areas: juntarAreas(camposDe(mostrada).areas, areas, camposDe(viva).areas, viva.areas_em_uso) }),
    }));
    setMostrada(viva);
  }, [recusa, viva, mostrada]);

  const emUso = new Set((viva ?? mostrada)?.areas_em_uso);
  const temRegistro = (viva ?? mostrada)?.tem_registro ?? false;
  const meta = lerTempo(v.meta);
  const questoes = v.questoes ?? '';
  const repetida = (i: number) => v.areas[i].nome.trim() !== '' && v.areas.findIndex((x) => semDiferenca(x.nome) === semDiferenca(v.areas[i].nome)) < i;
  const pode = v.nome.trim() !== '' && (v.comAreas ? v.areas.every((x, i) => x.nome.trim() !== '' && !repetida(i) && questoesValem(x.questoes)) : questoesValem(questoes) && meta !== undefined);

  // tirada uma área, o botão dela sai junto: o foco vai para o "+ Área", que volta a existir
  const mais = useRef<HTMLButtonElement>(null);
  const [tiradas, setTiradas] = useState(0);
  useEffect(() => {
    if (tiradas > 0) mais.current?.focus();
  }, [tiradas]);
  // a acrescentada recebe o foco
  const [acrescentada, setAcrescentada] = useState<number>();

  const [uma] = useState(() => umaVez((f: () => Promise<void>) => f()));
  function gravarE(comando: () => Promise<unknown>, texto: string, depois?: () => void) {
    if (gravando) return;
    void uma(async () => {
      setGravando(true);
      setRecusa(undefined);
      let codigo: string | undefined;
      const gravou = await gravar(comando, texto, (r) => (codigo = r));
      if (gravou || codigo === 'lote_vazio') {
        if (gravou) depois?.();
        return aoFechar();
      }
      setGravando(false);
      setRecusa(codigo);
    });
  }

  function salvar() {
    if (!pode) return;
    const categoria: Categoria = {
      nome: v.nome,
      formato: v.comAreas ? { Areas: v.areas.map((x) => ({ id: x.id, nome: x.nome, cor: x.cor, questoes: Number(x.questoes) })) } : { Inteira: { questoes: Number(questoes), meta: meta ?? null } },
      apagada: null,
    };
    let id: CategoriaDeSimuladoId | undefined;
    gravarE(
      async () => (id = await commands.salvarCategoriaDeSimulado(mostrada ? [mostrada.id, mostrada.categoria] : null, categoria)),
      'Categoria salva',
      () => id !== undefined && aoSalvar(id),
    );
  }

  const doNome = recusa?.startsWith('nome_de_categoria_de_simulado');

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
        value={v.nome}
        readOnly={gravando}
        error={doNome && recusa && <span role="alert">{fraseDaFalha(recusa)}</span>}
        inputWrapperOrder={['label', 'input', 'description', 'error']}
        description={<span className={c.contador}>{[...v.nome].length}/40</span>}
        onChange={(e) => tocar({ nome: ateOLimite(e.currentTarget, 40) })}
      />
      <div>
        <div className={c.tipos} role="group" aria-label="Formato">
          {(
            [
              [true, 'Com áreas'],
              [false, 'Prova inteira'],
            ] as const
          ).map(([comAreas, rotulo]) => (
            <BotaoAdesivo px={13} key={rotulo} type="button" tipo={v.comAreas === comAreas ? 'ligado' : 'normal'} aria-pressed={v.comAreas === comAreas} aria-describedby={temRegistro ? 'formato-parado' : undefined} disabled={temRegistro || gravando} onClick={() => {
              setAcrescentada(undefined); // remontada, a área não toma o foco do botão
              tocar({ comAreas });
            }}>
              {rotulo}
            </BotaoAdesivo>
          ))}
        </div>
        {temRegistro && (
          <div className={c.dica} id="formato-parado">
            Já tem registro, mesmo que apagado.
          </div>
        )}
      </div>
      {v.comAreas ? (
        <div role="group" aria-label="Áreas">
          <div className={c.rotulo}>Áreas</div>
          {v.areas.map((x, i) => (
            <div key={x.chave} className={c.areaDaCategoria}>
              <Cor area={x.nome || `área ${i + 1}`} cor={x.cor} desligada={gravando} aoEscolher={(cor) => tocarArea(x.chave, { cor })} />
              <TextInput aria-label={`Área ${i + 1}`} placeholder="Nome da área" autoFocus={x.chave === acrescentada} value={x.nome} readOnly={gravando} error={repetida(i) && 'Nome repetido.'} onChange={(e) => tocarArea(x.chave, { nome: ateOLimite(e.currentTarget, 24) })} />
              <TextInput aria-label={`Questões da área ${i + 1}`} inputMode="numeric" rightSection={<span className={c.dica}>questões</span>} rightSectionWidth={66} value={x.questoes} readOnly={gravando} error={erroDasQuestoes(x.questoes, x.mexida)} onChange={(e) => tocarArea(x.chave, { questoes: e.currentTarget.value, mexida: true })} />
              {emUso.has(x.id) ? (
                <div className={`${c.dica} ${c.motivo}`}>Já tem resultado, mesmo que apagado.</div>
              ) : (
                // a categoria com áreas fica com pelo menos uma
                v.areas.length > 1 && (
                  <BotaoRedondo
                    rotulo={`Tirar ${x.nome.trim() || `a área ${i + 1}`}`}
                    Icone={TrashIcon}
                    cor="var(--botao-cancelar)"
                    tamanho={28}
                    icone={16}
                    desabilitado={gravando}
                    aoClicar={() => {
                      tocar({ areas: v.areas.filter((y) => y.chave !== x.chave) });
                      setTiradas((n) => n + 1);
                    }}
                  />
                )
              )}
            </div>
          ))}
          {v.areas.length < MAXIMO_DE_AREAS && (
            <BotaoAdesivo
              ref={mais}
              type="button"
              tipo="aceitar"
              Icone={PlusIcon}
              tamanhoSelo={22}
              mt={10}
              disabled={gravando}
              onClick={() => {
                const chave = Math.min(0, ...v.areas.map((x) => x.chave)) - 1;
                const livre = CORES_DAS_AREAS.find(([token]) => !v.areas.some((x) => x.cor === token)) ?? CORES_DAS_AREAS[0];
                // o total da anterior, que quase sempre é o mesmo
                const anterior = v.areas.at(-1)?.questoes ?? '';
                tocar({ areas: [...v.areas, { chave, id: 0, nome: '', cor: livre[0], questoes: anterior, mexida: false }] });
                setAcrescentada(chave);
              }}
            >
              Área
            </BotaoAdesivo>
          )}
        </div>
      ) : (
        <div className={c.duas}>
          <TextInput label="Questões" inputMode="numeric" value={questoes} readOnly={gravando} error={erroDasQuestoes(questoes, v.questoes !== undefined)} onChange={(e) => tocar({ questoes: e.currentTarget.value })} />
          <TextInput label="Meta de tempo (opcional)" value={v.meta} readOnly={gravando} error={meta === undefined && 'Use 5h12, 5:12 ou 45 min.'} onChange={(e) => tocar({ meta: e.currentTarget.value })} />
        </div>
      )}
      <div className={`${c.rodape} ${c.rodapeFixo} ${j.rodape}`}>
        <div className={j.avisos}>
          {recusa && !doNome && (
            <div className={c.erro} role="alert">
              {fraseDaFalha(recusa)}
            </div>
          )}
        </div>
        {mostrada && (
          <BotaoAdesivo type="button" Icone={TrashIcon} className={c.apagar} aria-disabled={gravando || undefined} data-disabled={gravando || undefined} onClick={() => gravarE(() => commands.apagarCategoriaDeSimulado(mostrada.id, agoraLocal()), `Categoria apagada: ${mostrada.categoria.nome}`)}>
            Apagar categoria
          </BotaoAdesivo>
        )}
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoFechar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || gravando || undefined} data-disabled={!pode || gravando || undefined}>
          {mostrada ? 'Salvar' : 'Criar categoria'}
        </BotaoAdesivo>
      </div>
    </form>
  );
}

/** A cor de uma área: a bolinha abre as mesmas cores da janela da matéria. */
function Cor({ area, cor, desligada, aoEscolher }: { area: string; cor: string; desligada: boolean; aoEscolher: (cor: string) => void }) {
  const [aberta, setAberta] = useState(false);
  return (
    <Popover opened={aberta} onChange={setAberta} position="bottom-start" withArrow={false} trapFocus returnFocus>
      <Popover.Target>
        <button type="button" className={`${a.adesivo} ${j.amostra} foco`} aria-label={`Cor de ${area}`} aria-haspopup="dialog" aria-expanded={aberta} style={{ background: coresDaMateria(cor).fundo }} onClick={() => !desligada && setAberta((x) => !x)} />
      </Popover.Target>
      <Popover.Dropdown aria-label="Cores">
        <div className={j.amostras}>
          {CORES_DAS_AREAS.map(([token, nome]) => (
            <button
              key={token}
              type="button"
              className={`${a.adesivo} ${j.amostra} foco`}
              aria-label={nome}
              title={nome}
              aria-pressed={cor === token}
              data-autofocus={cor === token || undefined}
              style={{ background: coresDaMateria(token).fundo, color: coresDaMateria(token).texto }}
              onClick={() => {
                aoEscolher(token);
                setAberta(false);
              }}
            >
              {cor === token && <CheckIcon size={16} />}
            </button>
          ))}
        </div>
      </Popover.Dropdown>
    </Popover>
  );
}
