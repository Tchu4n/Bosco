import type { Situacao } from '../bindings';

/** Decide pela situação do dia, nunca pelo rascunho: um `rascunho.json` que sobrou depois do
 *  Começar não pode reabrir o assistente. */
export function mostraHojeVazio(situacao: Situacao): boolean {
  return situacao === 'SemPlano';
}

export type Tela = 'espera' | 'so-aviso' | 'hoje-vazio' | 'assistente' | 'hoje';

type Entrada = {
  /** `hoje` já respondeu uma vez. */
  carregado: boolean;
  erro?: string;
  situacao: Situacao;
  /** `rascunho()` já respondeu uma vez (certo ou com falha). */
  rascunhoLido: boolean;
  assistenteAberto: boolean;
};

/** Qual tela o app mostra. Antes da primeira leitura de `hoje` nada de convite para criar plano
 *  (o valor de partida é "sem plano"); um erro nessa leitura mostra só o aviso. O cartão do Hoje
 *  vazio espera a resposta de `rascunho()`, para não piscar "Usar modelo ENEM" antes de virar
 *  "Continuar configuração". */
export function escolherTela(e: Entrada): Tela {
  if (!e.carregado) return e.erro === undefined ? 'espera' : 'so-aviso';
  if (!mostraHojeVazio(e.situacao)) return 'hoje';
  if (e.assistenteAberto) return 'assistente';
  return e.rascunhoLido ? 'hoje-vazio' : 'espera';
}
