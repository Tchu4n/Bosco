import { describe, expect, it, vi } from 'vitest';

import type { Aberta, Efeito_Serialize } from '../../bindings';
import { destinoDe, escolhaDoPadrao, fraseDoEfeito, linhaFilaAnda, linhaTempoLivre, resolver, tituloDoEfeito, todasFilaAnda } from './ficou-de-ontem';

const aberta = (assunto: number, materia = 'Matemática', padrao: Aberta['padrao'] = 'TempoLivre'): Aberta => ({
  tarefa: { dia: '2027-01-11', bloco: 0, assunto, parte: 1 },
  nome: `Tarefa ${assunto}`,
  materia,
  materia_cor: 'materia/mat',
  minutos: 70,
  padrao,
});
const efeito = (nome: string, dias: number, termina: string | null = null): Efeito_Serialize => ({ materia: 1, nome, dias, termina });

describe('textos do efeito (só apresentação dos números do núcleo)', () => {
  it('dias = 0: não atrasa; senão, termina N dia(s) depois, com a data', () => {
    expect(fraseDoEfeito(efeito('Matemática', 0))).toBe('Matemática não atrasa');
    expect(fraseDoEfeito(efeito('Física', 1, '2027-08-12'))).toBe('Física termina 1 dia depois (12 ago)');
    expect(fraseDoEfeito(efeito('Física', 3, '2027-08-14'))).toBe('Física termina 3 dias depois (14 ago)');
    expect(fraseDoEfeito(efeito('Física', -2))).toBe('Física termina 2 dias antes');
  });

  it('o título soma as matérias afetadas; sem nenhuma, diz que não atrasa', () => {
    expect(tituloDoEfeito([efeito('Matemática', 0), efeito('Física', 1, '2027-08-12')], [aberta(1), aberta(2, 'Física')])).toBe('Física termina 1 dia depois (12 ago)');
    expect(tituloDoEfeito([], [aberta(1)])).toBe('Matemática não atrasa');
    expect(tituloDoEfeito([], [aberta(1), aberta(2, 'Física')])).toBe('Nenhuma matéria atrasa');
  });

  it('a linha do tempo livre e a da fila anda', () => {
    expect(linhaTempoLivre(['2027-01-16', 1], 'Matemática', ['Manhã', 'Tarde'])).toBe('Sábado 16, tarde: o tempo livre da semana. A fila de Matemática não muda.');
    expect(linhaTempoLivre(null, 'Matemática', [])).toBe('Não há tempo livre até a data limite: a tarefa volta para a fila.');
    expect(linhaFilaAnda(efeito('Matemática', 1, '2027-08-12'), 'Matemática')).toBe('Volta para o início da fila de Matemática, que termina 1 dia depois (12 ago).');
    expect(linhaFilaAnda(efeito('Matemática', 0), 'Matemática')).toBe('Volta para o início da fila de Matemática, que não atrasa.');
  });
});

describe('escolhas', () => {
  it('a escolha vem do padrão e vira o destino do comando', () => {
    expect(destinoDe(escolhaDoPadrao('FilaAnda'))).toBe('FilaAnda');
    expect(destinoDe(escolhaDoPadrao({ Dia: { dia: '2027-01-14', bloco: 1 } }))).toEqual({ Dia: { dia: '2027-01-14', bloco: 1 } });
    expect(destinoDe({ tipo: 'Dia', bloco: 0 })).toBeUndefined(); // dia ainda sem data
  });
});

describe('resolver', () => {
  it('manda a tarefa e o destino de cada escolha, com agora, uma vez só', async () => {
    const c = { resolverFicouDeOntem: vi.fn().mockResolvedValue(null) };
    const tarefas = [aberta(1), aberta(2)];
    await resolver(c, tarefas, [{ tipo: 'TempoLivre', bloco: 0 }, { tipo: 'Dia', dia: '2027-01-14', bloco: 2 }], '2027-01-12T06:12:00');
    expect(c.resolverFicouDeOntem).toHaveBeenCalledOnce();
    expect(c.resolverFicouDeOntem).toHaveBeenCalledWith(
      [
        [tarefas[0].tarefa, 'TempoLivre'],
        [tarefas[1].tarefa, { Dia: { dia: '2027-01-14', bloco: 2 } }],
      ],
      '2027-01-12T06:12:00',
    );
  });

  it('o X e o Esc: tudo FilaAnda', async () => {
    const c = { resolverFicouDeOntem: vi.fn().mockResolvedValue(null) };
    const tarefas = [aberta(1), aberta(2)];
    await resolver(c, tarefas, todasFilaAnda(tarefas), '2027-01-12T06:12:00');
    expect(c.resolverFicouDeOntem).toHaveBeenCalledWith(tarefas.map((t) => [t.tarefa, 'FilaAnda']), '2027-01-12T06:12:00');
  });
});
