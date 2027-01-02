import { Paper, Text } from '@mantine/core';
import { ArrowsClockwiseIcon, CalendarBlankIcon, CalendarXIcon, ExamIcon, PencilSimpleIcon, TimerIcon, type Icon } from '@phosphor-icons/react';
import type { DragEvent, ReactNode } from 'react';

import { TIPO_DO_DIA } from '../arrasto';
import type { Bloco, CelulaDaSemana, Conteudo, DiaDaSemana_Serialize, MateriaDaSemana, TipoDia } from '../bindings';
import { periodo, titulo } from '../telas/hoje-do-banco';
import type { MenuAberto } from '../telas/semana-do-banco';
import c from '../telas/Semana.module.css';
import b from './Bloco.module.css';
import { seloDoPeriodo } from './Bloco';
import { coresDaMateria, iconeDaMateria } from './materia';
import { MenuDaCelula } from './MenuDaCelula';
import { AlcaDoDia, MenuDoDia } from './MenuDoDia';
import { Selo } from './Selo';

const SEMANA = ['Dom', 'Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb'];
/** "Ter 12", a partir de AAAA-MM-DD. */
const etiqueta = (iso: string) => {
  const [ano, mes, dia] = iso.split('-').map(Number);
  return `${SEMANA[new Date(ano, mes - 1, dia).getDay()]} ${dia}`;
};

type Marca = { nome: string; Icone: Icon; fundo: string; texto: string };
const REVISAO: Marca = { nome: 'Revisão', Icone: ArrowsClockwiseIcon, fundo: 'var(--ligado)', texto: 'var(--contorno)' };
const SIMULADO: Marca = { nome: 'Simulado', Icone: ExamIcon, fundo: 'var(--ligado)', texto: 'var(--contorno)' };
const LIVRE: Marca = { nome: 'Livre', Icone: CalendarXIcon, fundo: 'var(--ligado)', texto: 'var(--contorno)' };
const daMateria = (nome: string, icone: string, cor: string): Marca => {
  const { fundo, texto } = coresDaMateria(cor);
  return { nome, Icone: iconeDaMateria(icone), fundo, texto };
};
const atividade = (nome: string): Marca => ({ nome, Icone: TimerIcon, fundo: 'var(--contorno)', texto: 'var(--texto-invertido)' });

type Cartao = { chave: string; marca: Marca; assunto?: string; tracejado?: boolean };

/** O que a célula mostra: um cartão por tarefa; sem tarefa, a Revisão, o Simulado ou a atividade fixa.
 *  Tempo livre e matéria sem assunto não têm cartão. */
function cartoesDa(celula: CelulaDaSemana): Cartao[] {
  if (celula.tarefas.length > 0)
    return celula.tarefas.map((t) => ({ chave: `${t.tarefa.assunto}-${t.tarefa.parte}`, marca: daMateria(t.materia, t.materia_icone, t.materia_cor), assunto: t.nome }));
  const conteudo = celula.conteudo;
  if (conteudo === 'Revisao') return [{ chave: 'revisao', marca: REVISAO, assunto: 'Revisão livre', tracejado: true }];
  if (conteudo === 'Simulado') return [{ chave: 'simulado', marca: SIMULADO }];
  if (typeof conteudo === 'object' && conteudo.AtividadeFixa !== undefined) return [{ chave: 'fixa', marca: atividade(conteudo.AtividadeFixa), assunto: conteudo.AtividadeFixa }];
  return [];
}

/** O conteúdo escolhido, enquanto a janela está aberta: sem assunto, porque a tela não calcula prévia. */
function cartaoEscolhido(conteudo: Conteudo, materias: MateriaDaSemana[]): Cartao {
  const chave = 'escolhido';
  if (conteudo === 'Revisao') return { chave, marca: REVISAO, tracejado: true };
  if (conteudo === 'Simulado') return { chave, marca: SIMULADO };
  if (conteudo === 'Livre') return { chave, marca: LIVRE };
  if (conteudo.AtividadeFixa !== undefined) return { chave, marca: atividade(conteudo.AtividadeFixa) };
  const m = materias.find((x) => x.id === conteudo.Materia);
  return { chave, marca: daMateria(m?.nome ?? '', m?.icone ?? '', m?.cor ?? '') };
}

/** O cartão: a marca da matéria (ícone e cor, nunca só a cor), o nome cortado com "…", o lápis (janela aberta), o selo do bloco e o assunto. */
function cartao({ chave, marca, assunto, tracejado }: Cartao, bloco: Bloco | undefined, lapis = false): ReactNode {
  return (
    <div key={chave} className={c.cartao} data-cartao data-tracejado={tracejado || undefined}>
      <div className={c.cartaoTopo}>
        <span className={c.marca} style={{ background: marca.fundo, color: marca.texto }}>
          <marca.Icone size={10} weight="bold" />
        </span>
        <Text className={c.materia} truncate="end" title={marca.nome}>
          {marca.nome}
        </Text>
        {lapis && <PencilSimpleIcon size={14} className={c.lapis} aria-hidden />}
        {bloco && (
          // o selo do bloco vem do horário de início, como no Hoje; o nome vai para o leitor de tela
          <span className={c.seloDoBloco} role="img" aria-label={bloco.nome} title={bloco.nome}>
            <Selo {...seloDoPeriodo[periodo(bloco.inicio)]} tamanho={16} />
          </span>
        )}
      </div>
      {assunto && (
        <Text className={c.assunto} lineClamp={2}>
          {assunto}
        </Text>
      )}
    </div>
  );
}

/** O que a tela faz com as células e os dias: o menu aberto, a janela aberta e as escolhas. */
export type AcoesDaSemana = {
  menu?: MenuAberto;
  /** `dia:bloco` da célula (ou `dia:troca` da alça) com "Aplicar a troca" aberta. */
  editando?: string;
  /** Os dois dias com "Aplicar a troca" aberta. */
  trocando?: { a: string; b: string };
  /** O que ela mostra enquanto a janela está aberta; sem isto (a cena de exemplo), o que já tem. */
  escolhido?: Conteudo;
  aoAbrir: (dia: string, bloco: number) => void;
  aoFechar: () => void;
  aoEscolher: (conteudo: Conteudo) => void;
  /** As portas do menu para a Configuração: "+" (matéria) e "+ atividade fixa". */
  aoNovaMateria: () => void;
  /** `bloco`: a posição na Grade da Configuração. */
  aoNovaAtividade: (dia: string, bloco: number) => void;
  /** Clicar no nome do dia (o tipo dele) ou na alça (trocar com outro dia). */
  aoAbrirDoDia: (dia: string, doDia: 'tipo' | 'troca') => void;
  aoEscolherTipo: (tipo: TipoDia) => void;
  aoTrocar: (a: string, b: string) => void;
  /** O dia com "Estudar neste dia" aberta. */
  estudando?: string;
  aoEstudar: (dia: string) => void;
};

type Props = {
  dia: DiaDaSemana_Serialize;
  /** As matérias e as atividades fixas que o menu da célula oferece (D6). */
  materias?: MateriaDaSemana[];
  atividades?: string[];
  /** Os dias trocáveis da semana (o núcleo diz), entre eles este. */
  trocaveis?: string[];
  /** A edição das células e do dia; sem ela, nada é clicável. */
  edicao?: AcoesDaSemana;
};

/** Um dia da Semana: a coluna com a etiqueta e um cartão por tarefa, ou a coluna do dia especial. Só mostra. */
export function DiaDaSemana({ dia, materias = [], atividades = [], trocaveis = [], edicao }: Props) {
  // o dia especial fica por cima de tudo (R1); depois a reta final; depois o dia fora dos dias de estudo
  // o dia livre com tarefa é uma coluna comum: cada uma no seu bloco, sem o "Livre"
  const livre = !dia.de_estudo && dia.celulas.every((x) => x.tarefas.length === 0);
  const especial: [string, Icon | undefined] | undefined =
    dia.tipo === 'Folga' ? ['Folga', CalendarXIcon] : dia.tipo === 'Simulado' ? ['Simulado', ExamIcon] : dia.tipo === 'Revisao' ? [REVISAO.nome, REVISAO.Icone] : dia.reta_final ? ['Reta final · só simulados', ExamIcon] : livre ? ['Livre', undefined] : undefined;
  // no dia especial ficam só os blocos com feitas ou presas (D3)
  const celulas = especial ? dia.celulas.filter((x) => x.tarefas.length > 0) : dia.celulas;
  const Icone = especial?.[1];
  const doDia = edicao?.menu?.dia === dia.dia ? edicao.menu.doDia : undefined;
  const trocando = edicao?.trocando?.a === dia.dia || edicao?.trocando?.b === dia.dia;
  const outros = trocaveis.filter((d) => d !== dia.dia);
  // só o arrasto que sai de um dia, sobre um dia trocável
  const alvo = edicao &&
    dia.trocavel && {
      onDragOver: (e: DragEvent) => {
        if (!e.dataTransfer.types.includes(TIPO_DO_DIA)) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = 'move';
      },
      onDrop: (e: DragEvent) => {
        // o valor pode vir de outro programa: só um dia trocável desta semana vale
        const de = e.dataTransfer.getData(TIPO_DO_DIA);
        if (!outros.includes(de)) return;
        e.preventDefault();
        edicao.aoTrocar(de, dia.dia);
      },
    };
  // o dia inteiro se arrasta, pego por qualquer parte (a alça é só a dica e o caminho do teclado)
  const origem = edicao &&
    dia.trocavel &&
    outros.length > 0 && {
      draggable: true,
      onDragStart: (e: DragEvent<HTMLElement>) => {
        // o menu aberto fica fora da coluna, mas o React entrega aqui o arrasto que sai dele
        if (e.target !== e.currentTarget) return;
        const { left, top } = e.currentTarget.getBoundingClientRect();
        e.dataTransfer.setData(TIPO_DO_DIA, dia.dia);
        e.dataTransfer.effectAllowed = 'move';
        e.dataTransfer.setDragImage(e.currentTarget, e.clientX - left, e.clientY - top);
      },
    };
  const nome = (
    <>
      <Selo Icone={CalendarBlankIcon} cor={dia.hoje ? 'var(--selo-manha)' : 'var(--selo-calendario)'} />
      {etiqueta(dia.dia)}
    </>
  );
  const classeDoNome = `${b.etiqueta} ${c.etiqueta}`;
  return (
    <Paper
      component="section"
      aria-label={titulo(dia.dia)}
      className={[b.bloco, c.dia].join(' ')}
      data-agora={dia.hoje || undefined}
      data-passado={dia.passado || undefined}
      data-editando={trocando || undefined}
      aria-current={dia.hoje ? 'date' : undefined}
      {...alvo}
      {...origem}
    >
      {edicao && dia.muda_tipo ? (
        <MenuDoDia
          dia={dia.dia}
          tipo={dia.tipo}
          aberto={doDia === 'tipo'}
          className={classeDoNome}
          rotulo={etiqueta(dia.dia)}
          aoAbrir={() => edicao.aoAbrirDoDia(dia.dia, 'tipo')}
          aoFechar={edicao.aoFechar}
          aoEscolher={edicao.aoEscolherTipo}
          livre={!dia.de_estudo}
          podeRevisar={dia.pode_revisar}
          estudar={dia.estudar}
          editando={edicao.estudando === dia.dia}
          aoEstudar={() => edicao.aoEstudar(dia.dia)}
        >
          {nome}
        </MenuDoDia>
      ) : (
        <div className={classeDoNome}>{nome}</div>
      )}
      <div className={c.alca}>
        {trocando && <PencilSimpleIcon size={14} className={c.lapis} aria-hidden />}
        {edicao && dia.trocavel && outros.length > 0 && (
          <AlcaDoDia
            dia={dia.dia}
            outros={outros}
            aberto={doDia === 'troca'}
            editando={edicao.trocando?.a === dia.dia}
            aoAbrir={() => edicao.aoAbrirDoDia(dia.dia, 'troca')}
            aoFechar={edicao.aoFechar}
            aoTrocar={edicao.aoTrocar}
          />
        )}
      </div>
      {celulas.map((x) => {
        const chave = `${dia.dia}:${x.bloco}`;
        const naGrade = x.na_grade;
        const editando = edicao?.editando === chave;
        const escolhido = editando && edicao.escolhido !== undefined ? cartaoEscolhido(edicao.escolhido, materias) : undefined;
        const cartoes = (escolhido ? [escolhido] : cartoesDa(x)).map((k, i) => cartao(k, dia.blocos[x.bloco], editando && i === 0));
        // o passado e o bloco que já começou não são editáveis (o núcleo diz); a coluna especial não tem alvo
        if (!edicao || !x.editavel || especial)
          return (
            // o bloco pode começar com a janela aberta: ao fechar, o foco ainda cabe aqui (só por programa)
            <div key={x.bloco} className={`${c.celula} foco`} data-celula={edicao && chave} tabIndex={edicao && -1} data-editando={editando || undefined}>
              {cartoes}
            </div>
          );
        return (
          <MenuDaCelula
            key={x.bloco}
            dia={dia.dia}
            celula={x}
            bloco={dia.blocos[x.bloco]?.nome ?? ''}
            materias={materias}
            atividades={atividades}
            aberto={edicao.menu?.dia === dia.dia && edicao.menu.bloco === x.bloco}
            editando={editando}
            escolhido={escolhido?.marca.nome}
            aoAbrir={() => edicao.aoAbrir(dia.dia, x.bloco)}
            aoFechar={edicao.aoFechar}
            aoEscolher={edicao.aoEscolher}
            aoNovaMateria={edicao.aoNovaMateria}
            aoNovaAtividade={naGrade === null ? undefined : () => edicao.aoNovaAtividade(dia.dia, naGrade)}
          >
            {cartoes.length > 0 ? cartoes : null}
          </MenuDaCelula>
        );
      })}
      {especial &&
        (dia.tipo === 'Simulado' ? (
          <div className={c.simulado} data-simulado>
            <ExamIcon size={22} />
            <Text className={c.simuladoTitulo}>Simulado</Text>
          </div>
        ) : (
          <div className={c.tracejado} data-tracejado>
            {Icone && <Icone size={22} />}
            <Text className={c.livre}>{especial[0]}</Text>
          </div>
        ))}
    </Paper>
  );
}
