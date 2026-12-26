import { Alert, Modal, ScrollArea } from '@mantine/core';
import { PersonSimpleRunIcon } from '@phosphor-icons/react';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { Aberta_Serialize, Efeito_Serialize, FicouDeOntem_Serialize } from '../../bindings';
import { EscolherNoCalendario } from '../../componentes/CalendarioDoMes';
import { CampoData } from '../assistente/Campos';
import { JanelaFicouDeOntem } from './FicouDeOntem';
import type { Escolha } from './ficou-de-ontem';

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
const radios = (arvore: ReactNode) => achar(arvore, (e) => e.props.name === 'destino');
const desc = (o: El) => texto(o.props.description as ReactNode);
const rotulo = (o: El) => texto(o.props.label as ReactNode);

const aberta = (assunto: number, nome: string, materia: string, minutos: number): Aberta_Serialize => ({
  tarefa: { dia: '2027-01-11', bloco: 0, assunto, parte: 1 },
  nome,
  materia,
  materia_cor: 'materia/mat',
  minutos,
  padrao: 'TempoLivre',
  tempo_livre: ['2027-01-16', 1],
});
const desdeHoje = [{ desde: '2027-01-12', nomes: ['Manhã', 'Tarde', 'Noite'] }];
// a rotina muda amanhã: sai a Tarde e entra a Madrugada
const mudaAmanha = [...desdeHoje, { desde: '2027-01-13', nomes: ['Madrugada', 'Manhã', 'Noite'] }];
const um: FicouDeOntem_Serialize = { dia: '2027-01-11', tarefas: [aberta(1, 'Razão e proporção — 15 questões', 'Matemática', 70)], tempo_livre: ['2027-01-16', 1], blocos: desdeHoje, blocos_acabados: [], limite: '2027-08-08' };
const tres: FicouDeOntem_Serialize = { dia: '2027-01-11', tarefas: [um.tarefas[0], aberta(2, 'Escalas termométricas', 'Física', 60), aberta(3, 'Citoplasma 1 e 2', 'Biologia', 90)], tempo_livre: ['2027-01-16', 1], blocos: desdeHoje, blocos_acabados: [], limite: '2027-08-08' };
const efeito = (nome: string, dias: number, termina: string | null = null, passa_do_limite = false): Efeito_Serialize => ({ materia: 1, nome, dias, blocos: 0, termina, passa_do_limite, passa_do_evento: termina === null, apertada: false, perde: dias > 0 });
const livre: Escolha = { tipo: 'TempoLivre', bloco: 0 };

const base = {
  escolhas: [livre],
  efeitos: [efeito('Matemática', 0)],
  efeitoFila: efeito('Matemática', 1, '2027-08-12'),
  cheios: [false],
  podeAplicar: true,
  marcar: vi.fn(),
  aoEscolher: vi.fn(),
  aoParaTodas: vi.fn(),
  aoAplicar: vi.fn(),
  aoFechar: vi.fn(),
};

describe('JanelaFicouDeOntem', () => {
  it('uma tarefa: título com o ícone, a pergunta, o cartão, as 3 opções com o efeito e o aviso Info', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um });
    const t = texto(arvore);
    expect(t).toContain('Ficou de ontem');
    expect(achar(arvore, (e) => e.props.Icone === PersonSimpleRunIcon)).toHaveLength(1);
    expect(t).toContain('Segunda terminou com 1 tarefa aberta. Para onde ela vai?');
    expect(t).toContain('Razão e proporção — 15 questões');
    expect(t).toContain('1h10');
    const opcoes = radios(arvore);
    expect(opcoes.map((o) => rotulo(o))).toEqual(['No próximo tempo livre', 'Num dia que eu escolher', 'A fila anda']);
    expect(desc(opcoes[0])).toBe('Sábado 16, tarde: o tempo livre da semana. A fila de Matemática não muda.');
    expect(desc(opcoes[1])).toBe('Você escolhe o dia e o bloco.');
    expect(desc(opcoes[2])).toBe('Volta para o início da fila de Matemática, que termina 1 dia depois (12 ago).');
    expect(opcoes.map((o) => o.props.checked)).toEqual([true, false, false]); // a padrão
    const [info] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'info');
    expect(texto(info)).toContain('Matemática não atrasa');
  });

  it('a opção marcada é a que o núcleo trouxe (FilaAnda quando não há tempo livre) e a 1ª mostra o aviso, sem bloquear', () => {
    const sem = { ...um, tempo_livre: null, tarefas: [{ ...um.tarefas[0], tempo_livre: null }] };
    const arvore = JanelaFicouDeOntem({ ...base, dados: sem, escolhas: [{ tipo: 'FilaAnda', bloco: 0 }] });
    const opcoes = radios(arvore);
    expect(desc(opcoes[0])).toBe('Não há tempo livre até a data limite: a tarefa volta para a fila.');
    expect(opcoes[0].props.disabled).not.toBe(true);
    expect(opcoes.map((o) => o.props.checked)).toEqual([false, false, true]);
  });

  it('escolher uma opção avisa a tela', () => {
    const aoEscolher = vi.fn();
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, aoEscolher });
    (radios(arvore)[2].props.onChange as () => void)();
    expect(aoEscolher).toHaveBeenCalledWith(0, { tipo: 'FilaAnda' });
  });

  it('num dia que eu escolher: aparecem a data e o bloco; com bloco cheio, aviso vermelho e Aplicar continua habilitado', () => {
    const escolhas: Escolha[] = [{ tipo: 'Dia', dia: '2027-01-14', bloco: 1 }];
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, escolhas, cheios: [true] });
    const [campo] = achar(arvore, (e) => e.type === CampoData);
    expect(campo.props.valor).toBe('14 / 01 / 2027');
    expect(texto(botao(arvore, 'Manhã'))).toBe('Manhã');
    expect(texto(botao(arvore, 'Tarde'))).toBe('Tarde');
    expect(texto(botao(arvore, 'Noite'))).toBe('Noite');
    const [vermelho] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'cheio');
    expect(texto(vermelho)).toContain('Dá para aplicar mesmo assim');
    expect(botao(arvore, 'Aplicar').props.disabled).not.toBe(true);
  });

  it('sem bloco cheio não há aviso vermelho; sem data, Aplicar espera', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, escolhas: [{ tipo: 'Dia', bloco: 0 }], podeAplicar: false });
    expect(achar(arvore, (e) => e.props['data-tipo'] === 'cheio')).toHaveLength(0);
    expect(botao(arvore, 'Aplicar').props.disabled).toBe(true);
  });

  it('sem efeito do núcleo (ainda calculando, ou escolha sem data) o aviso Info não aparece', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, efeitos: undefined });
    expect(achar(arvore, (e) => e.props['data-tipo'] === 'info')).toHaveLength(0);
  });

  it('o aviso Info traz, abaixo do título, o uso do tempo livre da semana', () => {
    const info = (tempoLivre: { escolhidos: number; ja_ocupados: number; total: number; passa: boolean } | null) =>
      achar(JanelaFicouDeOntem({ ...base, dados: um, tempoLivre }), (e) => e.type === Alert && e.props.className !== undefined && String(e.props.className).includes('ontemInfo'))[0];
    expect(texto(info({ escolhidos: 70, ja_ocupados: 0, total: 240, passa: false }))).toBe('Matemática não atrasaUsa 1h10 das 4h00 livres da semana. Sobram 2h50.');
    expect(texto(info(null))).toBe('Matemática não atrasa');
  });

  it('passou do tempo livre: o aviso vira alerta com o título próprio, e Aplicar continua habilitado', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, tempoLivre: { escolhidos: 410, ja_ocupados: 290, total: 360, passa: true } });
    const [alerta] = achar(arvore, (e) => e.type === Alert && e.props['data-excede'] === true);
    expect(texto(alerta)).toBe('O tempo livre da semana não dá para tudoUsa 11h40 das 6h00 livres da semana (4h50 já estavam marcadas). Passa 5h40.');
    expect(String(alerta.props.className)).toContain('ontemCheio');
    expect(texto(arvore)).not.toContain('não atrasa');
    expect(botao(arvore, 'Aplicar').props.disabled).not.toBe(true);
  });

  it('Escolher dia: o calendário usa o mesmo caminho de quem digita, com hoje e a data limite do núcleo', () => {
    const aoEscolher = vi.fn();
    const carregarMes = vi.fn();
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, escolhas: [{ tipo: 'Dia', bloco: 0 }], hoje: '2027-01-12', carregarMes, aoEscolher });
    const [cal] = achar(arvore, (e) => e.type === EscolherNoCalendario);
    expect(cal.props.hoje).toBe('2027-01-12');
    expect(cal.props.limite).toBe('2027-08-08');
    (cal.props.aoEscolher as (d: string) => void)('2027-01-14');
    expect(aoEscolher).toHaveBeenCalledWith(0, { dia: '2027-01-14' });
  });

  it('enquanto o efeito não chegou (recalculando, ou dia sem data), o aviso de tempo livre não aparece', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, efeitos: undefined, tempoLivre: { escolhidos: 410, ja_ocupados: 290, total: 360, passa: true } });
    expect(achar(arvore, (e) => e.props['data-excede'] === true)).toHaveLength(0);
    expect(texto(arvore)).not.toContain('não dá para tudo');
  });

  it('a escolha que o núcleo recusa: o aviso Info diz por quê, e não que não atrasa', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, efeitos: undefined, recusa: 'Esse bloco de hoje já acabou: escolha outro bloco ou outro dia.' });
    const [info] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'info');
    expect(texto(info)).toContain('Esse bloco de hoje já acabou');
    expect(texto(info)).not.toContain('não atrasa');
  });

  it('com hoje, a data de outro ano leva o ano: no aviso, na opção da fila e na linha do limite', () => {
    const e = efeito('Matemática', 7, '2028-01-06', true);
    const t = texto(JanelaFicouDeOntem({ ...base, dados: um, hoje: '2026-12-24', efeitos: [e], efeitoFila: e }));
    expect(t).toContain('Matemática termina 7 dias depois (6 jan 2028)');
    expect(t).toContain('que termina 7 dias depois (6 jan 2028).');
    expect(t).toContain('termina 6 jan 2028, a data limite é 8 ago 2027.');
  });

  it('hoje como dia: os blocos que o núcleo diz que acabaram ficam desabilitados; em outro dia, não', () => {
    const dados = { ...um, blocos_acabados: [0, 1] };
    const hoje = JanelaFicouDeOntem({ ...base, dados, hoje: '2027-01-12', escolhas: [{ tipo: 'Dia', dia: '2027-01-12', bloco: 2 }] });
    expect(['Manhã', 'Tarde', 'Noite'].map((b) => botao(hoje, b).props.disabled === true)).toEqual([true, true, false]);
    const outro = JanelaFicouDeOntem({ ...base, dados, hoje: '2027-01-12', escolhas: [{ tipo: 'Dia', dia: '2027-01-13', bloco: 0 }] });
    expect(['Manhã', 'Tarde', 'Noite'].map((b) => botao(outro, b).props.disabled === true)).toEqual([false, false, false]);
  });

  it('a matéria que passa da data limite: linha vermelha com as datas do núcleo, e Aplicar continua habilitado', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, efeitos: [efeito('Física', 3, '2027-08-12', true), efeito('Matemática', 1, '2027-08-01')] });
    const vermelhas = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'limite');
    expect(vermelhas.map((v) => texto(v))).toEqual(['Física passa da data limite: termina 12 ago, a data limite é 8 ago.']);
    expect(botao(arvore, 'Aplicar').props.disabled).not.toBe(true);
  });

  it('uma tarefa: "No próximo tempo livre" diz o bloco que o núcleo deu a ela', () => {
    const dados = { ...um, tarefas: [{ ...um.tarefas[0], tempo_livre: ['2027-01-16', 2] as [string, number] }] };
    expect(desc(radios(JanelaFicouDeOntem({ ...base, dados }))[0])).toBe('Sábado 16, noite: o tempo livre da semana. A fila de Matemática não muda.');
  });

  it('com a rotina mudando amanhã, "Num dia que eu escolher" mostra os blocos do dia: os de hoje para hoje, os novos para depois', () => {
    const botoesDoBloco = (dia: string | undefined) => {
      const arvore = JanelaFicouDeOntem({ ...base, dados: { ...um, blocos: mudaAmanha }, hoje: '2027-01-12', escolhas: [{ tipo: 'Dia', dia, bloco: 0 }] });
      const [grupo] = achar(arvore, (e) => e.props['aria-label'] === 'Bloco');
      return achar(grupo, (e) => typeof e.props.onClick === 'function').map(texto);
    };
    expect(botoesDoBloco(undefined)).toEqual(['Manhã', 'Tarde', 'Noite']);
    expect(botoesDoBloco('2027-01-12')).toEqual(['Manhã', 'Tarde', 'Noite']);
    expect(botoesDoBloco('2027-01-13')).toEqual(['Madrugada', 'Manhã', 'Noite']);
    expect(botoesDoBloco('2027-01-20')).toEqual(['Madrugada', 'Manhã', 'Noite']);
  });

  it('com a rotina mudando amanhã, "No próximo tempo livre" diz o nome do bloco daquele dia', () => {
    const dados = { ...um, blocos: mudaAmanha };
    expect(desc(radios(JanelaFicouDeOntem({ ...base, dados }))[0])).toBe('Sábado 16, manhã: o tempo livre da semana. A fila de Matemática não muda.');
  });

  it('enquanto o núcleo recalcula, o aviso Info guarda a altura do anterior sem mostrá-lo', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, efeitos: undefined, reserva: 'Matemática não atrasa' });
    const [info] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'info');
    expect(info.props['aria-hidden']).toBe(true);
    expect((info.props.style as { visibility?: string }).visibility).toBe('hidden');
  });

  it('Aplicar chama aoAplicar uma vez', () => {
    const aoAplicar = vi.fn();
    (botao(JanelaFicouDeOntem({ ...base, dados: um, aoAplicar }), 'Aplicar').props.onClick as () => void)();
    expect(aoAplicar).toHaveBeenCalledOnce();
  });

  it('várias tarefas: cada uma com seu destino, "Para todas" e o efeito somado; a lista rola por dentro', () => {
    const escolhas: Escolha[] = [livre, { tipo: 'FilaAnda', bloco: 0 }, livre];
    const aoEscolher = vi.fn();
    const aoParaTodas = vi.fn();
    const arvore = JanelaFicouDeOntem({ ...base, dados: tres, escolhas, efeitos: [efeito('Física', 1, '2027-08-12')], cheios: [false, false, false], aoEscolher, aoParaTodas });
    const t = texto(arvore);
    expect(t).toContain('Segunda terminou com 3 tarefas abertas.');
    expect(t).toContain('Para todas');
    expect(radios(arvore)).toHaveLength(0); // as opções em cartões são da janela de uma tarefa
    expect(achar(arvore, (e) => e.props.children === 'Tempo livre' || texto(e) === 'Tempo livre').length).toBeGreaterThanOrEqual(4); // 1 por tarefa + Para todas
    const [info] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'info');
    expect(texto(info)).toContain('Física termina 1 dia depois (12 ago)');
    const filas = achar(arvore, (e) => typeof e.props.onClick === 'function' && texto(e) === 'Fila anda');
    expect(filas).toHaveLength(4);
    (filas[2].props.onClick as () => void)(); // a 2ª tarefa: [0] é o "Para todas"
    expect(aoEscolher).toHaveBeenCalledWith(1, { tipo: 'FilaAnda' });
    (filas[0].props.onClick as () => void)();
    expect(aoParaTodas).toHaveBeenCalledWith('FilaAnda');
    const [modal] = achar(arvore, (e) => e.type === Modal);
    expect(modal.props.scrollAreaComponent).toBe(ScrollArea.Autosize);
  });

  it('40 tarefas cabem na lista (rola dentro da janela)', () => {
    const muitas: FicouDeOntem_Serialize = { ...tres, tarefas: Array.from({ length: 40 }, (_, i) => aberta(i + 1, `Tarefa ${i + 1}`, 'Matemática', 30)) };
    const arvore = JanelaFicouDeOntem({ ...base, dados: muitas, escolhas: muitas.tarefas.map(() => livre), cheios: muitas.tarefas.map(() => false) });
    expect(texto(arvore)).toContain('Segunda terminou com 40 tarefas abertas.');
    expect(achar(arvore, (e) => e.type === Modal)[0].props.scrollAreaComponent).toBe(ScrollArea.Autosize);
  });

  it('o X e o Esc fecham pelo onClose do Modal (o clique fora não); o foco volta; sem "Não perguntar de novo" (D4)', () => {
    const aoFechar = vi.fn();
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, aoFechar });
    const [modal] = achar(arvore, (e) => e.type === Modal);
    expect(modal.props.onClose).toBe(aoFechar);
    expect(modal.props.closeOnEscape).not.toBe(false);
    expect(modal.props.closeOnClickOutside).toBe(false);
    expect(modal.props.withCloseButton).not.toBe(false);
    expect(modal.props.returnFocus).not.toBe(false);
    expect(texto(arvore)).not.toContain('Não perguntar');
  });

  it('falha ao ler o banco para o efeito: título neutro, não "Não deu para aplicar"', () => {
    const arvore = JanelaFicouDeOntem({ ...base, dados: um, falha: 'banco: database is locked' });
    const [alerta] = achar(arvore, (e) => e.type === Alert && e.props['data-tipo'] === 'falha');
    expect(alerta.props.title).toBe('Não deu para calcular o efeito');
    expect(texto(alerta)).toContain('banco: database is locked');
    expect(texto(arvore)).not.toContain('Não deu para aplicar');
  });

  it('mostra o erro do comando e deixa a janela aberta', () => {
    expect(texto(JanelaFicouDeOntem({ ...base, dados: um, erro: 'Esse dia está fora do plano.' }))).toContain('Esse dia está fora do plano.');
  });
});
