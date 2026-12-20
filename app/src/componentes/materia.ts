import { AtomIcon, BookOpenIcon, BookOpenTextIcon, DnaIcon, FlaskIcon, GlobeIcon, LeafIcon, SigmaIcon, type Icon } from '@phosphor-icons/react';

// Os ícones de matéria da folha de componentes (seção 2); o núcleo guarda só o nome.
const ICONES: Record<string, Icon> = {
  sigma: SigmaIcon,
  atom: AtomIcon,
  flask: FlaskIcon,
  dna: DnaIcon,
  'book-open-text': BookOpenTextIcon,
  globe: GlobeIcon,
  leaf: LeafIcon,
};

export const iconeDaMateria = (nome: string): Icon => ICONES[nome] ?? BookOpenIcon;

/** O token de cor da matéria (`materia/mat`) como variáveis do tema: fundo e texto (AA). */
export function coresDaMateria(token: string): { fundo: string; texto: string } {
  // matéria de banco antigo, sem token: cor neutra do tema em vez de `var(--materia-)`
  if (token === '') return { fundo: 'var(--ligado)', texto: 'var(--texto-primario)' };
  const nome = token.replace('materia/', '');
  return { fundo: `var(--materia-${nome})`, texto: `var(--materia-${nome}-texto)` };
}
