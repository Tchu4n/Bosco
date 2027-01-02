// Página de exemplo (exemplo-hoje.html): o app inteiro (main.tsx) com os comandos trocados por um falso
// (mockIPC), para o teste de interação do Playwright: o Hoje e, pelo menu, o Calendário. Fica fora do app.
// `?situacao=DiaLivre` (ou AntesDoInicio, DepoisDoLimite, SoSimulados) mostra o dia sem blocos;
// `?situacao=Revisao`, os blocos todos de Revisão e sem tarefa.
// `?ficou`: abre com o "Ficou de ontem" e uma tarefa arrastada da Manhã; responder a janela tira o arrasto.
// `?ficoufalha`: o comando do "Ficou de ontem" falha.
// `__iaDesfaz()`: a IA desfaz a resposta com a página aberta; a pergunta volta a valer e o núcleo recusa a fila.
// `?lembretes=N`: N lembretes (2 ou mais: um vencido e os outros de hoje); `?questoes=N`: N questões para refazer.
// `?pendencias=cheio|muitas|vazio|encerrados|virada`: a página Pendências com linhas, em 11/01/2027 (pendencias-exemplo).
// `?pendencias=revisao|revisaoCurta|revisaoLonga`: a Noite e a Madrugada são de Revisão, com as questões na Noite.
// `?agora=Noite` muda o bloco em andamento; `?longo` põe 120 letras e matéria de 24 na tarefa atual.
// `__iaMoveQuestoes(bloco)`: a lista passa para outro bloco de Revisão, e a versão muda.
// `?pendencias=assuntos|assuntosCurto`: revisões no bloco da Manhã; `misto|mistoCheio|assuntosLongo`: no de Revisão.
// `__iaMoveRevisoes(bloco)`: as revisões passam para outro bloco, e a versão muda.
// `__iaApagaRevisao(assunto)`: a IA tira uma revisão sem a versão mudar ainda.
// `__iaMoveTarefa(assunto)`: a tarefa da Manhã passa para a Tarde; `__iaTiraTarefa(assunto)`: ela sai do dia.
// `?falha-lembretes`: a leitura dos lembretes falha; `__lembretesFalham = true`, dali em diante.
// `__iaConcluiTarefa(assunto)`: a IA a conclui sem a versão mudar ainda: marcá-la é recusado.
// `?simulados=cheio|vazio|largo|sem-meta`: a página Simulados (simulados-exemplo); sem o parâmetro, não há categoria.
// `?falha-simulados`: a leitura deles falha; `__simuladosFalham = true`, dali em diante. `__iaApagaSimulado(id)`: a IA apaga um registro sem a versão mudar ainda.
// `__iaMudaSimulado(id, prova)` e `__iaApagaCategoriaDeSimulado(id)`: idem. `?lento-lugar`: a resposta de que o registro vai para a 2ª vez demora.
// `?bloco-simulado=Tarde,Noite`: a grade põe Simulado nesses blocos.
// `?soSegunda`: só 11/01 tem Revisão. `?arrasto`: o toast de uma tarefa arrastada, sem o "Ficou de ontem".
// `__iaApagaLembrete(id)`: a IA apaga um lembrete sem a versão mudar ainda, como se a pessoa clicasse antes da releitura;
// `__iaCriaLembrete(dia)`: a IA cria um para o dia (AAAA-MM-DD), e a versão muda.
const ficouFalha = new URLSearchParams(window.location.search).has('ficoufalha');
import { mockIPC } from '@tauri-apps/api/mocks';

import type { Arrasto, BlocoDoDia, FicouDeOntem_Serialize, Hoje, MudancaNaFila_Serialize, Situacao, TarefaDeHoje } from './bindings';
import { criarFalso, PAGINAS } from './telas/pendencias-exemplo';
import { semanaExemplo } from './telas/semana-exemplo';
import { criarFalsoDeSimulados, PAGINAS_DE_SIMULADOS } from './telas/simulados-exemplo';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[] };
janela.__chamadas = [];

// O falso do núcleo: a tarefa 1 (Manhã) começa feita; marcar/desmarcar grava num histórico que
// `desfazer` e `refazer` percorrem, como o de verdade.
const situacao = (new URLSearchParams(window.location.search).get('situacao') ?? 'DiaDeEstudo') as Situacao;
const feitas = new Set<number>([1]);
// o Treino (atividade fixa da Noite) entra no mesmo histórico, com o número 0
const TREINO = 0;
let versao = 0;
// `?lento` atrasa a gravação e o desfazer; `__gravarFora()` imita a IA gravando de outra conexão (a versão muda).
const lento = new URLSearchParams(window.location.search).has('lento');
(window as unknown as { __gravarFora: () => void }).__gravarFora = () => void versao++;
(window as unknown as { __iaDesfaz: () => void }).__iaDesfaz = () => {
  ficouAberto = true;
  versao++;
};
// Os assuntos de Física que a pessoa criou ou colou; como no núcleo, gravar não muda `versao_dados`.
const novos: string[] = [];
const desfeitos: Passo[] = [];
// assunto da Manhã → o que a IA fez com ele
const mexidas = new Map<number, 'Tarde' | 'fora'>();
let ficouAberto = new URLSearchParams(window.location.search).has('ficou');
const ontem = { dia: '2026-12-20', bloco: 0, assunto: 9, parte: 1 };
const ficou: FicouDeOntem_Serialize = {
  dia: ontem.dia,
  tarefas: [{ tarefa: ontem, nome: 'Funções', materia: 'Matemática', materia_cor: 'materia/mat', minutos: 290, padrao: 'FilaAnda', tempo_livre: null }],
  tempo_livre: null,
  // de 2027 em diante a rotina é outra: sem a Tarde
  blocos: [
    { desde: '2026-12-21', nomes: ['Manhã', 'Tarde', 'Noite', 'Madrugada'] },
    { desde: '2027-01-01', nomes: ['Manhã', 'Noite', 'Madrugada'] },
  ],
  blocos_acabados: [],
  limite: '2027-08-08',
};
const arrasto: Arrasto = { tarefa: { dia: '2026-12-21', bloco: 0, assunto: 2, parte: 1 }, nome: 'Porcentagem', de: 'Manhã', para: 'Tarde' };
type Passo = { refazer: () => void; voltar: () => void };
const historico: Passo[] = [];

const t = (assunto: number, nome: string, materia: string, cor: string): TarefaDeHoje => ({
  bloco: 0, assunto, nome, materia_id: materia === 'Matemática' ? 1 : 7, materia, materia_cor: cor, materia_icone: 'sigma', tipo: 'Aula', parte: 1, blocos: 1,
  feita: feitas.has(assunto), estado: feitas.has(assunto) ? 'Feita' : 'Pendente', origem: null, minutos: 0,
});
const dia = (): Hoje => {
  if (situacao === 'Revisao') {
    const bloco = (nome: string, inicio: string, fim: string): BlocoDoDia => ({ nome, inicio, fim, agora: nome === 'Noite', revisao: true, simulado: false, tarefas: [], atividade: null, sem_assuntos: [], cronometro_desde: null, minutos_planejados: 0, minutos_feitos: 0 });
    return { situacao, blocos: [bloco('Manhã', '06:00:00', '10:50:00'), bloco('Tarde', '14:00:00', '18:00:00'), bloco('Noite', '19:00:00', '21:00:00')], inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' };
  }
  if (situacao !== 'DiaDeEstudo') return { situacao, blocos: [], inicio_do_plano: situacao === 'AntesDoInicio' ? '2026-12-21' : null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' };
  const manha = [t(1, 'Razão e proporção', 'Matemática', 'materia/mat'), t(2, 'Porcentagem', 'Matemática', 'materia/mat'), t(3, 'Leitura livre', 'Antiga', '')];
  const longo = consulta.has('longo');
  if (longo) Object.assign(manha[1], { nome: 'Porcentagem aplicada a descontos sucessivos, juros compostos, lucro sobre o custo e variação de preços no mês de outubro', materia: 'Matemática e Raciocínios', minutos: 70 });
  const agoraEm = consulta.get('agora') ?? 'Manhã';
  const atual = manha.find((x) => !x.feita);
  if (atual && agoraEm === 'Manhã') atual.estado = 'Atual';
  const revisao = pagina?.no_hoje != null && temRevisao(new Date().getDate());
  const bloco = (nome: string, inicio: string, fim: string, extra: Partial<BlocoDoDia> = {}): BlocoDoDia => ({ nome, inicio, fim, agora: nome === agoraEm, revisao: revisao && (nome === 'Noite' || nome === 'Madrugada'), simulado: (consulta.get('bloco-simulado') ?? '').split(',').includes(nome), tarefas: [], atividade: null, sem_assuntos: [], cronometro_desde: null, minutos_planejados: 0, minutos_feitos: 0, ...extra });
  return {
    situacao,
    inicio_do_plano: null, arrastadas: ficouAberto || consulta.has('arrasto') ? [arrasto] : [], dia_completo: false, nome: '', saudacao: '', mensagem: '',
    blocos: [
      bloco('Manhã', '06:00:00', '10:50:00', { tarefas: manha.filter((x) => !mexidas.has(x.assunto)), cronometro_desde: longo ? '06:00:00' : null }),
      bloco('Tarde', '14:00:00', '18:00:00', {
        tarefas: [...manha.filter((x) => mexidas.get(x.assunto) === 'Tarde').map((x) => ({ ...x, bloco: 1 })), ...novos.map((nome, i) => ({ ...t(100 + i, nome, 'Física', 'materia/fis'), bloco: 1 }))],
        sem_assuntos: novos.length > 0 ? [] : [{ id: 7, nome: 'Física' }],
      }),
      bloco('Noite', '19:00:00', '21:00:00', { atividade: { bloco: 2, nome: 'Treino', minutos: 120, feita: feitas.has(TREINO) } }),
      bloco('Madrugada', '22:00:00', '23:30:00'),
    ],
  };
};
const anotar = (refazer: () => void, voltar: () => void) => {
  historico.push({ refazer, voltar });
  desfeitos.length = 0;
};
const gravar = (assunto: number, feita: boolean) => {
  const por = (sim: boolean) => void (sim ? feitas.add(assunto) : feitas.delete(assunto));
  por(feita);
  anotar(() => por(feita), () => por(!feita));
};
const consulta = new URLSearchParams(window.location.search);
const temRevisao = (diaDoMes: number) => !consulta.has('soSegunda') || diaDoMes === 11;
const nada = () => undefined;
// shortcut: dos lembretes, o refazer só marca de novo (não apaga nem salva); trocar quando um teste precisar
const pagina = PAGINAS[consulta.get('pendencias') ?? ''];
const lembretes = criarFalso({ quantas: Number(consulta.get('lembretes') ?? 0), questoes: Number(consulta.get('questoes') ?? 0), base: pagina, gravou: (_texto, voltar, refazer) => anotar(refazer ?? nada, voltar) });
(window as unknown as { __iaApagaLembrete: (id: number) => void }).__iaApagaLembrete = lembretes.apagarFora;
(window as unknown as { __iaMoveQuestoes: (bloco: number) => void }).__iaMoveQuestoes = (bloco) => {
  lembretes.moverQuestoes(bloco);
  versao++;
};
(window as unknown as { __iaMoveRevisoes: (bloco: number) => void }).__iaMoveRevisoes = (bloco) => {
  lembretes.moverRevisoes(bloco);
  versao++;
};
(window as unknown as { __iaApagaRevisao: (assunto: number) => void }).__iaApagaRevisao = lembretes.apagarRevisaoFora;
const mexer = (onde: 'Tarde' | 'fora') => (assunto: number) => {
  mexidas.set(assunto, onde);
  versao++;
};
(window as unknown as { __iaMoveTarefa: (assunto: number) => void }).__iaMoveTarefa = mexer('Tarde');
(window as unknown as { __iaTiraTarefa: (assunto: number) => void }).__iaTiraTarefa = mexer('fora');
(window as unknown as { __iaConcluiTarefa: (assunto: number) => void }).__iaConcluiTarefa = (assunto) => void feitas.add(assunto);
(window as unknown as { __iaApagaCategoria: (id: number) => void }).__iaApagaCategoria = (id) => {
  lembretes.apagarCategoriaFora(id);
  versao++;
};
(window as unknown as { __iaCriaLembrete: (dia: string) => void }).__iaCriaLembrete = (dia) => {
  lembretes.criarFora(dia);
  versao++;
};

const simulados = criarFalsoDeSimulados({ base: PAGINAS_DE_SIMULADOS[consulta.get('simulados') ?? ''], gravou: (voltar, refazer) => anotar(refazer, voltar) });
(window as unknown as { __iaApagaSimulado: (id: number) => void }).__iaApagaSimulado = simulados.apagarFora;
(window as unknown as { __iaMudaSimulado: (id: number, prova: string) => void }).__iaMudaSimulado = simulados.mudarFora;
(window as unknown as { __iaMudaCategoriaDeSimulado: typeof simulados.mudarCategoriaFora }).__iaMudaCategoriaDeSimulado = simulados.mudarCategoriaFora;
(window as unknown as { __iaApagaCategoriaDeSimulado: (id: number) => void }).__iaApagaCategoriaDeSimulado = simulados.apagarCategoriaFora;

mockIPC(async (cmd, args) => {
  const a = (args ?? {}) as Record<string, unknown>;
  janela.__chamadas.push({ cmd, args: a });
  const alvo = (a.t as { assunto: number } | undefined)?.assunto ?? 0;
  switch (cmd) {
    case 'hoje':
      return dia();
    case 'versao_dados':
      return String(versao);
    case 'marcar_feita':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      if (feitas.has(alvo)) throw 'TarefaJaFeita'; // como o núcleo
      return gravar(alvo, true) ?? null;
    case 'desmarcar_feita':
      return gravar(alvo, false) ?? null;
    case 'marcar_atividade':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      if (feitas.has(TREINO)) throw 'atividade_ja_feita'; // como o núcleo
      return gravar(TREINO, true) ?? null;
    case 'desmarcar_atividade':
      return gravar(TREINO, false) ?? null;
    case 'desfazer': {
      if (lento) await new Promise((r) => setTimeout(r, 500));
      const p = historico.pop();
      if (!p) return false;
      desfeitos.push(p);
      p.voltar();
      return true;
    }
    case 'refazer': {
      const p = desfeitos.pop();
      if (!p) return false;
      historico.push(p);
      p.refazer();
      return true;
    }
    case 'pendencias': {
      if (consulta.has('falha-lembretes') || (window as unknown as { __lembretesFalham?: boolean }).__lembretesFalham) throw 'os lembretes não puderam ser lidos';
      const lido = lembretes.ler(String(a.agora));
      const semRevisao = !temRevisao(Number(String(a.agora).slice(8, 10)));
      return { ...lido, ...(semRevisao && { no_hoje: null }), tem_plano: situacao !== 'SemPlano' };
    }
    case 'simulados':
      if (consulta.has('falha-simulados') || (window as unknown as { __simuladosFalham?: boolean }).__simuladosFalham) throw 'os simulados não puderam ser lidos';
      return simulados.ler();
    case 'apagar_simulado':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      return simulados.apagar(Number(a.id));
    case 'salvar_simulado':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      return simulados.salvar(a.mostrado as Parameters<typeof simulados.salvar>[0], a.dados as Parameters<typeof simulados.salvar>[1]);
    case 'lugar_do_simulado': {
      const vez = simulados.lugar(a.id as number | null, a.dados as Parameters<typeof simulados.lugar>[1]);
      if (vez > 1 && consulta.has('lento-lugar')) await new Promise((r) => setTimeout(r, 1000));
      return vez;
    }
    case 'salvar_categoria_de_simulado':
      return simulados.salvarCategoria(a.mostrada as Parameters<typeof simulados.salvarCategoria>[0], a.categoria as Parameters<typeof simulados.salvarCategoria>[1]);
    case 'apagar_categoria_de_simulado':
      return simulados.apagarCategoria(Number(a.id));
    case 'usar_categorias_do_enem':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      return simulados.usarDoEnem();
    case 'salvar_lembrete':
      if (pagina) return lembretes.salvar(a as Parameters<typeof lembretes.salvar>[0]);
      anotar(nada, nada);
      return null;
    case 'apagar_lembrete':
      return lembretes.apagar(Number(a.id));
    case 'marcar_lembrete':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      return lembretes.marcar(a as { id: number; vez: string }, true);
    case 'desmarcar_lembrete':
      return lembretes.marcar(a as { id: number; vez: string }, false);
    case 'responder_revisao':
      return lembretes.responderRevisao(a as Parameters<typeof lembretes.responderRevisao>[0]);
    case 'desmarcar_revisao':
      return lembretes.desmarcarRevisao(a as Parameters<typeof lembretes.desmarcarRevisao>[0]);
    case 'configuracao':
      // só a janela "Novo lembrete" aberta pelo Hoje precisa das matérias
      return pagina?.no_hoje ? { materias: [{ id: 1, nome: 'Matemática', cor: 'materia/mat', icone: 'sigma' }, { id: 7, nome: 'Física', cor: 'materia/fis', icone: 'atom' }] } : null;
    case 'semana':
      return semanaExemplo;
    case 'mudar_semana':
      anotar(nada, nada);
      return [];
    case 'mudar_fila': {
      if (ficouAberto) throw 'ontem_sem_resposta'; // como o núcleo, para o assunto que troca as perguntas
      const { Criar, Importar } = a.mudanca as MudancaNaFila_Serialize;
      if (Criar) novos.push(Criar.dados.nome);
      if (Importar) novos.push(...Importar.texto.split(/\r?\n/).map((l) => l.trim()).filter((l) => l !== ''));
      return [];
    }
    case 'ficou_de_ontem':
      if (ficouFalha) throw 'o banco não pôde ser lido';
      return ficouAberto ? ficou : null;
    case 'efeito':
      return { efeitos: [{ materia: 1, nome: 'Matemática', dias: 0, blocos: 0, termina: null, passa_do_limite: false, passa_do_evento: true, apertada: false, perde: false }], tempo_livre: { escolhidos: 70, ja_ocupados: 0, total: 240, passa: false } };
    case 'mes': {
      const [ano, mes] = [Number(a.ano), Number(a.mes)];
      const n = new Date(ano, mes, 0).getDate();
      const dia = (d: number) => `${ano}-${String(mes).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
      return { dias: Array.from({ length: n }, (_, i) => ({ dia: dia(i + 1), dourado: i + 1 === 16, hoje: dia(i + 1) === a.hoje, cores: i + 1 === 14 ? ['materia/mat'] : [] })), anterior: dia(1) > String(a.hoje), seguinte: true };
    }
    case 'bloco_cheio':
      return false;
    case 'resolver_ficou_de_ontem':
      ficouAberto = false;
      return null;
    case 'linhas_da_lista':
      return String(a.texto).split(/\r?\n/).map((l) => l.trim()).filter((l) => l !== '');
    default:
      return null;
  }
});

void import('./main');
