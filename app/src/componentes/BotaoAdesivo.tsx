import { Button, type ButtonProps } from '@mantine/core';
import type { Icon } from '@phosphor-icons/react';
import type { ComponentPropsWithoutRef, ReactNode, Ref } from 'react';

import a from './adesivo.module.css';
import c from './BotaoAdesivo.module.css';
import { Selo } from './Selo';

export type TipoBotao = 'ligado' | 'destaque' | 'normal' | 'aceitar' | 'cancelar' | 'perigo';

const fundo: Record<TipoBotao, string> = {
  ligado: 'var(--ligado)',
  destaque: 'var(--agora-etiqueta)',
  normal: 'var(--fundo-superficie)',
  aceitar: 'var(--botao-aceitar)',
  cancelar: 'var(--botao-cancelar)',
  perigo: 'var(--alerta-cor)',
};

type Props = Omit<ButtonProps, 'variant' | 'leftSection'> &
  Omit<ComponentPropsWithoutRef<'button'>, keyof ButtonProps> & {
    ref?: Ref<HTMLButtonElement>;
    tipo?: TipoBotao;
    /** O ícone vai num selo à esquerda; `selo` troca o selo inteiro (ícones coloridos). */
    Icone?: Icon;
    selo?: ReactNode;
    corSelo?: string;
    /** Diâmetro do selo do ícone (padrão 26; as telas do assistente usam 22). */
    tamanhoSelo?: number;
  };

/** Botão adesivo (DESIGN.md): Tipo × Estado; o estado vem do navegador (hover, :active, foco, disabled). */
export function BotaoAdesivo({ tipo = 'normal', Icone, selo, corSelo = 'var(--fundo-superficie)', tamanhoSelo, className, ...props }: Props) {
  const texto = tipo === 'perigo' ? 'var(--texto-invertido)' : 'var(--texto-primario)';
  return (
    <Button
      {...props}
      variant="adesivo"
      data-tipo={tipo}
      className={[a.adesivo, c.botao, className].filter(Boolean).join(' ')}
      classNames={{ section: c.selo }}
      leftSection={selo ?? (Icone ? <Selo Icone={Icone} cor={corSelo} tamanho={tamanhoSelo} /> : undefined)}
      vars={() => ({
        root: {
          '--button-bg': fundo[tipo],
          '--button-hover': fundo[tipo],
          '--button-color': texto,
          '--button-hover-color': texto,
          '--button-bd': '0 solid transparent',
          '--button-radius': '99px',
          '--button-height': '31px',
        },
      })}
    />
  );
}
