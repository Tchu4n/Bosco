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

it('o "?" de Pendências e a palavra Revisão são os da spec, palavra por palavra', () => {
  expect(PAINEIS.pendencias).toEqual({
    comMenu: true,
    itens: [
      ['Errou uma questão?', 'Clique em +\u00a0Lembrete e escolha Refazer questão. Ela volta na {revisao:Revisão}.'],
      ['Tem data para fazer?', 'Crie um lembrete. O sino avisa no dia.'],
      ['Repete toda semana?', 'Escolha em Repetir. Se você pular uma vez, ela não acumula.'],
      ['Terminou?', 'Clique no círculo. Errou a questão outra vez? Clique em Errei de novo.'],
      ['Passou da validade?', 'Fica em Encerrados, no fim da página.'],
    ],
  });
  expect(PALAVRAS.revisao).toBe('Voltar ao que já foi visto. O Bosco sugere assuntos no {bloco:bloco} da matéria. No de Revisão, vêm antes as questões que você errou.');
});

it('o "?" do Hoje troca o "Dia dourado" pela questão errada, e o do Calendário o ganha (spec de Pendências)', () => {
  const dourado = ['Dia dourado, no Mês:', 'você concluiu tudo naquele dia.'];
  expect(PAINEIS.hoje.itens).toHaveLength(5);
  expect(PAINEIS.hoje.itens[4]).toEqual(['Errou uma questão?', 'Clique no marcador da tarefa. Ela volta na {revisao:Revisão} da semana seguinte.']);
  expect(PAINEIS.hoje.itens).not.toContainEqual(dourado);
  expect(PAINEIS.calendario.itens).toHaveLength(5);
  expect(PAINEIS.calendario.itens[4]).toEqual(dourado);
});

it('o "?" do Hoje explica os três botões da revisão (plano 13)', () => {
  expect(PAINEIS.hoje.itens).toContainEqual(['Para revisar:', 'o círculo é revisei, Rever de novo traz na semana seguinte e ✕ dispensa desta vez.']);
});

/** Marcadas nas telas e janelas, fora do painel (tarefa 4). */
const NAS_TELAS = ['grade', 'ritmo', 'tempo-livre', 'historico', 'alcance', 'ontem'];

it('toda palavra é alcançável: por um painel, pelas telas ou por outra palavra alcançável', () => {
  const marcadas = (textos: string[]) => textos.flatMap((t) => citadas(t).map((p) => p.id));
  const dosPaineis = marcadas(Object.values(PAINEIS).flatMap((p) => p.itens.flat()));
  // um Set percorrido enquanto cresce também visita o que entrou depois
  const achadas = new Set<string>([...NAS_TELAS, ...dosPaineis]);
  for (const id of achadas) for (const outra of marcadas([PALAVRAS[id as keyof typeof PALAVRAS]])) achadas.add(outra);
  expect([...achadas].sort()).toEqual(Object.keys(PALAVRAS).sort());
});

it('o "?" de Simulados explica o que a spec pede, e a palavra simulado diz onde vão os acertos (plano 14)', () => {
  const dito = PAINEIS.simulados.itens.flat().join(' ');
  for (const assunto of ['Registrar simulado', 'mesmo nome', '2ª vez', 'gráfico', 'Dentro do tempo', 'passou do tempo', 'Rápida']) expect(dito).toContain(assunto);
  expect(PALAVRAS.simulado).toMatch(/^Um dia reservado para uma prova de treino\. .*Simulados\.$/);
});
