// As frases de Simulados. Só formato: as linhas, os totais, as porcentagens e o resultado vêm do núcleo.
import { duracao } from './hoje-do-banco';

export const textoDoTempo = (minutos: number) => duracao(minutos);

/** "ENEM 2011 Regular · 2ª vez". */
export const nomeDaLinha = (prova: string, vez: number) => (vez > 1 ? `${prova} · ${vez}ª vez` : prova);
