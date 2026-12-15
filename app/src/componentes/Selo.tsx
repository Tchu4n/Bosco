import { ThemeIcon } from '@mantine/core';
import type { Icon } from '@phosphor-icons/react';

import c from './Selo.module.css';

/** Selo não clicável: o ícone num círculo com contorno (HANDOFF: selo → ThemeIcon). */
export function Selo({ Icone, cor, tamanho = 26 }: { Icone: Icon; cor: string; tamanho?: number }) {
  return (
    <ThemeIcon
      className={c.selo}
      radius="xl"
      vars={() => ({ root: { '--ti-size': `${tamanho}px`, '--ti-bg': cor, '--ti-color': 'var(--contorno)', '--ti-bd': '0 solid transparent' } })}
    >
      <Icone size={Math.round(tamanho * 0.6)} />
    </ThemeIcon>
  );
}
