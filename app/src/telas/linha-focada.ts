import { useEffect, useRef } from 'react';

/** O foco de uma lista de linhas (D22 do plano 12), na página Pendências e no Hoje. Guarda a linha que o
 *  tinha e, quando `mostradas` muda e o que estava focado saiu da tela, chama `focar` com ela. Um clique
 *  fora de `dentro` a esquece: uma mudança de fora, depois, não rola a tela até ela. O menu da linha e o
 *  Desfazer do aviso não são sair dela. */
export function usarLinhaFocada<T>(dentro: string, mostradas: string, focar: (alvo: T) => void) {
  const focada = useRef<T>(undefined);
  useEffect(() => {
    const esquecer = (e: PointerEvent) => {
      if (!(e.target as Element).closest(`${dentro}, [role="menu"], [role="status"]`)) focada.current = undefined;
    };
    document.addEventListener('pointerdown', esquecer, true);
    return () => document.removeEventListener('pointerdown', esquecer, true);
  }, [dentro]);
  useEffect(() => {
    if (focada.current !== undefined && document.activeElement === document.body) focar(focada.current);
  }, [mostradas]);
  return focada;
}
