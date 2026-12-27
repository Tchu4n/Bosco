import { Checkbox } from '@mantine/core';
import { CheckIcon } from '@phosphor-icons/react';

import caixa from '../telas/assistente/Assistente.module.css';
import a from './adesivo.module.css';
import c from './CaixaDeMarcar.module.css';

/** A caixinha com texto das preferências que ficam neste computador. */
export function CaixaDeMarcar({ rotulo, marcada, aoMarcar }: { rotulo: string; marcada: boolean; aoMarcar: (marcada: boolean) => void }) {
  return (
    <Checkbox
      label={rotulo}
      size="24px"
      checked={marcada}
      color="var(--ligado)"
      iconColor="var(--contorno)"
      icon={({ className }) => <CheckIcon className={className} weight="light" />}
      classNames={{ body: c.marcacao, inner: `${caixa.caixaInteira} ${a.adesivo} ${a.vazado}`, input: caixa.caixa, label: c.rotulo }}
      onChange={(e) => aoMarcar(e.currentTarget.checked)}
    />
  );
}
