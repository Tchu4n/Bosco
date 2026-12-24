import { Menu, Popover } from '@mantine/core';
import { CheckIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { TIPO_DO_DIA } from '../arrasto';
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

  it('traz "Sábado, 16 de janeiro", Dia normal, Simulado e Folga (o atual com o check) e o rodapé', () => {
    const arvore = MenuDoDia(props());
    const janela = achar(arvore, (e) => e.type === Popover.Dropdown)[0];
    expect(texto(janela)).toBe('Sábado, 16 de janeiroDia normalSimuladoFolgaO Bosco reorganiza as matérias sozinho.');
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

  it('arrastar leva o dia, no tipo que só a Semana aceita', () => {
    const b = botao(AlcaDoDia(props()));
    expect(b.props.draggable).toBe(true);
    const coluna = {};
    const dataTransfer = { setData: vi.fn(), setDragImage: vi.fn(), effectAllowed: '' };
    (b.props.onDragStart as (e: unknown) => void)({ dataTransfer, currentTarget: { closest: () => coluna } });
    expect(dataTransfer.setData).toHaveBeenCalledWith(TIPO_DO_DIA, '2027-01-12');
    expect(dataTransfer.effectAllowed).toBe('move');
    expect(dataTransfer.setDragImage).toHaveBeenCalledWith(coluna, expect.any(Number), expect.any(Number));
  });

  it('com a janela aberta, o Menu não puxa o foco de volta', () => {
    expect(achar(AlcaDoDia({ ...props(), editando: true }), (e) => e.type === Menu)[0].props.returnFocus).toBe(false);
  });
});
