import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { DiaDoMes, Mes } from '../bindings';
import { comSentido, GradeDoMes, PROPS_DO_POPOVER, ROTULO_ESCOLHER } from './CalendarioDoMes';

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
const montar = (m: Mes = mes, aoMudar = vi.fn()) => GradeDoMes({ ano: 2027, mes: 1, dados: m, hoje: '2027-01-11', aoMudar });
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

  it('os dias antes de hoje ficam apagados, sem o círculo; o dourado fica', () => {
    const arvore = montar();
    const fundo = (d: number) => (celula(arvore, d).props.style as Record<string, string>)['--dia-fundo'];
    expect([10, 11, 12].map((d) => celula(arvore, d).props['data-passado'])).toEqual([true, undefined, undefined]);
    expect([5, 10, 12].map(fundo)).toEqual(['var(--ouro)', 'transparent', 'var(--calendario-dia)']);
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

  it('os dias deslizam para o lado do mês pedido, também na virada do ano; ao abrir e ao reler o mesmo mês, não', () => {
    const em = (ano: number, m: number) => ({ ano, mes: m, dados: mes });
    expect(comSentido(undefined, em(2027, 1)).sentido).toBeUndefined();
    expect(comSentido(em(2026, 12), em(2027, 1)).sentido).toBe('depois');
    expect(comSentido(em(2027, 1), em(2026, 12)).sentido).toBe('antes');
    expect(comSentido(em(2027, 1), em(2027, 1)).sentido).toBeUndefined();
  });

  it('a altura acompanha as linhas do mês: janeiro de 2027 tem 5 e agosto tem 6', () => {
    const linhas = (m: number) => {
      const arvore = GradeDoMes({ ano: 2027, mes: m, dados: mes, hoje: '2027-01-11', aoMudar: vi.fn() });
      return um(achar(arvore, (e) => (e.props.style as Record<string, unknown> | undefined)?.['--linhas'] !== undefined)).props.style;
    };
    expect(linhas(1)).toEqual({ '--linhas': 5 });
    expect(linhas(8)).toEqual({ '--linhas': 6 });
  });

  it('as props do Popover pedem Esc, foco preso e retorno do foco ao botão', () => {
    expect(PROPS_DO_POPOVER).toEqual({ closeOnEscape: true, trapFocus: true, returnFocus: true });
  });
});

describe('modo escolher (Ficou de ontem)', () => {
  const escolher = (aoEscolher = vi.fn(), desabilitado = (d: string) => d < '2027-01-11' || d > '2027-01-20') => GradeDoMes({ ano: 2027, mes: 1, dados: mes, hoje: '2027-01-11', aoMudar: vi.fn(), aoEscolher, desabilitado });
  const botaoDoDia = (arvore: ReactNode, d: number) => um(achar(arvore, (e) => e.type === 'button' && e.props['data-dia'] === `2027-01-${String(d).padStart(2, '0')}`));

  it('cada dia é um botão com nome acessível; clicar chama aoEscolher com a data', () => {
    const aoEscolher = vi.fn();
    const arvore = escolher(aoEscolher);
    const b = botaoDoDia(arvore, 12);
    expect(b.props['aria-label']).toBe('12 de janeiro');
    (b.props.onClick as () => void)();
    expect(aoEscolher).toHaveBeenCalledWith('2027-01-12');
  });

  it('dia antes de hoje ou depois do limite fica desabilitado e não escolhe', () => {
    const aoEscolher = vi.fn();
    const arvore = escolher(aoEscolher);
    expect(botaoDoDia(arvore, 10).props.disabled).toBe(true);
    expect(botaoDoDia(arvore, 21).props.disabled).toBe(true);
    expect(botaoDoDia(arvore, 11).props.disabled).toBe(false);
    expect(botaoDoDia(arvore, 20).props.disabled).toBe(false);
  });

  it('o calendário do Mês continua só de leitura (sem botões de dia)', () => {
    expect(achar(montar(), (e) => e.type === 'button')).toHaveLength(0);
  });

  it('o botão do calendário tem rótulo próprio (o Popover reusa PROPS_DO_POPOVER: Esc e retorno do foco)', () => {
    expect(ROTULO_ESCOLHER).toBe('Escolher no calendário');
    expect(PROPS_DO_POPOVER).toMatchObject({ closeOnEscape: true, returnFocus: true });
  });
});
