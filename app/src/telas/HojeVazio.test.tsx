import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { HojeVazio } from './HojeVazio';
import { mostraHojeVazio } from './escolher-tela';

// Sem jsdom (nenhuma dependência nova): o componente é função pura, então o teste desce pela
// árvore de elementos que ele devolve, sem montar nada.
function achar(no: ReactNode, aceita: (e: ReactElement<Record<string, unknown>>) => boolean, achados: ReactElement<Record<string, unknown>>[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}
const texto = (no: ReactNode): string =>
  Array.isArray(no) ? no.map((n) => texto(n as ReactNode)).join('') : isValidElement<{ children?: ReactNode }>(no) ? texto(no.props.children) : typeof no === 'string' ? no : '';
const botoes = (arvore: ReactNode) => achar(arvore, (e) => typeof e.props.onClick === 'function' && texto(e) !== '');
const botao = (arvore: ReactNode, rotulo: string) => botoes(arvore).find((b) => texto(b) === rotulo);
const todoTexto = (arvore: ReactNode) => achar(arvore, () => true).map((e) => texto(e)).join('|');

describe('HojeVazio', () => {
  it('sem rascunho mostra Usar modelo ENEM e Criar do zero, e não o Continuar', () => {
    const arvore = HojeVazio({ temRascunho: false, aoEscolher: vi.fn(), aoContinuar: vi.fn() });
    expect(botao(arvore, 'Usar modelo ENEM')).toBeDefined();
    expect(botao(arvore, 'Criar do zero')).toBeDefined();
    expect(botao(arvore, 'Continuar configuração')).toBeUndefined();
    expect(todoTexto(arvore)).toContain('Seu dia ainda está em branco');
  });

  it('com rascunho mostra só o Continuar configuração', () => {
    const arvore = HojeVazio({ temRascunho: true, aoEscolher: vi.fn(), aoContinuar: vi.fn() });
    expect(botao(arvore, 'Continuar configuração')).toBeDefined();
    expect(botao(arvore, 'Usar modelo ENEM')).toBeUndefined();
    expect(botao(arvore, 'Criar do zero')).toBeUndefined();
  });

  it('cada botão chama o callback certo', () => {
    const aoEscolher = vi.fn();
    const aoContinuar = vi.fn();
    const sem = HojeVazio({ temRascunho: false, aoEscolher, aoContinuar });
    (botao(sem, 'Usar modelo ENEM')?.props.onClick as () => void)();
    expect(aoEscolher).toHaveBeenLastCalledWith('Enem');
    (botao(sem, 'Criar do zero')?.props.onClick as () => void)();
    expect(aoEscolher).toHaveBeenLastCalledWith('DoZero');
    const com = HojeVazio({ temRascunho: true, aoEscolher, aoContinuar });
    (botao(com, 'Continuar configuração')?.props.onClick as () => void)();
    expect(aoContinuar).toHaveBeenCalledTimes(1);
    expect(aoEscolher).toHaveBeenCalledTimes(2);
  });
});

describe('mostraHojeVazio', () => {
  it('decide pela situação: só SemPlano abre o Hoje vazio, mesmo com rascunho sobrando', () => {
    expect(mostraHojeVazio('SemPlano')).toBe(true);
    for (const s of ['AntesDoInicio', 'DiaDeEstudo', 'DiaLivre', 'DepoisDoLimite'] as const) {
      expect(mostraHojeVazio(s)).toBe(false);
    }
  });
});
