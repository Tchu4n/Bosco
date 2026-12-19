// Mudanças pequenas e puras do rascunho, para os passos chamarem. Nenhuma regra: o núcleo confere.
import type { Bloco, MateriaDoRascunho, Rascunho_Serialize } from '../../bindings';
import { dataDeSemanasAntes } from './datas';

type R = Rascunho_Serialize;

/** As cores e os ícones que a troca oferece (D3, D6): as matérias do tema e os da folha de componentes. */
export const CORES_DE_MATERIA = ['materia/mat', 'materia/fis', 'materia/qui', 'materia/bio', 'materia/lin', 'materia/hum', 'materia/nat'];
export const ICONES_DE_MATERIA = ['sigma', 'atom', 'flask', 'dna', 'book-open-text', 'globe', 'leaf'];

/** A cor e o ícone sugeridos para a próxima matéria, pela posição. */
export function sugerirMateria(r: R): { icone: string; cor: string } {
  const i = r.materias.length;
  return { icone: ICONES_DE_MATERIA[i % ICONES_DE_MATERIA.length], cor: CORES_DE_MATERIA[i % CORES_DE_MATERIA.length] };
}

const trocar = <T>(lista: T[], i: number, f: (x: T) => T) => lista.map((x, j) => (j === i ? f(x) : x));

export const acrescentarMateria = (r: R, m: Pick<MateriaDoRascunho, 'nome' | 'icone' | 'cor'>): R => ({ ...r, materias: [...r.materias, { ...m, marcada: true, assuntos: [] }] });
export const trocarMateria = (r: R, i: number, patch: Partial<MateriaDoRascunho>): R => ({ ...r, materias: trocar(r.materias, i, (m) => ({ ...m, ...patch })) });
export const acrescentarAssuntos = (r: R, i: number, nomes: string[]): R => trocarMateria(r, i, { assuntos: [...(r.materias[i]?.assuntos ?? []), ...nomes] });
export const limparAssuntos = (r: R, i: number): R => trocarMateria(r, i, { assuntos: [] });

export const alternarDia = (r: R, dia: number): R => ({ ...r, dias_ativos: (r.dias_ativos.includes(dia) ? r.dias_ativos.filter((d) => d !== dia) : [...r.dias_ativos, dia]).sort((a, b) => a - b) });

const dois = (n: number) => String(n).padStart(2, '0');
/** O bloco novo começa onde o último termina e dura 1 h (ou até 23:59). */
export function blocoNovo(r: R): R {
  const ultimo = r.blocos.at(-1);
  const inicio = ultimo?.fim ?? '08:00:00';
  const hora = Number(inicio.slice(0, 2));
  const fim = hora >= 23 ? '23:59:00' : `${dois(hora + 1)}${inicio.slice(2)}`;
  return { ...r, blocos: [...r.blocos, { nome: `Bloco ${r.blocos.length + 1}`, inicio, fim }] };
}
export const tirarBloco = (r: R, i: number): R => ({ ...r, blocos: r.blocos.filter((_, j) => j !== i) });
export const mudarBloco = (r: R, i: number, patch: Partial<Bloco>): R => ({ ...r, blocos: trocar(r.blocos, i, (b) => ({ ...b, ...patch })) });

/** Troca o tipo da reta final; a Personalizada abre 9 semanas antes da data limite (ou no início, sem data limite). */
export function trocarReta(r: R, tipo: 'Sem' | 'Padrao' | 'Personalizada'): R {
  if (tipo !== 'Personalizada') return { ...r, reta_final: tipo };
  return { ...r, reta_final: { Personalizada: r.limite ? dataDeSemanasAntes(r.limite, 9) : r.inicio } };
}
