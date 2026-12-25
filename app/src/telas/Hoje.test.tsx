import { Children, isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it } from 'vitest';

import { Bloco } from '../componentes/Bloco';
import { Hoje } from './Hoje';
import type { DadosHoje } from './tipos';

// Sem jsdom (nenhuma dependência nova): o teste desce pela árvore que o componente devolve.
const blocos = (no: ReactNode): ReactElement[] =>
  Children.toArray(no).flatMap((n) => (!isValidElement<{ children?: ReactNode }>(n) ? [] : n.type === Bloco ? [n] : blocos(n.props.children)));

describe('Hoje', () => {
  it('dois blocos depois das 18h têm chaves diferentes, para o React não confundir um com o outro', () => {
    const bloco = (nome: string) => ({ periodo: 'noite' as const, nome, agora: false, tarefas: [], revisoes: [] });
    const dados: DadosHoje = { data: 'Sexta, 25 de dezembro', naoLidas: 0, blocos: [bloco('Noite'), bloco('Madrugada')] };
    const chaves = blocos(Hoje({ dados })).map((b) => b.key);
    expect(chaves).toHaveLength(2);
    expect(new Set(chaves).size).toBe(2);
  });
});
