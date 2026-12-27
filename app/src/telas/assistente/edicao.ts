// Mudanças pequenas e puras do rascunho, para os passos chamarem. Nenhuma regra: o núcleo confere.
import type { Bloco, MateriaDoRascunho_Serialize as MateriaDoRascunho, Rascunho_Serialize } from '../../bindings';

type R = Rascunho_Serialize;

const trocar = <T>(lista: T[], i: number, f: (x: T) => T) => lista.map((x, j) => (j === i ? f(x) : x));

export const acrescentarMateria = (r: R, m: Pick<MateriaDoRascunho, 'nome' | 'icone' | 'cor'>): R => ({ ...r, materias: [...r.materias, { ...m, marcada: true, modelo: null, assuntos: [] }] });
export const trocarMateria = (r: R, i: number, patch: Partial<MateriaDoRascunho>): R => ({ ...r, materias: trocar(r.materias, i, (m) => ({ ...m, ...patch })) });
export const acrescentarAssuntos = (r: R, i: number, nomes: string[]): R => trocarMateria(r, i, { assuntos: [...(r.materias[i]?.assuntos ?? []), ...nomes] });
export const limparAssuntos = (r: R, i: number): R => trocarMateria(r, i, { assuntos: [] });

// os campos do dia servem também à Configuração: cada um traz o seu tipo, e o que o bloco tem a mais fica
type ComBlocos = { blocos: Bloco[] };

export const alternarDia = <V extends { dias_ativos: number[] }>(r: V, dia: number): V => ({ ...r, dias_ativos: (r.dias_ativos.includes(dia) ? r.dias_ativos.filter((d) => d !== dia) : [...r.dias_ativos, dia]).sort((a, b) => a - b) });

export const tirarBloco = <V extends ComBlocos>(r: V, i: number): V => ({ ...r, blocos: r.blocos.filter((_, j) => j !== i) });
export const mudarBloco = <V extends ComBlocos>(r: V, i: number, patch: Partial<Bloco>): V => ({ ...r, blocos: trocar(r.blocos, i, (b) => ({ ...b, ...patch })) });
export const dividirEm = <V extends ComBlocos>(r: V, i: number, partes: V['blocos']): V => ({ ...r, blocos: r.blocos.flatMap((b, j) => (j === i ? partes : [b])) });
export const acrescentarBloco = <V extends ComBlocos>(r: V, b: V['blocos'][number]): V => ({ ...r, blocos: [...r.blocos, b] });
