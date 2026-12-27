import { describe, expect, it } from 'vitest';

import { DATA, DIA_MES, editar, HORA, lerData, lerDiaMes, lerHora, parteEm, rotuloCurto, textoDaData, textoDaHora, tituloDoDia } from './formato-data';

describe('máscara de data', () => {
  /** Digita: cada tecla entra no cursor (ou no lugar do que está selecionado). */
  const teclar = (texto: string, de: number, ate: number, teclas: string, formato = DATA) =>
    [...teclas].reduce(
      (c, t) => editar(c.texto, c.texto.slice(0, c.selecao[0]) + t + c.texto.slice(c.selecao[1]), c.selecao[0] + 1, formato),
      { texto, selecao: [de, ate] as [number, number] },
    );
  const digitar = (teclas: string, formato = DATA) => teclar('', 0, 0, teclas, formato).texto;
  const colar = (texto: string, formato = DATA) => editar('', texto, texto.length, formato).texto;

  it('põe as barras e ignora o que não é dígito', () => {
    expect(digitar('0')).toBe('0');
    expect(digitar('040')).toBe('04 / 0');
    expect(digitar('04012027')).toBe('04 / 01 / 2027');
    expect(digitar('040120279')).toBe('04 / 01 / 2027');
    expect(digitar('0600', HORA)).toBe('06:00');
    expect(colar('04012027')).toBe('04 / 01 / 2027');
    expect(colar('04/01/2027999')).toBe('04 / 01 / 2027');
    expect(colar('04-01-2027')).toBe('04 / 01 / 2027');
    expect(colar('11 / 01', DIA_MES)).toBe('11 / 01');
    expect(colar('abc', DIA_MES)).toBe('');
  });

  it('muda só o dia, só o mês ou só o ano, e passa para a parte seguinte', () => {
    const data = '04 / 01 / 2027';
    expect(teclar(data, 0, 2, '1')).toEqual({ texto: '1 / 01 / 2027', selecao: [1, 1] });
    expect(teclar(data, 0, 2, '15')).toEqual({ texto: '15 / 01 / 2027', selecao: [5, 7] });
    expect(teclar(data, 5, 7, '11')).toEqual({ texto: '04 / 11 / 2027', selecao: [10, 14] });
    expect(teclar(data, 10, 14, '2028')).toEqual({ texto: '04 / 01 / 2028', selecao: [14, 14] });
    expect(teclar(data, 0, 2, '15112028').texto).toBe('15 / 11 / 2028');
    expect(teclar('06:00', 3, 5, '10', HORA).texto).toBe('06:10');
    // sem seleção, do começo, escreve por cima
    expect(teclar(data, 0, 0, '15').texto).toBe('15 / 01 / 2027');
  });

  it('apagar uma parte não mexe nas outras', () => {
    const data = '04 / 01 / 2027';
    expect(editar(data, ' / 01 / 2027', 0, DATA)).toEqual({ texto: ' / 01 / 2027', selecao: [0, 0] });
    expect(editar(data, '0 / 01 / 2027', 1, DATA)).toEqual({ texto: '0 / 01 / 2027', selecao: [1, 1] });
    expect(editar(data, '04 /  / 2027', 5, DATA)).toEqual({ texto: '04 /  / 2027', selecao: [5, 5] });
    // o dia e o mês juntos: o ano não vira mês
    expect(editar(data, ' / 2027', 0, DATA).texto).toBe(' /  / 2027');
    expect(editar(data, '', 0, DATA).texto).toBe('');
    // do fim para o começo, uma tecla por vez, até esvaziar
    let c = { texto: data, selecao: [14, 14] as [number, number] };
    for (let i = 0; i < 20 && c.texto; i++) c = editar(c.texto, c.texto.slice(0, c.selecao[0] - 1) + c.texto.slice(c.selecao[0]), c.selecao[0] - 1, DATA);
    expect(c.texto).toBe('');
  });

  it('apagar em cima da barra só anda: a barra fica e o cursor passa para o outro lado', () => {
    const data = '04 / 01 / 2027';
    expect(editar(data, '04 / 01 /2027', 9, DATA)).toEqual({ texto: data, selecao: [7, 7] });
    expect(editar(data, '04/ 01 / 2027', 2, DATA, true)).toEqual({ texto: data, selecao: [5, 5] });
  });

  it('acha a parte onde se clicou', () => {
    const data = '04 / 01 / 2027';
    expect([0, 2, 3, 5, 6, 8, 12, 14].map((x) => parteEm(data, x, DATA).join('-'))).toEqual(['0-2', '0-2', '0-2', '5-7', '5-7', '5-7', '10-14', '10-14']);
    expect(parteEm('06:00', 4, HORA)).toEqual([3, 5]);
    expect(parteEm('', 0, DATA)).toEqual([0, 0]);
  });

  it('lê só data que existe no calendário', () => {
    expect(lerData('04 / 01 / 2027')).toBe('2027-01-04');
    expect(lerData('29 / 02 / 2028')).toBe('2028-02-29');
    expect(lerData('29 / 02 / 2027')).toBeUndefined();
    expect(lerData('31 / 04 / 2027')).toBeUndefined();
    expect(lerData('04 / 01 / 20')).toBeUndefined();
    expect(lerData('')).toBeUndefined();
  });

  it('lê dia e mês completos; quem diz se o dia existe é o núcleo', () => {
    expect(lerDiaMes('11 / 01')).toEqual({ dia: 11, mes: 1 });
    expect(lerDiaMes('31 / 02')).toEqual({ dia: 31, mes: 2 });
    expect(lerDiaMes('11 / 1')).toBeUndefined();
    expect(lerDiaMes('11 / 13')).toBeUndefined();
  });

  it('escreve a data e a hora para o campo', () => {
    expect(textoDaData('2027-01-04')).toBe('04 / 01 / 2027');
    expect(textoDaData(null)).toBe('');
    expect(textoDaHora('06:00:00')).toBe('06:00');
  });

  it('lê a hora como o núcleo espera', () => {
    expect(lerHora('06:05')).toBe('06:05:00');
    expect(lerHora('24:00')).toBeUndefined();
    expect(lerHora('10:60')).toBeUndefined();
    expect(lerHora('10:')).toBeUndefined();
  });
});

describe('textos de data', () => {
  it('rótulo curto e título do dia em português', () => {
    expect(rotuloCurto('2027-01-04')).toBe('4 jan');
    expect(rotuloCurto('2027-09-01')).toBe('1 set');
    // com a data de hoje, o ano aparece só quando é outro
    expect(rotuloCurto('2027-09-01', '2027-01-11')).toBe('1 set');
    expect(rotuloCurto('2028-01-14', '2027-01-11')).toBe('14 jan 2028');
    expect(tituloDoDia('2027-01-04')).toBe('Segunda, 4 de janeiro');
  });

});
