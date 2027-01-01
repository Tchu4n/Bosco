import { Modal, Select } from '@mantine/core';
import { CalendarPlusIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { BlocoDoDiaLivre_Serialize, DiaLivre_Serialize, EstadoDoBloco, ParteDoAssunto_Serialize } from '../../bindings';
import { JanelaEstudarNoDia } from './EstudarNoDia';
import { AvisoDoEfeito, Recusa } from './NaFila';

// Sem jsdom: a janela é função pura; o teste desce pela árvore.
type El = ReactElement<Record<string, unknown>>;
const PROPS_DE_TEXTO = ['title', 'label', 'children'];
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
const seletores = (a: ReactNode) => achar(a, (e) => e.type === Select);
const botao = (a: ReactNode, rotulo: string) => achar(a, (e) => typeof e.props.onClick === 'function' && texto(e) === rotulo)[0];
const efeitoDe = (a: ReactNode) => achar(a, (e) => e.type === AvisoDoEfeito)[0].props.efeito as { visto?: unknown; atual?: unknown };

const parte = (assunto: number, nome: string): ParteDoAssunto_Serialize => ({ assunto, nome, materia: 2, parte: 1, partes: 1, quando: null });
const HORAS = [['Manhã', '06:00:00', '10:50:00'], ['Tarde', '14:00:00', '16:30:00'], ['Noite', '19:00:00', '21:00:00']];
const bloco = (i: number, estado: EstadoDoBloco = 'Aberto', tarefas: ParteDoAssunto_Serialize[] = []): BlocoDoDiaLivre_Serialize => ({ bloco: { nome: HORAS[i][0], inicio: HORAS[i][1], fim: HORAS[i][2] }, estado, tarefas });
const lido = (extra: Partial<DiaLivre_Serialize> = {}): DiaLivre_Serialize => ({
  dia: '2027-01-17',
  evento: 'RetaFinal',
  blocos: [bloco(0, 'JaAcabou'), bloco(1), bloco(2)],
  materias: [{ materia: 2, nome: 'Física', termina: '2027-08-20', atrasada: false, assuntos: [parte(2001, 'Leis de Newton')] }],
  efeitos: [],
  muda: false,
  cairam: [],
  ontem_sem_resposta: false,
  ...extra,
});
const base = {
  dia: '2027-01-17',
  materias: [{ id: 2, nome: 'Física' }],
  estado: { lido: lido(), escolhas: [], pendente: false, gravando: false },
  aoEscolher: vi.fn(),
  aoAplicar: vi.fn(),
  aoFechar: vi.fn(),
  aoIrParaOHoje: vi.fn(),
  aoTentarDeNovo: vi.fn(),
};
const janela = (l: Partial<DiaLivre_Serialize> = {}, estado: object = {}) => JanelaEstudarNoDia({ ...base, estado: { ...base.estado, lido: lido(l), ...estado } });

describe('JanelaEstudarNoDia', () => {
  it('o título com o ícone, uma linha por bloco com nome e horário, e o bloco acabado sem seletor', () => {
    const a = janela();
    expect(texto(a)).toContain('Estudar no domingo, 17 de janeiro');
    expect(achar(a, (e) => e.props.Icone === CalendarPlusIcon)).toHaveLength(1);
    expect(texto(a)).toContain('Manhã06:00 às 10:50já acabou');
    expect(seletores(a).map((s) => [s.props['aria-label'], s.props.placeholder, s.props.value])).toEqual([
      ['Tarde', 'Escolher assunto', null],
      ['Noite', 'Escolher assunto', null],
    ]);
    expect(achar(a, (e) => e.type === Modal)[0].props.closeOnClickOutside).toBe(false);
  });

  it('o bloco travado mostra as tarefas, sem seletor', () => {
    const a = janela({ blocos: [bloco(0, 'Travado', [parte(1, 'Óptica'), parte(2, 'Ondas')]), bloco(1), bloco(2)] });
    expect(texto(a)).toContain('Física: ÓpticaFísica: Ondas');
    expect(seletores(a)).toHaveLength(2);
  });

  it('o seletor manda o bloco e o assunto; o valor é a escolha, mesmo antes da resposta', () => {
    const aoEscolher = vi.fn();
    const a = JanelaEstudarNoDia({ ...base, aoEscolher, estado: { ...base.estado, escolhas: [{ bloco: 2, assunto: 2001 }] } });
    expect(seletores(a)[1].props.value).toBe('2001');
    (seletores(a)[0].props.onChange as (v: string | null) => void)('2001');
    (seletores(a)[1].props.onChange as (v: string | null) => void)(null);
    expect(aoEscolher.mock.calls).toEqual([[1, 2001], [2, null]]);
    // dá para esvaziar pelo teclado, com nome próprio
    expect(seletores(a)[1].props.clearable).toBe(true);
    expect(seletores(a)[1].props.clearButtonProps).toMatchObject({ tabIndex: 0, 'aria-hidden': undefined, 'aria-label': 'Esvaziar Noite' });
  });

  it('o efeito só aparece quando algo mudou; Aplicar apagado sem mudança e gravando', () => {
    expect(efeitoDe(janela()).visto).toBeUndefined();
    expect(botao(janela(), 'Aplicar').props.disabled).toBe(true);
    const mudou = janela({ muda: true });
    expect(efeitoDe(mudou).visto).toEqual({ chave: '', efeitos: [] });
    expect(botao(mudou, 'Aplicar').props.disabled).toBe(false);
    expect(botao(janela({ muda: true }, { gravando: true }), 'Aplicar').props.disabled).toBe(true);
    expect(botao(janela({ muda: true }, { gravando: true }), 'Cancelar').props.disabled).toBe(true);
  });

  it('D6: a recusa com o botão para o Hoje, sem efeito e com Aplicar apagado', () => {
    const a = janela({ muda: true, ontem_sem_resposta: true });
    const [recusa] = achar(a, (e) => e.type === Recusa);
    expect(recusa.props.codigo).toBe('ontem_sem_resposta');
    expect(recusa.props.aoIrParaOHoje).toBe(base.aoIrParaOHoje);
    expect(achar(a, (e) => e.type === AvisoDoEfeito)).toHaveLength(0);
    expect(botao(a, 'Aplicar').props.disabled).toBe(true);
    expect(seletores(a)).toHaveLength(2);
  });

  it('o aviso de D4 só quando algo ficou de fora', () => {
    const D4 = 'A lista mostra os 10 próximos de cada matéria. Para os outros, busque pelo nome.';
    expect(texto(janela())).not.toContain(D4);
    const muitos = Array.from({ length: 11 }, (_, i) => parte(i + 1, `A${i}`));
    expect(texto(janela({ materias: [{ ...lido().materias[0], assuntos: muitos }] }))).toContain(D4);
  });

  it('sem nada a oferecer, e com os blocos todos acabados', () => {
    const NADA = 'Todos os assuntos já estão planejados para antes deste dia.';
    expect(texto(janela())).not.toContain(NADA);
    expect(texto(janela({ materias: [] }))).toContain(NADA);
    expect(texto(janela({ materias: [], blocos: [bloco(1, 'Aberto', [parte(1, 'Óptica')])] }))).not.toContain(NADA);
    const acabou = janela({ blocos: [0, 1, 2].map((i) => bloco(i, 'JaAcabou')), materias: [] });
    expect(texto(acabou)).toContain('Os blocos de hoje já acabaram.');
    expect(texto(acabou)).not.toContain(NADA);
  });

  it('o aviso e a falha saem com role="alert"; o dia fechado só deixa fechar', () => {
    const alertas = (a: ReactNode) => achar(a, (e) => e.props.role === 'alert').map(texto);
    expect(alertas(janela({}, { aviso: 'A tarde já acabou.' }))).toEqual(['A tarde já acabou.']);
    expect(alertas(janela({}, { semLeitura: 'Não deu para ler o dia. Tente de novo.' }))).toEqual(['Não deu para ler o dia. Tente de novo.']);
    const fechado = janela({ muda: true }, { fechado: 'Este dia não pode mais receber tarefas.' });
    expect(alertas(fechado)).toEqual(['Este dia não pode mais receber tarefas.']);
    expect(seletores(fechado)).toHaveLength(0);
    expect(botao(fechado, 'Aplicar').props.disabled).toBe(true);
  });

  it('com a leitura falhada não há efeito, e "Tentar de novo" lê outra vez', () => {
    const a = janela({ muda: true }, { semLeitura: 'Não deu para ler o dia. Tente de novo.' });
    expect(achar(a, (e) => e.type === AvisoDoEfeito)).toHaveLength(0);
    (botao(a, 'Tentar de novo').props.onClick as (e: unknown) => void)({ currentTarget: { closest: () => null } });
    expect(base.aoTentarDeNovo).toHaveBeenCalledTimes(1);
    expect(botao(janela({ muda: true }), 'Tentar de novo')).toBeUndefined();
  });

  it('sem bloco aberto, e nem todos acabados, diz que nada pode mudar agora', () => {
    const FRASE = 'Nenhum bloco deste dia pode mudar agora.';
    const estados = (...e: EstadoDoBloco[]) => janela({ blocos: e.map((x, i) => bloco(i, x, x === 'Travado' ? [parte(i + 1, 'Óptica')] : [])) });
    const travado = estados('JaAcabou', 'JaAcabou', 'Travado');
    expect(achar(travado, (e) => e.props.role === 'status').map(texto)).toContain(FRASE);
    expect(texto(estados('JaAcabou', 'JaAcabou', 'JaAcabou'))).not.toContain(FRASE);
    expect(texto(estados('JaAcabou', 'Aberto', 'Travado'))).not.toContain(FRASE);
    expect(texto(janela({}, { lido: undefined }))).not.toContain(FRASE);
  });
});
