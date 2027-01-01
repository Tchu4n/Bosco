import { Modal, TextInput } from '@mantine/core';
import { BellIcon, CheckIcon, PencilSimpleIcon, PlusIcon, XIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState } from 'react';

import type { Categoria, CategoriaDaLista, CategoriaId } from '../../bindings';
import a from '../../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { BotaoRedondo } from '../../componentes/BotaoRedondo';
import { Selo } from '../../componentes/Selo';
import { fraseDaFalha } from '../frases-da-fila';
import { ICONES, iconeDaCategoria } from '../pendencias-do-banco';
import { umaVez } from './aplicar-a-troca';
import j from './JanelaDaMateria.module.css';
import c from './Modais.module.css';
import { ateOLimite, propsDaJanela, usarGravando } from './NaFila';

export type SalvarCategoria = (id: CategoriaId | null, categoria: Categoria, aoRecusar: (codigo: string) => void) => Promise<boolean>;

type PropsDaLista = {
  categorias: CategoriaDaLista[];
  /** A que se acabou de editar: o foco volta ao lápis dela. */
  focar?: CategoriaId;
  aoEscolher: (id: CategoriaId | null) => void;
};

function Lista({ categorias, focar, aoEscolher }: PropsDaLista) {
  const nova = useRef<HTMLButtonElement>(null);
  const lapis = useRef<HTMLButtonElement>(null);
  // a troca de vista não refaz a armadilha de foco da janela
  useEffect(() => (lapis.current ?? nova.current)?.focus(), []);
  return (
    <div className={c.campos}>
      <ul className={c.categorias}>
        {categorias.map((x) => (
          <li key={x.id} className={c.categoria}>
            <Selo Icone={iconeDaCategoria(x.icone)} cor="var(--fundo-app)" tamanho={28} />
            <span className={c.categoriaNome}>{x.nome}</span>
            <BotaoRedondo ref={x.id === focar ? lapis : undefined} rotulo={`Editar ${x.nome}`} Icone={PencilSimpleIcon} tamanho={28} icone={16} aoClicar={() => aoEscolher(x.id)} />
          </li>
        ))}
      </ul>
      <div className={`${c.rodape} ${c.rodapeFixo}`}>
        <BotaoAdesivo ref={nova} data-autofocus type="button" tipo="aceitar" Icone={PlusIcon} onClick={() => aoEscolher(null)}>
          Nova categoria
        </BotaoAdesivo>
      </div>
    </div>
  );
}

type PropsDoFormulario = {
  categorias: CategoriaDaLista[];
  id: CategoriaId | null;
  salvar: SalvarCategoria;
  gravando: boolean;
  setGravando: (g: boolean) => void;
  aoVoltar: () => void;
};

function Formulario({ categorias, id, salvar, gravando, setGravando, aoVoltar }: PropsDoFormulario) {
  const [{ nome, icone }, setDados] = useState(() => categorias.find((x) => x.id === id) ?? { nome: '', icone: 'bell' });
  const [recusa, setRecusa] = useState<string>();
  const tocar = (campo: Partial<Categoria>) => {
    setRecusa(undefined); // a recusa era do que estava nos campos
    setDados((d) => ({ ...d, ...campo }));
  };
  const campo = useRef<HTMLInputElement>(null);
  useEffect(() => campo.current?.focus(), []);
  const [uma] = useState(() => umaVez((f: () => Promise<void>) => f()));
  const pode = nome.trim() !== '' && !gravando;

  function criar() {
    if (!pode) return;
    void uma(async () => {
      setGravando(true);
      setRecusa(undefined);
      let codigo: string | undefined;
      const gravou = await salvar(id, { nome, icone }, (r) => (codigo = r));
      setGravando(false); // a janela continua aberta
      if (gravou || codigo === 'lote_vazio') return aoVoltar();
      setRecusa(codigo);
      campo.current?.focus();
    });
  }

  const doNome = recusa?.startsWith('nome_de_categoria');
  // o núcleo recusa "Questão" como nome repetido: a pessoa precisa saber por quê
  const frase = recusa === 'nome_de_categoria_repetido' && nome.trim().toLowerCase() === 'questão' ? '“Questão” já é um tipo de lembrete: escolha outro nome.' : recusa && fraseDaFalha(recusa);
  return (
    <form
      className={c.campos}
      onSubmit={(e) => {
        e.preventDefault();
        criar();
      }}
    >
      <TextInput
        label="Nome"
        ref={campo}
        data-autofocus
        value={nome}
        readOnly={gravando}
        error={doNome && <span role="alert">{frase}</span>}
        inputWrapperOrder={['label', 'input', 'description', 'error']}
        description={
          <span className={c.contador}>
            {[...nome].length}/24
          </span>
        }
        onChange={(e) => tocar({ nome: ateOLimite(e.currentTarget, 24) })}
      />
      <div role="group" aria-labelledby="rotulo-icone-da-categoria">
        <div className={c.rotulo} id="rotulo-icone-da-categoria">
          Ícone
        </div>
        <div className={c.tipos}>
          {ICONES.map(([chave, Icone, rotulo]) => (
            <button key={chave} type="button" className={`${a.adesivo} ${j.icone} foco`} aria-label={rotulo} title={rotulo} aria-pressed={icone === chave} style={icone === chave ? { background: 'var(--ligado)' } : undefined} onClick={() => tocar({ icone: chave })}>
              <Icone size={20} />
            </button>
          ))}
        </div>
      </div>
      <div className={`${c.rodape} ${c.rodapeFixo} ${j.rodape}`}>
        <div className={j.avisos}>
          {recusa && !doNome && (
            <div className={c.erro} role="alert">
              {frase}
            </div>
          )}
        </div>
        <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} disabled={gravando} onClick={aoVoltar}>
          Cancelar
        </BotaoAdesivo>
        <BotaoAdesivo type="submit" tipo="aceitar" Icone={CheckIcon} aria-disabled={!pode || undefined} data-disabled={!pode || undefined}>
          {id === null ? 'Criar categoria' : 'Salvar'}
        </BotaoAdesivo>
      </div>
    </form>
  );
}

type Props = { aberto: boolean; aoFechar: () => void; categorias: CategoriaDaLista[]; salvar: SalvarCategoria };

/** "Categorias" (docs/design/telas/Pendências — nova categoria.png). */
export function Categorias({ aberto, aoFechar, categorias, salvar }: Props) {
  const [gravando, setGravando] = usarGravando(aberto);
  // `aberta`: o formulário de uma categoria (`id` nulo: nova); sem ele, a lista
  const [{ aberta, voltouDe }, setVista] = useState<{ aberta?: { id: CategoriaId | null }; voltouDe?: CategoriaId }>({});
  useEffect(() => {
    if (aberto) setVista({});
  }, [aberto]);
  return (
    <Modal
      {...propsDaJanela(true, gravando, aoFechar)}
      opened={aberto}
      closeOnClickOutside={false}
      size={498}
      title={
        <span className={c.ontemTitulo}>
          <Selo Icone={BellIcon} cor="var(--fundo-superficie)" tamanho={28} />
          {!aberta ? 'Categorias' : aberta.id === null ? 'Nova categoria de lembrete' : 'Editar categoria'}
        </span>
      }
    >
      {aberta ? (
        <Formulario key={aberta.id ?? 'nova'} categorias={categorias} id={aberta.id} salvar={salvar} gravando={gravando} setGravando={setGravando} aoVoltar={() => setVista({ voltouDe: aberta.id ?? undefined })} />
      ) : (
        <Lista categorias={categorias} focar={voltouDe} aoEscolher={(id) => setVista({ aberta: { id } })} />
      )}
    </Modal>
  );
}
