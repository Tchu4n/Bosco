import { NavLink } from '@mantine/core';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { CalendarioDoMes } from '../componentes/CalendarioDoMes';
import { Casca, CascaView } from './Casca';
import { Hoje } from './Hoje';
import { hojeExemplo } from './hoje-exemplo';
import { HojeVazio } from './HojeVazio';

// Sem jsdom: a CascaView é função pura; o teste desce pela árvore.
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const itens = (arvore: ReactNode) => achar(arvore, (e) => e.type === NavLink);
const item = (arvore: ReactNode, rotulo: string) => {
  const achado = itens(arvore).find((e) => e.props.label === rotulo);
  if (!achado) throw new Error(`item ${rotulo} não achado`);
  return achado;
};
const marcados = (arvore: ReactNode) => itens(arvore).filter((e) => e.props.active === true);
const casca = (extra: Partial<Parameters<typeof CascaView>[0]> = {}) => CascaView({ pilulas: [], recolhido: false, aoRecolher: vi.fn(), ...extra });

describe('Casca: o menu', () => {
  it('sem ativo, Hoje fica marcado: anel adesivo e aria-current="page", só nele; os outros se movem sem anel, e o que não abre fica parado', () => {
    const arvore = casca();
    expect(marcados(arvore).map((e) => e.props.label)).toEqual(['Hoje']);
    const hoje = item(arvore, 'Hoje');
    expect(hoje.props['aria-current']).toBe('page');
    expect(hoje.props.className).toContain('adesivo');
    expect(item(arvore, 'Calendário').props['aria-current']).toBeUndefined();
    expect(hoje.props.className).not.toContain('liso');
    expect(item(arvore, 'Calendário').props.className).toContain('liso');
    expect(item(arvore, 'Pendências').props.className).toContain('liso');
    expect(item(arvore, 'Planejamento').props.className).not.toContain('adesivo');
  });

  it('com Pendências aberta, só Pendências fica marcado', () => {
    const arvore = casca({ ativo: 'Pendências' });
    expect(marcados(arvore).map((e) => e.props.label)).toEqual(['Pendências']);
    expect(item(arvore, 'Pendências').props['aria-current']).toBe('page');
  });

  it('com Calendário aberto, só Calendário fica marcado', () => {
    const arvore = casca({ ativo: 'Calendário' });
    expect(marcados(arvore).map((e) => e.props.label)).toEqual(['Calendário']);
    expect(item(arvore, 'Calendário').props['aria-current']).toBe('page');
    expect(item(arvore, 'Hoje').props['aria-current']).toBeUndefined();
  });

  it('clicar em Calendário, Pendências, Simulados, Configuração ou Hoje chama aoNavegar com o item, sem seguir o link', () => {
    const aoNavegar = vi.fn();
    const arvore = casca({ aoNavegar });
    for (const rotulo of ['Calendário', 'Pendências', 'Simulados', 'Configuração', 'Hoje']) {
      const evento = { preventDefault: vi.fn() };
      (item(arvore, rotulo).props.onClick as (e: typeof evento) => void)(evento);
      expect(aoNavegar).toHaveBeenLastCalledWith(rotulo);
      expect(evento.preventDefault).toHaveBeenCalled();
    }
  });

  it('os outros itens do menu continuam sem fazer nada', () => {
    const arvore = casca({ aoNavegar: vi.fn() });
    for (const rotulo of ['Planejamento', 'Desempenho']) expect(item(arvore, rotulo).props.onClick).toBeUndefined();
  });
});

describe('Casca: o Mês do Hoje', () => {
  it('clicar num dia do calendário abre a Semana desse dia', () => {
    const aoEscolherDia = vi.fn();
    const [mes] = achar(casca({ aoEscolherDia }), (e) => e.type === CalendarioDoMes);
    expect(mes.props.aoEscolherDia).toBe(aoEscolherDia);
  });
});

describe('o Hoje e o Hoje vazio passam a navegação para a Casca', () => {
  it('o Hoje: o menu e o dia escolhido no Mês', () => {
    const aoNavegar = vi.fn();
    const aoEscolherDia = vi.fn();
    const [c] = achar(Hoje({ dados: hojeExemplo, aoNavegar, aoEscolherDia }), (e) => e.type === Casca);
    expect(c.props).toMatchObject({ aoNavegar, aoEscolherDia });
    expect(c.props.ativo).toBeUndefined(); // Hoje, o padrão
  });

  it('o título do Hoje e o do Hoje vazio recebem o foco (fora do Tab) pela ref do App', () => {
    const refDoTitulo = { current: null };
    for (const arvore of [Hoje({ dados: hojeExemplo, refDoTitulo }), HojeVazio({ temRascunho: false, aoEscolher: vi.fn(), aoContinuar: vi.fn(), refDoTitulo })]) {
      const [c] = achar(arvore, (e) => e.type === Casca);
      const [titulo] = achar(c.props.children as ReactNode, (e) => e.props.order === 1);
      expect(titulo.props.tabIndex).toBe(-1);
      expect(titulo.props.ref).toBe(refDoTitulo);
      expect(String(titulo.props.className)).toContain('foco');
    }
  });

  it('o Hoje vazio: o menu', () => {
    const aoNavegar = vi.fn();
    const [c] = achar(HojeVazio({ temRascunho: false, aoEscolher: vi.fn(), aoContinuar: vi.fn(), aoNavegar }), (e) => e.type === Casca);
    expect(c.props.aoNavegar).toBe(aoNavegar);
  });
});
