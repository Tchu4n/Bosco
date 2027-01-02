import { describe, expect, it, vi } from 'vitest';

import type { Arrasto, BlocoDoDia, Hoje, TarefaDeHoje } from '../bindings';
import type { DadosQuestoes, DadosRevisoes, Materia } from './tipos';
import { agoraLocal, alternar, alternarFixa, arrastosVigentes, chaveDeLeitura, dadosDoDia, fechouODia, ficouAoMudarODia, novosArrastos, prenderArrasto, marcarDesfeito } from './hoje-do-banco';

const tarefa: TarefaDeHoje = {
  bloco: 0,
  assunto: 1,
  nome: 'Razão e proporção',
  materia_id: 1,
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
const bloco = (nome: string, inicio: string, fim: string, extra: Partial<BlocoDoDia> = {}): BlocoDoDia => ({ nome, inicio, fim, agora: false, revisao: false, simulado: false, tarefas: [], atividade: null, sem_assuntos: [], cronometro_desde: null, minutos_planejados: 0, minutos_feitos: 0, ...extra });

describe('dadosDoDia', () => {
  it('monta os blocos do núcleo na ordem, com o nome, o horário e o período vindos dele', () => {
    const hoje: Hoje = {
      situacao: 'DiaDeEstudo',
      inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '',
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
      inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '',
      blocos: [bloco('Cedo', '05:00:00', '06:00:00'), bloco('Manhã', '06:00:00', '10:50:00'), bloco('Tarde', '14:00:00', '18:00:00'), bloco('Noite', '19:00:00', '21:00:00'), bloco('Madrugada', '22:00:00', '23:30:00')],
    };
    expect(dadosDoDia(hoje, '2027-01-11').blocos.map((b) => b.nome)).toEqual(['Cedo', 'Manhã', 'Tarde', 'Noite', 'Madrugada']);
  });

  it('usa agora, Atual e sem_assuntos do núcleo', () => {
    const atual: TarefaDeHoje = { ...tarefa, feita: false, estado: 'Atual' };
    const pendente: TarefaDeHoje = { ...tarefa, assunto: 2, feita: false, estado: 'Pendente' };
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '', blocos: [bloco('Manhã', '06:00:00', '10:50:00', { agora: true, tarefas: [atual, pendente], sem_assuntos: [{ id: 7, nome: 'Física' }] })] };
    const b = dadosDoDia(hoje, '2027-01-11').blocos[0];
    expect(b.agora).toBe(true);
    expect(b.tarefas.map((t) => t.estado)).toEqual(['atual', 'pendente']);
    expect(b.semAssuntos).toEqual([{ id: 7, nome: 'Física' }]);
  });

  it('a cor da matéria vem do token do tema; sem token, uma cor neutra do tema', () => {
    const hoje: Hoje = {
      situacao: 'DiaDeEstudo',
      inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '',
      blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [tarefa, { ...tarefa, assunto: 2, materia_cor: '', materia_icone: '' }] })],
    };
    const [com, sem] = dadosDoDia(hoje, '2027-01-11').blocos[0].tarefas.map((t) => t.materia as Materia);
    expect([com.cor, com.corTexto]).toEqual(['var(--materia-mat)', 'var(--materia-mat-texto)']);
    expect(sem.cor).not.toContain('materia-)');
    expect(sem.corTexto).not.toContain('materia-');
  });

  it('a marca de Revisão é a do núcleo, e as questões vão só ao bloco que ele diz', () => {
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '', blocos: [bloco('Manhã', '06:00:00', '10:50:00', { revisao: true }), bloco('Tarde', '14:00:00', '18:00:00'), bloco('Noite', '19:00:00', '21:00:00', { revisao: true })] };
    const questoes = { noHoje: { bloco: 2, abertas: [], mais: 0, respondidas: [] }, aberto: false } as unknown as DadosQuestoes;
    const { blocos } = dadosDoDia(hoje, '2027-01-11', undefined, undefined, questoes);
    expect(blocos.map((b) => b.revisao)).toEqual([true, false, true]);
    expect(blocos.map((b) => b.questoes)).toEqual([undefined, undefined, questoes]);
    // o número de um bloco que não é de Revisão não recebe a lista
    const fora = { ...questoes, noHoje: { ...questoes.noHoje, bloco: 1 } };
    expect(dadosDoDia(hoje, '2027-01-11', undefined, undefined, fora).blocos.map((b) => b.questoes)).toEqual([undefined, undefined, undefined]);
  });

  it('as revisões vão ao bloco de cada uma, de matéria ou de Revisão', () => {
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '', blocos: [bloco('Manhã', '06:00:00', '10:50:00'), bloco('Tarde', '14:00:00', '18:00:00'), bloco('Noite', '19:00:00', '21:00:00', { revisao: true })] };
    const daManha = { chave: '1' } as DadosRevisoes;
    const daNoite = { chave: 'revisao' } as DadosRevisoes;
    const { blocos } = dadosDoDia(hoje, '2027-01-11', undefined, undefined, undefined, new Map([[0, daManha], [2, daNoite]]));
    expect(blocos.map((b) => b.revisoes)).toEqual([daManha, undefined, daNoite]);
  });

  it('anotar leva a matéria da tarefa e o nome do assunto, sem a parte; a atividade fixa não tem', () => {
    const anotar = vi.fn();
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '', blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [{ ...tarefa, materia_id: 7 }], atividade: { bloco: 0, nome: 'Treino', minutos: 120, feita: false } })] };
    const [t, atividade] = dadosDoDia(hoje, '2027-01-11', { alternar: vi.fn(), alternarAtividade: vi.fn(), anotar }).blocos[0].tarefas;
    expect(t.anotar?.assunto).toBe('Razão e proporção');
    t.anotar?.aoClicar();
    expect(anotar).toHaveBeenCalledWith(7, 'Razão e proporção');
    expect(atividade.anotar).toBeUndefined();
    // sem a janela, não há botão
    expect(dadosDoDia(hoje, '2027-01-11', { alternar: vi.fn(), alternarAtividade: vi.fn() }).blocos[0].tarefas[0].anotar).toBeUndefined();
  });

  it('as ações recebem a tarefa do núcleo e a matéria sem assuntos', () => {
    const alternarTarefa = vi.fn();
    const adicionar = vi.fn();
    const hoje: Hoje = { situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '', blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [tarefa], sem_assuntos: [{ id: 7, nome: 'Física' }] })] };
    const b = dadosDoDia(hoje, '2027-01-11', { alternar: alternarTarefa, alternarAtividade: vi.fn(), adicionar }).blocos[0];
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
    const dados = dadosDoDia({ situacao, blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' }, '2027-01-10');
    expect(dados.blocos).toEqual([]);
    expect(dados.frase).toContain(trecho);
  });

  it.each([
    ['Folga', 'Hoje é folga: nada planejado. Aproveite para descansar.'],
    ['Simulado', 'Hoje é dia de simulado.'],
  ] as const)('%s: a frase dela, com os blocos que têm feita ou presa', (situacao, frase) => {
    const dados = dadosDoDia({ situacao, blocos: [bloco('Manhã', '06:00:00', '10:50:00', { tarefas: [tarefa] })], inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' }, '2027-01-12');
    expect(dados.frase).toBe(frase);
    expect(dados.blocos.map((b) => b.nome)).toEqual(['Manhã']);
  });

  describe('dia de revisão', () => {
    const hoje: Hoje = { situacao: 'Revisao', blocos: ['Manhã', 'Tarde'].map((n) => bloco(n, '06:00:00', '10:50:00', { revisao: true })), inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' };
    const ler = (questoes?: DadosQuestoes, revisoes?: Map<number, DadosRevisoes>) => dadosDoDia(hoje, '2027-01-16', undefined, undefined, questoes, revisoes);

    it('diz que é dia de revisão, com todos os blocos', () => {
      const dados = ler({ noHoje: { bloco: 0 } } as DadosQuestoes, new Map());
      expect(dados.frase).toBe('Hoje é dia de revisão.');
      expect(dados.blocos.map((b) => [b.nome, b.revisao])).toEqual([['Manhã', true], ['Tarde', true]]);
      expect(ler(undefined, new Map([[0, {} as DadosRevisoes]])).frase).toBe('Hoje é dia de revisão.');
    });

    it('sem questão nem assunto, diz que não há nada; sem a leitura das listas, não afirma', () => {
      expect(ler(undefined, new Map()).frase).toBe('Hoje é dia de revisão. Nada para revisar hoje.');
      expect(ler().frase).toBe('Hoje é dia de revisão.');
    });
  });

  it('antes do início diz quando o plano começa', () => {
    const dados = dadosDoDia({ situacao: 'AntesDoInicio', blocos: [], inicio_do_plano: '2026-12-21', arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' }, '2026-12-20');
    expect(dados.frase).toBe('Seu plano começa segunda, 21 de dezembro.');
  });

  it('dia de estudo não tem a frase de dia sem blocos', () => {
    expect(dadosDoDia({ situacao: 'DiaDeEstudo', blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' }, '2027-01-11').frase).toBeUndefined();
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

describe('atividade fixa', () => {
  const treino = { bloco: 2, nome: 'Treino', minutos: 120, feita: false };
  // num dia só com a marcada, o núcleo pula os blocos vazios: o número vem da atividade
  const hoje = () => dia([bloco('Noite', '19:00:00', '21:00:00', { atividade: treino })]);

  it('é a linha depois das tarefas, com "Atividade fixa", a duração do bloco e sem matéria', () => {
    const marcar = vi.fn();
    const [linha] = dadosDoDia(hoje(), '2027-01-11', { alternar: vi.fn(), alternarAtividade: marcar }).blocos[0].tarefas;
    expect(linha).toMatchObject({ titulo: 'Treino', detalhe: 'Atividade fixa', duracao: '2h00', estado: 'pendente', chave: 'atividade-2' });
    expect(linha.materia).toBeUndefined();
    linha.aoAlternar?.();
    expect(marcar).toHaveBeenCalledWith(treino);
  });

  it('feita, a linha fica feita', () => {
    const feita = bloco('Noite', '19:00:00', '21:00:00', { atividade: { ...treino, feita: true } });
    expect(dadosDoDia(dia([feita]), '2027-01-11').blocos[0].tarefas[0].estado).toBe('feita');
  });

  it('marcar e desmarcar chamam o comando com o dia e o bloco dela, e dizem o que fizeram', async () => {
    const c = { marcarAtividade: vi.fn().mockResolvedValue(null), desmarcarAtividade: vi.fn().mockResolvedValue(null) };
    expect(await alternarFixa(c, '2027-01-11', treino, AGORA)).toBe('Feita: Treino');
    expect(c.marcarAtividade).toHaveBeenCalledWith('2027-01-11', 2, AGORA);
    expect(c.desmarcarAtividade).not.toHaveBeenCalled();
    expect(await alternarFixa(c, '2027-01-11', { ...treino, feita: true }, AGORA)).toBe('Desmarcada: Treino');
    expect(c.desmarcarAtividade).toHaveBeenCalledWith('2027-01-11', 2, AGORA);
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

const dia = (blocos: BlocoDoDia[], extra: Partial<Hoje> = {}): Hoje => ({ situacao: 'DiaDeEstudo', inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '', blocos, ...extra });

describe('saudação', () => {
  it('mostra a saudação e a frase de contexto do núcleo, sem recalcular', () => {
    const dados = dadosDoDia(dia([], { saudacao: 'Boa noite, Ana', mensagem: '— o último bloco acabou de fechar.' }), '2027-01-11');
    expect(dados.saudacao).toBe('Boa noite, Ana');
    expect(dados.mensagem).toBe('— o último bloco acabou de fechar.');
  });
});

describe('Atrasada', () => {
  it('a linha de baixo diz "Atrasada de <Bloco> · <duração>" e o estado é atrasada', () => {
    const atrasada: TarefaDeHoje = { ...tarefa, bloco: 1, feita: false, estado: 'Atrasada', origem: 'Manhã', minutos: 290 };
    const [t] = dadosDoDia(dia([bloco('Tarde', '14:00:00', '18:00:00', { tarefas: [atrasada] })]), '2027-01-11').blocos[0].tarefas;
    expect(t.estado).toBe('atrasada');
    expect(t.detalhe).toBe('Atrasada de Manhã · 4h50');
  });

  it('abaixo de uma hora a duração sai em minutos', () => {
    const atrasada: TarefaDeHoje = { ...tarefa, feita: false, estado: 'Atrasada', origem: 'Manhã', minutos: 20 };
    expect(dadosDoDia(dia([bloco('Tarde', '14:00:00', '18:00:00', { tarefas: [atrasada] })]), '2027-01-11').blocos[0].tarefas[0].detalhe).toBe('Atrasada de Manhã · 20 min');
  });

  it('marcar a Atrasada manda o bloco em que ela está desenhada', async () => {
    const c = { marcarFeita: vi.fn().mockResolvedValue(null), desmarcarFeita: vi.fn() };
    await alternar(c, '2027-01-11', { ...tarefa, bloco: 1, feita: false, estado: 'Atrasada', origem: 'Manhã' }, AGORA);
    expect(c.marcarFeita).toHaveBeenCalledWith({ dia: '2027-01-11', bloco: 1, assunto: 1, parte: 1 }, AGORA);
  });
});

describe('cronômetro da Atual (D5)', () => {
  const atual: TarefaDeHoje = { ...tarefa, assunto: 2, bloco: 1, feita: false, estado: 'Atual', minutos: 150 };
  const tarde = bloco('Tarde', '14:00:00', '18:00:00', { agora: true, tarefas: [atual], cronometro_desde: '14:00:00' });
  const texto = (agora: string) => dadosDoDia(dia([tarde]), '2027-01-11', undefined, agora).blocos[0].tarefas[0].cronometro;

  it('mostra "0:05 de 2h30" às 14:05 e "0:06 de 2h30" um minuto depois', () => {
    expect(texto('2027-01-11T14:05:00')).toBe('0:05 de 2h30');
    expect(texto('2027-01-11T14:06:00')).toBe('0:06 de 2h30');
  });

  it('passado o tempo da tarefa, continua contando', () => {
    expect(texto('2027-01-11T16:40:30')).toBe('2:40 de 2h30');
  });

  it('só a Atual tem cronômetro, e só com o relógio dado', () => {
    expect(texto(undefined as unknown as string)).toBeUndefined();
    const outra = bloco('Tarde', '14:00:00', '18:00:00', { agora: true, tarefas: [{ ...atual, estado: 'Pendente' }] });
    expect(dadosDoDia(dia([outra]), '2027-01-11', undefined, '2027-01-11T14:05:00').blocos[0].tarefas[0].cronometro).toBeUndefined();
  });
});

describe('rodapé do bloco estourado', () => {
  const rodape = (planejados: number) => dadosDoDia(dia([bloco('Tarde', '14:00:00', '18:00:00', { minutos_planejados: planejados })]), '2027-01-11').blocos[0].rodape;

  it('passou do tempo: "4h50 de 4h00 — 50 min a mais", com o aviso', () => {
    expect(rodape(290)).toEqual({ horario: '14:00–18:00', planejado: '4h50 de 4h00 — 50 min a mais', excesso: true });
  });

  it('o excesso a partir de uma hora sai em "1h10"', () => {
    expect(rodape(310)?.planejado).toBe('5h10 de 4h00 — 1h10 a mais');
  });

  it('dentro do tempo, o rodapé fica como já é', () => {
    expect(rodape(240)).toEqual({ horario: '14:00–18:00' });
  });
});

describe('citação do dia', () => {
  it('a citação do Hoje vem da lista de frases, a mesma o dia todo', () => {
    const d = (data: string) => dadosDoDia(dia([]), data).citacao;
    expect(d('2027-01-11')).toEqual(d('2027-01-11'));
    expect(d('2027-01-11')?.autor).toMatch(/^— /);
    expect(d('2027-01-12')).not.toEqual(d('2027-01-11'));
  });
});

describe('toast do arrasto (D3)', () => {
  const arrasto = (assunto: number, nome: string): Arrasto => ({ tarefa: { dia: '2027-01-11', bloco: 0, assunto, parte: 1 }, nome, de: 'Manhã', para: 'Tarde' });

  it('sai um toast por item, com os nomes como a pessoa escreveu', () => {
    const novos = novosArrastos([arrasto(1, 'Cálculo mental'), arrasto(2, 'Porcentagem')], new Set());
    expect(novos.map((n) => n.texto)).toEqual(['Manhã não terminou · Cálculo mental foi para Tarde', 'Manhã não terminou · Porcentagem foi para Tarde']);
  });

  it('uma vez só por tarefa', () => {
    const lista = [arrasto(1, 'Cálculo mental')];
    const vistos = new Set(novosArrastos(lista, new Set()).map((n) => n.chave));
    expect(novosArrastos(lista, vistos)).toEqual([]);
    expect(novosArrastos([...lista, arrasto(2, 'Porcentagem')], vistos)).toHaveLength(1);
  });

  it('o mesmo assunto em outro dia é outro aviso', () => {
    const vistos = new Set(novosArrastos([arrasto(1, 'A')], new Set()).map((n) => n.chave));
    const amanha = { ...arrasto(1, 'A'), tarefa: { dia: '2027-01-12', bloco: 0, assunto: 1, parte: 1 } };
    expect(novosArrastos([amanha], vistos)).toHaveLength(1);
  });

  it('sai da fila o arrasto que o núcleo não manda mais; o já desfeito fica até fechar', () => {
    const [a, b, c] = novosArrastos([arrasto(1, 'A'), arrasto(2, 'B'), arrasto(3, 'C')], new Set());
    const fila = [a, b, { ...c, desfeito: true }];
    expect(arrastosVigentes(fila, [arrasto(2, 'B')]).map((x) => x.arrasto.nome)).toEqual(['B', 'C']);
  });

  it('o Desfazer chama prender_no_bloco com a célula de origem, sem mudar nada', async () => {
    const c = { prenderNoBloco: vi.fn().mockResolvedValue(null) };
    const a = arrasto(1, 'Cálculo mental');
    await prenderArrasto(c, a);
    expect(c.prenderNoBloco).toHaveBeenCalledExactlyOnceWith(a.tarefa);
  });

  it('se prender falha, o Desfazer do toast volta a valer (e só o dele)', () => {
    const [a, b] = novosArrastos([arrasto(1, 'A'), arrasto(2, 'B')], new Set());
    const clicado = marcarDesfeito([a, b], a.chave, true);
    expect(clicado.map((x) => !!x.desfeito)).toEqual([true, false]);
    expect(marcarDesfeito(clicado, a.chave, false).map((x) => !!x.desfeito)).toEqual([false, false]);
  });
});

describe('dia completo (D6)', () => {
  const antes = dia([]);
  const depois = dia([], { dia_completo: true });

  it('abre quando a marcação fecha o dia', () => {
    expect(fechouODia(antes, depois, { ...tarefa, feita: false })).toBe(true);
  });

  it('não abre ao desmarcar, nem quando o dia já estava dourado, nem se não fechou', () => {
    expect(fechouODia(depois, antes, { ...tarefa, feita: true })).toBe(false);
    expect(fechouODia(depois, depois, { ...tarefa, feita: false })).toBe(false);
    expect(fechouODia(antes, antes, { ...tarefa, feita: false })).toBe(false);
  });
});

describe('a data muda com o app aberto', () => {
  it('a chave de leitura muda na virada do dia, mesmo com a mesma hora e a mesma versão', () => {
    expect(chaveDeLeitura('7', '2027-01-12T23:59:30')).not.toBe(chaveDeLeitura('7', '2027-01-11T23:59:30'));
    expect(chaveDeLeitura('7', '2027-01-12T00:00:00')).not.toBe(chaveDeLeitura('7', '2027-01-11T23:59:59'));
  });
});

describe('nome da pessoa', () => {
  it('vem do núcleo, para a janela do dia completo', () => {
    expect(dadosDoDia({ ...dia([]), nome: 'Fulana' }, '2027-01-11').nome).toBe('Fulana');
  });
});

describe('ficouAoMudarODia', () => {
  const ficou = { dia: '2027-01-11', tarefas: [], tempo_livre: null };
  it('pergunta ao abrir o app e quando a data muda; no mesmo dia não pergunta de novo', async () => {
    const c = { ficouDeOntem: vi.fn().mockResolvedValue(ficou) };
    expect(await ficouAoMudarODia(c, undefined, '2027-01-12T06:12:00')).toEqual({ dia: '2027-01-12', ficou });
    expect(await ficouAoMudarODia(c, '2027-01-12', '2027-01-12T23:59:00')).toBeUndefined();
    expect(c.ficouDeOntem).toHaveBeenCalledTimes(1);
    expect(await ficouAoMudarODia(c, '2027-01-12', '2027-01-13T00:00:00')).toEqual({ dia: '2027-01-13', ficou });
    expect(c.ficouDeOntem).toHaveBeenLastCalledWith('2027-01-13T00:00:00');
  });
});

// Plano 14, tarefa 6: o simulado no Hoje.
describe('o simulado no Hoje', () => {
  const doDia = (situacao: Hoje['situacao'], blocos: BlocoDoDia[] = []): Hoje => ({ situacao, blocos, inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' });
  const acoes = () => ({ alternar: vi.fn(), alternarAtividade: vi.fn(), registrarSimulado: vi.fn() });

  it('o bloco marcado diz Simulado, com a ação, e a tarefa arrastada para ele continua', () => {
    const a = acoes();
    const blocos = [bloco('Manhã', '06:00:00', '10:50:00', { simulado: true, tarefas: [tarefa] }), bloco('Tarde', '14:00:00', '18:00:00')];
    const dados = dadosDoDia(doDia('DiaDeEstudo', blocos), '2027-01-11', a);
    expect(dados.blocos.map((b) => b.simulado)).toEqual([true, false]);
    expect(dados.blocos[0].tarefas).toHaveLength(1); // o simulado não é tarefa
    expect(dados.blocos[0].aoRegistrarSimulado).toBe(a.registrarSimulado);
    expect(dados.aoRegistrarSimulado).toBeUndefined();
  });

  it.each(['Simulado', 'SoSimulados'] as const)('%s: a ação vai junto da frase do dia', (situacao) => {
    const a = acoes();
    expect(dadosDoDia(doDia(situacao), '2027-01-12', a).aoRegistrarSimulado).toBe(a.registrarSimulado);
  });

  it.each(['DiaDeEstudo', 'Folga', 'DiaLivre', 'Revisao', 'AntesDoInicio', 'DepoisDoLimite'] as const)('%s: sem ação na frase', (situacao) => {
    expect(dadosDoDia(doDia(situacao), '2027-01-12', acoes()).aoRegistrarSimulado).toBeUndefined();
  });
});
