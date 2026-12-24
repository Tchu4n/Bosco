import { useLayoutEffect, useRef, type RefObject } from 'react';

import c from './MarcaDoItem.module.css';

// cada tela monta a sua casca: o lugar da marca que sai fica aqui para a que entra partir dele
const doMenu: RefObject<number | undefined> = { current: undefined };

/** O fundo do item marcado num painel de seleção: ao escolher outro, desliza de onde estava até o item novo.
 *  `onde` guarda o lugar dela no painel; sem ele, vale o do menu lateral. */
export function MarcaDoItem({ onde = doMenu }: { onde?: RefObject<number | undefined> }) {
  const ref = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const marca = ref.current;
    if (!marca) return;
    const desvio = (onde.current ?? NaN) - marca.getBoundingClientRect().top;
    const parada = !desvio || window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const animacao = parada ? undefined : marca.animate([{ transform: `translateY(${desvio}px)` }, { transform: 'none' }], { duration: 200, easing: 'ease-out' });
    return () => {
      onde.current = marca.getBoundingClientRect().top; // no meio do caminho, se ainda desliza
      animacao?.cancel();
    };
  }, [onde]);
  return <span ref={ref} className={c.selecao} data-marca="" />;
}
