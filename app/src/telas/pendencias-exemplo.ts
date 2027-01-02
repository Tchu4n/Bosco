// Pendências das páginas de exemplo e dos testes: a leitura parada e um falso do núcleo, só o bastante
// para o sino e o aviso. O app lê o banco.
import type { DadosDoLembrete_Serialize, LinhaDePendencia_Serialize as Linha, LinhaDeRevisao_Serialize as Revisao, Mostrado_Serialize, Pendencias_Serialize, RespostaDaRevisao, Repeticao } from '../bindings';
import { somarDias } from './semana-do-banco';

export const semPendencias: Pendencias_Serialize = {
  tem_plano: true,
  semana: null,
  abertas: 0,
  questoes_abertas: 0,
  para_hoje: 0,
  hoje: [],
  questoes: [],
  esta_semana: [],
  longo: [],
  encerrados: [],
  categorias: [
    { id: 1, nome: 'Isolada', icone: 'file-text', abertas: 0, feitas_hoje: false },
    { id: 2, nome: 'Anki', icone: 'arrows-clockwise', abertas: 0, feitas_hoje: false },
  ],
  sino: { numero: 0, lembretes: 0, questoes: 0 },
  no_hoje: null,
  revisoes: [],
};

const linha = (id: number, texto: string, categoria: number, vez: string, repete: 'Nao' | 'TodoDia', referencia = ''): Linha => ({
  id,
  lembrete: { texto, referencia, materia: null, criado: vez, tipo: { Tarefa: { categoria, desde: vez, repete, ate: null } }, apagado: null },
  materia: null,
  vez,
  estado: 'Aberta',
  aberta_ha: 0,
});

/** Uma vencida anteontem e uma de hoje; `mais` acrescenta outras de hoje. */
export const linhasDoExemplo = (hoje: string, mais = 0): Linha[] => [
  { ...linha(1, 'Treinamento ENEM, lista 3', 1, somarDias(hoje, -2), 'Nao', 'enviar terça'), estado: 'Venceu', aberta_ha: 2 },
  linha(2, 'Fazer Anki', 2, hoje, 'TodoDia'),
  ...Array.from({ length: mais }, (_, i) => linha(3 + i, `Lembrete ${i + 1}`, 1, hoje, 'Nao')),
];

const comLinhas = (linhas: Linha[], questoes: number): Pendencias_Serialize => {
  const lembretes = linhas.filter((l) => l.estado !== 'Feita').length;
  return { ...semPendencias, abertas: lembretes + questoes, questoes_abertas: questoes, para_hoje: lembretes, hoje: linhas, sino: { numero: lembretes + (questoes > 0 ? 1 : 0), lembretes, questoes } };
};

/** As das telas do FigCraft, em 11/01/2027: o sino com 3. */
export const pendenciasExemplo = comLinhas(linhasDoExemplo('2027-01-11'), 3);

const MAT = { id: 1, nome: 'Matemática', cor: 'materia/mat', icone: 'sigma' };
const QUI = { id: 2, nome: 'Química', cor: 'materia/qui', icone: 'flask' };
const FIS = { id: 3, nome: 'Física', cor: 'materia/fis', icone: 'atom' };

type Extra = { materia?: Linha['materia']; referencia?: string; estado?: Linha['estado']; aberta_ha?: number };
const daPagina = (id: number, texto: string, tipo: Linha['lembrete']['tipo'], vez: string, { materia = null, referencia = '', estado = 'Aberta', aberta_ha = 0 }: Extra = {}): Linha => ({
  id,
  lembrete: { texto, referencia, materia: materia?.id ?? null, criado: somarDias('2027-01-11', -aberta_ha), tipo, apagado: null },
  materia,
  vez,
  estado,
  aberta_ha,
});
const tarefa = (categoria: number, desde: string, repete: Repeticao = 'Nao', ate: string | null = null) => ({ Tarefa: { categoria, desde, repete, ate } });

/** A página Pendências cheia, em 11/01/2027. Cada caso difere do vizinho: a vez não é o começo da série, e
 *  as contagens dos filtros são todas diferentes (Aula 1, Anki 2, Isolada 3, Questão 4, Redação 0). */
export const paginaExemplo: Pendencias_Serialize = {
  ...semPendencias,
  semana: { numero: 2, total: 34 },
  hoje: [
    daPagina(1, 'Faltou aula: estequiometria 2', tarefa(1, '2027-01-09'), '2027-01-09', { materia: QUI, estado: 'Venceu', aberta_ha: 9 }),
    daPagina(2, 'Fazer Anki', tarefa(2, '2027-01-04', 'TodoDia'), '2027-01-11', { aberta_ha: 7 }),
    daPagina(13, 'Redação da semana', tarefa(5, '2026-12-28', 'TodaSemana'), '2027-01-11', { estado: 'Feita', aberta_ha: 14 }),
  ],
  questoes: [
    daPagina(14, 'Questão 2 de cinética', 'Questao', '2027-01-11', { materia: QUI, estado: 'ErrouDeNovo', aberta_ha: 8 }),
    daPagina(3, 'Questão 12, razão e proporção', 'Questao', '2027-01-11', { materia: MAT, referencia: 'PDF, página 4', aberta_ha: 3 }),
    daPagina(4, 'Questão 31', 'Questao', '2027-01-11', { materia: QUI, referencia: 'estuda.com', aberta_ha: 6 }),
    daPagina(5, 'Questão 7, simulado ENEM 2009', 'Questao', '2027-01-11', { materia: FIS, aberta_ha: 1 }),
    daPagina(6, 'Questão 40', 'Questao', '2027-01-11', { materia: MAT }),
  ],
  esta_semana: [
    daPagina(8, 'Revisar o baralho de Bio', tarefa(2, '2027-01-13'), '2027-01-13', { aberta_ha: 2 }),
    daPagina(7, 'Isolada de humanas', tarefa(3, '2026-12-25', 'TodaSemana', '2027-08-31'), '2027-01-15', { aberta_ha: 21 }),
  ],
  longo: [
    daPagina(9, 'Isolada: figuras de linguagem', tarefa(3, '2027-08-31'), '2027-08-31', { aberta_ha: 12 }),
    daPagina(10, 'Lista do ano que vem', tarefa(3, '2028-02-05'), '2028-02-05', { materia: MAT, referencia: 'caderno azul', aberta_ha: 1 }),
  ],
  encerrados: [
    daPagina(11, 'Isolada de quinta', tarefa(3, '2027-01-07', 'Nao', '2027-01-07'), '2027-01-07', { estado: 'Encerrada', aberta_ha: 5 }),
    daPagina(12, 'Aula de reforço', tarefa(1, '2026-12-22', 'TodaSemana', '2027-01-05'), '2027-01-05', { materia: FIS, estado: 'Encerrada', aberta_ha: 20 }),
  ],
  categorias: [
    ['Aula', 'book-open'],
    ['Anki', 'arrows-clockwise'],
    ['Isolada', 'pen-nib'],
    ['Treinamento', 'flag'],
    ['Redação', 'file-text'],
  ].map(([nome, icone], i) => ({ id: i + 1, nome, icone, abertas: 0, feitas_hoje: false })),
};

const MUITAS = ['Simulado corrigido', 'Leitura obrigatória', 'Plantão de dúvidas', 'Monitoria de exatas', 'Lista de exercícios', 'Resumo para entregar', 'Videoaula atrasada', 'Caderno de erros'];

const doBloco = (id: number, texto: string, materia: Linha['materia'], aberta_ha: number, extra: Extra = {}) => daPagina(id, texto, 'Questao', '2027-01-11', { materia, aberta_ha, ...extra });

/** O bloco de Revisão cheio, no terceiro bloco do dia: 12 que já podem voltar (5 à vista), 3 respondidas hoje e uma
 *  anotada hoje, que não volta ainda. A ordem é a do núcleo (a mais antiga primeiro), e não a dos ids. O falso
 *  calcula `no_hoje` a partir de `questoes`. */
const revisao: Pendencias_Serialize = {
  ...semPendencias,
  semana: { numero: 2, total: 34 },
  questoes: [
    doBloco(31, 'Questão 12, razão e proporção', MAT, 20, { referencia: 'PDF, página 4' }),
    doBloco(18, 'Questão 31, estequiometria', QUI, 19, { referencia: 'estuda.com' }),
    doBloco(9, 'Questão 55, ondas', FIS, 18, { referencia: 'lista 2', estado: 'ErrouDeNovo' }),
    doBloco(44, 'Questão 7, simulado ENEM 2009', FIS, 17),
    doBloco(12, 'Questão 40, juros compostos', MAT, 16, { referencia: 'caderno azul' }),
    doBloco(27, 'Questão 2, cinética', QUI, 15),
    doBloco(52, 'Questão 3, logaritmo', MAT, 14, { estado: 'Feita' }),
    doBloco(23, 'Questão 8, soluções', QUI, 13, { referencia: 'apostila', estado: 'Feita' }),
    ...Array.from({ length: 7 }, (_, i) => doBloco(101 + i, `Questão ${101 + i}`, MAT, 12 - i)),
    doBloco(60, 'Questão 90, anotada hoje', MAT, 0),
  ],
  no_hoje: { bloco: 2, abertas: [], mais: 0, respondidas: [] },
};

const NO_LIMITE = { id: 1, nome: 'Matemática e Raciocínios', cor: 'materia/mat', icone: 'sigma' };

const assunto = (id: number, nome: string, materia: Revisao['materia'], vista_ha: number, extra: Partial<Revisao> = {}): Revisao => ({ assunto: id, nome, materia, vista_ha, de_novo: false, resposta: null, ...extra });
const jaRespondida = (l: Revisao, resposta: RespostaDaRevisao): Revisao => ({ ...l, resposta: { assunto: l.assunto, dia: '2027-01-11', resposta } });
// um bloco só; as linhas vão todas em `abertas`, as já respondidas com `resposta`: o falso separa e corta
const noBloco = (bloco: number, abertas: Revisao[]) => [{ bloco, abertas, respondidas: [] }];

/** As de um bloco de Física, na ordem do núcleo: a que voltou, e as outras pela que vence antes. */
const DE_FISICA = [
  assunto(201, 'Capacidade térmica', FIS, 14, { de_novo: true }),
  assunto(202, 'Calorimetria', FIS, 1),
  assunto(203, 'Dilatação linear', FIS, 7),
  assunto(204, 'Escalas termométricas', FIS, 8),
];
const DE_VARIAS = [assunto(203, 'Dilatação linear', FIS, 7), assunto(205, 'Soluções', QUI, 8), assunto(206, 'Logaritmos', MAT, 30)];
const semQuestoes = { ...semPendencias, semana: { numero: 2, total: 34 } };

/** As páginas de `?pendencias=`: a cheia, a com muitas categorias, a sem nada, a só com Encerrados e as do bloco de Revisão. */
export const PAGINAS: Record<string, Pendencias_Serialize> = {
  revisao,
  // só duas, para marcar a última da lista
  revisaoCurta: { ...revisao, questoes: revisao.questoes.slice(0, 2) },
  // o texto de 120 letras, a referência comprida e a matéria de 24
  revisaoLonga: {
    ...revisao,
    questoes: revisao.questoes.map((l) => (l.id === 31 ? { ...l, lembrete: { ...l.lembrete, texto: 'Questão 12 do caderno amarelo: razão e proporção entre as áreas de dois terrenos, com a escala do mapa e a conversão fim', referencia: 'PDF da apostila de matemática básica, capítulo de razão e proporção, página 4, a segunda coluna' }, materia: NO_LIMITE } : l)),
  },
  // só revisões: no bloco da Manhã, de uma matéria
  assuntos: { ...semQuestoes, revisoes: noBloco(0, DE_FISICA) },
  assuntosCurto: { ...semQuestoes, revisoes: noBloco(0, DE_FISICA.slice(2)) },
  // no bloco de Revisão: duas questões e três assuntos
  misto: { ...revisao, questoes: revisao.questoes.slice(0, 2), revisoes: noBloco(2, DE_VARIAS) },
  // cinco questões à vista, 3 respondidas, e 2 assuntos respondidos: as listas não gastam vaga uma da outra
  mistoCheio: { ...revisao, revisoes: noBloco(2, [jaRespondida(DE_VARIAS[0], 'Revisou'), jaRespondida(DE_VARIAS[1], 'VaiRever'), DE_VARIAS[2]]) },
  // o nome de 120 letras e a matéria de 24, no bloco de Revisão, que tem a pílula
  assuntosLongo: {
    ...semQuestoes,
    no_hoje: { bloco: 2, abertas: [], mais: 0, respondidas: [] },
    revisoes: noBloco(2, [assunto(207, 'Dilatação linear, superficial e volumétrica dos sólidos e dos líquidos, com os coeficientes e os exercícios resolvidos', NO_LIMITE, 14, { de_novo: true })]),
  },
  cheio: paginaExemplo,
  muitas: {
    ...paginaExemplo,
    // o texto no limite (120 letras) e a matéria de 24
    questoes: paginaExemplo.questoes.map((l) => (l.id === 3 ? { ...l, lembrete: { ...l.lembrete, texto: 'Questão 12 do caderno amarelo: razão e proporção entre as áreas de dois terrenos, com a escala do mapa e a conversão fim', referencia: 'PDF da apostila de matemática básica, capítulo de razão e proporção, página 4, a segunda coluna' }, materia: { id: 1, nome: 'Matemática e Raciocínio', cor: 'materia/mat', icone: 'sigma' } } : l)),
    longo: [...paginaExemplo.longo, ...MUITAS.map((nome, i) => daPagina(20 + i, `Item de ${nome.toLowerCase()}`, tarefa(6 + i, '2027-03-01'), '2027-03-01'))],
    categorias: [...paginaExemplo.categorias, ...MUITAS.map((nome, i) => ({ id: 6 + i, nome, icone: 'star', abertas: 0, feitas_hoje: false }))],
  },
  vazio: { ...semPendencias, semana: { numero: 2, total: 34 } },
  encerrados: { ...semPendencias, semana: { numero: 2, total: 34 }, encerrados: paginaExemplo.encerrados },
  // para a meia-noite: a primeira de "Esta semana" vence amanhã, e nada mais muda nos outros cartões
  virada: {
    ...paginaExemplo,
    hoje: paginaExemplo.hoje.slice(0, 1),
    questoes: [],
    esta_semana: [daPagina(8, 'Revisar o baralho de Bio', tarefa(2, '2027-01-12'), '2027-01-12', { aberta_ha: 2 }), ...paginaExemplo.esta_semana.slice(1)],
    longo: [],
    encerrados: [],
  },
};

const CARTOES = ['hoje', 'questoes', 'esta_semana', 'longo', 'encerrados'] as const;
const aberta = (l: Linha) => l.estado === 'Aberta' || l.estado === 'Venceu';
/** A segunda-feira em que volta a questão que conta de `dia` (`segunda_da_volta`, no núcleo). */
const segundaDaVolta = (dia: string) => somarDias(dia, 7 - ((new Date(dia).getUTCDay() + 6) % 7));

/** O falso do núcleo. `gravou` recebe o texto, como voltar atrás e (no marcar) como refazer, para o histórico da página; com `base`,
 *  as linhas são as dela (a página Pendências). */
export function criarFalso({ quantas = 0, questoes = 0, base, gravou }: { quantas?: number; questoes?: number; base?: Pendencias_Serialize; gravou: (texto: string, voltar: () => void, refazer?: () => void) => void }) {
  let dados = base; // sem ela, as linhas nascem na primeira leitura, a partir do dia dela
  const linhas = () => (dados ? CARTOES.flatMap((c) => dados?.[c] ?? []) : []);
  /** A linha `id` sai; com `nova`, entra no cartão dela, no mesmo lugar se é o mesmo. */
  const trocar = (id: number, nova?: Linha, cartao?: (typeof CARTOES)[number]) => {
    if (!dados) return;
    const depois = { ...dados };
    for (const c of CARTOES) {
      const i = depois[c].findIndex((x) => x.id === id);
      const sem = depois[c].filter((x) => x.id !== id);
      const fica = nova && (cartao === undefined ? i >= 0 : cartao === c);
      depois[c] = fica ? sem.toSpliced(i < 0 ? sem.length : i, 0, nova) : sem;
    }
    dados = depois;
  };
  let lidoEm: string | undefined;
  // o dia do último "Errei de novo" de antes de hoje, de que a questão passa a contar (D5)
  const errouEm = new Map<number, string>();
  /** Como o núcleo depois da meia-noite: a feita sai, a errada de novo volta a abrir e a vez que chegou passa a "Para hoje". */
  const virar = (hoje: string, ontem: string) => {
    if (!dados) return;
    for (const l of dados.questoes) if (l.estado === 'ErrouDeNovo') errouEm.set(l.id, ontem);
    const fica = (ls: Linha[]) => ls.filter((l) => l.estado !== 'Feita').map((l): Linha => (l.estado === 'ErrouDeNovo' ? { ...l, estado: 'Aberta' } : l));
    const semana = fica(dados.esta_semana);
    dados = { ...dados, hoje: [...fica(dados.hoje), ...semana.filter((l) => l.vez <= hoje)], questoes: fica(dados.questoes), esta_semana: semana.filter((l) => l.vez > hoje), longo: fica(dados.longo) };
  };
  const ler = (agora: string) => {
    const hoje = agora.slice(0, 10);
    if (base && lidoEm !== undefined && hoje > lidoEm) virar(hoje, lidoEm);
    lidoEm = hoje;
    dados ??= { ...semPendencias, hoje: quantas === 0 ? [] : linhasDoExemplo(hoje, quantas - 2) };
    // como o núcleo: a aberta que passou do dia venceu
    const doDia = (l: Linha): Linha => (aberta(l) ? { ...l, estado: l.lembrete.tipo !== 'Questao' && l.vez < hoje ? 'Venceu' : 'Aberta' } : l);
    const p = { ...dados, hoje: dados.hoje.map(doDia), questoes: dados.questoes.map(doDia), esta_semana: dados.esta_semana.map(doDia), longo: dados.longo.map(doDia) };
    const tarefas = [...p.hoje, ...p.esta_semana, ...p.longo];
    const lembretes = p.hoje.filter(aberta).length;
    const q = base ? p.questoes.filter(aberta).length : questoes;
    // como o núcleo (lembretes.rs): só podem voltar as que já chegaram à segunda seguinte, a mais antiga
    // primeiro, e o bloco some sem nada que volte nem respondido
    const contaDe = (l: Linha) => errouEm.get(l.id) ?? l.lembrete.criado;
    const prontas = p.questoes.filter((l) => aberta(l) && segundaDaVolta(contaDe(l)) <= hoje).sort((a, b) => contaDe(a).localeCompare(contaDe(b)));
    const noSino = base ? prontas.length : questoes;
    const respondidas = p.questoes.filter((l) => !aberta(l));
    const no_hoje = p.no_hoje && prontas.length + respondidas.length > 0 ? { ...p.no_hoje, abertas: prontas.slice(0, 5), mais: Math.max(prontas.length - 5, 0), respondidas } : null;
    // como o núcleo: 2 por bloco de matéria; no de Revisão, o que sobra das 5 linhas. As respondidas não gastam vaga
    const vagas = (bloco: number) => (bloco === p.no_hoje?.bloco ? Math.max(5 - (no_hoje?.abertas.length ?? 0), 0) : 2);
    const revisoes = p.revisoes
      .map((b) => ({ bloco: b.bloco, abertas: b.abertas.filter((l) => !l.resposta).slice(0, vagas(b.bloco)), respondidas: b.abertas.filter((l) => l.resposta) }))
      .filter((b) => b.abertas.length + b.respondidas.length > 0);
    return {
      ...p,
      revisoes,
      no_hoje,
      abertas: tarefas.filter(aberta).length + q,
      questoes_abertas: q,
      para_hoje: lembretes,
      categorias: p.categorias.map((c) => {
        const dela = tarefas.filter((l) => l.lembrete.tipo !== 'Questao' && l.lembrete.tipo.Tarefa.categoria === c.id);
        return { ...c, abertas: dela.filter(aberta).length, feitas_hoje: dela.some((l) => l.estado === 'Feita') };
      }),
      sino: { numero: lembretes + (noSino > 0 ? 1 : 0), lembretes, questoes: noSino },
    };
  };
  const linhaDaRevisao = (id: number) => dados?.revisoes.flatMap((b) => b.abertas).find((l) => l.assunto === id);
  /** A linha do assunto `id` vira `nova`, no mesmo lugar; sem `nova`, sai. */
  const trocarRevisao = (id: number, nova?: Revisao) => {
    if (dados) dados = { ...dados, revisoes: dados.revisoes.map((b) => ({ ...b, abertas: b.abertas.flatMap((l) => (l.assunto !== id ? [l] : nova ? [nova] : [])) })) };
  };
  const responder = (id: number, resposta: Revisao['resposta'], vale: (l: Revisao) => boolean) => {
    const l = linhaDaRevisao(id);
    if (!l || !vale(l)) throw 'revisao_mudou'; // como o núcleo
    const nova = { ...l, resposta };
    trocarRevisao(id, nova);
    gravou(l.nome, () => trocarRevisao(id, l), () => trocarRevisao(id, nova));
    return null;
  };
  return {
    ler,
    responderRevisao: ({ assunto: id, resposta, visto }: { assunto: number; resposta: RespostaDaRevisao; visto: string }) => responder(id, { assunto: id, dia: visto, resposta }, (l) => !l.resposta),
    desmarcarRevisao: ({ assunto: id, dia }: { assunto: number; dia: string }) => responder(id, null, (l) => l.resposta?.dia === dia),
    /** A lista de revisões passa para outro bloco. */
    moverRevisoes(bloco: number) {
      if (dados) dados = { ...dados, revisoes: dados.revisoes.map((b) => ({ ...b, bloco })) };
    },
    /** A IA tira a revisão de outra conexão. */
    apagarRevisaoFora: (id: number) => trocarRevisao(id),
    /** Como o núcleo: a vez que já não vale é recusada. */
    marcar({ id, vez, errou }: { id: number; vez: string; errou?: boolean }, feita: boolean) {
      const l = linhas().find((x) => x.id === id && x.vez === vez);
      if (!l || aberta(l) !== feita) throw 'lembrete_mudou';
      const nova: Linha = { ...l, estado: !feita ? 'Aberta' : errou ? 'ErrouDeNovo' : 'Feita' };
      trocar(id, nova);
      gravou(l.lembrete.texto, () => trocar(id, l), () => trocar(id, nova));
      return null;
    },
    apagar(id: number) {
      const antes = dados;
      const l = linhas().find((x) => x.id === id);
      if (!l) throw 'lembrete_mudou';
      trocar(id);
      gravou(l.lembrete.texto, () => (dados = antes));
      return null;
    },
    /** Criar ou editar, só o bastante para a linha mudar de cartão como no núcleo. */
    salvar({ mostrado, dados: novos, agora }: { mostrado: Mostrado_Serialize | null; dados: DadosDoLembrete_Serialize; agora: string }) {
      const hoje = agora.slice(0, 10);
      const antes = dados;
      const l = mostrado ? linhas().find((x) => x.id === mostrado.id) : undefined;
      if (mostrado && JSON.stringify(l?.lembrete) !== JSON.stringify(mostrado.lembrete)) throw 'lembrete_mudou';
      const id = l?.id ?? 1 + Math.max(0, ...linhas().map((x) => x.id));
      const { tipo } = novos;
      let vez = hoje;
      let cartao: (typeof CARTOES)[number] = 'questoes';
      if (tipo !== 'Questao') {
        const { desde, ate } = tipo.Tarefa;
        vez = desde;
        const domingo = somarDias(hoje, (7 - new Date(hoje).getUTCDay()) % 7);
        cartao = ate !== null && ate < hoje ? 'encerrados' : vez <= hoje ? 'hoje' : vez <= domingo ? 'esta_semana' : 'longo';
      }
      const lembrete = { criado: hoje, apagado: null, ...l?.lembrete, ...novos };
      const nova: Linha = { id, lembrete, materia: [MAT, QUI, FIS].find((m) => m.id === novos.materia) ?? null, vez, estado: cartao === 'encerrados' ? 'Encerrada' : 'Aberta', aberta_ha: l?.aberta_ha ?? 0 };
      trocar(id, nova, cartao);
      gravou(lembrete.texto, () => (dados = antes));
      return null;
    },
    /** A IA cria um lembrete para o dia, de outra conexão. */
    criarFora: (hoje: string) => {
      if (dados) dados = { ...dados, hoje: [...dados.hoje, linha(90, 'Lembrete da IA', 1, hoje, 'Nao')] };
    },
    /** A categoria deixa de existir, como no desfazer da criação dela: some com as linhas. */
    apagarCategoriaFora(id: number) {
      if (!dados) return;
      const sem = (ls: Linha[]) => ls.filter((l) => l.lembrete.tipo === 'Questao' || l.lembrete.tipo.Tarefa.categoria !== id);
      dados = { ...dados, hoje: sem(dados.hoje), esta_semana: sem(dados.esta_semana), longo: sem(dados.longo), encerrados: sem(dados.encerrados), categorias: dados.categorias.filter((c) => c.id !== id) };
    },
    /** O bloco em andamento passa a ser outro: a lista vai para ele. */
    moverQuestoes(bloco: number) {
      if (dados?.no_hoje) dados = { ...dados, no_hoje: { ...dados.no_hoje, bloco } };
    },
    /** A IA apaga um lembrete de outra conexão. */
    apagarFora: (id: number) => trocar(id),
  };
}
