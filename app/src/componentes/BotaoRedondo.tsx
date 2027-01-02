import { ActionIcon } from '@mantine/core';
import type { Icon } from '@phosphor-icons/react';
import type { ComponentPropsWithRef, MouseEvent } from 'react';

import c from '../telas/Hoje.module.css';
import a from './adesivo.module.css';

type PropsRedondo = Pick<ComponentPropsWithRef<'button'>, 'ref'> & { rotulo: string; Icone: Icon; cor?: string; tamanho?: number; icone?: number; aoClicar?: (e: MouseEvent) => void; desabilitado?: boolean };

export function BotaoRedondo({ rotulo, Icone, cor = 'var(--fundo-superficie)', tamanho = 34, icone = 20, aoClicar, desabilitado, ...resto }: PropsRedondo) {
  return (
    <ActionIcon
      {...resto} // o que o `Popover.Target` põe no botão que abre um painel
      // apagado, continua no teclado: com `disabled`, a seta que chega ao fim perderia o foco
      onClick={desabilitado ? undefined : aoClicar}
      data-disabled={desabilitado || undefined}
      aria-disabled={desabilitado || undefined}
      className={[a.adesivo, c.redondo].join(' ')}
      aria-label={rotulo}
      radius="xl"
      vars={() => ({
        root: {
          '--ai-size': `${tamanho}px`,
          '--ai-bg': cor,
          '--ai-hover': cor,
          '--ai-color': 'var(--contorno)',
          '--ai-hover-color': 'var(--contorno)',
          '--ai-bd': '0 solid transparent',
        },
      })}
    >
      <Icone size={icone} />
    </ActionIcon>
  );
}
