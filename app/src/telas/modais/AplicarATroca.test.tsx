import { Alert, Modal, Radio } from '@mantine/core';
import { PencilSimpleIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { Efeito_Serialize, OpcaoDeAlcance_Serialize, Troca } from '../../bindings';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { JanelaAplicarATroca } from './AplicarATroca';

// Sem jsdom (nenhuma dependência nova): a janela é função pura; o teste desce pela árvore,
// inclusive pelos textos que o Mantine recebe como propriedade (title, label, description).
type El = ReactElement<Record<string, unknown>>;
const PROPS_DE_TEXTO = ['title', 'label', 'description', 'children'];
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
const botao = (arvore: ReactNode, rotulo: string) => achar(arvore, (e) => typeof e.props.onClick === 'function' && texto(e) === rotulo)[0];
const radios = (arvore: ReactNode) => achar(arvore, (e) => e.type === Radio);

const efeito = (nome: string, e: Partial<Efeito_Serialize>): Efeito_Serialize => ({ materia: 1, nome, dias: 0, blocos: 0, termina: '2027-08-01', passa_do_limite: false, passa_do_evento: false, apertada: false, perde: false, ...e });
const quimica = efeito('Química', { dias: 7, termina: '2027-09-01', apertada: true, perde: true });
const fisica = efeito('Física', { dias: -2, blocos: 1, passa_do_evento: true });
const quimicaPassa = (termina: string) => efeito('Química', { dias: 60, termina, passa_do_evento: true, perde: true });
const opcoes: OpcaoDeAlcance_Serialize[] = [
  { alcance: 'SoEstaSemana', ate: '2027-01-12', fase: null, evento: 'RetaFinal', efeitos: [quimica, fisica] },
  { alcance: 'DaquiPraFrente', ate: '2027-11-07', fase: null, evento: 'RetaFinal', efeitos: [quimicaPassa('2027-11-03'), fisica] },
  { alcance: 'AteOFimDaFase', ate: '2027-06-27', fase: 'Base', evento: 'RetaFinal', efeitos: [quimicaPassa('2027-10-06'), fisica] },
];
const troca: Troca = { Celula: { dia: '2027-01-12', bloco: 1, conteudo: { Materia: 2 } } };

const base = {
  troca,
  de: { nome: 'Química', icone: 'flask', cor: 'materia/qui' },
  para: { nome: 'Física', icone: 'atom', cor: 'materia/fis' },
  bloco: 'Tarde',
  opcoes,
  marcado: 'SoEstaSemana' as const,
  aoMarcar: vi.fn(),
  aoAplicar: vi.fn(),
  aoFechar: vi.fn(),
};

describe('JanelaAplicarATroca', () => {
  it('o título com o lápis, Química › Física e "terça 12 · tarde"', () => {
    const arvore = JanelaAplicarATroca(base);
    const t = texto(arvore);
    expect(t).toContain('Aplicar a troca');
    const lapis = achar(arvore, (e) => e.props.Icone === PencilSimpleIcon);
    expect(lapis).toHaveLength(1);
    expect(lapis[0].props.cor).toBe('var(--ligado-claro)'); // lavanda, como no PNG
    expect(achar(arvore, (e) => e.type === PilulaMateria).map((e) => e.props.nome)).toEqual(['Química', 'Física']);
    expect(t).toContain('terça 12 · tarde');
  });

  it('com hoje, a data de outro ano leva o ano na opção e no aviso', () => {
    const outroAno: OpcaoDeAlcance_Serialize = { alcance: 'SoEstaSemana', ate: '2026-12-25', fase: null, evento: 'RetaFinal', efeitos: [quimicaPassa('2028-01-14')] };
    const t = texto(JanelaAplicarATroca({ ...base, opcoes: [outroAno], hoje: '2026-12-24' }));
    expect(t.split('Química termina 14 jan 2028, depois da reta final')).toHaveLength(3);
  });

  it('nos dias, o topo é "terça 12 ⇄ quinta 14", sem pílulas', () => {
    const arvore = JanelaAplicarATroca({ ...base, troca: { Dias: { a: '2027-01-12', b: '2027-01-14' } }, de: undefined, para: undefined, bloco: undefined });
    expect(texto(arvore)).toContain('terça 12 ⇄ quinta 14');
    expect(achar(arvore, (e) => e.type === PilulaMateria)).toHaveLength(0);
  });

  it('as opções vêm de alcances, "Só esta semana" marcada, cada uma com a sua linha', () => {
    const arvore = JanelaAplicarATroca(base);
    const r = radios(arvore);
    expect(r.map((o) => texto(o.props.label as ReactNode))).toEqual(['Só esta semana', 'Daqui pra frente', 'Até o fim da fase "Base"']);
    expect(r.map((o) => o.props.checked)).toEqual([true, false, false]);
    const [grupo] = achar(arvore, (e) => e.props.role === 'radiogroup');
    expect(grupo.props['aria-label']).toBe('Até quando vale');
    expect(radios(grupo.props.children as ReactNode)).toHaveLength(3);
    // os tamanhos da escala (15 e 12 px) vêm de uma classe só desta janela
    expect(achar(grupo.props.children as ReactNode, (e) => typeof e.props.className === 'string' && e.props.className.includes('trocaOpcao'))).toHaveLength(3);
    expect(texto(r[0].props.description as ReactNode)).toBe('Química é adiada 1 semana');
    expect(texto(r[1].props.description as ReactNode)).toBe('Toda terça à tarde vira Física. Química termina 3 nov, depois da reta final.');
    expect(texto(r[2].props.description as ReactNode)).toBe('Vale até 27 jun. Química termina 6 out, depois da reta final.');
  });

  it('o vermelho: só a opção em que quem perde passa do evento; ela continua escolhível', () => {
    const arvore = JanelaAplicarATroca(base);
    const r = radios(arvore);
    expect(r.map((o) => o.props['data-vermelha'] === true)).toEqual([false, true, true]);
    expect(r.every((o) => !o.props.disabled)).toBe(true);
    (r[1].props.onChange as () => void)();
    expect(base.aoMarcar).toHaveBeenCalledWith('DaquiPraFrente');
  });

  it('o aviso Info da opção marcada e a nota de baixo', () => {
    const arvore = JanelaAplicarATroca(base);
    const [info] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'info');
    expect(info.props.title).toBe('Química é adiada 1 semana');
    expect(texto(info.props.children as ReactNode)).toBe('Ainda cabe: termina em 1º set, no limite da reta final. Física adianta 1 bloco.');
    expect(texto(arvore)).toContain('Os dias que já passaram não mudam. Dá para desfazer depois.');
  });

  it('Cancelar, o X e o Esc fecham sem gravar (onClose do Modal); Aplicar chama aoAplicar', () => {
    const aoFechar = vi.fn();
    const aoAplicar = vi.fn();
    const arvore = JanelaAplicarATroca({ ...base, aoFechar, aoAplicar });
    const [modal] = achar(arvore, (e) => e.type === Modal);
    expect(modal.props.onClose).toBe(aoFechar);
    expect(modal.props.closeOnEscape).not.toBe(false);
    expect(modal.props.trapFocus).not.toBe(false);
    expect(modal.props.returnFocus).not.toBe(false);
    expect((modal.props.closeButtonProps as Record<string, unknown>)['aria-label']).toBe('Fechar');
    expect(botao(arvore, 'Cancelar').props.onClick).toBe(aoFechar);
    expect(botao(arvore, 'Aplicar').props.onClick).toBe(aoAplicar);
  });

  it('enquanto grava ou sem opções, Aplicar fica desabilitado; gravando, Cancelar, o X e o Esc também', () => {
    const gravando = JanelaAplicarATroca({ ...base, aplicando: true });
    expect(botao(gravando, 'Aplicar').props.disabled).toBe(true);
    expect(botao(gravando, 'Cancelar').props.disabled).toBe(true);
    const [modal] = achar(gravando, (e) => e.type === Modal);
    expect(modal.props.closeOnEscape).toBe(false);
    expect((modal.props.closeButtonProps as Record<string, unknown>).disabled).toBe(true);
    expect(botao(JanelaAplicarATroca({ ...base, opcoes: undefined }), 'Aplicar').props.disabled).toBe(true);
  });

  it('a recusa fica na janela, em vermelho; "nada a fazer" não é erro', () => {
    const recusa = JanelaAplicarATroca({ ...base, aviso: { tipo: 'recusa', frase: 'Esse bloco já começou: só os blocos que ainda não começaram podem trocar.' } });
    const [erro] = achar(recusa, (e) => e.type === Alert && e.props['data-tipo'] === 'erro');
    expect(texto(erro)).toContain('Esse bloco já começou');
    const nada = JanelaAplicarATroca({ ...base, aviso: { tipo: 'nada', frase: 'Nada a fazer: a semana já está assim.' } });
    expect(achar(nada, (e) => e.type === Alert && e.props['data-tipo'] === 'erro')).toHaveLength(0);
    expect(texto(nada)).toContain('Nada a fazer: a semana já está assim.');
  });
});
