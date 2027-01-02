/** O tempo digitado, em minutos: "5h12", "5:12", "45 min" ou o número sozinho. `null` é vazio; `undefined`,
 *  o que não vale (o limite é o do núcleo, de 1 minuto a 24 horas). */
export function lerTempo(texto: string): number | null | undefined {
  const t = texto.trim();
  if (t === '') return null;
  const m = /^(?:(\d+)(?:\s*h\s*(\d{1,2})?|:(\d{2}))|(\d+)(?:\s*min)?)$/i.exec(t);
  if (!m) return undefined;
  const [, horas, depoisDoH, depoisDosPontos, sozinho] = m;
  const resto = Number(depoisDoH ?? depoisDosPontos ?? 0);
  const minutos = sozinho === undefined ? Number(horas) * 60 + resto : Number(sozinho);
  return resto < 60 && minutos >= 1 && minutos <= 1440 ? minutos : undefined;
}
