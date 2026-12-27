import { Popover, Text } from '@mantine/core';
import { ArrowsClockwiseIcon, CalendarXIcon, ExamIcon, PlusIcon, TimerIcon, type Icon } from '@phosphor-icons/react';
import type { KeyboardEvent, ReactNode } from 'react';

import type { CelulaDaSemana, Conteudo, MateriaDaSemana } from '../bindings';
import { titulo } from '../telas/hoje-do-banco';
import c from '../telas/Semana.module.css';
import a from './adesivo.module.css';
import { PilulaMateria } from './PilulaMateria';

type Props = {
  /** O dia (AAAA-MM-DD; na grade, o da semana) e a célula; quem chama já conferiu se o núcleo deixa mudar. */
  dia: string;
  celula: Pick<CelulaDaSemana, 'bloco' | 'conteudo' | 'tarefas'>;
  /** O nome do bloco, como a pessoa escreveu. */
  bloco: string;
  /** As matérias do plano e as atividades fixas da semana (D6). */
  materias: MateriaDaSemana[];
  atividades: string[];
  aberto: boolean;
  /** A janela "Aplicar a troca" está aberta para esta célula: o contorno grosso e o lápis. */
  editando: boolean;
  /** O nome do conteúdo escolhido, que a célula mostra enquanto a janela está aberta. */
  escolhido?: string;
  aoAbrir: () => void;
  aoFechar: () => void;
  aoEscolher: (conteudo: Conteudo) => void;
  /** "+" (matéria) e "+ atividade fixa": na Semana, levam à Configuração. */
  aoNovaMateria: () => void;
  /** Sem ela, o bloco não está mais na Grade da Configuração. */
  aoNovaAtividade?: () => void;
  /** Os cartões da célula; sem eles (`null`), o alvo do bloco vazio. */
  children: ReactNode;
  /** A Grade semanal da Configuração, que vale toda semana: o que muda do menu da Semana. */
  grade?: {
    cabeca: string;
    /** O nome falado do alvo, com o dia e o bloco. */
    rotulo: string;
    classe: string;
    /** Depois da escolha, no lugar das opções. */
    confirmacao?: ReactNode;
  };
};

/** O menu da célula (D6): um Popover logo abaixo da célula, como em "Configuração — grade, escolher célula". Só desenha. */
export function MenuDaCelula({ dia, celula, bloco, materias, atividades, aberto, editando, escolhido, aoAbrir, aoFechar, aoEscolher, aoNovaMateria, aoNovaAtividade, children, grade }: Props) {
  const atual = JSON.stringify(celula.conteudo);
  const k = celula.conteudo;
  const semTarefa = k === 'Revisao' ? 'Revisão livre' : k === 'Simulado' ? 'Simulado' : typeof k === 'object' && k.AtividadeFixa !== undefined ? k.AtividadeFixa : 'vazio';
  const nomes = celula.tarefas.length > 0 ? celula.tarefas.map((t) => `${t.materia}, ${t.nome}`).join('; ') : semTarefa;
  const cabeca = grade?.cabeca ?? `${titulo(dia).split(',')[0]} · ${bloco}`;
  const teclar = (e: KeyboardEvent) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    e.preventDefault();
    aoAbrir();
  };
  const item = (Icone: Icon, nome: string, dica: string, conteudo: Conteudo) => (
    <button key={nome} type="button" className={`${c.menuItem} ${a.adesivo} ${a.liso} foco`} aria-pressed={JSON.stringify(conteudo) === atual} onClick={() => aoEscolher(conteudo)}>
      <Icone size={16} />
      <span>
        <span className={c.menuItemNome}>{nome}</span>
        <span className={c.menuItemDica}>{dica}</span>
      </span>
    </button>
  );
  return (
    // sem espaço abaixo nem acima da célula, o menu desliza por cima dela (`crossAxis`) para caber na janela
    // a escolha abre a janela, que leva o foco; só o Esc e o clique fora devolvem o foco à célula
    <Popover opened={aberto} onChange={(o) => !o && aoFechar()} position="bottom-start" offset={8} width={300} middlewares={{ shift: { crossAxis: true } }} withArrow={false} closeOnEscape trapFocus returnFocus={!editando} classNames={{ dropdown: c.menu }}>
      <Popover.Target>
        <div
          role="button"
          tabIndex={0}
          className={grade ? `${grade.classe} foco` : `${c.celula} ${c.alvo} ${a.adesivo} ${a.rente} foco`}
          data-celula={`${dia}:${celula.bloco}`}
          data-vazio={children === null || undefined}
          data-aberta={aberto || undefined}
          data-editando={editando || undefined}
          aria-label={grade?.rotulo ?? `${bloco}: ${escolhido ?? nomes}`}
          onClick={aoAbrir}
          onKeyDown={teclar}
        >
          {children}
        </div>
      </Popover.Target>
      <Popover.Dropdown aria-label={cabeca}>
        {grade?.confirmacao ?? (
          <>
            <Text className={c.menuCabeca}>{cabeca}</Text>
            <Text className={c.menuRotulo}>Matéria</Text>
            <div className={c.menuPilulas}>
              {materias.map((m) => (
                <button key={m.id} type="button" className={`${c.menuPilula} ${a.adesivo} ${a.rente} ${a.vazado} foco`} aria-pressed={JSON.stringify({ Materia: m.id }) === atual} onClick={() => aoEscolher({ Materia: m.id })}>
                  <PilulaMateria nome={m.nome} icone={m.icone} cor={m.cor} />
                </button>
              ))}
              <button type="button" className={`${c.menuMais} ${a.adesivo} foco`} aria-label="+ matéria" onClick={aoNovaMateria}>
                <PlusIcon size={14} weight="bold" />
              </button>
            </div>
            <div className={c.menuLista}>
              {atividades.map((f) => item(TimerIcon, f, 'atividade fixa', { AtividadeFixa: f }))}
              {aoNovaAtividade && (
                <button type="button" className={`${c.menuItem} ${a.adesivo} ${a.liso} foco`} onClick={aoNovaAtividade}>
                  <PlusIcon size={16} />
                  <span className={c.menuItemNome}>+ atividade fixa</span>
                </button>
              )}
              {item(ArrowsClockwiseIcon, 'Revisão', 'bloco livre com sugestões', 'Revisao')}
              {item(ExamIcon, 'Simulado', 'só este bloco', 'Simulado')}
              {item(CalendarXIcon, 'Livre', 'sem nada neste bloco', 'Livre')}
            </div>
            <Text className={c.menuRodape}>{grade ? 'Vale toda semana. Para mudar só uma semana, use a tela Semana.' : 'Ao aplicar, você escolhe até quando vale.'}</Text>
          </>
        )}
      </Popover.Dropdown>
    </Popover>
  );
}
