// Só apresentação: máscaras dos campos e textos de data. Quem decide se o plano vale é o núcleo.
const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
const MESES_POR_EXTENSO = ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'];
const SEMANA = ['Domingo', 'Segunda', 'Terça', 'Quarta', 'Quinta', 'Sexta', 'Sábado'];

const dois = (n: number) => String(n).padStart(2, '0');
const partes = (iso: string) => iso.split('-').map(Number) as [number, number, number];
const emDias = (iso: string) => {
  const [a, m, d] = partes(iso);
  return Date.UTC(a, m - 1, d) / 86_400_000;
};

/** Quantos dígitos tem cada parte e o que vai entre elas. */
export type Formato = { tamanhos: number[]; junta: string };
export const DATA: Formato = { tamanhos: [2, 2, 4], junta: ' / ' };
export const DIA_MES: Formato = { tamanhos: [2, 2], junta: ' / ' };
export const HORA: Formato = { tamanhos: [2, 2], junta: ':' };

const digitos = (t: string) => t.replace(/\D/g, '');
const separadores = (t: string, f: Formato) => t.split(f.junta.trim()).length - 1;

/** O que o campo mostra depois de uma edição, e onde fica o cursor. Cada parte muda sozinha: apagar o dia não puxa o
 *  mês para o lugar dele. A parte que se completa passa para a seguinte, já selecionada para escrever por cima.
 *  `novo` e `cursor` são os do campo logo após a tecla; `paraFrente`, se foi o Delete. */
export function editar(antes: string, novo: string, cursor: number, f: Formato, paraFrente = false): { texto: string; selecao: [number, number] } {
  const ultima = f.tamanhos.length - 1;
  const depois = novo.length - cursor;
  let i = 0;
  while (i < cursor && i < antes.length - depois && antes[i] === novo[i]) i++;
  const posto = novo.slice(i, cursor);
  // a barra apagada volta: é ela que separa as partes
  const faltam = separadores(antes.slice(i, Math.max(i, antes.length - depois)), f) - separadores(posto, f);
  const lidas = (novo.slice(0, cursor) + f.junta.repeat(Math.max(0, faltam)) + novo.slice(cursor)).split(f.junta.trim()).map(digitos);
  const partes = f.tamanhos.map((_, k) => lidas[k] ?? '');
  f.tamanhos.forEach((n, k) => {
    // o que não coube segue para a parte de depois, se ela está vazia
    if (k < ultima && partes[k + 1] === '') partes[k + 1] = partes[k].slice(n);
    partes[k] = partes[k].slice(0, n);
  });
  const texto = partes.slice(0, partes.findLastIndex((p) => p !== '') + 1).join(f.junta);

  if (texto === antes && novo.length < antes.length) {
    // só a barra foi apagada: o cursor passa para o outro lado dela
    const x = paraFrente ? i + antes.slice(i).search(/\d|$/) : antes.slice(0, i).replace(/\D+$/, '').length;
    return { texto, selecao: [x, x] };
  }
  const comeco = (k: number) => partes.slice(0, k).reduce((soma, p) => soma + p.length + f.junta.length, 0);
  const atras = novo.slice(0, cursor).split(f.junta.trim());
  let parte = Math.min(atras.length - 1, ultima);
  let dentro = digitos(atras[parte]).length;
  if (posto !== '' && parte < ultima && dentro >= f.tamanhos[parte] && lidas[parte + 1]) return { texto, selecao: [comeco(parte + 1), comeco(parte + 1) + partes[parte + 1].length] };
  while (parte < ultima && dentro > f.tamanhos[parte]) dentro -= f.tamanhos[parte++];
  const x = Math.min(comeco(parte) + Math.min(dentro, partes[parte].length), texto.length);
  return { texto, selecao: [x, x] };
}

/** A parte (dia, mês, ano, hora ou minuto) onde está o cursor. */
export function parteEm(texto: string, cursor: number, f: Formato): [number, number] {
  const partes = texto.split(f.junta);
  const k = Math.min(separadores(texto.slice(0, cursor), f), partes.length - 1);
  const comeco = partes.slice(0, k).reduce((soma, p) => soma + p.length + f.junta.length, 0);
  return [comeco, comeco + partes[k].length];
}

/** `DD / MM / AAAA` completo e que existe no calendário → `AAAA-MM-DD`. */
export function lerData(texto: string): string | undefined {
  const m = /^(\d{2}) \/ (\d{2}) \/ (\d{4})$/.exec(texto);
  if (!m) return undefined;
  const [dia, mes, ano] = [Number(m[1]), Number(m[2]), Number(m[3])];
  const d = new Date(Date.UTC(ano, mes - 1, dia));
  return d.getUTCFullYear() === ano && d.getUTCMonth() === mes - 1 && d.getUTCDate() === dia ? `${m[3]}-${m[2]}-${m[1]}` : undefined;
}

/** `DD / MM` completo, com mês de 1 a 12 e dia de 1 a 31; se o dia existe naquele mês, o núcleo diz. */
export function lerDiaMes(texto: string): { dia: number; mes: number } | undefined {
  const m = /^(\d{2}) \/ (\d{2})$/.exec(texto);
  if (!m) return undefined;
  const [dia, mes] = [Number(m[1]), Number(m[2])];
  return dia >= 1 && dia <= 31 && mes >= 1 && mes <= 12 ? { dia, mes } : undefined;
}

export const textoDaData = (iso: string | null | undefined) => (iso ? partes(iso).reverse().map((n, i) => (i === 2 ? String(n) : dois(n))).join(' / ') : '');
export const textoDiaMes = (a: { dia: number; mes: number } | null | undefined) => (a ? `${dois(a.dia)} / ${dois(a.mes)}` : '');
export const textoDaHora = (hora: string) => hora.slice(0, 5);

/** `HH:MM` completo e válido → `HH:MM:00`, como o núcleo guarda. */
export function lerHora(texto: string): string | undefined {
  const m = /^(\d{2}):(\d{2})$/.exec(texto);
  return m && Number(m[1]) <= 23 && Number(m[2]) <= 59 ? `${texto}:00` : undefined;
}

/** "4 jan"; com a data de `hoje`, "4 jan 2028" quando o ano é outro. */
export function rotuloCurto(iso: string, hoje?: string): string {
  const [a, m, d] = partes(iso);
  return `${d} ${MESES[m - 1]}${hoje && partes(hoje)[0] !== a ? ` ${a}` : ''}`;
}

/** "Segunda, 4 de janeiro". */
export function tituloDoDia(iso: string): string {
  const [a, m, d] = partes(iso);
  return `${SEMANA[new Date(Date.UTC(a, m - 1, d)).getUTCDay()]}, ${d} de ${MESES_POR_EXTENSO[m - 1]}`;
}

/** "4 de setembro" (o dia 1 é "1º"); com `comAno`, "4 de setembro de 2027". */
export function diaPorExtenso(iso: string, comAno: boolean): string {
  const [a, m, d] = partes(iso);
  return `${d === 1 ? '1º' : d} de ${MESES_POR_EXTENSO[m - 1]}${comAno ? ` de ${a}` : ''}`;
}

export const mesDoRotulo = (m: number) => MESES[m - 1];

/** Dias corridos entre duas datas. */
export const diasEntre = (de: string, ate: string) => emDias(ate) - emDias(de);
