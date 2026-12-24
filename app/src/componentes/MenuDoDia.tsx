import { Menu, Popover, Text } from '@mantine/core';
import { CalendarXIcon, CheckIcon, DotsSixVerticalIcon, ExamIcon, SunIcon, type Icon } from '@phosphor-icons/react';
import type { DragEvent, ReactNode } from 'react';

import { TIPO_DO_DIA } from '../arrasto';
import type { TipoDia } from '../bindings';
import { titulo } from '../telas/hoje-do-banco';
import c from '../telas/Semana.module.css';

const TIPOS: [TipoDia, string, Icon][] = [
  ['Normal', 'Dia normal', SunIcon],
  ['Simulado', 'Simulado', ExamIcon],
  ['Folga', 'Folga', CalendarXIcon],
];

type PropsDoTipo = {
  /** O dia (AAAA-MM-DD); o `muda_tipo` do núcleo já foi conferido por quem chama. */
  dia: string;
  tipo: TipoDia;
  aberto: boolean;
  /** A classe da etiqueta do dia. */
  className: string;
  aoAbrir: () => void;
  aoFechar: () => void;
  aoEscolher: (tipo: TipoDia) => void;
  /** O texto que a etiqueta mostra ("Sáb 16"), que também abre o nome acessível. */
  rotulo: string;
  children: ReactNode;
};

/** O nome do dia, que abre o menu do tipo (D3): dia normal, simulado ou folga. Escolher grava na hora. */
export function MenuDoDia({ dia, tipo, aberto, className, aoAbrir, aoFechar, aoEscolher, rotulo, children }: PropsDoTipo) {
  const nome = titulo(dia);
  const atual = TIPOS.find(([t]) => t === tipo)?.[1] ?? '';
  return (
    <Popover opened={aberto} onChange={(o) => !o && aoFechar()} position="bottom-start" offset={{ mainAxis: 31, crossAxis: -10 }} width={239} withArrow={false} closeOnEscape trapFocus returnFocus classNames={{ dropdown: c.menuDoDia }}>
      <Popover.Target>
        <button type="button" className={`${className} ${c.nomeDoDia} foco`} aria-label={`${rotulo}: ${nome.toLowerCase()}, ${atual.toLowerCase()}`} onClick={aberto ? aoFechar : aoAbrir}>
          {children}
        </button>
      </Popover.Target>
      <Popover.Dropdown>
        <Text className={c.menuCabeca}>{nome}</Text>
        {TIPOS.map(([t, texto, Icone]) => (
          <button key={t} type="button" className={`${c.tipoDoDia} foco`} aria-pressed={t === tipo} onClick={() => aoEscolher(t)}>
            <Icone size={16} />
            <span>{texto}</span>
            {t === tipo && <CheckIcon size={18} />}
          </button>
        ))}
        <Text className={c.menuDoDiaRodape}>O Bosco reorganiza as matérias sozinho.</Text>
      </Popover.Dropdown>
    </Popover>
  );
}

type PropsDaAlca = {
  /** O dia (AAAA-MM-DD) e os outros dias trocáveis da semana, como o núcleo diz. */
  dia: string;
  outros: string[];
  aberto: boolean;
  /** A janela "Aplicar a troca" está aberta: ela leva o foco, e a tela o devolve à alça. */
  editando: boolean;
  aoAbrir: () => void;
  aoFechar: () => void;
  aoTrocar: (a: string, b: string) => void;
};

/** A alça ⠿ (D5): com o mouse, arrasta o dia inteiro; pelo teclado e pelo leitor de tela, abre o menu dos outros dias. */
export function AlcaDoDia({ dia, outros, aberto, editando, aoAbrir, aoFechar, aoTrocar }: PropsDaAlca) {
  const arrastar = (e: DragEvent<HTMLButtonElement>) => {
    e.dataTransfer.setData(TIPO_DO_DIA, dia);
    e.dataTransfer.effectAllowed = 'move';
    const coluna = e.currentTarget.closest('section');
    if (coluna) e.dataTransfer.setDragImage(coluna, 130, 40);
  };
  return (
    <Menu opened={aberto} onChange={(o) => (o ? aoAbrir() : aoFechar())} position="bottom-end" returnFocus={!editando} classNames={{ dropdown: c.menuDaTroca, item: c.menuDaTrocaItem }}>
      <Menu.Target>
        <button type="button" className={`${c.alcaBotao} foco`} data-celula={`${dia}:troca`} draggable aria-label={`Trocar ${titulo(dia).toLowerCase()} com…`} onDragStart={arrastar}>
          <DotsSixVerticalIcon size={24} />
        </button>
      </Menu.Target>
      <Menu.Dropdown>
        <Menu.Label className={c.menuCabeca}>Trocar com</Menu.Label>
        {outros.map((o) => (
          <Menu.Item key={o} onClick={() => aoTrocar(dia, o)}>
            {titulo(o)}
          </Menu.Item>
        ))}
      </Menu.Dropdown>
    </Menu>
  );
}
