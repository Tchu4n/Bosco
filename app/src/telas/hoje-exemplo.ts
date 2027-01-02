// A tela "Hoje" do FigCraft (docs/design/telas/Hoje.png), só para a página de exemplo do teste
// visual (exemplo.html); o app lê o banco. Os nomes de matéria e assunto vêm do plano de exemplo
// do núcleo (semente.json, gerado de `bosco_nucleo::exemplo`); aqui fica só o que o modelo ainda
// não tem (detalhe, duração, cor, horários, revisões, citação) e a Física de exemplo, que no
// núcleo tem a fila vazia de propósito.
import { AtomIcon, DnaIcon, SigmaIcon } from '@phosphor-icons/react';

import semente from './semente.json';
import type { DadosHoje, DadosRevisoes, Materia } from './tipos';

const plano: { materias: Record<string, { nome: string }>; filas: Record<string, { nome: string }[]> } = semente;
const nome = (materia: number) => plano.materias[materia].nome;
const assunto = (materia: number, i: number) => plano.filas[materia][i].nome;

const matematica: Materia = { nome: nome(1), cor: 'var(--materia-mat)', corTexto: 'var(--materia-mat-texto)', Icone: SigmaIcon };
const fisica: Materia = { nome: nome(2), cor: 'var(--materia-fis)', corTexto: 'var(--materia-fis-texto)', Icone: AtomIcon };
const biologia: Materia = { nome: nome(3), cor: 'var(--materia-bio)', corTexto: 'var(--materia-bio-texto)', Icone: DnaIcon };

const nada = () => undefined;
const paraRevisar = (assunto: number, texto: string, vista_ha: number) => ({ assunto, nome: texto, materia: { id: 2, nome: fisica.nome, cor: 'materia/fis', icone: 'atom' }, vista_ha, de_novo: false, resposta: null });
/** As da Tarde, de Física. */
const daTarde: DadosRevisoes = {
  chave: '2',
  noBloco: { bloco: 1, abertas: [paraRevisar(201, 'Dilatação linear', 7), paraRevisar(202, 'Escalas termométricas', 8)], respondidas: [] },
  aberto: false,
  aoAbrir: nada,
  aoFocar: nada,
  aoResponder: nada,
  aoDesmarcar: nada,
};

/** Como no app: cada tarefa tem o botão de anotar a questão errada. */
const comBotaoDeAnotar = (dados: DadosHoje): DadosHoje => ({
  ...dados,
  blocos: dados.blocos.map((b) => ({ ...b, tarefas: b.tarefas.map((t) => ({ ...t, anotar: { assunto: t.titulo, aoClicar: () => undefined } })) })),
});

export const hojeExemplo: DadosHoje = comBotaoDeAnotar({
  pilulas: { semana: 'Semana 2 de 34', bloco: 'Bloco 1 de 3', retaFinal: '33 semanas até a reta final' },
  data: 'Segunda, 11 de janeiro',
  saudacao: 'Bom dia, Fulana',
  mensagem: '— o bloco da manhã já começou.',
  citacao: { texto: '“Nada na vida deve ser temido, somente compreendido.”', autor: '— Marie Curie' },
  relogio: '06:12',
  blocos: [
    {
      periodo: 'manha',
      nome: 'Manhã',
      agora: true,
      tarefas: [
        { titulo: assunto(1, 0), detalhe: 'Aula · Mente Matemática', materia: matematica, duracao: '1h40', estado: 'feita' },
        { titulo: assunto(1, 1), detalhe: 'Exercícios · PDF p. 1–4', materia: matematica, duracao: '1h10', estado: 'atual', cronometro: '0:32 de 1h10' },
        { titulo: assunto(1, 2), detalhe: 'Treino · 20 min', materia: matematica, duracao: '0h20', estado: 'pendente' },
      ],
      rodape: { horario: '06:00–10:50 · 4h50', planejado: '3h10 de 4h50 planejadas' },
    },
    {
      periodo: 'tarde',
      nome: 'Tarde',
      agora: false,
      tarefas: [
        { titulo: 'Fundamentos da termologia', detalhe: 'Aula + 10 questões · Ferretto', materia: fisica, duracao: '2h30', estado: 'pendente' },
      ],
      revisoes: daTarde,
      rodape: { horario: '14:00–18:00 · 4h00', planejado: '4h30 de 4h00 — 30 min a mais', excesso: true },
    },
    {
      periodo: 'noite',
      nome: 'Noite',
      agora: false,
      tarefas: [
        { titulo: assunto(1, 3), detalhe: '15 questões · meta 40 min', materia: matematica, duracao: '0h40', estado: 'pendente' },
        { titulo: assunto(3, 0), detalhe: 'Aula · Ferretto', materia: biologia, duracao: '1h00', estado: 'pendente' },
      ],
      rodape: { horario: '19:00–21:00 · 2h00', planejado: '1h40 de 2h00 planejadas' },
    },
  ],
});

// "Hoje — 14_05, manhã não terminou" (docs/design/telas): às 14:05 o Cálculo mental da manhã foi
// para a Tarde como Atrasada; a Tarde estourou (4h50 de 4h00) e a Atual conta desde as 14:00.
export const hojeAtrasadaExemplo: DadosHoje = comBotaoDeAnotar({
  ...hojeExemplo,
  pilulas: { semana: 'Semana 2 de 34', bloco: 'Bloco 2 de 3', periodo: 'tarde', retaFinal: '33 semanas até a reta final' },
  mensagem: '— a manhã não fechou: o Cálculo mental foi para a tarde.',
  saudacao: 'Boa tarde, Fulana',
  relogio: '14:05',
  blocos: [
    {
      periodo: 'manha',
      nome: 'Manhã',
      agora: false,
      tarefas: [
        { titulo: 'Razão e proporção — aulas 1 a 4', detalhe: 'Aula · Mente Matemática', materia: matematica, duracao: '1h40', estado: 'feita' },
        { titulo: 'Razão e proporção — 15 questões', detalhe: 'Exercícios · PDF p. 1–4', materia: matematica, duracao: '1h10', estado: 'feita' },
      ],
      rodape: { horario: '06:00–10:50 · 4h50', planejado: '2h50 de 4h50 planejadas' },
    },
    {
      periodo: 'tarde',
      nome: 'Tarde',
      agora: true,
      tarefas: [
        { titulo: 'Cálculo mental', detalhe: 'Arrastada da manhã · 20 min', materia: matematica, duracao: '0h20', estado: 'atrasada' },
        { titulo: 'Fundamentos da termologia', detalhe: 'Aula + 10 questões · Ferretto', materia: fisica, duracao: '2h30', estado: 'atual', cronometro: '0:05 de 2h30' },
      ],
      revisoes: daTarde,
      rodape: { horario: '14:00–18:00 · 4h00', planejado: '4h50 de 4h00 — 50 min a mais', excesso: true },
    },
    {
      periodo: 'noite',
      nome: 'Noite',
      agora: false,
      tarefas: [
        { titulo: 'Treinamento ENEM — lista 3', detalhe: '15 questões · meta 40 min', materia: matematica, duracao: '0h40', estado: 'pendente' },
        { titulo: 'Membrana celular — função', detalhe: 'Aula · Ferretto', materia: biologia, duracao: '1h00', estado: 'pendente' },
      ],
      rodape: { horario: '19:00–21:00 · 2h00', planejado: '1h40 de 2h00 planejadas' },
    },
  ],
});
