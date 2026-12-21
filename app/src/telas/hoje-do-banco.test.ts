import { describe, expect, it, vi } from 'vitest';

import type { BlocoDoDia, Hoje, TarefaDeHoje } from '../bindings';
import { agoraLocal, alternar, chaveDeLeitura, dadosDoDia } from './hoje-do-banco';

const tarefa: TarefaDeHoje = {
  bloco: 0,
  assunto: 1,
  nome: 'Razão e proporção',
  materia: 'Matemática',
  materia_cor: 'materia/mat',
  materia_icone: 'sigma',
  tipo: 'Questoes',
  parte: 1,
  blocos: 2,
  feita: true,
  estado: 'Feita',
  origem: null,
  minutos: 0,
};
const bloco = (nome: string, inicio: string, fim: string, extra: Partial<BlocoDoDia> = {}): BlocoDoDia => ({ nome, inicio, fim, agora: false, tarefas: [], sem_assuntos: [], cronometro_desde: null, minutos_planejados: 0, minutos_feitos: 0, ...extra });

describe('dadosDoDia', () => {
  it('monta os blocos do núcleo na ordem, com o nome, o horário e o período vindos dele', () => {
    const hoje: Hoje = {
      situacao: 'DiaDeEstudo',
      inicio_do_plano: null, arrastadas: [], dia_completo: false,
      blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [tarefa] }), bloco('Tarde', '14:00:00', '18:00:00'), bloco('Noite', '19:00:00', '21:00:00')],
    };
    const dados = dadosDoDia(hoje, '2027-01-11');
    expect(dados.data).toBe('Segunda, 11 de janeiro');
    expect(dados.blocos.map((b) => [b.periodo, b.nome, b.rodape?.horario])).toEqual([
      ['manha', 'Manhã', '06:00–10:50'],
      ['tarde', 'Tarde', '14:00–18:00'],
      ['noite', 'Noite', '19:00–21:00'],
    ]);
    expect(dados.blocos[0].tarefas[0]).toMatchObject({ titulo: 'Razão e proporção (parte 1 de 2)', detalhe: 'Questões', estado: 'feita' });
  });

  it('mostra todos os blocos que o núcleo mandar, com os nomes dele', () => {
    const hoje: Hoje = {
      situacao: 'DiaDeEstudo',
      inicio_do_plano: null, arrastadas: [], dia_completo: false,
      blocos: [bloco('Cedo', '05:00:00', '06:00:00'), bloco('Manhã', '06:00:00', '10:50:00'), bloco('Tarde', '14:00:00', '18:00:00'), bloco('Noite', '19:00:00', '21:00:00'), bloco('Madrugada', '22:00:00', '23:30:00')],
    };
    expect(dadosDoDia(hoje, '2027-01-11').blocos.map((b) => b.nome)).toEqual(['Cedo', 'Manhã', 'Tarde', 'Noite', 'Madrugada']);
  });

  it('usa agora, Atual e sem_assuntos do núcleo', () => {
    const atual: TarefaDeHoje = { ...tarefa, feita: false, estado: 'Atual' };
    const pendente: TarefaDeHoje = { ...tarefa, assunto: 2, feita: false, estado: 'Pendente' };
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, blocos: [bloco('Manhã', '06:00:00', '10:50:00', { agora: true, tarefas: [atual, pendente], sem_assuntos: [{ id: 7, nome: 'Física' }] })] };
    const b = dadosDoDia(hoje, '2027-01-11').blocos[0];
    expect(b.agora).toBe(true);
    expect(b.tarefas.map((t) => t.estado)).toEqual(['atual', 'pendente']);
    expect(b.semAssuntos).toEqual([{ id: 7, nome: 'Física' }]);
  });

  it('a cor da matéria vem do token do tema; sem token, uma cor neutra do tema', () => {
    const hoje: Hoje = {
      situacao: 'DiaDeEstudo',
      inicio_do_plano: null, arrastadas: [], dia_completo: false,
      blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [tarefa, { ...tarefa, assunto: 2, materia_cor: '', materia_icone: '' }] })],
    };
    const [com, sem] = dadosDoDia(hoje, '2027-01-11').blocos[0].tarefas.map((t) => t.materia);
    expect([com.cor, com.corTexto]).toEqual(['var(--materia-mat)', 'var(--materia-mat-texto)']);
    expect(sem.cor).not.toContain('materia-)');
    expect(sem.corTexto).not.toContain('materia-');
  });

  it('as ações recebem a tarefa do núcleo e a matéria sem assuntos', () => {
    const alternarTarefa = vi.fn();
    const adicionar = vi.fn();
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [tarefa], sem_assuntos: [{ id: 7, nome: 'Física' }] })] };
    const b = dadosDoDia(hoje, '2027-01-11', { alternar: alternarTarefa, adicionar }).blocos[0];
    b.tarefas[0].aoAlternar?.();
    b.aoAdicionarAssuntos?.({ id: 7, nome: 'Física' });
    expect(alternarTarefa).toHaveBeenCalledWith(tarefa);
    expect(adicionar).toHaveBeenCalledWith({ id: 7, nome: 'Física' });
  });

  it.each([
    ['DiaLivre', 'Hoje é dia livre'],
    ['SoSimulados', 'dia de simulados'],
    ['AntesDoInicio', 'ainda não começou'],
    ['DepoisDoLimite', 'data limite'],
  ] as const)('%s: uma frase e nenhum bloco', (situacao, trecho) => {
    const dados = dadosDoDia({ situacao, blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false }, '2027-01-10');
    expect(dados.blocos).toEqual([]);
    expect(dados.frase).toContain(trecho);
  });

  it('antes do início diz quando o plano começa', () => {
    const dados = dadosDoDia({ situacao: 'AntesDoInicio', blocos: [], inicio_do_plano: '2026-12-21', arrastadas: [], dia_completo: false }, '2026-12-20');
    expect(dados.frase).toBe('Seu plano começa segunda, 21 de dezembro.');
  });

  it('dia de estudo não tem a frase de dia sem blocos', () => {
    expect(dadosDoDia({ situacao: 'DiaDeEstudo', blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false }, '2027-01-11').frase).toBeUndefined();
  });
});

const AGORA = '2027-01-11T09:00:00';

describe('alternar', () => {
  const comandos = () => ({ marcarFeita: vi.fn().mockResolvedValue(null), desmarcarFeita: vi.fn().mockResolvedValue(null) });
  const id = { dia: '2027-01-11', bloco: 0, assunto: 1, parte: 1 };

  it('tarefa pendente chama marcar_feita com o dia, o bloco, o assunto e a parte', async () => {
    const c = comandos();
    const texto = await alternar(c, '2027-01-11', { ...tarefa, feita: false, estado: 'Pendente' }, AGORA);
    expect(c.marcarFeita).toHaveBeenCalledWith(id, AGORA);
    expect(c.desmarcarFeita).not.toHaveBeenCalled();
    expect(texto).toContain('Razão e proporção');
  });

  it('tarefa feita chama desmarcar_feita', async () => {
    const c = comandos();
    await alternar(c, '2027-01-11', tarefa, AGORA);
    expect(c.desmarcarFeita).toHaveBeenCalledWith(id, AGORA);
    expect(c.marcarFeita).not.toHaveBeenCalled();
  });
});

describe('chaveDeLeitura', () => {
  it('muda com a versão dos dados e com o minuto, não com o segundo', () => {
    expect(chaveDeLeitura('7', '2027-01-11T23:59:01')).toBe(chaveDeLeitura('7', '2027-01-11T23:59:58'));
    expect(chaveDeLeitura('7', '2027-01-11T23:59:58')).not.toBe(chaveDeLeitura('7', '2027-01-12T00:00:00'));
    expect(chaveDeLeitura('7', '2027-01-11T10:00:00')).not.toBe(chaveDeLeitura('8', '2027-01-11T10:00:00'));
  });
});

describe('agoraLocal', () => {
  it('escreve a data e a hora locais como o comando espera', () => {
    expect(agoraLocal(new Date(2027, 0, 11, 9, 5, 3))).toBe('2027-01-11T09:05:03');
  });
});
