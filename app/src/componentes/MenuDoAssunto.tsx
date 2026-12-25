import { Menu } from '@mantine/core';
import { useLayoutEffect, type RefCallback } from 'react';

import type { AssuntoId, Lugar } from '../bindings';
import c from '../telas/Configuracao.module.css';
import { lugarEm } from './reordenar';

/** Diz ao Menu qual alça é o alvo dele: o `Menu.Target` só aceita um filho fixo, e a alça muda. */
function Alvo({ alca, ref }: { alca: HTMLElement | null; ref?: RefCallback<HTMLElement> }) {
  useLayoutEffect(() => {
    ref?.(alca);
  }, [alca, ref]);
  return null;
}

type Props = {
  /** Sem ele (nenhuma alça usada ainda), o menu fica fechado. */
  assunto?: AssuntoId;
  nome: string;
  /** Os abertos da fila, na ordem, entre eles este. */
  abertos: AssuntoId[];
  alca: HTMLElement | null;
  aberto: boolean;
  aoFechar: () => void;
  aoMover: (assunto: AssuntoId, lugar: Lugar) => void;
};

/** O menu da alça ⠿ da fila, para o teclado e o leitor de tela. É um só para a fila toda: um por linha
 *  (até 155) travava a tela ao abrir e a cada releitura. */
export function MenuDoAssunto({ assunto = -1, nome, abertos, alca, aberto, aoFechar, aoMover }: Props) {
  const i = abertos.indexOf(assunto);
  const primeiro = i === 0;
  const ultimo = i === abertos.length - 1;
  const opcoes: [string, boolean, () => Lugar | undefined][] = [
    ['Uma acima', primeiro, () => lugarEm(abertos, assunto, i - 1)],
    ['Uma abaixo', ultimo, () => lugarEm(abertos, assunto, i + 2)],
    ['Para o começo', primeiro, () => 'Comeco'],
    ['Para o fim', ultimo, () => 'Fim'],
  ];
  return (
    <Menu opened={aberto} onChange={(o) => !o && aoFechar()} position="bottom-start" classNames={{ dropdown: c.menu, item: c.menuItem }}>
      <Menu.Target>
        <Alvo alca={alca} />
      </Menu.Target>
      <Menu.Dropdown aria-labelledby={undefined} aria-label={`Mover ${nome}`}>
        {opcoes.map(([texto, desabilitada, lugar]) => (
          <Menu.Item
            key={texto}
            disabled={desabilitada}
            onClick={() => {
              const l = lugar();
              if (l) aoMover(assunto, l);
            }}
          >
            {texto}
          </Menu.Item>
        ))}
      </Menu.Dropdown>
    </Menu>
  );
}
