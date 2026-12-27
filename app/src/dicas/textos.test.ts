import { describe, expect, it } from 'vitest';

import { PAINEIS, PALAVRAS, partes } from './textos';

const citadas = (texto: string) => partes(texto).filter((p) => typeof p !== 'string');
const lido = (texto: string) => partes(texto).map((p) => (typeof p === 'string' ? p : p.escrita)).join('');

/** Só cita palavras que têm texto, e a marcação está inteira: malfeita não vira palavra, e sobraria uma chave. */
function conferirMarcas(texto: string) {
  for (const p of citadas(texto)) expect(Object.keys(PALAVRAS)).toContain(p.id);
  expect(citadas(texto)).toHaveLength(texto.split(/[{}]/).length >> 1);
}

describe('partes', () => {
  it('separa a palavra marcada do texto em volta', () => {
    expect(partes('Um {bloco:blocos} só')).toEqual(['Um ', { id: 'bloco', escrita: 'blocos' }, ' só']);
    expect(partes('Sem marca.')).toEqual(['Sem marca.']);
    expect(partes('{tempo-livre:tempo livre} e {fila:fila}')).toEqual([{ id: 'tempo-livre', escrita: 'tempo livre' }, ' e ', { id: 'fila', escrita: 'fila' }]);
  });
});

describe.each(Object.entries(PALAVRAS))('o texto de %s', (id, texto) => {
  it('só cita palavras que têm texto, e nunca ela mesma', () => {
    conferirMarcas(texto);
    expect(citadas(texto).map((p) => p.id)).not.toContain(id);
  });

  it('cabe em 160 letras, sem contar a marcação', () => {
    expect(lido(texto).length).toBeLessThanOrEqual(160);
  });
});

describe.each(Object.entries(PAINEIS))('o painel %s', (id, { itens, comMenu }) => {
  it('tem de dois a cinco itens', () => {
    expect(itens.length).toBeGreaterThanOrEqual(2);
    expect(itens.length).toBeLessThanOrEqual(5);
  });

  it('cabe em 120 letras por item, título mais texto, e só cita palavras que têm texto', () => {
    for (const [titulo, texto] of itens) {
      conferirMarcas(titulo);
      conferirMarcas(texto);
      expect(`${lido(titulo)} ${lido(texto)}`.length).toBeLessThanOrEqual(120);
    }
  });

  it('só fala no menu onde há menu: fora dos passos do assistente', () => {
    expect(comMenu).toBe(!id.startsWith('passo-'));
  });
});

/** Marcadas nas telas e janelas, fora do painel (tarefa 4). */
const NAS_TELAS = ['folga', 'simulado', 'grade', 'ritmo', 'tempo-livre', 'historico', 'alcance', 'ontem'];

it('toda palavra é alcançável: por um painel, pelas telas ou por outra palavra alcançável', () => {
  const marcadas = (textos: string[]) => textos.flatMap((t) => citadas(t).map((p) => p.id));
  const dosPaineis = marcadas(Object.values(PAINEIS).flatMap((p) => p.itens.flat()));
  // um Set percorrido enquanto cresce também visita o que entrou depois
  const achadas = new Set<string>([...NAS_TELAS, ...dosPaineis]);
  for (const id of achadas) for (const outra of marcadas([PALAVRAS[id as keyof typeof PALAVRAS]])) achadas.add(outra);
  expect([...achadas].sort()).toEqual(Object.keys(PALAVRAS).sort());
});
