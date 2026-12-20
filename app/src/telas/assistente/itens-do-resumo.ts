// Os textos do Resumo, montados da prévia e do rascunho (nada é calculado aqui além da frase).
import type { Conteudo, Previa_Serialize, Rascunho_Serialize } from '../../bindings';
import { rotuloCurto, textoDaHora } from './formato-data';

/** O id da matéria da célula, se ela é de uma matéria. */
export const idDaMateria = (c: Conteudo): number | undefined => (typeof c === 'object' && 'Materia' in c ? c.Materia : undefined);

export const lista = (itens: string[]) => (itens.length <= 1 ? (itens[0] ?? '') : `${itens.slice(0, -1).join(', ')} e ${itens.at(-1)}`);
const DIAS = ['seg', 'ter', 'qua', 'qui', 'sex', 'sáb', 'dom'];

export function resumoDaSemana(previa: Previa_Serialize, blocos: Rascunho_Serialize['blocos']): string {
  const porBloco = blocos.map((b, i) => {
    const nomes: string[] = [];
    for (const c of previa.semana) {
      const id = idDaMateria(c.conteudo);
      if (c.bloco !== i || id === undefined) continue;
      const nome = previa.materias[id - 1]?.nome;
      if (nome && !nomes.includes(nome)) nomes.push(nome);
    }
    return nomes.length > 0 ? `${b.nome}: ${lista(nomes)}` : undefined;
  });
  const extras = [previa.semana.some((c) => c.conteudo === 'Revisao') && 'revisão', previa.semana.some((c) => c.conteudo === 'Simulado') && 'simulado'].filter((x): x is string => x !== false);
  return [...porBloco.filter((x): x is string => x !== undefined), ...(extras.length > 0 ? [`com ${lista(extras)}`] : [])].join('; ');
}

export function resumoDasFases(previa: Previa_Serialize): string {
  if (previa.fases.length === 0) return 'ainda sem datas válidas';
  return lista(previa.fases.map((f) => (f.tipo === 'SoSimulados' ? `${f.nome} (só simulados, desde ${rotuloCurto(f.inicio)})` : f.nome)));
}

/** "seg a sáb" se os dias são seguidos, senão a lista. */
export function rotuloDias(dias: number[]): string {
  const d = [...dias].sort((a, b) => a - b);
  if (d.length === 0) return 'nenhum dia';
  const seguidos = d.length >= 3 && d.every((x, i) => i === 0 || x === d[i - 1] + 1);
  return seguidos ? `${DIAS[d[0] - 1]} a ${DIAS[d[d.length - 1] - 1]}` : lista(d.map((x) => DIAS[x - 1]));
}

export const horas = (min: number) => `${String(min / 60).replace('.', ',')} h`;

export function resumoDosBlocos(r: Pick<Rascunho_Serialize, 'blocos' | 'dias_ativos' | 'tempo_livre_minutos_semana'>): string {
  const partes = [...r.blocos.map((b) => `${b.nome} ${textoDaHora(b.inicio)}–${textoDaHora(b.fim)}`), rotuloDias(r.dias_ativos)];
  if (r.tempo_livre_minutos_semana > 0) partes.push(`${horas(r.tempo_livre_minutos_semana)} livres por semana`);
  return partes.join(' · ');
}
