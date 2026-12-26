import { Popover } from '@mantine/core';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { semanaExemplo } from '../telas/semana-exemplo';
import { MenuDaCelula } from './MenuDaCelula';
import { PilulaMateria } from './PilulaMateria';

// Sem jsdom: o menu é função pura; o teste desce pela árvore, inclusive pelos textos que o
// Mantine recebe como propriedade (o `label` da dica).
type El = ReactElement<Record<string, unknown>>;
const PROPS_DE_TEXTO = ['label', 'children'];
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    PROPS_DE_TEXTO.forEach((p) => achar(no.props[p] as ReactNode, aceita, achados));
  }
  return achados;
}
const texto = (no: ReactNode): string =>
  Array.isArray(no)
    ? no.map((n) => texto(n as ReactNode)).join('')
    : isValidElement<Record<string, unknown>>(no)
      ? PROPS_DE_TEXTO.map((p) => texto(no.props[p] as ReactNode)).join('')
      : typeof no === 'string' || typeof no === 'number'
        ? String(no)
        : '';

const terca = semanaExemplo.dias[1];
const props = () => ({
  dia: terca.dia,
  celula: terca.celulas[1], // Química, Mudanças de fase
  bloco: 'Tarde',
  materias: semanaExemplo.materias,
  atividades: semanaExemplo.atividades_fixas,
  aberto: true,
  editando: false,
  aoAbrir: vi.fn(),
  aoFechar: vi.fn(),
  aoEscolher: vi.fn(),
  aoNovaMateria: vi.fn(),
  aoNovaAtividade: vi.fn(),
  children: <span>cartão</span>,
});
const alvo = (arvore: ReactNode) => achar(arvore, (e) => e.props['data-celula'] !== undefined)[0];
const dropdown = (arvore: ReactNode) => achar(arvore, (e) => e.type === Popover.Dropdown)[0];
// a pílula recebe o nome por propriedade
const nomeDo = (e: El) => texto(e) || ((achar(e, (x) => x.type === PilulaMateria)[0]?.props.nome as string | undefined) ?? '');
const opcao = (arvore: ReactNode, nome: string) => achar(dropdown(arvore), (e) => e.type === 'button' && nomeDo(e).startsWith(nome))[0];

describe('MenuDaCelula: o alvo', () => {
  it('a célula editável é um botão que abre o menu (clique, Enter ou espaço)', () => {
    const p = props();
    const a = alvo(MenuDaCelula(p));
    expect(a.props['data-celula']).toBe('2027-01-12:1');
    expect(a.props.role).toBe('button');
    expect(a.props.tabIndex).toBe(0);
    expect(String(a.props.className)).toContain('foco');
    expect(a.props['aria-label']).toBe('Tarde: Química, Mudanças de fase');
    (a.props.onClick as () => void)();
    for (const key of ['Enter', ' ']) (a.props.onKeyDown as (e: unknown) => void)({ key, preventDefault: vi.fn() });
    (a.props.onKeyDown as (e: unknown) => void)({ key: 'a', preventDefault: vi.fn() });
    expect(p.aoAbrir).toHaveBeenCalledTimes(3);
    expect(texto(a)).toBe('cartão');
  });

  it('o bloco vazio também é alvo, com nome', () => {
    const vazio = semanaExemplo.dias[4].celulas[2]; // sexta à noite, Livre
    const a = alvo(MenuDaCelula({ ...props(), dia: '2027-01-15', celula: vazio, bloco: 'Noite', children: null }));
    expect(a.props['data-vazio']).toBe(true);
    expect(a.props['aria-label']).toBe('Noite: vazio');
  });

  it('o Popover abre logo abaixo da célula, com o anel; Esc e o clique fora fecham', () => {
    const p = props();
    const pop = achar(MenuDaCelula(p), (e) => e.type === Popover)[0];
    expect(pop.props.opened).toBe(true);
    expect(pop.props.position).toBe('bottom-start');
    expect(pop.props.closeOnEscape).toBe(true);
    expect(pop.props.trapFocus).toBe(true);
    expect(alvo(MenuDaCelula(p)).props['data-aberta']).toBe(true);
    (pop.props.onChange as (o: boolean) => void)(false);
    expect(p.aoFechar).toHaveBeenCalledTimes(1);
    expect(achar(MenuDaCelula({ ...props(), aberto: false }), (e) => e.type === Popover)[0].props.opened).toBe(false);
  });

  it('o foco volta à célula ao fechar, menos quando a escolha abre a janela (que fica com o lápis)', () => {
    expect(achar(MenuDaCelula(props()), (e) => e.type === Popover)[0].props.returnFocus).toBe(true);
    const editando = MenuDaCelula({ ...props(), aberto: false, editando: true });
    expect(achar(editando, (e) => e.type === Popover)[0].props.returnFocus).toBe(false);
    expect(alvo(editando).props['data-editando']).toBe(true);
  });
});

describe('MenuDaCelula: as opções (D6)', () => {
  it('"Terça · Tarde", as matérias como pílulas (a atual com o anel), Revisão, Simulado, Livre e as atividades fixas', () => {
    const d = dropdown(MenuDaCelula(props()));
    const t = texto(d);
    expect(t).toContain('Terça · Tarde');
    expect(achar(d, (e) => e.type === PilulaMateria).map((e) => e.props.nome)).toEqual(['Matemática', 'Física', 'Química', 'Biologia', 'Humanas']);
    const atual = achar(d, (e) => e.type === 'button' && e.props['aria-pressed'] === true);
    expect(atual.map(nomeDo)).toEqual(['Química']);
    for (const nome of ['Treinamento ENEM 3', 'Revisão', 'Simulado', 'Livre']) expect(t).toContain(nome);
    expect(t).toContain('Ao aplicar, você escolhe até quando vale.');
  });

  it('escolher chama a troca com o conteúdo', () => {
    const p = props();
    const arvore = MenuDaCelula(p);
    (opcao(arvore, 'Física').props.onClick as () => void)();
    expect(p.aoEscolher).toHaveBeenLastCalledWith({ Materia: 2 });
    (opcao(arvore, 'Revisão').props.onClick as () => void)();
    expect(p.aoEscolher).toHaveBeenLastCalledWith('Revisao');
    (opcao(arvore, 'Simulado').props.onClick as () => void)();
    expect(p.aoEscolher).toHaveBeenLastCalledWith('Simulado');
    (opcao(arvore, 'Livre').props.onClick as () => void)();
    expect(p.aoEscolher).toHaveBeenLastCalledWith('Livre');
    (opcao(arvore, 'Treinamento ENEM 3').props.onClick as () => void)();
    expect(p.aoEscolher).toHaveBeenLastCalledWith({ AtividadeFixa: 'Treinamento ENEM 3' });
  });

  it('"+ matéria" e "+ atividade fixa" chamam quem leva à Configuração, sem escolher nada', () => {
    const p = props();
    const d = dropdown(MenuDaCelula(p));
    const botao = (nome: string) => achar(d, (e) => e.type === 'button' && (e.props['aria-label'] ?? texto(e)) === nome)[0];
    (botao('+ matéria').props.onClick as () => void)();
    expect(p.aoNovaMateria).toHaveBeenCalledTimes(1);
    (botao('+ atividade fixa').props.onClick as () => void)();
    expect(p.aoNovaAtividade).toHaveBeenCalledTimes(1);
    expect(p.aoEscolher).not.toHaveBeenCalled();
  });

  it('sem o bloco na grade da Configuração, não oferece "+ atividade fixa"', () => {
    const d = dropdown(MenuDaCelula({ ...props(), aoNovaAtividade: undefined }));
    expect(achar(d, (e) => e.type === 'button' && texto(e) === '+ atividade fixa')).toHaveLength(0);
  });
});
