import { Popover, Text, Tooltip } from "@mantine/core";
import {
  ArrowsClockwiseIcon,
  CalendarXIcon,
  ExamIcon,
  PlusIcon,
  TimerIcon,
  type Icon,
} from "@phosphor-icons/react";
import type { KeyboardEvent, ReactNode } from "react";

import type { CelulaDaSemana, Conteudo, MateriaDaSemana } from "../bindings";
import { titulo } from "../telas/hoje-do-banco";
import c from "../telas/Semana.module.css";
import { PilulaMateria } from "./PilulaMateria";

const EM_BREVE = "Chega com a Configuração";

type Props = {
  /** O dia (AAAA-MM-DD) e a célula; o `editavel` do núcleo já foi conferido por quem chama. */
  dia: string;
  celula: CelulaDaSemana;
  /** O nome do bloco, como a pessoa escreveu. */
  bloco: string;
  /** As matérias do plano e as atividades fixas da semana (D6). */
  materias: MateriaDaSemana[];
  atividades: string[];
  aberto: boolean;
  /** A janela "Aplicar a troca" está aberta para esta célula: o contorno grosso e o lápis. */
  editando: boolean;
  aoAbrir: () => void;
  aoFechar: () => void;
  aoEscolher: (conteudo: Conteudo) => void;
  /** Os cartões da célula; sem eles, o alvo do bloco vazio. */
  children: ReactNode;
};

/** O menu da célula (D6): um Popover logo abaixo da célula, como em "Configuração — grade, escolher célula". Só desenha. */
export function MenuDaCelula({
  dia,
  celula,
  bloco,
  materias,
  atividades,
  aberto,
  editando,
  aoAbrir,
  aoFechar,
  aoEscolher,
  children,
}: Props) {
  const atual = JSON.stringify(celula.conteudo);
  const k = celula.conteudo;
  const semTarefa =
    k === "Revisao"
      ? "Revisão livre"
      : k === "Simulado"
        ? "Simulado"
        : typeof k === "object" && k.AtividadeFixa !== undefined
          ? k.AtividadeFixa
          : "vazio";
  const nomes =
    celula.tarefas.length > 0
      ? celula.tarefas.map((t) => `${t.materia}, ${t.nome}`).join("; ")
      : semTarefa;
  const teclar = (e: KeyboardEvent) => {
    if (e.key !== "Enter" && e.key !== " ") return;
    e.preventDefault();
    aoAbrir();
  };
  const item = (
    Icone: Icon,
    nome: string,
    dica: string,
    conteudo: Conteudo,
  ) => (
    <button
      key={nome}
      type="button"
      className={`${c.menuItem} foco`}
      aria-pressed={JSON.stringify(conteudo) === atual}
      onClick={() => aoEscolher(conteudo)}
    >
      <Icone size={16} />
      <span>
        <span className={c.menuItemNome}>{nome}</span>
        <span className={c.menuItemDica}>{dica}</span>
      </span>
    </button>
  );
  return (
    // a escolha abre a janela, que leva o foco; só o Esc e o clique fora devolvem o foco à célula
    <Popover
      opened={aberto}
      onChange={(o) => !o && aoFechar()}
      position="bottom-start"
      offset={8}
      withArrow={false}
      closeOnEscape
      trapFocus
      returnFocus={!editando}
      classNames={{ dropdown: c.menu }}
    >
      <Popover.Target>
        <div
          role="button"
          tabIndex={0}
          className={`${c.celula} ${c.alvo} foco`}
          data-celula={`${dia}:${celula.bloco}`}
          data-vazio={children === null || undefined}
          data-aberta={aberto || undefined}
          data-editando={editando || undefined}
          aria-label={`${bloco}: ${nomes}`}
          onClick={aoAbrir}
          onKeyDown={teclar}
        >
          {children}
        </div>
      </Popover.Target>
      <Popover.Dropdown aria-label={`${titulo(dia).split(",")[0]} · ${bloco}`}>
        <Text
          className={c.menuCabeca}
        >{`${titulo(dia).split(",")[0]} · ${bloco}`}</Text>
        <Text className={c.menuRotulo}>Matéria</Text>
        <div className={c.menuPilulas}>
          {materias.map((m) => (
            <button
              key={m.id}
              type="button"
              className={`${c.menuPilula} foco`}
              aria-pressed={JSON.stringify({ Materia: m.id }) === atual}
              onClick={() => aoEscolher({ Materia: m.id })}
            >
              <PilulaMateria nome={m.nome} icone={m.icone} cor={m.cor} />
            </button>
          ))}
          <Tooltip
            label={EM_BREVE}
            events={{ hover: true, focus: true, touch: false }}
          >
            <button
              type="button"
              className={`${c.menuMais} foco`}
              aria-label="+ matéria"
              aria-disabled
              data-disabled
              onClick={() => undefined}
            >
              <PlusIcon size={14} weight="bold" />
            </button>
          </Tooltip>
        </div>
        <div className={c.menuLista}>
          {atividades.map((a) =>
            item(TimerIcon, a, "atividade fixa", { AtividadeFixa: a }),
          )}
          <Tooltip
            label={EM_BREVE}
            events={{ hover: true, focus: true, touch: false }}
          >
            <button
              type="button"
              className={`${c.menuItem} foco`}
              aria-disabled
              data-disabled
              onClick={() => undefined}
            >
              <PlusIcon size={16} />
              <span className={c.menuItemNome}>+ atividade fixa</span>
            </button>
          </Tooltip>
          {item(
            ArrowsClockwiseIcon,
            "Revisão",
            "bloco livre com sugestões",
            "Revisao",
          )}
          {item(ExamIcon, "Simulado", "só este bloco", "Simulado")}
          {item(CalendarXIcon, "Livre", "sem nada neste bloco", "Livre")}
        </div>
        <Text className={c.menuRodape}>
          Ao aplicar, você escolhe até quando vale.
        </Text>
      </Popover.Dropdown>
    </Popover>
  );
}
