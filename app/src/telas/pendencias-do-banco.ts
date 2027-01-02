// As frases de Pendências. Só formato: o cartão, o estado, a vez de cada linha e a volta na Revisão vêm do núcleo.
import { ArrowsClockwiseIcon, BellIcon, BookmarkSimpleIcon, BookOpenIcon, CalendarBlankIcon, FileTextIcon, FlagIcon, PencilSimpleIcon, PenNibIcon, StarIcon, WarningIcon, type Icon } from '@phosphor-icons/react';

import type { CategoriaDaLista, LinhaDePendencia_Serialize as Linha, Pendencias_Serialize, Repeticao, Sino, VoltaNaRevisao } from '../bindings';
import { diaComMes, diaMarcado } from './frases-da-fila';

const quantos = (n: number, um: string, varios: string) => `${n} ${n === 1 ? um : varios}`;

/** "1 lembrete e 3 questões para hoje": o que o leitor de tela lê no sino, e o aviso ao abrir. */
export function fraseDoSino({ lembretes, questoes }: Pick<Sino, 'lembretes' | 'questoes'>): string {
  const partes = [lembretes > 0 && quantos(lembretes, 'lembrete', 'lembretes'), questoes > 0 && quantos(questoes, 'questão', 'questões')].filter(Boolean);
  return `${partes.join(' e ') || 'nada'} para hoje`;
}

export const questoesParaRefazer = (n: number) => `${quantos(n, 'questão', 'questões')} para refazer`;

/** "Semana 2 de 34", em Pendências e em Simulados; fora do plano não há. */
export const pilulaDaSemana = (semana: Pendencias_Serialize['semana'] | undefined): [string, Icon][] => (semana ? [[`Semana ${semana.numero} de ${semana.total}`, CalendarBlankIcon]] : []);

/** As pílulas do alto da página; fora do plano não há a da semana. */
export function pilulasDePendencias({ semana, abertas, para_hoje }: Pick<Pendencias_Serialize, 'semana' | 'abertas' | 'para_hoje'>): [string, Icon][] {
  return [...pilulaDaSemana(semana), [quantos(abertas, 'pendência', 'pendências'), BellIcon], [`${para_hoje} para hoje`, WarningIcon]];
}

/** Os oito de `modelos::ICONES_DE_CATEGORIA`, com o nome de cada um. */
export const ICONES: [string, Icon, string][] = [
  ['pencil-simple', PencilSimpleIcon, 'Lápis'],
  ['book-open', BookOpenIcon, 'Livro'],
  ['arrows-clockwise', ArrowsClockwiseIcon, 'Setas em círculo'],
  ['pen-nib', PenNibIcon, 'Caneta'],
  ['file-text', FileTextIcon, 'Folha'],
  ['star', StarIcon, 'Estrela'],
  ['bell', BellIcon, 'Sino'],
  ['flag', FlagIcon, 'Bandeira'],
];
export const iconeDaCategoria = (nome: string | undefined): Icon => ICONES.find(([n]) => n === nome)?.[1] ?? BellIcon;

export const categoriaDaLinha = ({ lembrete: { tipo } }: Linha, categorias: CategoriaDaLista[]) => (tipo === 'Questao' ? undefined : categorias.find((c) => c.id === tipo.Tarefa.categoria));

/** O ícone que abre os detalhes: no que venceu, o triângulo, para não depender só da cor. */
export function iconeDaLinha(linha: Linha, categorias: CategoriaDaLista[]): Icon {
  if (linha.estado === 'Venceu') return WarningIcon;
  return linha.lembrete.tipo === 'Questao' ? BookmarkSimpleIcon : iconeDaCategoria(categoriaDaLinha(linha, categorias)?.icone);
}

const TODA = ['todo domingo', 'toda segunda', 'toda terça', 'toda quarta', 'toda quinta', 'toda sexta', 'todo sábado'];
/** "toda sexta"; a data sem hora é lida como meia-noite UTC. */
const todaSemana = (iso: string) => TODA[new Date(iso).getUTCDay()];
const todoMes = (dia: number) => `todo dia ${dia} do mês`;
const maiuscula = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);

/** As opções de Repetir, com as frases da data do Prazo; `diaDoMes` é o da série mensal que não muda. */
export const opcoesDeRepetir = (prazo: string, diaDoMes = Number(prazo.slice(8))): { value: Repeticao; label: string }[] => [
  { value: 'Nao', label: 'Não repete' },
  { value: 'TodoDia', label: 'Todo dia' },
  { value: 'TodaSemana', label: maiuscula(todaSemana(prazo)) },
  { value: 'TodoMes', label: maiuscula(todoMes(diaDoMes)) },
];

/** O que a janela da questão diz sobre quando ela volta (D7 do plano 12). */
export const fraseDaVolta = (volta: VoltaNaRevisao | null, hoje: string) =>
  volta ? `Volta na Revisão: ${diaComMes(volta.dia, hoje)}, ${volta.bloco}.` : 'Fica em Pendências: não há bloco de Revisão daqui até o fim do plano.';

/** Os detalhes embaixo do texto, na ordem de D19; `hoje` é o dia da leitura. */
export function detalhesDaLinha(linha: Linha, categorias: CategoriaDaLista[], hoje: string): string {
  const { lembrete, vez, aberta_ha: dias } = linha;
  const idade = dias === 0 ? 'aberta hoje' : `aberta há ${quantos(dias, 'dia', 'dias')}`;
  // a errada de novo fica riscada como a refeita: os detalhes dizem qual foi
  if (lembrete.tipo === 'Questao') return ['Questão', lembrete.referencia, linha.estado === 'ErrouDeNovo' && 'errei de novo', idade].filter(Boolean).join(' · ');
  const { desde, repete } = lembrete.tipo.Tarefa;
  const prazo = vez === hoje ? 'vence hoje' : `${vez < hoje ? 'venceu' : 'até'} ${diaMarcado(vez, hoje)}`;
  const repeticao = {
    Nao: idade,
    TodoDia: 'todo dia',
    TodaSemana: todaSemana(desde),
    TodoMes: todoMes(Number(desde.slice(8))),
  }[repete];
  return [categoriaDaLinha(linha, categorias)?.nome, lembrete.referencia, prazo, repeticao].filter(Boolean).join(' · ');
}

/** O lembrete e a vez: o que marcar identifica. */
export const chaveDaLinha = ({ id, vez }: Pick<Linha, 'id' | 'vez'>) => `${id}|${vez}`;

/** As linhas do painel do sino: as abertas e as concluídas ali, no lugar até ele fechar. A que a leitura
 *  já não traz (a meia-noite passou, e há outra vez) fica como estava, riscada. */
export function linhasDoPainel(lidas: Linha[], concluidasAqui: Linha[]): Linha[] {
  const aqui = new Set(concluidasAqui.map(chaveDaLinha));
  const chaves = new Set(lidas.map(chaveDaLinha));
  return [
    ...lidas.filter((l) => l.estado === 'Aberta' || l.estado === 'Venceu' || aqui.has(chaveDaLinha(l))),
    ...concluidasAqui.filter((l) => !chaves.has(chaveDaLinha(l))).map((l) => ({ ...l, estado: 'Feita' as const })),
  ].sort((a, b) => a.vez.localeCompare(b.vez) || a.id - b.id);
}
