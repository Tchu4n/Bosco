import { Tooltip } from '@mantine/core';
import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import type { LinhaDoHistorico } from '../bindings';
import { BotaoAdesivo } from './BotaoAdesivo';
import { Linha } from './HistoricoDeAlteracoes';

// Sem jsdom: a linha é função pura; o teste desce pela árvore. Foco e teclado ficam em tests/historico.spec.ts.
type El = ReactElement<Record<string, unknown>>;
function achar(no: ReactNode, aceita: (e: El) => boolean, achados: El[] = []) {
  if (Array.isArray(no)) no.forEach((n) => achar(n as ReactNode, aceita, achados));
  else if (isValidElement<Record<string, unknown>>(no)) {
    if (aceita(no)) achados.push(no);
    achar(no.props.children as ReactNode, aceita, achados);
  }
  return achados;
}

const linha: LinhaDoHistorico = { lote: 7, autor: 'Pessoa', quando: '2027-01-09T11:12:00Z', acao: 'CriouPlano', impedimento: null };
const montar = (l: LinhaDoHistorico) => {
  const aoDesfazer = vi.fn();
  const arvore = Linha({ linha: l, frase: 'Reordenou a fila de Química', hoje: '2027-01-11', aoDesfazer });
  return { arvore, aoDesfazer, botao: achar(arvore, (e) => e.type === BotaoAdesivo)[0], dica: achar(arvore, (e) => e.type === Tooltip)[0] };
};

describe('Linha do Histórico', () => {
  it('o botão diz o que desfaz e chama com um clique', () => {
    const { botao, dica, aoDesfazer } = montar(linha);
    expect(botao.props['aria-label']).toBe('Desfazer: Reordenou a fila de Química');
    expect(botao.props['aria-disabled']).toBeUndefined();
    expect(dica.props.disabled).toBe(true);
    const clicar = botao.props.onClick as (e: { detail: number }) => void;
    clicar({ detail: 1 });
    clicar({ detail: 0 }); // Enter e Espaço
    expect(aoDesfazer).toHaveBeenCalledTimes(2);
    clicar({ detail: 2 }); // o segundo clique de um clique duplo, já em cima da linha que subiu
    expect(aoDesfazer).toHaveBeenCalledTimes(2);
  });

  it('impedida: aria-disabled, a frase como dica no mouse e no foco, e o clique não faz nada', () => {
    const { arvore, botao, dica, aoDesfazer } = montar({ ...linha, impedimento: 'AssuntoMudou' });
    // o motivo está sempre no HTML, ligado ao botão, com a dica fechada também
    const [motivo] = achar(arvore, (e) => e.props.id === botao.props['aria-describedby']);
    expect(motivo?.props.children).toBe('Este assunto mudou depois');
    expect(botao.props['aria-disabled']).toBe(true);
    expect(botao.props.disabled).toBeUndefined(); // continua no Tab
    expect(dica.props.disabled).toBe(false);
    expect(dica.props.label).toBe('Este assunto mudou depois');
    expect(dica.props.events).toEqual({ hover: true, focus: true, touch: false });
    (botao.props.onClick as (() => void) | undefined)?.();
    expect(aoDesfazer).not.toHaveBeenCalled();
  });
});
