import { Alert, Menu, Popover, Tooltip } from '@mantine/core';
import { MoonIcon, PencilSimpleIcon, SunHorizonIcon, SunIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { TIPO_DO_DIA } from '../arrasto';
import type { Conteudo, Semana_Serialize } from '../bindings';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { BotaoRedondo } from '../componentes/BotaoRedondo';
import { CalendarioDoMes } from '../componentes/CalendarioDoMes';
import { DiaDaSemana } from '../componentes/DiaDaSemana';
import { MenuDaCelula } from '../componentes/MenuDaCelula';
import { AlcaDoDia, MenuDoDia } from '../componentes/MenuDoDia';
import { Selo } from '../componentes/Selo';
import { Casca, CascaView } from './Casca';
import { Semana } from './Semana';
import { diaDeEstudo, semanaExemplo } from './semana-exemplo';

// Sem jsdom (nenhuma dependência nova): as peças são funções puras; o teste desce pela árvore,
// abrindo a Casca e o DiaDaSemana, e lê os textos que o Mantine recebe como propriedade.
type El = ReactElement<Record<string, unknown>>;
const ABRIR = new Set<unknown>([Casca, DiaDaSemana, MenuDaCelula, MenuDoDia, AlcaDoDia]);
// o `title` só no Alert: no nome cortado da matéria ele é a dica do hover, que repetiria o texto
const filhos = (e: El): ReactNode[] =>
  // a Casca só guarda se o menu está recolhido; a parte pura é a CascaView
  ABRIR.has(e.type) ? [((e.type === Casca ? CascaView : e.type) as (p: unknown) => ReactNode)(e.props)] : (e.type === Alert ? ['title', 'children'] : ['children', 'label']).map((p) => e.props[p] as ReactNode);
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []): El[] {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    filhos(no).forEach((f) => achar(f, aceita, achados));
  }
  return achados;
}
const texto = (no: ReactNode): string =>
  Array.isArray(no) ? no.map((n) => texto(n as ReactNode)).join('') : isValidElement<Record<string, unknown>>(no) ? filhos(no).map(texto).join('') : typeof no === 'string' || typeof no === 'number' ? String(no) : '';
const clicaveis = (no: ReactNode) => achar(no, (e) => typeof e.props.onClick === 'function');
/** Os nomes do que se clica sem abrir nenhum menu: os botões e o que tem `onClick`, fora dos menus. */
const alvos = (no: ReactNode): string[] => {
  if (Array.isArray(no)) return no.flatMap((n) => alvos(n as ReactNode));
  if (!isValidElement<Record<string, unknown>>(no) || no.type === Popover.Dropdown || no.type === Menu.Dropdown) return [];
  const clicavel = no.type === 'button' || typeof no.props.onClick === 'function';
  return [...(clicavel ? [String(no.props['aria-label'] ?? texto(no))] : []), ...filhos(no).flatMap(alvos)];
};
const regiao = (arvore: ReactNode, nome: string) => achar(arvore, (e) => e.props['aria-label'] === nome && e.props.component === 'section')[0];

const base = { hoje: '2027-01-11', carregarMes: vi.fn(), aoIr: vi.fn(), aoEstaSemana: vi.fn(), aoMontarGrade: vi.fn(), aoNavegar: vi.fn(), aoEscolherDia: vi.fn() };
const tela = (semana: Semana_Serialize = semanaExemplo, extra: Partial<Parameters<typeof Semana>[0]> = {}) => Semana({ ...base, semPlano: false, semana, ...extra });

describe('Semana: a barra', () => {
  it('traz as pílulas do núcleo', () => {
    const casca = achar(tela(), (e) => e.type === Casca)[0];
    expect((casca.props.pilulas as [string][]).map(([t]) => t)).toEqual(['Semana 2 de 34', '11 a 17 de janeiro', '33 semanas até a reta final']);
  });

  it('traz Semana marcada, Mês, Ano desabilitado com "Em breve", as setas e Esta semana', () => {
    const arvore = tela();
    const botoes = achar(arvore, (e) => e.type === BotaoAdesivo);
    const semana = botoes.find((b) => texto(b) === 'Semana');
    expect(semana?.props['aria-pressed']).toBe(true);
    expect(achar(arvore, (e) => e.type === CalendarioDoMes)).toHaveLength(1);
    // desabilitado no padrão do Mantine para Tooltip: continua no Tab, para a dica "Em breve" ser lida
    const ano = botoes.find((b) => texto(b) === 'Ano');
    expect(ano?.props['aria-disabled']).toBe(true);
    expect(ano?.props['data-disabled']).toBe(true);
    expect(ano?.props.disabled).toBeUndefined();
    expect(typeof ano?.props.onClick).toBe('function');
    const dica = achar(arvore, (e) => e.type === Tooltip && e.props.children === ano)[0];
    expect(dica.props.label).toBe('Em breve');
    expect(dica.props.events).toEqual({ hover: true, focus: true, touch: false }); // abre também com o foco do teclado
    expect(dica.props.children).toBe(ano);
    expect(botoes.find((b) => texto(b) === 'Esta semana')?.props.onClick).toBe(base.aoEstaSemana);
    const setas = achar(arvore, (e) => e.type === BotaoRedondo).map((b) => b.props.rotulo);
    expect(setas).toEqual(expect.arrayContaining(['Semana anterior', 'Semana seguinte']));
  });

  it('as setas andam uma semana e ficam desabilitadas fora do plano', () => {
    const aoIr = vi.fn();
    const seta = (s: Semana_Serialize, rotulo: string) => achar(tela(s, { aoIr }), (e) => e.type === BotaoRedondo && e.props.rotulo === rotulo)[0];
    (seta(semanaExemplo, 'Semana anterior').props.aoClicar as () => void)();
    expect(aoIr).toHaveBeenLastCalledWith(-1);
    (seta(semanaExemplo, 'Semana seguinte').props.aoClicar as () => void)();
    expect(aoIr).toHaveBeenLastCalledWith(1);
    expect(seta(semanaExemplo, 'Semana anterior').props.desabilitado).toBe(false);
    const borda = { ...semanaExemplo, anterior: false, seguinte: false };
    expect(seta(borda, 'Semana anterior').props.desabilitado).toBe(true);
    expect(seta(borda, 'Semana seguinte').props.desabilitado).toBe(true);
  });

  it('o título é "Semana N"', () => {
    expect(texto(achar(tela(), (e) => e.props.order === 1)[0])).toBe('Semana 2');
  });
});

describe('Semana: a navegação', () => {
  it('no menu, Calendário fica marcado (com e sem plano), e o menu navega pelo App', () => {
    const aoNavegar = vi.fn();
    for (const semPlano of [false, true]) {
      const casca = achar(tela(semanaExemplo, { semPlano, aoNavegar }), (e) => e.type === Casca)[0];
      expect(casca.props.ativo).toBe('Calendário');
      expect(casca.props.aoNavegar).toBe(aoNavegar);
    }
  });

  it('no Mês, clicar num dia abre a Semana desse dia', () => {
    const aoEscolherDia = vi.fn();
    const mes = achar(tela(semanaExemplo, { aoEscolherDia }), (e) => e.type === CalendarioDoMes)[0];
    expect(mes.props.aoEscolherDia).toBe(aoEscolherDia);
  });

  it('o título "Semana N" pode receber o foco (fora do Tab) pela ref que vem do banco', () => {
    const refDoTitulo = { current: null };
    const titulo = achar(tela(semanaExemplo, { refDoTitulo }), (e) => e.props.order === 1)[0];
    expect(titulo.props.tabIndex).toBe(-1);
    expect(titulo.props.ref).toBe(refDoTitulo);
    expect(String(titulo.props.className)).toContain('foco'); // o anel do design no foco do teclado
  });
});

describe('Semana: os dias', () => {
  it('cada dia é uma região com nome, e hoje tem o destaque amarelo', () => {
    const arvore = tela();
    const nomes = ['Segunda, 11 de janeiro', 'Terça, 12 de janeiro', 'Quarta, 13 de janeiro', 'Quinta, 14 de janeiro', 'Sexta, 15 de janeiro', 'Sábado, 16 de janeiro', 'Domingo, 17 de janeiro'];
    nomes.forEach((n) => expect(regiao(arvore, n)).toBeDefined());
    expect(regiao(arvore, 'Segunda, 11 de janeiro').props['data-agora']).toBe(true);
    expect(regiao(arvore, 'Segunda, 11 de janeiro').props['aria-current']).toBe('date');
    expect(regiao(arvore, 'Terça, 12 de janeiro').props['data-agora']).toBeUndefined();
    expect(regiao(arvore, 'Terça, 12 de janeiro').props['aria-current']).toBeUndefined();
    expect(texto(regiao(arvore, 'Terça, 12 de janeiro'))).toContain('Ter 12');
  });

  it('o dia livre mostra "Livre" tracejado, e o de Simulado o cartão "Simulado"', () => {
    const arvore = tela();
    const livre = achar(regiao(arvore, 'Domingo, 17 de janeiro'), (e) => e.props['data-tracejado'] === true);
    expect(livre.map(texto)).toEqual(['Livre']);
    const sabado = regiao(arvore, 'Sábado, 16 de janeiro');
    expect(achar(sabado, (e) => e.props['data-simulado'] === true).map(texto)).toEqual(['Simulado']);
  });

  it('o dia de Folga mostra "Folga" tracejado, e o da reta final "Reta final · só simulados"', () => {
    const s = { ...semanaExemplo, dias: semanaExemplo.dias.map((d, i) => (i === 5 ? { ...d, tipo: 'Folga' as const } : i === 6 ? { ...d, reta_final: true, de_estudo: false } : d)) };
    const arvore = tela(s);
    const tracejados = (n: string) => achar(regiao(arvore, n), (e) => e.props['data-tracejado'] === true).map(texto);
    expect(tracejados('Sábado, 16 de janeiro')).toEqual(['Folga']);
    expect(tracejados('Domingo, 17 de janeiro')).toEqual(['Reta final · só simulados']);
  });

  it('o dia de revisão mostra "Revisão" tracejado', () => {
    const s = { ...semanaExemplo, dias: semanaExemplo.dias.map((d, i) => (i === 6 ? { ...d, tipo: 'Revisao' as const } : d)) };
    expect(achar(regiao(tela(s), 'Domingo, 17 de janeiro'), (e) => e.props['data-tracejado'] === true).map(texto)).toEqual(['Revisão']);
  });

  it('cada tarefa é um cartão com a matéria, o assunto e o ícone do bloco', () => {
    const terca = regiao(tela(), 'Terça, 12 de janeiro');
    const cartoes = achar(terca, (e) => e.props['data-cartao'] === true);
    expect(cartoes.map(texto)).toEqual(['MatemáticaPorcentagem', 'QuímicaMudanças de fase', 'BiologiaCitoplasma 1 e 2']);
    const icones = cartoes.map((c) => achar(c, (e) => e.type === Selo)[0]?.props.Icone);
    expect(icones).toEqual([SunIcon, SunHorizonIcon, MoonIcon]);
    expect(achar(cartoes[0], (e) => e.props['aria-label'] === 'Manhã')).toHaveLength(1);
  });

  it('o ícone do bloco vem do horário de início, como no Hoje, não da posição', () => {
    const blocos = [
      { nome: 'Madrugada', inicio: '04:30:00', fim: '06:00:00' },
      { nome: 'Fim de noite', inicio: '22:00:00', fim: '23:30:00' },
      { nome: 'Almoço', inicio: '12:00:00', fim: '13:00:00' },
    ];
    const dias = semanaExemplo.dias.map((d) => ({ ...d, blocos }));
    const terca = regiao(tela({ ...semanaExemplo, dias }), 'Terça, 12 de janeiro');
    const cartoes = achar(terca, (e) => e.props['data-cartao'] === true);
    expect(cartoes.map((c) => achar(c, (e) => e.type === Selo)[0]?.props.Icone)).toEqual([SunIcon, MoonIcon, SunHorizonIcon]);
    expect(achar(cartoes[1], (e) => e.props['aria-label'] === 'Fim de noite')).toHaveLength(1);
  });

  it('com a rotina mudada numa quarta, cada dia usa os blocos dele: de quinta em diante, os novos', () => {
    const novos = [
      { nome: 'Cedo', inicio: '05:00:00', fim: '07:00:00' },
      { nome: 'Fim de noite', inicio: '22:00:00', fim: '23:30:00' },
    ];
    const dias = semanaExemplo.dias.map((d) => (d.dia < '2027-01-14' ? d : { ...d, blocos: novos, celulas: d.celulas.slice(0, 2) }));
    const arvore = tela({ ...semanaExemplo, dias }, { edicao: edicao() });
    const nomes = (dia: string) => achar(regiao(arvore, dia), (e) => e.type === MenuDaCelula).map((m) => m.props.bloco);
    expect(nomes('Quarta, 13 de janeiro')).toEqual(['Manhã', 'Tarde', 'Noite']);
    expect(nomes('Quinta, 14 de janeiro')).toEqual(['Cedo', 'Fim de noite']);
  });

  it('a Revisão mostra "Revisão livre", tracejada', () => {
    const quarta = regiao(tela(), 'Quarta, 13 de janeiro');
    const revisao = achar(quarta, (e) => e.props['data-cartao'] === true && e.props['data-tracejado'] === true);
    expect(revisao.map(texto)).toEqual(['RevisãoRevisão livre']);
  });

  it('a atividade fixa mostra o nome dela', () => {
    const segunda = regiao(tela(), 'Segunda, 11 de janeiro');
    expect(achar(segunda, (e) => e.props['data-cartao'] === true).map(texto)).toContain('Treinamento ENEM 3Treinamento ENEM 3');
  });

  it('os dias passados não têm nada clicável; o dia que vem tem o menu da célula', () => {
    const passado = diaDeEstudo('2027-01-11', [['Mat', 'Razão e proporção'], 'Revisao', null], { passado: true });
    const arvore = tela({ ...semanaExemplo, dias: [passado, ...semanaExemplo.dias.slice(1)] }, { edicao: edicao() });
    const dia = regiao(arvore, 'Segunda, 11 de janeiro');
    expect(texto(dia)).toContain('Razão e proporção');
    expect(clicaveis(dia)).toEqual([]);
    expect(achar(dia, (e) => e.type === MenuDaCelula)).toEqual([]);
    const terca = regiao(arvore, 'Terça, 12 de janeiro');
    expect(achar(terca, (e) => e.type === MenuDaCelula)).toHaveLength(3);
  });
});

const edicao = (extra = {}) => ({ aoAbrir: vi.fn(), aoFechar: vi.fn(), aoEscolher: vi.fn(), aoNovaMateria: vi.fn(), aoNovaAtividade: vi.fn(), aoAbrirDoDia: vi.fn(), aoEscolherTipo: vi.fn(), aoTrocar: vi.fn(), aoEstudar: vi.fn(), ...extra });

describe('Semana: trocar a matéria de uma célula (D6, D7)', () => {
  it('clicar num cartão editável (ou no alvo do bloco vazio) abre o menu dessa célula', () => {
    const e = edicao();
    const arvore = tela(semanaExemplo, { edicao: e });
    const alvo = (dia: string, bloco: number) => achar(arvore, (x) => x.props['data-celula'] === `${dia}:${bloco}`)[0];
    (alvo('2027-01-12', 1).props.onClick as () => void)();
    expect(e.aoAbrir).toHaveBeenLastCalledWith('2027-01-12', 1);
    (alvo('2027-01-15', 2).props.onClick as () => void)(); // sexta à noite, sem tarefa
    expect(e.aoAbrir).toHaveBeenLastCalledWith('2027-01-15', 2);
    // o menu traz as matérias e as atividades fixas da semana, e escolher vai para a tela
    const menu = achar(arvore, (x) => x.type === MenuDaCelula && x.props.dia === '2027-01-12' && x.props.celula === semanaExemplo.dias[1].celulas[1])[0];
    expect(menu.props).toMatchObject({ bloco: 'Tarde', materias: semanaExemplo.materias, atividades: ['Treinamento ENEM 3'], aberto: false, aoFechar: e.aoFechar, aoEscolher: e.aoEscolher });
  });

  it('só a célula pedida abre o menu', () => {
    const arvore = tela(semanaExemplo, { edicao: edicao({ menu: { dia: '2027-01-12', bloco: 1 } }) });
    const abertos = achar(arvore, (x) => x.type === MenuDaCelula && x.props.aberto === true);
    expect(abertos.map((x) => `${x.props.dia as string}:${x.props.bloco as string}`)).toEqual(['2027-01-12:Tarde']);
  });

  it('com a janela aberta, o cartão fica com o contorno grosso e o lápis', () => {
    const arvore = tela(semanaExemplo, { edicao: edicao({ editando: '2027-01-12:1' }) });
    const editada = achar(arvore, (x) => x.props['data-celula'] === '2027-01-12:1')[0];
    expect(editada.props['data-editando']).toBe(true);
    expect(achar(editada, (x) => x.type === PencilSimpleIcon)).toHaveLength(1);
    expect(achar(arvore, (x) => x.type === PencilSimpleIcon)).toHaveLength(1);
  });

  it.each<[string, Conteudo, boolean]>([
    ['Física', { Materia: 2 }, false],
    ['Treinamento ENEM 3', { AtividadeFixa: 'Treinamento ENEM 3' }, false],
    ['Revisão', 'Revisao', true],
    ['Simulado', 'Simulado', false],
    ['Livre', 'Livre', false],
  ])('com a janela aberta, a célula mostra o escolhido (%s), sem assunto, também no bloco vazio', (nome, escolhido, tracejado) => {
    for (const [chave, bloco] of [['2027-01-12:1', 'Tarde'], ['2027-01-15:2', 'Noite']]) {
      const arvore = tela(semanaExemplo, { edicao: edicao({ editando: chave, escolhido }) });
      const editada = achar(arvore, (x) => x.props['data-celula'] === chave)[0];
      const cartoes = achar(editada, (x) => x.props['data-cartao'] === true);
      expect(cartoes.map(texto)).toEqual([nome]);
      expect(cartoes[0].props['data-tracejado'] === true).toBe(tracejado);
      expect(achar(cartoes[0], (x) => x.type === PencilSimpleIcon)).toHaveLength(1);
      expect(editada.props['aria-label']).toBe(`${bloco}: ${nome}`);
      expect(editada.props['data-editando']).toBe(true);
      expect(editada.props['data-vazio']).toBeUndefined();
    }
  });

  it('o escolhido não muda os outros dias, e cancelar volta ao que era', () => {
    const cartoes = (extra: object, n: string) => achar(regiao(tela(semanaExemplo, { edicao: edicao(extra) }), n), (x) => x.props['data-cartao'] === true).map(texto);
    const aberta = { editando: '2027-01-12:1', escolhido: { Materia: 2 } };
    expect(cartoes(aberta, 'Terça, 12 de janeiro')).toEqual(['MatemáticaPorcentagem', 'Física', 'BiologiaCitoplasma 1 e 2']);
    expect(cartoes(aberta, 'Quarta, 13 de janeiro')).toEqual(cartoes({}, 'Quarta, 13 de janeiro'));
    expect(cartoes({}, 'Terça, 12 de janeiro')[1]).toBe('QuímicaMudanças de fase');
  });

  it('a célula que deixou de ser editável (o bloco começou) recebe o foco por programa, fora do Tab e sem virar botão', () => {
    const s = { ...semanaExemplo, dias: semanaExemplo.dias.map((d) => (d.dia === '2027-01-12' ? { ...d, celulas: d.celulas.map((x) => (x.bloco === 1 ? { ...x, editavel: false } : x)) } : d)) };
    const celula = (extra: object) => achar(tela(s, { edicao: edicao(extra) }), (x) => x.props['data-celula'] === '2027-01-12:1')[0];
    const fechada = celula({});
    expect(fechada.props.tabIndex).toBe(-1);
    expect(fechada.props.role).toBeUndefined();
    expect(clicaveis(fechada)).toEqual([]);
    expect(String(fechada.props.className)).toContain('foco');
    expect(String(fechada.props.className)).not.toContain('adesivo'); // o que não se clica não se move
    // com a janela ainda aberta, segue com o escolhido, o lápis e o contorno
    const aberta = celula({ editando: '2027-01-12:1', escolhido: { Materia: 2 } });
    expect(texto(aberta)).toBe('Física');
    expect(aberta.props['data-editando']).toBe(true);
  });

  it('na coluna do dia especial (Simulado, Livre) só o nome do dia e a alça são clicáveis, também com tarefa presa', () => {
    const presa = diaDeEstudo('2027-01-16', [['Mat', 'Geometria plana'], null, null], { tipo: 'Simulado' });
    const coluna = (n: string, trocavel: boolean) => {
      const dias = semanaExemplo.dias.map((d) => (d.dia === presa.dia ? { ...presa, trocavel } : d.dia === '2027-01-17' ? { ...d, trocavel } : d));
      return alvos(regiao(tela({ ...semanaExemplo, dias }, { edicao: edicao() }), n));
    };
    expect(coluna('Sábado, 16 de janeiro', true)).toEqual(['Sáb 16: sábado, 16 de janeiro, simulado', 'Trocar sábado, 16 de janeiro com…']);
    expect(coluna('Sábado, 16 de janeiro', false)).toEqual(['Sáb 16: sábado, 16 de janeiro, simulado']);
    expect(coluna('Domingo, 17 de janeiro', true)).toEqual(['Dom 17: domingo, 17 de janeiro, dia livre', 'Trocar domingo, 17 de janeiro com…']);
    expect(coluna('Domingo, 17 de janeiro', false)).toEqual(['Dom 17: domingo, 17 de janeiro, dia livre']);
  });
});

describe('Semana: o tipo do dia e a troca de dias (D2 a D5)', () => {
  const TERCA = 'Terça, 12 de janeiro';
  const menus = (arvore: ReactNode, tipo: unknown) => achar(arvore, (e) => e.type === tipo);

  it('clicar no nome do dia abre o menu do tipo, também hoje e no dia livre; no passado e na reta final, não', () => {
    const e = edicao();
    const dias = semanaExemplo.dias.map((d, i) => (i === 0 ? { ...d, hoje: false, passado: true, trocavel: false, muda_tipo: false } : i === 1 ? { ...d, hoje: true, trocavel: false } : i === 5 ? { ...d, tipo: 'Normal' as const, reta_final: true, trocavel: false, muda_tipo: false } : d));
    const arvore = tela({ ...semanaExemplo, dias }, { edicao: e });
    expect(menus(arvore, MenuDoDia).map((m) => m.props.dia)).toEqual(['2027-01-12', '2027-01-13', '2027-01-14', '2027-01-15', '2027-01-17']);
    (menus(arvore, MenuDoDia)[0].props.aoAbrir as () => void)();
    expect(e.aoAbrirDoDia).toHaveBeenCalledWith('2027-01-12', 'tipo');
    expect(menus(arvore, MenuDoDia)[0].props.aoEscolher).toBe(e.aoEscolherTipo);
    // o nome continua escrito nos dias sem menu
    expect(texto(regiao(arvore, 'Segunda, 11 de janeiro'))).toContain('Seg 11');
  });

  it('hoje e os dias passados não têm alça; o dia livre e o de simulado têm, com os outros dias trocáveis', () => {
    const e = edicao();
    const dias = semanaExemplo.dias.map((d, i) => (i === 0 ? { ...d, hoje: false, passado: true, trocavel: false, muda_tipo: false } : i === 1 ? { ...d, hoje: true, trocavel: false } : d));
    const alcas = menus(tela({ ...semanaExemplo, dias }, { edicao: e }), AlcaDoDia);
    expect(alcas.map((a) => a.props.dia)).toEqual(['2027-01-13', '2027-01-14', '2027-01-15', '2027-01-16', '2027-01-17']);
    expect(alcas[4].props.outros).toEqual(['2027-01-13', '2027-01-14', '2027-01-15', '2027-01-16']);
    (alcas[0].props.aoAbrir as () => void)();
    expect(e.aoAbrirDoDia).toHaveBeenCalledWith('2027-01-13', 'troca');
    expect(alcas[0].props.aoTrocar).toBe(e.aoTrocar);
  });

  it('o único dia trocável da semana não tem alça: não há com quem trocar', () => {
    const dias = semanaExemplo.dias.map((d, i) => ({ ...d, trocavel: i === 6 }));
    expect(menus(tela({ ...semanaExemplo, dias }, { edicao: edicao() }), AlcaDoDia)).toEqual([]);
  });

  it('só o menu pedido abre: o do tipo, o da troca ou o da célula', () => {
    const abertos = (menu: object) => {
      const arvore = tela(semanaExemplo, { edicao: edicao({ menu }) });
      return [MenuDoDia, AlcaDoDia, MenuDaCelula].map((t) => menus(arvore, t).filter((m) => m.props.aberto).map((m) => m.props.dia));
    };
    expect(abertos({ dia: '2027-01-12', doDia: 'tipo' })).toEqual([['2027-01-12'], [], []]);
    expect(abertos({ dia: '2027-01-12', doDia: 'troca' })).toEqual([[], ['2027-01-12'], []]);
    expect(abertos({ dia: '2027-01-12', bloco: 0 })).toEqual([[], [], ['2027-01-12']]);
  });

  it('o dia trocável se arrasta inteiro e leva a data; hoje e o único trocável, não; nem o arrasto que sai do menu', () => {
    const arvore = tela(semanaExemplo, { edicao: edicao() });
    const terca = regiao(arvore, 'Terça, 12 de janeiro');
    expect(terca.props.draggable).toBe(true);
    const coluna = { getBoundingClientRect: () => ({ left: 100, top: 50 }) };
    const dataTransfer = { setData: vi.fn(), setDragImage: vi.fn(), effectAllowed: '' };
    const arrastar = (target: unknown) => (terca.props.onDragStart as (e: unknown) => void)({ dataTransfer, target, currentTarget: coluna, clientX: 130, clientY: 90 });
    arrastar({});
    expect(dataTransfer.setData).not.toHaveBeenCalled();
    arrastar(coluna);
    expect(dataTransfer.setData).toHaveBeenCalledWith(TIPO_DO_DIA, '2027-01-12');
    expect(dataTransfer.effectAllowed).toBe('move');
    expect(dataTransfer.setDragImage).toHaveBeenCalledWith(coluna, 30, 40);
    expect(regiao(arvore, 'Segunda, 11 de janeiro').props.draggable).toBeUndefined();
    const dias = semanaExemplo.dias.map((d, i) => ({ ...d, trocavel: i === 6 }));
    expect(regiao(tela({ ...semanaExemplo, dias }, { edicao: edicao() }), 'Domingo, 17 de janeiro').props.draggable).toBeUndefined();
  });

  it('soltar um dia sobre outro trocável pede a troca; hoje não aceita, nem outro arrasto', () => {
    const e = edicao();
    const arvore = tela(semanaExemplo, { edicao: e });
    const quinta = regiao(arvore, 'Quinta, 14 de janeiro');
    const evento = (types: string[]) => ({ preventDefault: vi.fn(), dataTransfer: { types, dropEffect: '', getData: (t: string) => (types.includes(t) ? '2027-01-12' : '') } });
    const chamar = (nome: string, ev: unknown) => (quinta.props[nome] as (e: unknown) => void)(ev);
    const dia = evento([TIPO_DO_DIA]);
    chamar('onDragOver', dia);
    expect(dia.preventDefault).toHaveBeenCalledTimes(1);
    chamar('onDrop', dia);
    expect(e.aoTrocar).toHaveBeenCalledWith('2027-01-12', '2027-01-14');
    const arquivo = evento(['Files']);
    chamar('onDragOver', arquivo);
    chamar('onDrop', arquivo);
    expect(arquivo.preventDefault).not.toHaveBeenCalled();
    expect(e.aoTrocar).toHaveBeenCalledTimes(1);
    expect(regiao(arvore, 'Segunda, 11 de janeiro').props.onDrop).toBeUndefined();
  });

  it('com a janela da troca aberta, os dois dias ficam com o contorno grosso e o lápis', () => {
    const arvore = tela(semanaExemplo, { edicao: edicao({ editando: '2027-01-12:troca', trocando: { a: '2027-01-12', b: '2027-01-14' } }) });
    const marcados = achar(arvore, (e) => e.props.component === 'section' && e.props['data-editando'] === true);
    expect(marcados.map((e) => e.props['aria-label'])).toEqual([TERCA, 'Quinta, 14 de janeiro']);
    for (const m of marcados) expect(achar(m, (e) => e.type === PencilSimpleIcon)).toHaveLength(1);
    expect(achar(arvore, (e) => e.type === PencilSimpleIcon)).toHaveLength(2);
    // a alça de quem foi arrastado recebe o foco quando a janela fecha
    expect(achar(regiao(arvore, TERCA), (e) => e.props['data-celula'] === '2027-01-12:troca')).toHaveLength(1);
  });

  it('sem edição (a tela só mostra), não há menu nem alça', () => {
    const arvore = tela();
    expect([...menus(arvore, MenuDoDia), ...menus(arvore, AlcaDoDia)]).toEqual([]);
  });
});

describe('Semana: o cartão e as Metas', () => {
  it('sem mudança nesta sessão não há cartão, e o app não desenha as Metas da semana', () => {
    const tudo = texto(tela());
    expect(tudo).not.toContain('Semana reorganizada');
    expect(tudo).not.toContain('Metas da semana');
  });

  it('com mudança, o cartão Info traz o texto dela', () => {
    const tudo = texto(tela(semanaExemplo, { cartao: 'Sábado virou folga na semana 2: Química foi adiada 1 semana.' }));
    expect(tudo).toContain('Semana reorganizada');
    expect(tudo).toContain('Sábado virou folga na semana 2: Química foi adiada 1 semana.');
  });
});

describe('Semana: sem plano', () => {
  it('mostra o vazio "Sem grade semanal", e "Montar grade" volta ao Hoje vazio', () => {
    const aoMontarGrade = vi.fn();
    const arvore = Semana({ ...base, semPlano: true, aoMontarGrade });
    const tudo = texto(arvore);
    expect(tudo).toContain('Sem grade semanal');
    expect(tudo).toContain('Diga que matéria vai em cada bloco e o Bosco distribui os assuntos da fila.');
    expect(regiao(arvore, 'Segunda, 11 de janeiro')).toBeUndefined();
    const casca = achar(arvore, (e) => e.type === Casca)[0];
    expect((casca.props.pilulas as [string][]).map(([t]) => t)).toEqual(['Plano ainda não criado']);
    const montar = clicaveis(arvore).find((b) => texto(b) === 'Montar grade');
    (montar?.props.onClick as () => void)();
    expect(aoMontarGrade).toHaveBeenCalledTimes(1);
  });
});

describe('Semana: o dia livre (Plano 8)', () => {
  it('o menu do dia livre sabe que é livre, abre a janela deste dia e não puxa o foco com ela aberta', () => {
    const e = edicao({ estudando: '2027-01-17' });
    const menus = achar(tela(semanaExemplo, { edicao: e }), (x) => x.type === MenuDoDia).map((m) => m.props);
    expect(menus.map((m) => [m.livre, m.estudar, m.editando]).slice(-2)).toEqual([[false, 'Nao', false], [true, 'Sim', true]]);
    (menus[menus.length - 1].aoEstudar as () => void)();
    expect(e.aoEstudar).toHaveBeenCalledWith('2027-01-17');
  });

  const coluna = (itens: Parameters<typeof diaDeEstudo>[1]) => <DiaDaSemana dia={diaDeEstudo('2027-01-17', itens, { de_estudo: false })} />;
  const cartoes = (no: ReactNode) => achar(no, (e) => e.props['data-cartao'] === true);

  it('com tarefa, mostra os cartões e não mostra "Livre"', () => {
    const arvore = coluna([null, ['Mat', 'Porcentagem'], null]);
    expect(cartoes(arvore)).toHaveLength(1);
    expect(texto(arvore)).toContain('Porcentagem');
    expect(texto(arvore)).not.toContain('Livre');
    // a tarefa fica no bloco dela: as três células continuam na coluna
    expect(achar(arvore, (e) => 'data-celula' in e.props)).toHaveLength(3);
  });

  it('vazio, mostra "Livre"', () => {
    const arvore = coluna([null, null, null]);
    expect(cartoes(arvore)).toHaveLength(0);
    expect(texto(arvore)).toContain('Livre');
  });
});
