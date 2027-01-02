// Simulados das páginas de exemplo e dos testes: a leitura parada e um falso do núcleo, só o bastante
// para a página. Os números são inventados, e o falso não refaz contas: o app lê o banco.
import type { Acerto, CategoriaLida_Serialize as Categoria, LinhaDeSimulado_Serialize as Linha, RegistroLido_Serialize as Registro, Simulados_Serialize } from '../bindings';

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

const ENEM = categoria(1, 'ENEM', { Areas: AREAS }, [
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

const lista = (id: number, nome: string, data: string, certas: number, minutos: number | null, resultado: Linha['resultado']): Linha => ({
  prova: nome,
  vez: 1,
  data,
  areas: [],
  total: placar(certas, 15),
  resultado,
  registros: [registro(id, 2, nome, data, [acerto(0, certas, 15)], minutos)],
});
const TREINO = categoria(2, 'Treinamento ENEM', { Inteira: { questoes: 15, meta: 40 } }, [
  lista(14, 'Lista 4', '2027-01-08', 13, 36, 'DentroDoTempo'),
  lista(13, 'Lista 3', '2027-01-07', 12, 52, 'PassouDoTempo'),
  lista(12, 'Lista 2', '2027-01-06', 8, 22, 'Rapida'),
  lista(11, 'Lista 1', '2027-01-05', 10, null, null),
]);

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
};
export const simuladosDoEnem = de(categoria(1, 'ENEM', { Areas: AREAS }), categoria(2, 'Treinamento ENEM', { Inteira: { questoes: 15, meta: 40 } }), categoria(3, 'ENCCEJA · Fatec · UERJ', UMA_AREA.categoria.formato));

/** O falso do núcleo. `gravou` recebe como voltar atrás e como refazer, para o histórico da página. */
export function criarFalsoDeSimulados({ base = de(), gravou }: { base?: Simulados_Serialize; gravou: (voltar: () => void, refazer: () => void) => void }) {
  let dados = base;
  const sem = (id: number): Simulados_Serialize => ({
    categorias: dados.categorias.map((c) => ({
      ...c,
      linhas: c.linhas.flatMap((l) => {
        const registros = l.registros.filter((r) => r.id !== id);
        return registros.length > 0 ? [{ ...l, registros }] : [];
      }),
    })),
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
    usarDoEnem() {
      if (dados.categorias.length > 0) throw 'categoria_de_simulado_mudou'; // como o núcleo
      return trocar(simuladosDoEnem);
    },
    /** A IA apaga um registro de outra conexão. */
    apagarFora: (id: number) => void (dados = sem(id)),
  };
}
