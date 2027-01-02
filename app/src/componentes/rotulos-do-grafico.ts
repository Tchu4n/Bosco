// Os textos do gráfico de Simulados e o lugar dos nomes no fim das linhas.
import type { Ponto } from '../bindings';
import { nomeDaLinha } from '../telas/simulados-do-banco';

export const nomeDoPonto = ({ prova, vez }: Ponto) => nomeDaLinha(prova, vez);

/** "ENEM 2011 Regular · Matemática: 20 de 25 (80%)". */
export const textoDoPonto = (ponto: Ponto, area: string) =>
  `${nomeDoPonto(ponto)} · ${area}: ${ponto.placar.certas} de ${ponto.placar.questoes} (${ponto.placar.por_cento}%)`;

/**
 * Afasta alturas até nenhum par ficar a menos de `minimo`, sem sair de 0 a `limite` nem trocar quem
 * está em cima. Devolve na ordem da entrada; se não cabem todas, divide a altura por igual.
 */
export function afastarRotulos(alturas: number[], minimo: number, limite: number): number[] {
  const folga = Math.min(minimo, limite / Math.max(alturas.length - 1, 1));
  const ordem = alturas.map((_, i) => i).sort((a, b) => alturas[a] - alturas[b]);
  const saida = [...alturas];
  // de cima para baixo empurra quem encosta no de antes; na volta, quem passou do limite
  ordem.forEach((i, n) => (saida[i] = Math.max(alturas[i], n === 0 ? 0 : saida[ordem[n - 1]] + folga)));
  for (let n = ordem.length - 1; n >= 0; n--) saida[ordem[n]] = Math.min(saida[ordem[n]], n === ordem.length - 1 ? limite : saida[ordem[n + 1]] - folga);
  return saida;
}
