// Mudanças pequenas e puras do rascunho, para os passos chamarem. Nenhuma regra: o núcleo confere.
import type { Bloco, MateriaDoRascunho_Serialize as MateriaDoRascunho, Rascunho_Serialize } from '../../bindings';

type R = Rascunho_Serialize;

/** As cores e os ícones que a troca oferece (D3, D6): os do tema e da folha de componentes. A sugestão para matéria nova vem do núcleo. */
export const CORES_DE_MATERIA = ['materia/mat', 'materia/fis', 'materia/qui', 'materia/bio', 'materia/lin', 'materia/hum', 'materia/nat'];
export const ICONES_DE_MATERIA = ['sigma', 'atom', 'flask', 'dna', 'book-open-text', 'globe', 'leaf'];

const trocar = <T>(lista: T[], i: number, f: (x: T) => T) => lista.map((x, j) => (j === i ? f(x) : x));

export const acrescentarMateria = (r: R, m: Pick<MateriaDoRascunho, 'nome' | 'icone' | 'cor'>): R => ({ ...r, materias: [...r.materias, { ...m, marcada: true, modelo: null, assuntos: [] }] });
export const trocarMateria = (r: R, i: number, patch: Partial<MateriaDoRascunho>): R => ({ ...r, materias: trocar(r.materias, i, (m) => ({ ...m, ...patch })) });
export const acrescentarAssuntos = (r: R, i: number, nomes: string[]): R => trocarMateria(r, i, { assuntos: [...(r.materias[i]?.assuntos ?? []), ...nomes] });
export const limparAssuntos = (r: R, i: number): R => trocarMateria(r, i, { assuntos: [] });

export const alternarDia = (r: R, dia: number): R => ({ ...r, dias_ativos: (r.dias_ativos.includes(dia) ? r.dias_ativos.filter((d) => d !== dia) : [...r.dias_ativos, dia]).sort((a, b) => a - b) });

export const tirarBloco = (r: R, i: number): R => ({ ...r, blocos: r.blocos.filter((_, j) => j !== i) });
export const mudarBloco = (r: R, i: number, patch: Partial<Bloco>): R => ({ ...r, blocos: trocar(r.blocos, i, (b) => ({ ...b, ...patch })) });
export const acrescentarBloco = (r: R, b: Bloco): R => ({ ...r, blocos: [...r.blocos, b] });
