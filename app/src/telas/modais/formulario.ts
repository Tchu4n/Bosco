import type { AssuntoId, LinhaDaFila, Lugar, MateriaId, TipoAssunto } from '../../bindings';

/** Uma matéria para escolher no modal (o assistente e o Hoje dão a lista). */
export type OpcaoMateria = { id: MateriaId; nome: string };

/** O que o Novo assunto devolve no modo rascunho (`aoSalvar`). */
export type AssuntoNovo = { materia: MateriaId; nome: string; tipo: TipoAssunto; blocos: number };

export const tiposDeAssunto: { valor: TipoAssunto; rotulo: string }[] = [
  { valor: 'Aula', rotulo: 'Aula' },
  { valor: 'Questoes', rotulo: 'Questões' },
  { valor: 'Leitura', rotulo: 'Leitura' },
  { valor: 'Projeto', rotulo: 'Projeto' },
];

// O comando recebe `u8`: um assunto tem de 1 a 255 blocos.
export const maxBlocos = 255;

export const blocosValidos = (n: number) => Number.isInteger(n) && n >= 1 && n <= maxBlocos;

/** Só a interface: o modal não deixa salvar nome vazio. O núcleo confere de novo ao gravar. */
export const podeSalvarNovo = (nome: string, blocos: number) => nome.trim() !== '' && blocosValidos(blocos);

/** Matéria da linha de onde a pessoa abriu; se ela não estiver na lista, a primeira. */
export function valoresIniciais(materias: OpcaoMateria[], materia: MateriaId): AssuntoNovo {
  const escolhida = materias.find((m) => m.id === materia) ?? materias[0];
  return { nome: '', materia: escolhida?.id ?? materia, tipo: 'Aula', blocos: 1 };
}

export const rotuloAssuntos = (n: number) => `${n} ${n === 1 ? 'assunto' : 'assuntos'}`;

/** Os que ainda têm o que fazer, na ordem da fila: só entre eles dá para escolher o lugar. */
const abertos = (linhas: LinhaDaFila[]) => linhas.filter((l) => typeof l.situacao === 'string' || !('Concluido' in l.situacao));

/** As opções de "Onde entra na fila"; `editando` não entra "depois" dele mesmo. */
export const opcoesDeLugar = (linhas: LinhaDaFila[], editando?: AssuntoId) => [
  { value: 'fim', label: 'No fim' },
  { value: 'comeco', label: 'No começo' },
  ...abertos(linhas)
    .filter((l) => l.assunto !== editando)
    .map((l) => ({ value: String(l.assunto), label: `Depois de ${l.nome}` })),
];

/** A opção que descreve onde o assunto está agora; `null` se ele não está entre os abertos. */
export function lugarAtual(linhas: LinhaDaFila[], assunto: AssuntoId): string | null {
  const a = abertos(linhas);
  const i = a.findIndex((l) => l.assunto === assunto);
  if (i < 0) return null;
  if (i === a.length - 1) return 'fim';
  return i === 0 ? 'comeco' : String(a[i - 1].assunto);
}

export const paraLugar = (valor: string): Lugar => (valor === 'fim' ? 'Fim' : valor === 'comeco' ? 'Comeco' : { DepoisDe: Number(valor) });
