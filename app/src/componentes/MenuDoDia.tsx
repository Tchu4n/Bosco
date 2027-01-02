import { Menu, Popover, Text } from '@mantine/core';
import { ArrowsClockwiseIcon, CalendarPlusIcon, CalendarXIcon, CheckIcon, DotsSixVerticalIcon, ExamIcon, SunIcon, type Icon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import type { Estudar, TipoDia } from '../bindings';
import { titulo } from '../telas/hoje-do-banco';
import c from '../telas/Semana.module.css';
import a from './adesivo.module.css';

const TIPOS: [TipoDia, string, Icon][] = [
  ['Normal', 'Dia normal', SunIcon],
  ['Simulado', 'Simulado', ExamIcon],
  ['Folga', 'Folga', CalendarXIcon],
  ['Revisao', 'Dia de revisão', ArrowsClockwiseIcon],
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
  /** Fora dos dias de estudo: "Dia livre" no lugar de "Dia normal". */
  livre?: boolean;
  /** Se o dia abre em "Estudar neste dia" (o núcleo diz). */
  estudar?: Estudar;
  /** O dia não tem nada e pode virar dia de revisão, como o núcleo diz; o que já é mostra a opção sempre. */
  podeRevisar?: boolean;
  /** A janela "Estudar neste dia" está aberta: ela leva o foco, e a tela o devolve ao nome. */
  editando?: boolean;
  aoEstudar?: () => void;
  /** O texto que a etiqueta mostra ("Sáb 16"), que também abre o nome acessível. */
  rotulo: string;
  children: ReactNode;
};

/** O nome do dia, que abre o menu do tipo (D3): dia normal (ou livre), simulado, folga ou revisão. Escolher grava na
 *  hora. No dia livre que recebe estudo, o menu também abre "Estudar neste dia…". */
export function MenuDoDia({ dia, tipo, aberto, className, aoAbrir, aoFechar, aoEscolher, livre, podeRevisar, estudar = 'Nao', editando, aoEstudar, rotulo, children }: PropsDoTipo) {
  const nome = titulo(dia);
  const textoDe = (t: TipoDia, texto: string) => (livre && t === 'Normal' ? 'Dia livre' : texto);
  const atual = TIPOS.filter(([t]) => t === tipo).map(([t, texto]) => textoDe(t, texto))[0] ?? '';
  const acabou = estudar === 'JaAcabou';
  const porQue = `acabou-${dia}`;
  return (
    <Popover opened={aberto} onChange={(o) => !o && aoFechar()} position="bottom-start" offset={{ mainAxis: 31, crossAxis: -10 }} width={239} withArrow={false} closeOnEscape trapFocus returnFocus={!editando} classNames={{ dropdown: c.menuDoDia }}>
      <Popover.Target>
        <button type="button" data-celula={`${dia}:tipo`} className={`${className} ${c.nomeDoDia} ${a.adesivo} ${a.rente} foco`} aria-label={`${rotulo}: ${nome.toLowerCase()}, ${atual.toLowerCase()}`} onClick={aberto ? aoFechar : aoAbrir}>
          {children}
        </button>
      </Popover.Target>
      <Popover.Dropdown>
        <Text className={c.menuCabeca}>{nome}</Text>
        {TIPOS.filter(([t]) => t !== 'Revisao' || podeRevisar || tipo === 'Revisao').map(([t, texto, Icone]) => (
          <button key={t} type="button" className={`${c.tipoDoDia} ${a.adesivo} ${a.liso} foco`} aria-pressed={t === tipo} onClick={() => aoEscolher(t)}>
            <Icone size={16} />
            <span>{textoDe(t, texto)}</span>
            {t === tipo && <CheckIcon size={18} />}
          </button>
        ))}
        {estudar !== 'Nao' && (
          // apagado sem `disabled`: fica no Tab, e o motivo é lido com ele
          <button type="button" data-estudar className={`${c.tipoDoDia} ${a.adesivo} ${a.liso} foco`} aria-disabled={acabou || undefined} aria-describedby={acabou ? porQue : undefined} onClick={() => !acabou && aoEstudar?.()}>
            <CalendarPlusIcon size={16} />
            <span>Estudar neste dia…</span>
          </button>
        )}
        {acabou && (
          <Text className={c.menuDoDiaMotivo} id={porQue}>
            Os blocos de hoje já acabaram.
          </Text>
        )}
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

/** A alça ⠿ (D5): com o mouse, arrasta o dia, como o resto da coluna; pelo teclado e pelo leitor de tela, abre o menu dos outros dias. */
export function AlcaDoDia({ dia, outros, aberto, editando, aoAbrir, aoFechar, aoTrocar }: PropsDaAlca) {
  return (
    <Menu opened={aberto} onChange={(o) => (o ? aoAbrir() : aoFechar())} position="bottom-end" returnFocus={!editando} classNames={{ dropdown: c.menuDaTroca, item: c.menuDaTrocaItem }}>
      <Menu.Target>
        <button type="button" className={`${c.alcaBotao} ${a.adesivo} ${a.liso} foco`} data-celula={`${dia}:troca`} aria-label={`Trocar ${titulo(dia).toLowerCase()} com…`}>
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
