// A lista curta de frases de domínio público do dia (o dono troca à vontade): a citação do Hoje e a
// janela "Dia completo!" usam a mesma, escolhida pelo dia.
export type Frase = { texto: string; autor: string };

export const frases: Frase[] = [
  { texto: 'Nada na vida deve ser temido, somente compreendido.', autor: 'Marie Curie' },
  { texto: 'Não é porque as coisas são difíceis que não ousamos; é porque não ousamos que elas são difíceis.', autor: 'Sêneca' },
  { texto: 'Não importa o quão devagar você vá, desde que não pare.', autor: 'Confúcio' },
  { texto: 'Uma jornada de mil milhas começa com um único passo.', autor: 'Lao Tsé' },
  { texto: 'A natureza está escrita em linguagem matemática.', autor: 'Galileu Galilei' },
];

/** A frase de um dia (AAAA-MM-DD): a mesma o dia todo, outra no dia seguinte. */
export function fraseDoDia(data: string): Frase {
  const [ano, mes, dia] = data.split('-').map(Number);
  const n = Math.floor(Date.UTC(ano, mes - 1, dia) / 86_400_000);
  return frases[((n % frases.length) + frases.length) % frases.length];
}
