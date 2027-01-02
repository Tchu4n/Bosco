// Simulados das páginas de exemplo e dos testes: a leitura parada e um falso do núcleo, só o bastante
// para a página. Os números são inventados, e o falso não refaz contas: o app lê o banco.
import type { Acerto, CategoriaDeSimulado_Serialize as Formada, CategoriaLida_Serialize as Categoria, DadosDoSimulado_Serialize as Dados, LinhaDeSimulado_Serialize as Linha, RegistroLido_Serialize as Registro, Simulados_Serialize } from '../bindings';

const placar = (certas: number, questoes: number) => ({ certas, questoes, por_cento: Math.floor((certas * 100) / questoes) });

const registro = (id: number, categoria: number, prova: string, data: string, acertos: Acerto[], minutos: number | null = null): Registro => ({
  id,
  simulado: { categoria, prova, data, minutos, acertos, apagado: null },
});
const acerto = (area: number, certas: number, questoes = 45): Acerto => ({ area, certas, questoes });

const AREAS = [
  { id: 1, nome: 'Linguagens', cor: 'materia/lin', questoes: 45 },
  { id: 2, nome: 'Humanas', cor: 'materia/hum', questoes: 45 },
  { id: 3, nome: 'Natureza', cor: 'materia/nat', questoes: 45 },
  { id: 4, nome: 'Matemática', cor: 'materia/mat', questoes: 45 },
];

const categoria = (id: number, nome: string, formato: Categoria['categoria']['formato'], linhas: Linha[] = []): Categoria => ({
  id,
  categoria: { nome, formato, apagada: null },
  tem_registro: linhas.length > 0,
  areas_em_uso: [],
  linhas,
  provas: [],
  proximo_nome: '',
  evolucao: [],
});

const prova = (nome: string, ja_tem: string[], falta = true) => ({ nome, ja_tem, falta });

const ENEM_LIDO = categoria(1, 'ENEM', { Areas: AREAS }, [
  {
    prova: 'ENEM 2012 Regular',
    vez: 1,
    data: '2027-01-09',
    areas: [placar(31, 45), placar(29, 45), null, placar(18, 25)],
    total: placar(78, 115),
    resultado: null,
    registros: [
      registro(4, 1, 'ENEM 2012 Regular', '2027-01-02', [acerto(1, 31)]),
      registro(5, 1, 'ENEM 2012 Regular', '2027-01-09', [acerto(2, 29), acerto(4, 18, 25)], 312),
    ],
  },
  {
    prova: 'ENEM 2012 Regular',
    vez: 2,
    data: '2027-01-05',
    areas: [placar(33, 45), null, null, null],
    total: placar(33, 45),
    resultado: null,
    registros: [registro(6, 1, 'ENEM 2012 Regular', '2027-01-05', [acerto(1, 33)], 45)],
  },
  { prova: 'ENEM 2009 PPL', vez: 1, data: '2026-05-16', areas: [null, null, null, null], total: null, resultado: null, registros: [registro(1, 1, 'ENEM 2009 PPL', '2026-05-16', [])] },
]);
// a ordem é a do núcleo: as que têm área faltando primeiro
const ENEM: Categoria = {
  ...ENEM_LIDO,
  areas_em_uso: [1, 2, 4],
  provas: [prova('ENEM 2012 Regular', ['Linguagens', 'Humanas', 'Matemática']), prova('ENEM 2010 Regular', ['Linguagens', 'Humanas']), prova('ENEM 2009 PPL', [], false)],
};

const lista = (id: number, nome: string, data: string, certas: number, minutos: number | null, resultado: Linha['resultado']): Linha => ({
  prova: nome,
  vez: 1,
  data,
  areas: [],
  total: placar(certas, 15),
  resultado,
  registros: [registro(id, 2, nome, data, [acerto(0, certas, 15)], minutos)],
});
const TREINO_LIDO = categoria(2, 'Treinamento ENEM', { Inteira: { questoes: 15, meta: 40 } }, [
  lista(14, 'Lista 4', '2027-01-08', 13, 36, 'DentroDoTempo'),
  lista(13, 'Lista 3', '2027-01-07', 12, 52, 'PassouDoTempo'),
  lista(12, 'Lista 2', '2027-01-06', 8, 22, 'Rapida'),
  lista(11, 'Lista 1', '2027-01-05', 10, null, null),
]);
const TREINO: Categoria = { ...TREINO_LIDO, areas_em_uso: [0], proximo_nome: 'Lista 5' };

const UMA_AREA = categoria(3, 'ENCCEJA · Fatec · UERJ', { Areas: [{ ...AREAS[3], id: 1, questoes: 30 }] });

const DEZ = ['Linguagens e Códigos', 'Ciências Humanas', 'Ciências da Natureza', 'Matemática', 'Redação discursiva', 'Língua estrangeira', 'Atualidades do mundo', 'Raciocínio lógico', 'Informática básica', 'Noções de direito'];
/** 60 letras, o limite do núcleo. */
export const PROVA_LONGA = 'Vestibular unificado das estaduais, segunda fase, caderno 12';

const LARGA = categoria(1, 'Dez áreas', { Areas: DEZ.map((nome, i) => ({ id: i + 1, nome, cor: 'materia/mat', questoes: 20 })) }, [
  {
    prova: PROVA_LONGA,
    vez: 2,
    data: '2027-01-09',
    areas: DEZ.map((_, i) => placar(10 + i, 20)),
    total: placar(145, 200),
    resultado: null,
    registros: [registro(1, 1, PROVA_LONGA, '2027-01-09', DEZ.map((_, i) => acerto(i + 1, 10 + i, 20)))],
  },
]);

const de = (...categorias: Categoria[]): Simulados_Serialize => ({ categorias });

/** As páginas de `?simulados=`: a cheia, a das três categorias sem registro, a de dez áreas e a prova inteira sem meta. Sem o parâmetro, não há categoria. */
export const PAGINAS_DE_SIMULADOS: Record<string, Simulados_Serialize> = {
  cheio: de(ENEM, TREINO, UMA_AREA),
  vazio: de(categoria(1, 'ENEM', { Areas: AREAS })),
  largo: de(LARGA),
  'sem-meta': de(categoria(2, 'Listas', { Inteira: { questoes: 15, meta: null } }, [lista(11, 'Lista 1', '2027-01-05', 10, 30, null)])),
  // o único registro está apagado: não há linha, e a área continua em uso
  apagado: de({ ...categoria(1, 'ENEM', { Areas: AREAS }), tem_registro: true, areas_em_uso: [1] }),
};
export const simuladosDoEnem = de(categoria(1, 'ENEM', { Areas: AREAS }), categoria(2, 'Treinamento ENEM', { Inteira: { questoes: 15, meta: 40 } }), categoria(3, 'ENCCEJA · Fatec · UERJ', UMA_AREA.categoria.formato));

/** O falso do núcleo. `gravou` recebe como voltar atrás e como refazer, para o histórico da página. */
export function criarFalsoDeSimulados({ base = de(), gravou }: { base?: Simulados_Serialize; gravou: (voltar: () => void, refazer: () => void) => void }) {
  let dados = base;
  const sem = (id: number): Simulados_Serialize => ({
    categorias: dados.categorias.map((c) => {
      const linhas = c.linhas.flatMap((l) => {
        const registros = l.registros.filter((r) => r.id !== id);
        return registros.length > 0 ? [{ ...l, registros }] : [];
      });
      // a prova que saiu da tabela sai do gráfico, e as outras andam, como no núcleo
      const saiu = c.linhas.find((l) => !linhas.some((x) => x.prova === l.prova && x.vez === l.vez));
      const sai = c.evolucao.flatMap((s) => s.pontos).find((p) => p.prova === saiu?.prova && p.vez === saiu.vez)?.posicao;
      const evolucao = sai === undefined ? c.evolucao : c.evolucao.map((s) => ({ ...s, pontos: s.pontos.filter((p) => p.posicao !== sai).map((p) => ({ ...p, posicao: p.posicao > sai ? p.posicao - 1 : p.posicao })) })).filter((s) => s.pontos.length > 0);
      return { ...c, linhas, evolucao };
    }),
  });
  const trocar = (depois: Simulados_Serialize) => {
    const antes = dados;
    dados = depois;
    gravou(
      () => (dados = antes),
      () => (dados = depois),
    );
    return null;
  };
  return {
    ler: () => dados,
    apagar(id: number) {
      if (!dados.categorias.some((c) => c.linhas.some((l) => l.registros.some((r) => r.id === id)))) throw 'simulado_mudou'; // como o núcleo
      return trocar(sem(id));
    },
    // como o núcleo, na recusa e no "nada muda"; a linha salva é sempre nova e vai para o alto
    salvar(mostrado: Registro | null, d: Dados) {
      const c = dados.categorias.find((x) => x.id === d.categoria);
      if (!c) throw 'categoria_de_simulado_mudou';
      const todos = dados.categorias.flatMap((x) => x.linhas.flatMap((l) => l.registros));
      const atual = todos.find((r) => r.id === mostrado?.id);
      if (mostrado && JSON.stringify(atual) !== JSON.stringify(mostrado)) throw 'simulado_mudou';
      const areas = 'Areas' in c.categoria.formato ? (c.categoria.formato.Areas ?? []) : [];
      if (d.data > '2027-01-11' || d.data < '2000-01-01') throw 'data_do_simulado_invalida';
      if (areas.length > 0 && d.acertos.some((x) => !areas.some((a) => a.id === x.area))) throw 'acertos_invalidos';
      const simulado = { ...d, apagado: null };
      if (atual && JSON.stringify(atual.simulado) === JSON.stringify(simulado)) throw 'lote_vazio';
      const id = mostrado?.id ?? Math.max(0, ...todos.map((r) => r.id)) + 1;
      const soma = (acertos: Acerto[]) => (acertos.length ? placar(acertos.reduce((n, a) => n + a.certas, 0), acertos.reduce((n, a) => n + a.questoes, 0)) : null);
      const linha: Linha = { prova: d.prova, vez: 1, data: d.data, areas: areas.map((a) => soma(d.acertos.filter((x) => x.area === a.id))), total: soma(d.acertos), resultado: null, registros: [{ id, simulado }] };
      const resto = sem(id);
      return trocar({ categorias: resto.categorias.map((x) => (x.id === c.id ? { ...x, tem_registro: true, linhas: [linha, ...x.linhas] } : x)) });
    },
    /** 2 se a prova já tem uma das áreas. */
    lugar(id: number | null, d: Dados) {
      const linhas = dados.categorias.find((x) => x.id === d.categoria)?.linhas ?? [];
      const outros = linhas.filter((l) => l.prova.toLowerCase() === d.prova.trim().toLowerCase()).flatMap((l) => l.registros);
      return outros.some((r) => r.id !== id && r.simulado.acertos.some((x) => d.acertos.some((y) => x.area === y.area))) ? 2 : 1;
    },
    salvarCategoria(mostrada: [number, Formada] | null, nova: Formada) {
      const atual = dados.categorias.find((x) => x.id === mostrada?.[0]);
      if (mostrada && JSON.stringify(atual?.categoria) !== JSON.stringify(mostrada[1])) throw 'categoria_de_simulado_mudou';
      if (dados.categorias.some((x) => x !== atual && x.categoria.nome.toLowerCase() === nova.nome.trim().toLowerCase())) throw 'nome_de_categoria_de_simulado_repetido';
      if (atual && JSON.stringify(atual.categoria) === JSON.stringify(nova)) throw 'lote_vazio';
      if (atual?.tem_registro && (!atual.categoria.formato.Areas !== !nova.formato.Areas || atual.areas_em_uso.some((id) => id > 0 && !nova.formato.Areas?.some((a) => a.id === id)))) throw 'area_em_uso';
      let maior = Math.max(0, ...(nova.formato.Areas ?? []).map((a) => a.id));
      const formato = nova.formato.Areas ? { Areas: nova.formato.Areas.map((a) => ({ ...a, id: a.id || ++maior })) } : nova.formato;
      const id = atual?.id ?? Math.max(0, ...dados.categorias.map((x) => x.id)) + 1;
      const salva = { ...(atual ?? categoria(id, '', formato)), categoria: { ...nova, formato } };
      trocar({ categorias: atual ? dados.categorias.map((x) => (x === atual ? salva : x)) : [...dados.categorias, salva] });
      return id;
    },
    apagarCategoria(id: number) {
      if (!dados.categorias.some((x) => x.id === id)) throw 'categoria_de_simulado_mudou';
      return trocar({ categorias: dados.categorias.filter((x) => x.id !== id) });
    },
    usarDoEnem() {
      if (dados.categorias.length > 0) throw 'categoria_de_simulado_mudou'; // como o núcleo
      return trocar(simuladosDoEnem);
    },
    /** A IA apaga um registro de outra conexão. */
    apagarFora: (id: number) => void (dados = sem(id)),
    /** A IA muda a prova de um registro. */
    mudarFora(id: number, prova: string) {
      const registros = (l: Linha) => l.registros.map((r) => (r.id === id ? { ...r, simulado: { ...r.simulado, prova } } : r));
      dados = { categorias: dados.categorias.map((c) => ({ ...c, linhas: c.linhas.map((l) => ({ ...l, registros: registros(l) })) })) };
    },
    /** A IA muda uma categoria, ou um registro entra nela. */
    mudarCategoriaFora: (id: number, mudanca: Partial<Categoria>) => void (dados = { categorias: dados.categorias.map((x) => (x.id === id ? { ...x, ...mudanca } : x)) }),
    apagarCategoriaFora: (id: number) => void (dados = { categorias: dados.categorias.filter((x) => x.id !== id) }),
  };
}

// Páginas do gráfico (tarefa 5 do plano 14). A prova vem da mais antiga para a mais nova, com os
// acertos de cada área em porcentagem de 20 questões ou em [certas, questões]; `null` é a que não foi feita.
type Feito = number | [certas: number, questoes: number] | null;
const comEvolucao = (base: Categoria, provas: [prova: string, vez: number, feitos: Feito[]][]): Categoria => {
  const areas = base.categoria.formato.Areas;
  const pontos = provas.map(([prova, vez, feitos], posicao) =>
    feitos.map((x) => (x === null ? null : { posicao, prova, vez, placar: Array.isArray(x) ? placar(...x) : placar(x / 5, 20) })),
  );
  const series = (areas ?? [{ id: null }]).map((area, i) => ({ area: area.id, pontos: pontos.flatMap((p) => p[i] ?? []) }));
  const linhas = provas.map(([prova, vez], i): Linha => {
    const feitas = pontos[i].flatMap((p) => p?.placar ?? []);
    const dia = `2027-01-${String(i + 1).padStart(2, '0')}`;
    return {
      prova,
      vez,
      data: dia,
      areas: areas ? pontos[i].map((p) => p?.placar ?? null) : [],
      total: placar(feitas.reduce((n, p) => n + p.certas, 0), feitas.reduce((n, p) => n + p.questoes, 0)),
      resultado: null,
      registros: [registro(100 * base.id + i, base.id, prova, dia, [])],
    };
  });
  return { ...base, tem_registro: true, linhas: linhas.reverse(), evolucao: series.filter((s) => s.pontos.length > 0) };
};

const EVOLUCAO_DO_ENEM = comEvolucao(categoria(1, 'ENEM', { Areas: AREAS }), [
  ['ENEM 2011 Regular', 1, [[25, 45], null, [20, 45], [20, 25]]],
  ['ENEM 2011 PPL', 1, [[28, 45], null, [22, 45], [24, 45]]],
  ['ENEM 2012 Regular', 1, [[31, 45], [29, 45], null, [26, 45]]],
  ['ENEM 2012 PPL', 1, [[30, 45], null, [27, 45], [30, 45]]],
  ['ENEM 2012 Regular', 2, [[35, 45], null, [30, 45], null]],
]);
const EVOLUCAO_DAS_LISTAS = comEvolucao(categoria(2, 'Treinamento ENEM', { Inteira: { questoes: 15, meta: 40 } }), [
  ['Lista 1', 1, [[10, 15]]],
  ['Lista 2', 1, [[8, 15]]],
  ['Lista 3', 1, [[12, 15]]],
]);

const dezAreas = (id: number, nome: string, nomes = DEZ) =>
  categoria(id, nome, { Areas: nomes.map((area, i) => ({ id: i + 1, nome: area, cor: ['materia/mat', 'materia/fis', 'materia/qui', 'materia/bio', 'materia/lin', 'materia/hum', 'materia/nat', 'paleta/amarelo', 'paleta/lima', 'paleta/rosa'][i], questoes: 20 })) });
/** 12 provas, o máximo do gráfico, com as 10 áreas perto umas das outras. */
const EVOLUCAO_LARGA = comEvolucao(
  dezAreas(1, 'Dez áreas'),
  Array.from({ length: 12 }, (_, p) => [p === 5 ? PROVA_LONGA : `Vestibular ${2015 + p}`, p === 11 ? 2 : 1, DEZ.map((_, i) => 5 * (4 + ((i * 3 + p * (i + 1)) % 13)))]),
);

const iguais = (base: Categoria, valor: number) => comEvolucao(base, ['A', 'B', 'C'].map((x) => [`Prova ${x}`, 1, (base.categoria.formato.Areas ?? []).map(() => valor)]));

PAGINAS_DE_SIMULADOS.grafico = de(EVOLUCAO_DO_ENEM, EVOLUCAO_DAS_LISTAS);
PAGINAS_DE_SIMULADOS['grafico-largo'] = de(EVOLUCAO_LARGA);
PAGINAS_DE_SIMULADOS['grafico-iguais'] = de(iguais(categoria(1, 'Quatro no meio', { Areas: AREAS }), 50), iguais(dezAreas(2, 'Dez no alto'), 100), iguais(dezAreas(3, 'Dez embaixo'), 0), iguais(categoria(4, 'Uma área', { Areas: [AREAS[3]] }), 50), iguais(dezAreas(5, 'Dez em 10%'), 10));
