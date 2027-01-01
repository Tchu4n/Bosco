import type { ComponentProps } from 'react';

import a from './adesivo.module.css';
import c from './Chave.module.css';

type Props = Omit<ComponentProps<'button'>, 'children' | 'className'> & { rotulo: string; ligada: boolean };

/** Liga e desliga. A palavra ao lado diz o estado: a cor e o lado da bolinha nunca são a única pista. */
export function Chave({ rotulo, ligada, ...resto }: Props) {
  return (
    <button type="button" role="switch" aria-label={rotulo} aria-checked={ligada} className={`${c.chave} ${a.adesivo} foco`} {...resto}>
      <span className={c.trilho} aria-hidden />
      <span aria-hidden>{ligada ? 'Ligada' : 'Desligada'}</span>
    </button>
  );
}
