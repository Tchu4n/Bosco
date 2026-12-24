import { useLayoutEffect, useRef } from 'react';

import c from '../telas/Hoje.module.css';

// cada tela monta a sua casca: o lugar da marca que sai fica aqui para a que entra partir dele
let ondeEstava: number | undefined;

/** O fundo do item marcado no menu: ao trocar de página, desliza de onde estava até o item novo. */
export function MarcaDoItem() {
  const ref = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const marca = ref.current;
    if (!marca) return;
    const desvio = (ondeEstava ?? NaN) - marca.getBoundingClientRect().top;
    const parada = !desvio || window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const animacao = parada ? undefined : marca.animate([{ transform: `translateY(${desvio}px)` }, { transform: 'none' }], { duration: 200, easing: 'ease-out' });
    return () => {
      ondeEstava = marca.getBoundingClientRect().top; // no meio do caminho, se ainda desliza
      animacao?.cancel();
    };
  }, []);
  return <span ref={ref} className={c.selecao} data-marca="" />;
}
