import { Menu, Popover } from '@mantine/core';
import { CalendarPlusIcon, CheckIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { TipoDia } from '../bindings';
import { AlcaDoDia, MenuDoDia } from './MenuDoDia';

// Sem jsdom: os menus são funções puras; o teste desce pela árvore.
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
  Array.isArray(no) ? no.map((n) => texto(n as ReactNode)).join('') : isValidElement<Record<string, unknown>>(no) ? texto(no.props.children as ReactNode) : typeof no === 'string' ? no : '';
const clicar = (e: El) => (e.props.onClick as () => void)();

describe('MenuDoDia: o tipo do dia (D3)', () => {
  const props = () => ({ dia: '2027-01-16', tipo: 'Simulado' as const, aberto: true, className: 'etiqueta', rotulo: 'Sáb 16', aoAbrir: vi.fn(), aoFechar: vi.fn(), aoEscolher: vi.fn(), children: 'Sáb 16' });
  const alvo = (arvore: ReactNode) => achar(achar(arvore, (e) => e.type === Popover.Target)[0], (e) => e.type === 'button')[0];
  const opcoes = (arvore: ReactNode) => achar(achar(arvore, (e) => e.type === Popover.Dropdown)[0], (e) => e.type === 'button');

  it('o nome do dia é um botão que diz o dia e o tipo; clicar abre, e clicar de novo fecha', () => {
    const fechado = { ...props(), aberto: false };
    const botao = alvo(MenuDoDia(fechado));
    expect(texto(botao)).toBe('Sáb 16');
    expect(botao.props['aria-label']).toBe('Sáb 16: sábado, 16 de janeiro, simulado');
    expect(String(botao.props.className)).toContain('foco');
    clicar(botao);
    expect(fechado.aoAbrir).toHaveBeenCalledTimes(1);
    const aberto = props();
    clicar(alvo(MenuDoDia(aberto)));
    expect(aberto.aoAbrir).not.toHaveBeenCalled();
    expect(aberto.aoFechar).toHaveBeenCalledTimes(1);
  });

  it('traz "Sábado, 16 de janeiro", Dia normal, Simulado e Folga (o atual com o check), e mais nada', () => {
    const arvore = MenuDoDia(props());
    const janela = achar(arvore, (e) => e.type === Popover.Dropdown)[0];
    expect(texto(janela)).toBe('Sábado, 16 de janeiroDia normalSimuladoFolga');
    expect(opcoes(arvore).map((o) => [texto(o), o.props['aria-pressed'], achar(o, (e) => e.type === CheckIcon).length])).toEqual([
      ['Dia normal', false, 0],
      ['Simulado', true, 1],
      ['Folga', false, 0],
    ]);
  });

  it('escolher manda o tipo', () => {
    const p = props();
    opcoes(MenuDoDia(p)).forEach(clicar);
    expect(p.aoEscolher.mock.calls).toEqual([['Normal'], ['Simulado'], ['Folga']]);
  });

  it('Esc e o clique fora fecham, e o foco volta ao nome do dia', () => {
    const p = props();
    const pop = achar(MenuDoDia(p), (e) => e.type === Popover)[0];
    expect(pop.props).toMatchObject({ opened: true, closeOnEscape: true, trapFocus: true, returnFocus: true });
    (pop.props.onChange as (o: boolean) => void)(false);
    expect(p.aoFechar).toHaveBeenCalledTimes(1);
  });
});

describe('MenuDoDia: o dia livre (Plano 8)', () => {
  const props = () => ({ dia: '2027-01-17', tipo: 'Normal' as const, aberto: true, className: 'etiqueta', rotulo: 'Dom 17', livre: true, estudar: 'Sim' as const, aoAbrir: vi.fn(), aoFechar: vi.fn(), aoEscolher: vi.fn(), aoEstudar: vi.fn(), children: 'Dom 17' });
  const botoes = (arvore: ReactNode) => achar(achar(arvore, (e) => e.type === Popover.Dropdown)[0], (e) => e.type === 'button');
  const janela = (arvore: ReactNode) => texto(achar(arvore, (e) => e.type === Popover.Dropdown)[0]);
  const nome = (arvore: ReactNode) => achar(achar(arvore, (e) => e.type === Popover.Target)[0], (e) => e.type === 'button')[0];

  it('lê-se "Dia livre", Simulado, Folga e "Estudar neste dia…", que abre a janela', () => {
    const p = props();
    const arvore = MenuDoDia(p);
    expect(botoes(arvore).map(texto)).toEqual(['Dia livre', 'Simulado', 'Folga', 'Estudar neste dia…']);
    expect(nome(arvore).props['aria-label']).toBe('Dom 17: domingo, 17 de janeiro, dia livre');
    expect(achar(botoes(arvore)[3], (e) => e.type === CalendarPlusIcon)).toHaveLength(1);
    clicar(botoes(arvore)[3]);
    expect(p.aoEstudar).toHaveBeenCalledTimes(1);
    expect(p.aoEscolher).not.toHaveBeenCalled();
    expect(janela(arvore)).not.toContain('já acabaram');
  });

  it('com os blocos de hoje acabados, o item fica apagado, com o motivo à vista, e não abre', () => {
    const p = { ...props(), estudar: 'JaAcabou' as const };
    const arvore = MenuDoDia(p);
    const item = botoes(arvore)[3];
    expect(item.props['aria-disabled']).toBe(true);
    expect(janela(arvore)).toContain('Os blocos de hoje já acabaram.');
    const motivo = achar(arvore, (e) => e.props.id === item.props['aria-describedby'])[0];
    expect(texto(motivo)).toBe('Os blocos de hoje já acabaram.');
    clicar(item);
    expect(p.aoEstudar).not.toHaveBeenCalled();
  });

  it('o dia livre que não recebe (folga, fora da fase) e o dia de estudo não têm o item', () => {
    expect(botoes(MenuDoDia({ ...props(), estudar: 'Nao' as never, tipo: 'Folga' as never })).map(texto)).toEqual(['Dia livre', 'Simulado', 'Folga']);
    expect(botoes(MenuDoDia({ ...props(), livre: false, estudar: 'Nao' as never })).map(texto)).toEqual(['Dia normal', 'Simulado', 'Folga']);
  });

  it('o nome recebe o foco na volta, e o menu não o puxa de volta ao abrir a janela', () => {
    expect(nome(MenuDoDia(props())).props['data-celula']).toBe('2027-01-17:tipo');
    const pop = achar(MenuDoDia({ ...props(), aberto: false, editando: true }), (e) => e.type === Popover)[0];
    expect(pop.props.returnFocus).toBe(false);
  });
});

describe('AlcaDoDia: trocar dois dias (D4, D5)', () => {
  const props = () => ({ dia: '2027-01-12', outros: ['2027-01-13', '2027-01-14'], aberto: false, editando: false, aoAbrir: vi.fn(), aoFechar: vi.fn(), aoTrocar: vi.fn() });
  const botao = (arvore: ReactNode) => achar(arvore, (e) => e.type === 'button')[0];

  it('é um botão "Trocar terça, 12 de janeiro com…", que abre o Menu com os outros dias', () => {
    const p = props();
    const arvore = AlcaDoDia(p);
    expect(botao(arvore).props['aria-label']).toBe('Trocar terça, 12 de janeiro com…');
    expect(String(botao(arvore).props.className)).toContain('foco');
    const menu = achar(arvore, (e) => e.type === Menu)[0];
    expect(menu.props).toMatchObject({ opened: false, returnFocus: true });
    (menu.props.onChange as (o: boolean) => void)(true);
    expect(p.aoAbrir).toHaveBeenCalledTimes(1);
    (menu.props.onChange as (o: boolean) => void)(false);
    expect(p.aoFechar).toHaveBeenCalledTimes(1);
    const itens = achar(arvore, (e) => e.type === Menu.Item);
    expect(itens.map(texto)).toEqual(['Quarta, 13 de janeiro', 'Quinta, 14 de janeiro']);
    clicar(itens[1]);
    expect(p.aoTrocar).toHaveBeenCalledWith('2027-01-12', '2027-01-14');
  });

  it('com a janela aberta, o Menu não puxa o foco de volta', () => {
    expect(achar(AlcaDoDia({ ...props(), editando: true }), (e) => e.type === Menu)[0].props.returnFocus).toBe(false);
  });
});

describe('MenuDoDia: o dia de revisão (Plano 13)', () => {
  const props = () => ({ dia: '2027-01-17', tipo: 'Normal' as TipoDia, aberto: true, className: 'etiqueta', rotulo: 'Dom 17', livre: true, podeRevisar: true, estudar: 'Sim' as const, aoAbrir: vi.fn(), aoFechar: vi.fn(), aoEscolher: vi.fn(), aoEstudar: vi.fn(), children: 'Dom 17' });
  const botoes = (arvore: ReactNode) => achar(achar(arvore, (e) => e.type === Popover.Dropdown)[0], (e) => e.type === 'button');
  const nome = (arvore: ReactNode) => achar(achar(arvore, (e) => e.type === Popover.Target)[0], (e) => e.type === 'button')[0];

  it('com `podeRevisar`, a opção vem depois de Folga, com a mesma peça das outras', () => {
    const p = props();
    const opcoes = botoes(MenuDoDia(p));
    expect(opcoes.map(texto)).toEqual(['Dia livre', 'Simulado', 'Folga', 'Dia de revisão', 'Estudar neste dia…']);
    expect(opcoes[3].props.className).toBe(opcoes[2].props.className);
    clicar(opcoes[3]);
    expect(p.aoEscolher.mock.calls).toEqual([['Revisao']]);
  });

  it('sem ele, a opção não aparece', () => {
    for (const tipo of ['Normal', 'Simulado', 'Folga'] as const) expect(botoes(MenuDoDia({ ...props(), tipo, podeRevisar: false })).map(texto)).not.toContain('Dia de revisão');
  });

  it('no dia que já é de revisão, ela fica, marcada, e dá para voltar', () => {
    const p = { ...props(), tipo: 'Revisao' as const, podeRevisar: false, estudar: 'Nao' as const };
    const arvore = MenuDoDia(p);
    expect(botoes(arvore).map((o) => [texto(o), o.props['aria-pressed']])).toEqual([
      ['Dia livre', false],
      ['Simulado', false],
      ['Folga', false],
      ['Dia de revisão', true],
    ]);
    expect(nome(arvore).props['aria-label']).toBe('Dom 17: domingo, 17 de janeiro, dia de revisão');
    clicar(botoes(arvore)[0]);
    expect(p.aoEscolher.mock.calls).toEqual([['Normal']]);
  });
});
