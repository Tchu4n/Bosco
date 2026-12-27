import { Popover } from '@mantine/core';
import { useLocalStorage } from '@mantine/hooks';
import { createContext, useContext, useEffect, useRef, useState, type RefObject } from 'react';

import c from './dicas.module.css';
import { PALAVRAS, partes, type IdDaPalavra } from './textos';

const ABRIR = 500;
const FECHAR = 300;
const MAXIMO_DE_CAIXAS = 3;

/** As caixas abertas em volta, da primeira à última. */
export const Trilha = createContext<readonly string[]>([]);

/** Prende as caixas em volta: sem isso, sair com o mouse fecharia a de fora e levaria junto a presa. */
const PrenderEmVolta = createContext<() => void>(() => undefined);

type Caixa = {
  /** Só o Esc e o clique fecham; enquanto houver uma, o mouse não abre palavra fora dela. */
  presa: boolean;
  /** Fecha e, se o foco estava na caixa, o devolve a quem a abriu. */
  fechar: () => void;
  /** Uma caixa de dentro fechou pelo Esc: o navegador não avisa que o mouse já não está nesta. */
  conferirOMouse?: () => void;
};

/** As caixas abertas. Cada uma está dentro da anterior: a palavra com trilha de tamanho n está na caixa n - 1. */
const pilha: RefObject<Caixa>[] = [];

/** O temporizador da palavra que o mouse está para abrir. */
let abrindo = 0;

// Registrado quando o módulo carrega, antes de qualquer janela: o Modal do Mantine também ouve o Esc
// em `window`, na captura, e quem se registra primeiro decide. O `?.`: os testes de unidade carregam
// as telas em Node, sem `window`.
globalThis.window?.addEventListener(
  'keydown',
  (e) => {
    if (e.key !== 'Escape' || e.isComposing) return;
    clearTimeout(abrindo);
    const ultima = pilha.at(-1);
    if (!ultima) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    ultima.current.fechar();
    for (const deFora of pilha.slice(0, -1)) deFora.current.conferirOMouse?.();
  },
  true,
);

/**
 * Enquanto `aberta`, a caixa fica na pilha: o Esc fecha só a última. Ao entrar, fecha as que estão fora
 * da trilha de quem abre, para a posição dela ser o tamanho da trilha. Ao desmontar, sai dela.
 */
export function usarPilha(aberta: boolean, caixa: Caixa) {
  const { length: nivel } = useContext(Trilha);
  const atual = useRef(caixa);
  useEffect(() => {
    atual.current = caixa;
  });
  useEffect(() => {
    if (!aberta) return;
    pilha.slice(nivel).toReversed().forEach((o) => o.current.fechar());
    pilha.push(atual);
    return () => void pilha.splice(pilha.indexOf(atual), 1);
  }, [aberta, nivel]);
}

/** O sublinhado das palavras nas telas; fica guardado neste computador, fora do Desfazer. */
export function usarSublinhado(): [boolean, (ligado: boolean) => void] {
  const [ligado, ligar] = useLocalStorage({ key: 'bosco.sublinhar-palavras', defaultValue: true, getInitialValueInEffect: false });
  return [ligado, ligar];
}

type Props = {
  id: IdDaPalavra;
  children: string;
  /** A caixa abre para cima: embaixo está aquilo em que a frase manda clicar. */
  paraCima?: boolean;
};

/** O texto com as palavras marcadas no lugar. */
export const marcado = (texto: string) =>
  partes(texto).map((p, i) =>
    typeof p === 'string' ? (
      p
    ) : (
      <Palavra key={i} id={p.id}>
        {p.escrita}
      </Palavra>
    ),
  );

/** Uma palavra da tela com explicação. Nunca em coisa que se arrasta, em botão ou em rótulo de campo. */
export function Palavra({ id, children, paraCima }: Props) {
  const trilha = useContext(Trilha);
  const [sublinhado] = usarSublinhado();
  const comum = trilha.length === 0 ? !sublinhado : trilha.length >= MAXIMO_DE_CAIXAS || trilha.includes(id);
  return comum ? children : <PalavraMarcada id={id} paraCima={paraCima}>{children}</PalavraMarcada>;
}

function PalavraMarcada({ id, children, paraCima }: Props) {
  const trilha = useContext(Trilha);
  const prenderEmVolta = useContext(PrenderEmVolta);
  // `segura`: presa porque uma caixa de dentro foi presa; o foco vai para a de dentro
  const [estado, setEstado] = useState<'fechada' | 'aberta' | 'segura' | 'presa'>('fechada');
  const aberta = estado !== 'fechada';
  const presa = estado === 'presa' || estado === 'segura';
  const alvo = useRef<HTMLButtonElement>(null);
  const caixa = useRef<HTMLDivElement>(null);
  const espera = useRef(0);

  const daquiA = (ms: number, fazer: () => void) => {
    clearTimeout(espera.current);
    espera.current = window.setTimeout(fazer, ms);
  };
  const focarAPalavra = () => alvo.current?.focus({ preventScroll: true });
  const fechar = (devolverOFoco = focarAPalavra) => {
    // aberta só pelo mouse, o foco pode estar num campo da tela, e fica lá
    if (presa || caixa.current?.contains(document.activeElement)) devolverOFoco();
    setEstado('fechada');
  };

  /** As caixas que não estão na trilha desta palavra, sem contar a dela. */
  const outras = () => pilha.slice(trilha.length + (aberta ? 1 : 0));
  const fecharOutras = () => outras().toReversed().forEach((o) => o.current.fechar());

  function entrar() {
    if (aberta) return clearTimeout(espera.current);
    daquiA(ABRIR, () => {
      if (!outras().some((o) => o.current.presa)) setEstado('aberta');
    });
    abrindo = espera.current;
  }
  const sair = () => !presa && daquiA(FECHAR, fechar);
  const prender = (como: 'segura' | 'presa') => {
    clearTimeout(espera.current);
    prenderEmVolta();
    setEstado(como);
  };

  const clicar = () => {
    // já aberta, ela não entra de novo na pilha: o que o mouse abriu dentro dela fecha aqui
    fecharOutras();
    prender('presa');
  };

  useEffect(() => () => clearTimeout(espera.current), []);
  usarPilha(aberta, {
    presa,
    fechar,
    // espera a caixa de dentro sair da tela: até lá, o mouse em cima dela conta como em cima desta
    conferirOMouse: () => !presa && daquiA(FECHAR, () => !caixa.current?.matches(':hover') && !alvo.current?.matches(':hover') && fechar()),
  });

  return (
    <Popover
      opened={aberta}
      // o navegador só leva o foco ao que foi clicado depois do mousedown; se não levou a nada, ele volta
      onChange={(o) => !o && fechar(() => daquiA(0, () => document.activeElement === document.body && focarAPalavra()))}
      position={paraCima ? 'top-start' : 'bottom-start'}
      offset={6}
      width={280}
      withArrow={false}
      closeOnEscape={false}
      trapFocus={presa}
      // solta num portal, a caixa de dentro contaria como "fora" da primeira
      withinPortal={trilha.length === 0}
      classNames={{ dropdown: c.caixa }}
    >
      <Popover.Target>
        <button ref={alvo} type="button" className={`${c.palavra} foco`} onMouseEnter={entrar} onMouseLeave={sair} onClick={clicar}>
          {children}
        </button>
      </Popover.Target>
      <Popover.Dropdown ref={caixa} data-presa={presa || undefined} onMouseEnter={() => clearTimeout(espera.current)} onMouseLeave={sair}>
        <Trilha value={[...trilha, id]}>
          <PrenderEmVolta value={() => prender('segura')}>
            {/* o foco vai para o texto, e não para a primeira palavra: o leitor de tela lê a explicação */}
            <div className={c.texto} tabIndex={-1} data-autofocus={estado === 'presa' || undefined}>
              {marcado(PALAVRAS[id])}
            </div>
          </PrenderEmVolta>
        </Trilha>
      </Popover.Dropdown>
    </Popover>
  );
}
