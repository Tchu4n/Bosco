import { MantineProvider } from '@mantine/core';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { Rascunho_Serialize } from '../bindings';
import { Assistente } from '../telas/assistente/Assistente';
import { CascaView } from '../telas/Casca';
import { BotoesDaJanela, BotoesView } from './BotoesDaJanela';

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({ minimize: vi.fn(), toggleMaximize: vi.fn(), close: vi.fn(), isMaximized: async () => false, onResized: async () => () => undefined }),
}));

// Sem jsdom: o teste desce pela árvore de elementos, como nos outros.
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const janela = () => ({ minimize: vi.fn(), toggleMaximize: vi.fn(), close: vi.fn() });
const rotulos = (arvore: ReactNode) => achar(arvore, (e) => typeof e.props.rotulo === 'string');
const clicar = (arvore: ReactNode, rotulo: string) => (rotulos(arvore).find((e) => e.props.rotulo === rotulo)?.props.aoClicar as () => void)();

afterEach(() => vi.unstubAllEnvs());

describe('BotoesDaJanela', () => {
  it('Minimizar, Maximizar e Fechar chamam a função certa da janela', () => {
    const j = janela();
    const arvore = BotoesView({ janela: j, maximizada: false });
    expect(rotulos(arvore).map((e) => e.props.rotulo)).toEqual(['Minimizar', 'Maximizar', 'Fechar']);
    clicar(arvore, 'Minimizar');
    clicar(arvore, 'Maximizar');
    clicar(arvore, 'Fechar');
    expect(j.minimize).toHaveBeenCalledTimes(1);
    expect(j.toggleMaximize).toHaveBeenCalledTimes(1);
    expect(j.close).toHaveBeenCalledTimes(1);
  });

  it('com a janela maximizada, o botão do meio é Restaurar', () => {
    const j = janela();
    const arvore = BotoesView({ janela: j, maximizada: true });
    expect(rotulos(arvore).map((e) => e.props.rotulo)).toEqual(['Minimizar', 'Restaurar', 'Fechar']);
    clicar(arvore, 'Restaurar');
    expect(j.toggleMaximize).toHaveBeenCalledTimes(1);
  });

  it('no modo teste os botões não aparecem; fora dele, sim', () => {
    const html = () => renderToStaticMarkup(<MantineProvider><BotoesDaJanela /></MantineProvider>);
    vi.stubEnv('MODE', 'teste');
    expect(html()).not.toContain('aria-label');
    vi.stubEnv('MODE', 'production');
    expect(html()).toContain('aria-label="Fechar"');
  });
});

describe('Casca', () => {
  it('a barra de pílulas e o topo do menu são área de arrastar; botões e pílulas dentro não', () => {
    const arvore = CascaView({ pilulas: [['Semana', (() => null) as never]], naoLidas: 0, recolhido: false, aoRecolher: vi.fn() });
    const areas = achar(arvore, (e) => 'data-tauri-drag-region' in e.props);
    expect(areas.map((e) => e.type)).toEqual(['div', 'header']);
    const dentro = areas.flatMap((a) => achar(a.props.children as ReactNode, (e) => 'data-tauri-drag-region' in e.props));
    expect(dentro).toHaveLength(0);
  });
});

describe('Assistente', () => {
  it('o topo das perguntas e a barra da janela são área de arrastar; nada dentro delas é', () => {
    const r: Rascunho_Serialize = {
      versao: 1, modelo: 'Enem', passo: 1, perfil: { nome: '', aniversario: null }, nome_plano: '', inicio: '2027-01-04', limite: null,
      reta_final: 'Sem', materias: [], blocos: [], dias_ativos: [1], tempo_livre_minutos_semana: 0, uso_do_periodo: 'Variado',
    };
    vi.stubEnv('MODE', 'production');
    const html = renderToStaticMarkup(<MantineProvider><Assistente rascunho={r} aoSair={vi.fn()} aoComecar={vi.fn()} /></MantineProvider>);
    // sem DOM: anda pelas tags e guarda a profundidade de cada área de arrastar
    const vazias = new Set(['input', 'img', 'br', 'hr', 'path']);
    let fundo = 0;
    const areas: number[] = [];
    for (const [, fecha, nome, resto] of html.matchAll(/<(\/?)([a-z0-9]+)([^>]*)>/g)) {
      if (fecha) { fundo--; continue; }
      if (resto.includes('data-tauri-drag-region')) areas.push(fundo);
      if (!vazias.has(nome) && !resto.endsWith('/')) fundo++;
    }
    expect(areas).toHaveLength(2);
    // aninhada seria uma área com outra aberta antes dela e ainda não fechada
    const abre = [...html.matchAll(/<(\/?)([a-z0-9]+)([^>]*)>/g)];
    let aberta: number | undefined;
    let nivel = 0;
    for (const [, fecha, nome, resto] of abre) {
      if (fecha) { nivel--; if (aberta === nivel) aberta = undefined; continue; }
      if (resto.includes('data-tauri-drag-region')) { expect(aberta).toBeUndefined(); aberta = nivel; }
      if (!vazias.has(nome) && !resto.endsWith('/')) nivel++;
    }
  });
});
