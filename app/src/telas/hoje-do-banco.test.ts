import { describe, expect, it } from 'vitest';

import type { Hoje } from '../bindings';
import { agoraLocal, dadosDoDia } from './hoje-do-banco';

const tarefa = {
  bloco: 0,
  assunto: 1,
  nome: 'Razão e proporção',
  materia: 'Matemática',
  materia_cor: 'materia/mat',
  materia_icone: 'Calculator',
  tipo: 'Aula' as const,
  parte: 1,
  blocos: 2,
  feita: true,
  estado: 'Feita' as const,
};

describe('dadosDoDia', () => {
  it('monta os blocos do núcleo na ordem, com o nome e o estado da tarefa', () => {
    const hoje: Hoje = {
      situacao: 'DiaDeEstudo',
      blocos: [
        { nome: 'Manhã', inicio: '06:00:00', fim: '10:50:00', agora: false, tarefas: [tarefa], sem_assuntos: [] },
        { nome: 'Tarde', inicio: '14:00:00', fim: '18:00:00', agora: false, tarefas: [], sem_assuntos: [] },
      ],
    };
    const dados = dadosDoDia(hoje, '2027-01-11');
    expect(dados.data).toBe('Segunda, 11 de janeiro');
    expect(dados.blocos.map((b) => [b.periodo, b.nome])).toEqual([
      ['manha', 'Manhã'],
      ['tarde', 'Tarde'],
    ]);
    expect(dados.blocos[0].tarefas[0]).toMatchObject({
      titulo: 'Razão e proporção (parte 1 de 2)',
      estado: 'feita',
    });
  });

  it('dia sem blocos (fora do plano) vira tela sem blocos, sem erro', () => {
    expect(dadosDoDia({ situacao: 'DiaLivre', blocos: [] }, '2027-01-10').blocos).toEqual([]);
  });
});

describe('agoraLocal', () => {
  it('escreve a data e a hora locais como o comando espera', () => {
    expect(agoraLocal(new Date(2027, 0, 11, 9, 5, 3))).toBe('2027-01-11T09:05:03');
  });
});
