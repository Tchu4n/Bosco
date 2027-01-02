// A tela "Semana" do FigCraft (docs/design/telas/Semana.png) no formato do comando `semana`, para a
// página de exemplo e os testes; o app lê o banco. Hoje é segunda, 11 de janeiro de 2027.
import type { CelulaDaSemana_Serialize, Conteudo, DiaDaSemana_Serialize, Semana_Serialize, TarefaDaSemana } from '../bindings';

const MATERIAS = {
  Mat: { id: 1, nome: 'Matemática', cor: 'materia/mat', icone: 'sigma' },
  Fis: { id: 2, nome: 'Física', cor: 'materia/fis', icone: 'atom' },
  Qui: { id: 3, nome: 'Química', cor: 'materia/qui', icone: 'flask' },
  Bio: { id: 4, nome: 'Biologia', cor: 'materia/bio', icone: 'dna' },
  Hum: { id: 5, nome: 'Humanas', cor: 'materia/hum', icone: 'globe' },
};
type Sigla = keyof typeof MATERIAS;
/** Uma célula: a matéria com o assunto, a Revisão, a atividade fixa, ou nada (Livre). */
type Item = [Sigla, string] | 'Revisao' | { fixa: string } | null;

let assunto = 0;
function celula(dia: string, bloco: number, item: Item, passado: boolean, editavel: boolean): CelulaDaSemana_Serialize {
  // o dia que passou só tem as feitas, sem Revisão nem atividade fixa (o núcleo manda Livre, D2)
  if (passado && !Array.isArray(item)) return { bloco, conteudo: 'Livre', editavel, tempo_livre: false, na_grade: bloco, tarefas: [] };
  if (item === null) return { bloco, conteudo: 'Livre', editavel, tempo_livre: false, na_grade: bloco, tarefas: [] };
  if (item === 'Revisao') return { bloco, conteudo: 'Revisao', editavel, tempo_livre: false, na_grade: bloco, tarefas: [] };
  if (!Array.isArray(item)) return { bloco, conteudo: { AtividadeFixa: item.fixa }, editavel, tempo_livre: false, na_grade: bloco, tarefas: [] };
  const m = MATERIAS[item[0]];
  assunto += 1;
  const tarefa: TarefaDaSemana = { tarefa: { dia, bloco, assunto, parte: 1 }, nome: item[1], materia: m.nome, materia_cor: m.cor, materia_icone: m.icone, feita: passado, presa: false };
  return { bloco, conteudo: passado ? 'Livre' : ({ Materia: m.id } satisfies Conteudo), editavel, tempo_livre: false, na_grade: bloco, tarefas: [tarefa] };
}

const FASE = { nome: 'Base', inicio: '2027-01-04', fim: '2027-06-27' };

/** Um dia de estudo normal, de amanhã em diante (hoje só muda o que não começou: aqui, nada começou). */
export function diaDeEstudo(dia: string, itens: Item[], marcas: Partial<DiaDaSemana_Serialize> = {}): DiaDaSemana_Serialize {
  const passado = marcas.passado ?? false;
  return {
    dia,
    tipo: 'Normal',
    de_estudo: true,
    reta_final: false,
    passado,
    hoje: false,
    trocavel: !passado && !marcas.hoje,
    muda_tipo: !passado,
    pode_revisar: false,
    estudar: 'Nao',
    fase: FASE,
    blocos: [
      { nome: 'Manhã', inicio: '06:00:00', fim: '10:50:00' },
      { nome: 'Tarde', inicio: '14:00:00', fim: '16:30:00' },
      { nome: 'Noite', inicio: '19:00:00', fim: '21:00:00' },
    ],
    ...marcas,
    celulas: itens.map((item, bloco) => celula(dia, bloco, item, passado, !passado && marcas.de_estudo !== false)),
  };
}

export const semanaExemplo: Semana_Serialize = {
  segunda: '2027-01-11',
  numero: 2,
  total: 34,
  evento: 'RetaFinal',
  semanas_ate_evento: 33,
  anterior: true,
  seguinte: true,
  materias: Object.values(MATERIAS),
  atividades_fixas: ['Treinamento ENEM 3'],
  dias: [
    diaDeEstudo('2027-01-11', [['Mat', 'Razão e proporção'], ['Fis', 'Fund. da termologia'], { fixa: 'Treinamento ENEM 3' }], { hoje: true }),
    diaDeEstudo('2027-01-12', [['Mat', 'Porcentagem'], ['Qui', 'Mudanças de fase'], ['Bio', 'Citoplasma 1 e 2']]),
    diaDeEstudo('2027-01-13', [['Mat', 'Razão e proporção · rev'], 'Revisao', ['Fis', 'Escalas termométricas']]),
    diaDeEstudo('2027-01-14', [['Mat', 'Geometria plana'], ['Bio', 'Fermentação'], ['Qui', 'Substâncias']]),
    diaDeEstudo('2027-01-15', [['Mat', 'Isolada ENCCEJA'], ['Hum', 'Isolada de humanas'], null]),
    { ...diaDeEstudo('2027-01-16', [null, null, null]), tipo: 'Simulado' },
    diaDeEstudo('2027-01-17', [null, null, null], { de_estudo: false, estudar: 'Sim', pode_revisar: true }),
  ],
};

/** "Semana — dia cheio": a terça com Matemática ×3, Química ×2 e Revisão, como no PNG (o dia não cabe e a página rola). */
export const semanaCheiaExemplo: Semana_Serialize = {
  ...semanaExemplo,
  dias: semanaExemplo.dias.map((d) => {
    if (d.dia !== '2027-01-12') return d;
    const cheio = diaDeEstudo(d.dia, [['Mat', 'Porcentagem — aula 1'], ['Qui', 'Mudanças de fase'], 'Revisao']);
    const [manha, tarde, noite] = cheio.celulas;
    const mais = (c: CelulaDaSemana_Serialize, nomes: string[]) => ({ ...c, tarefas: [...c.tarefas, ...nomes.map((nome, i) => ({ ...c.tarefas[0], tarefa: { ...c.tarefas[0].tarefa, assunto: 100 + c.bloco * 10 + i }, nome }))] });
    return { ...cheio, celulas: [mais(manha, ['Porcentagem — 10 questões', 'Caderno de erros']), mais(tarde, ['Gráficos de mudança de fase']), noite] };
  }),
};

/** "Semana — editar, aplicar mudança": a terça à tarde já mostra Física, e a fila de Física andou na quarta, como no PNG. */
export const semanaEditarExemplo: Semana_Serialize = {
  ...semanaExemplo,
  dias: semanaExemplo.dias.map((d) =>
    d.dia === '2027-01-12'
      ? diaDeEstudo(d.dia, [['Mat', 'Porcentagem'], ['Fis', 'Escalas termométricas'], ['Bio', 'Citoplasma 1 e 2']])
      : d.dia === '2027-01-13'
        ? diaDeEstudo(d.dia, [['Mat', 'Razão e proporção · rev'], 'Revisao', ['Fis', 'Dilatação linear']])
        : d,
  ),
};

/** "Semana — dois dias trocados": a terça com as matérias e os assuntos da quinta, e a quinta com os da terça. */
export const semanaTrocadaExemplo: Semana_Serialize = {
  ...semanaExemplo,
  dias: semanaExemplo.dias.map((d) =>
    d.dia === '2027-01-12'
      ? diaDeEstudo(d.dia, [['Mat', 'Geometria plana'], ['Bio', 'Fermentação'], ['Qui', 'Substâncias']])
      : d.dia === '2027-01-14'
        ? diaDeEstudo(d.dia, [['Mat', 'Porcentagem'], ['Qui', 'Mudanças de fase'], ['Bio', 'Citoplasma 1 e 2']])
        : d,
  ),
};
