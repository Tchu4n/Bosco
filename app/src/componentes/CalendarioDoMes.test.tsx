import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { DiaDoMes, Mes } from '../bindings';
import { dadosDaVista, GradeDoMes, PROPS_DO_POPOVER } from './CalendarioDoMes';

// Sem jsdom: o componente é função pura; o teste desce pela árvore.
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const texto = (no: ReactNode): string =>
  Array.isArray(no) ? no.map((n) => texto(n as ReactNode)).join('') : isValidElement<{ children?: ReactNode }>(no) ? texto(no.props.children) : typeof no === 'string' || typeof no === 'number' ? String(no) : '';

const dia = (n: number, extra: Partial<DiaDoMes> = {}): DiaDoMes => ({ dia: `2027-01-${String(n).padStart(2, '0')}`, dourado: false, hoje: false, cores: [], ...extra });
const dias = Array.from({ length: 31 }, (_, i) => {
  const n = i + 1;
  if (n === 11) return dia(n, { dourado: true, hoje: true, cores: ['materia/mat', 'materia/fis'] });
  if (n === 5) return dia(n, { dourado: true });
  return dia(n);
});
const mes: Mes = { dias, anterior: false, seguinte: true };
const montar = (m: Mes = mes, aoMudar = vi.fn()) => GradeDoMes({ ano: 2027, mes: 1, dados: m, aoMudar });
const um = (els: El[]): El => {
  if (els[0] === undefined) throw new Error('elemento não achado');
  return els[0];
};
const celula = (arvore: ReactNode, d: number) => um(achar(arvore, (e) => e.props['data-dia'] === `2027-01-${String(d).padStart(2, '0')}`));

describe('CalendarioDoMes', () => {
  it('mostra "Janeiro 2027", as letras S T Q Q S S D e o dia 1 na sexta', () => {
    const arvore = montar();
    expect(texto(arvore)).toContain('Janeiro 2027');
    const letras = achar(arvore, (e) => e.props['data-letra'] !== undefined).map((e) => texto(e));
    expect(letras).toEqual(['S', 'T', 'Q', 'Q', 'S', 'S', 'D']);
    // 1 de janeiro de 2027 é sexta: 4 espaços antes (S T Q Q), coluna 5 da grade
    expect(achar(arvore, (e) => e.props['data-vazio'] !== undefined)).toHaveLength(4);
    expect(achar(arvore, (e) => e.props['data-dia'] !== undefined)).toHaveLength(31);
  });

  it('o dourado usa a variável do tema, o hoje tem contorno e cada cor de matéria vira um ponto', () => {
    const arvore = montar();
    const onze = celula(arvore, 11);
    expect(onze.props['data-dourado']).toBe(true);
    expect(onze.props['data-hoje']).toBe(true);
    const pontos = achar(onze, (e) => e.props['data-ponto'] !== undefined);
    expect(pontos.map((p) => (p.props.style as { background: string }).background)).toEqual(['var(--materia-mat)', 'var(--materia-fis)']);
    expect(celula(arvore, 12).props['data-dourado']).toBe(false);
    expect((celula(arvore, 5).props.style as Record<string, string>)['--dia-fundo']).toBe('var(--ouro)');
  });

  it('cada dia tem nome acessível e a cor nunca é a única pista', () => {
    const arvore = montar();
    expect(celula(arvore, 5).props['aria-label']).toBe('5 de janeiro, dourado');
    expect(celula(arvore, 11).props['aria-label']).toBe('11 de janeiro, dourado, hoje, 2 matérias');
    expect(celula(arvore, 12).props['aria-label']).toBe('12 de janeiro');
  });

  it('as setas pedem o mês vizinho e ficam desabilitadas fora do plano', () => {
    const aoMudar = vi.fn();
    const arvore = montar(mes, aoMudar);
    const ant = um(achar(arvore, (e) => e.props.rotulo === 'Mês anterior'));
    const seg = um(achar(arvore, (e) => e.props.rotulo === 'Mês seguinte'));
    expect(ant.props.desabilitado).toBe(true);
    expect(seg.props.desabilitado).toBe(false);
    (seg.props.aoClicar as () => void)();
    expect(aoMudar).toHaveBeenCalledWith(2027, 2);
    const dez = montar({ ...mes, anterior: true }, aoMudar);
    (um(achar(dez, (e) => e.props.rotulo === 'Mês anterior')).props.aoClicar as () => void)();
    expect(aoMudar).toHaveBeenCalledWith(2026, 12);
  });

  it('ao trocar de mês, os dias do mês anterior não aparecem', () => {
    const carregado = { ano: 2027, mes: 1, dados: mes };
    expect(dadosDaVista(carregado, 2027, 1)).toBe(mes);
    expect(dadosDaVista(carregado, 2027, 2)).toBeUndefined();
    expect(dadosDaVista(undefined, 2027, 1)).toBeUndefined();
  });

  it('as props do Popover pedem Esc, foco preso e retorno do foco ao botão', () => {
    expect(PROPS_DO_POPOVER).toEqual({ closeOnEscape: true, trapFocus: true, returnFocus: true });
  });
});
