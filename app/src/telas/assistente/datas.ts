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
const deDias = (dias: number) => {
  const d = new Date(dias * 86_400_000);
  return `${d.getUTCFullYear()}-${dois(d.getUTCMonth() + 1)}-${dois(d.getUTCDate())}`;
};

/** A máscara `DD / MM / AAAA` (3 partes) ou `DD / MM` (2): fica só com os dígitos e põe as barras. */
export function mascara(texto: string, quantas: 2 | 3): string {
  const d = texto.replace(/\D/g, '').slice(0, quantas === 3 ? 8 : 4);
  return [d.slice(0, 2), d.slice(2, 4), d.slice(4)].filter((p) => p !== '').join(' / ');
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

/** A máscara `HH:MM`. */
export function mascaraHora(texto: string): string {
  const d = texto.replace(/\D/g, '').slice(0, 4);
  return d.length > 2 ? `${d.slice(0, 2)}:${d.slice(2)}` : d;
}

/** "4 jan". */
export function rotuloCurto(iso: string): string {
  const [, m, d] = partes(iso);
  return `${d} ${MESES[m - 1]}`;
}

/** "Segunda, 4 de janeiro". */
export function tituloDoDia(iso: string): string {
  const [a, m, d] = partes(iso);
  return `${SEMANA[new Date(Date.UTC(a, m - 1, d)).getUTCDay()]}, ${d} de ${MESES_POR_EXTENSO[m - 1]}`;
}

export const mesDoRotulo = (m: number) => MESES[m - 1];

/** O dia que fica `n` semanas antes de `limite`. */
export const dataDeSemanasAntes = (limite: string, n: number) => deDias(emDias(limite) - 7 * n);

/** Quantas semanas inteiras há de `comeca` até `limite`; `undefined` se não for um número exato. */
export function semanasAntes(limite: string, comeca: string): number | undefined {
  const dias = emDias(limite) - emDias(comeca);
  return dias > 0 && dias % 7 === 0 ? dias / 7 : undefined;
}

/** Quantos meses inteiros o plano tem (para o texto do cartão de IA). */
export function mesesDoPlano(inicio: string, limite: string | null): number {
  if (!limite) return 0;
  const [a1, m1, d1] = partes(inicio);
  const [a2, m2, d2] = partes(limite);
  return Math.max(0, (a2 - a1) * 12 + (m2 - m1) - (d2 < d1 ? 1 : 0));
}

/** Dias corridos entre duas datas. */
export const diasEntre = (de: string, ate: string) => emDias(ate) - emDias(de);
