import { describe, expect, it } from 'vitest';

import { dataDeSemanasAntes, lerData, lerDiaMes, lerHora, mascara, mesesDoPlano, rotuloCurto, semanasAntes, textoDaData, textoDaHora, tituloDoDia } from './datas';

describe('máscara de data', () => {
  it('põe as barras e ignora o que não é dígito', () => {
    expect(mascara('0', 3)).toBe('0');
    expect(mascara('040', 3)).toBe('04 / 0');
    expect(mascara('04012027', 3)).toBe('04 / 01 / 2027');
    expect(mascara('04/01/2027999', 3)).toBe('04 / 01 / 2027');
    expect(mascara('11 / 01', 2)).toBe('11 / 01');
    expect(mascara('abc', 2)).toBe('');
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
    expect(tituloDoDia('2027-01-04')).toBe('Segunda, 4 de janeiro');
  });

  it('semanas antes da data limite, nos dois sentidos', () => {
    expect(dataDeSemanasAntes('2027-11-07', 8)).toBe('2027-09-12');
    expect(semanasAntes('2027-11-07', '2027-09-12')).toBe(8);
    expect(semanasAntes('2027-11-07', '2027-09-13')).toBeUndefined();
  });

  it('meses inteiros entre o início e a data limite', () => {
    expect(mesesDoPlano('2027-01-04', '2027-11-07')).toBe(10);
    expect(mesesDoPlano('2027-01-04', '2027-06-30')).toBe(5);
    expect(mesesDoPlano('2027-01-04', '2027-07-04')).toBe(6);
    expect(mesesDoPlano('2027-01-04', null)).toBe(0);
  });
});
