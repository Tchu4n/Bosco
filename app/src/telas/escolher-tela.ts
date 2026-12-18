import type { Situacao } from '../bindings';

/** Decide pela situação do dia, nunca pelo rascunho: um `rascunho.json` que sobrou depois do
 *  Começar não pode reabrir o assistente. */
export function mostraHojeVazio(situacao: Situacao): boolean {
  return situacao === 'SemPlano';
}
