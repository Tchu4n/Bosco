import { isValidElement, type ReactElement, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { Bloco } from './Bloco';

// Sem jsdom (nenhuma dependência nova): o componente é função pura; o teste desce pela árvore.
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

describe('Bloco', () => {
  it('matéria sem assuntos mostra "<Matéria> · sem assuntos ainda" e Adicionar assuntos', () => {
    const adicionar = vi.fn();
    const arvore = Bloco({ periodo: 'tarde', nome: 'Tarde', agora: false, tarefas: [], revisoes: [], semAssuntos: [{ id: 7, nome: 'Física' }], aoAdicionarAssuntos: adicionar });
    const todo = achar(arvore, () => true).map((e) => texto(e));
    expect(todo.some((t) => t.includes('Física · sem assuntos ainda'))).toBe(true);
    const botao = achar(arvore, (e) => typeof e.props.onClick === 'function' && texto(e) === 'Adicionar assuntos')[0];
    (botao.props.onClick as () => void)();
    expect(adicionar).toHaveBeenCalledWith({ id: 7, nome: 'Física' });
  });

  it('sem matéria sem assuntos, não mostra nada disso', () => {
    const arvore = Bloco({ periodo: 'manha', nome: 'Manhã', agora: false, tarefas: [], revisoes: [] });
    expect(achar(arvore, () => true).map((e) => texto(e)).join('|')).not.toContain('sem assuntos ainda');
  });

  it('o de Revisão diz "Noite · Revisão", com "· agora" no fim quando é o bloco em andamento', () => {
    const bloco = (extra: { agora: boolean; revisao?: boolean }) => Bloco({ periodo: 'noite', nome: 'Noite', tarefas: [], revisoes: [], ...extra });
    for (const [extra, etiqueta, rotulo] of [
      [{ agora: false, revisao: true }, 'Noite · Revisão', 'Noite, Revisão'],
      [{ agora: true, revisao: true }, 'Noite · Revisão · agora', 'Noite, Revisão, agora'],
      [{ agora: true }, 'Noite · agora', 'Noite, agora'],
      [{ agora: false }, 'Noite', 'Noite'],
    ] as const) {
      const arvore = bloco(extra);
      expect(arvore.props['aria-label']).toBe(rotulo);
      expect(achar(arvore, (e) => e.type === 'div').map((e) => texto(e))).toContain(etiqueta);
    }
  });

  it('bloco estourado: o rodapé traz o aviso e o texto "4h50 de 4h00 — 50 min a mais"', () => {
    const arvore = Bloco({ periodo: 'tarde', nome: 'Tarde', agora: true, tarefas: [], revisoes: [], rodape: { horario: '14:00–18:00', planejado: '4h50 de 4h00 — 50 min a mais', excesso: true } });
    expect(achar(arvore, (e) => e.props['aria-label'] === 'Passou do planejado')).toHaveLength(1);
    expect(achar(arvore, () => true).map((e) => texto(e)).join('|')).toContain('4h50 de 4h00 — 50 min a mais');
  });
});
