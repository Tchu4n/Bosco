import type { Situacao } from '../bindings';
import type { ItemDoMenu } from './Casca';

/** Decide pela situação do dia, nunca pelo rascunho: um `rascunho.json` que sobrou depois do
 *  Começar não pode reabrir o assistente. */
export function mostraHojeVazio(situacao: Situacao): boolean {
  return situacao === 'SemPlano';
}

export type Tela = 'espera' | 'so-aviso' | 'hoje-vazio' | 'assistente' | 'hoje' | 'semana' | 'pendencias' | 'simulados' | 'configuracao';

type Entrada = {
  /** `hoje` já respondeu uma vez. */
  carregado: boolean;
  erro?: string;
  situacao: Situacao;
  /** `rascunho()` já respondeu uma vez (certo ou com falha). */
  rascunhoLido: boolean;
  assistenteAberto: boolean;
  /** O item do menu clicado por último (o App começa no Hoje). */
  aberta: ItemDoMenu;
};

/** Qual tela o app mostra. Antes da primeira leitura de `hoje` nada de convite para criar plano
 *  (o valor de partida é "sem plano"); um erro nessa leitura mostra só o aviso. O cartão do Hoje
 *  vazio espera a resposta de `rascunho()`, para não piscar "Usar modelo ENEM" antes de virar
 *  "Continuar configuração". */
export function escolherTela(e: Entrada): Tela {
  if (!e.carregado) return e.erro === undefined ? 'espera' : 'so-aviso';
  // sem plano, a Semana mostra o próprio estado vazio
  if (e.aberta === 'Calendário') return 'semana';
  // idem as Pendências
  if (e.aberta === 'Pendências') return 'pendencias';
  if (e.aberta === 'Simulados') return 'simulados';
  // sem plano, a Configuração mostra o mesmo convite do Hoje vazio
  if (!mostraHojeVazio(e.situacao)) return e.aberta === 'Configuração' ? 'configuracao' : 'hoje';
  if (e.assistenteAberto) return 'assistente';
  return e.rascunhoLido ? 'hoje-vazio' : 'espera';
}
