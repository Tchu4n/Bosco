// A tela "Hoje" do FigCraft (docs/design/telas/Hoje.png), só para a página de exemplo do teste
// visual (exemplo.html); o app lê o banco. Os nomes de matéria e assunto vêm do plano de exemplo
// do núcleo (semente.json, gerado de `bosco_nucleo::exemplo`); aqui fica só o que o modelo ainda
// não tem (detalhe, duração, cor, horários, revisões, citação) e a Física de exemplo, que no
// núcleo tem a fila vazia de propósito.
import { AtomIcon, DnaIcon, SigmaIcon } from '@phosphor-icons/react';

import semente from './semente.json';
import type { DadosHoje, Materia } from './tipos';

const plano: { materias: Record<string, { nome: string }>; filas: Record<string, { nome: string }[]> } = semente;
const nome = (materia: number) => plano.materias[materia].nome;
const assunto = (materia: number, i: number) => plano.filas[materia][i].nome;

const matematica: Materia = { nome: nome(1), cor: 'var(--materia-mat)', corTexto: 'var(--materia-mat-texto)', Icone: SigmaIcon };
const fisica: Materia = { nome: nome(2), cor: 'var(--materia-fis)', corTexto: 'var(--materia-fis-texto)', Icone: AtomIcon };
const biologia: Materia = { nome: nome(3), cor: 'var(--materia-bio)', corTexto: 'var(--materia-bio-texto)', Icone: DnaIcon };

export const hojeExemplo: DadosHoje = {
  pilulas: { semana: 'Semana 2 de 34', bloco: 'Bloco 1 de 3', retaFinal: '33 semanas até a reta final' },
  naoLidas: 3,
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
      revisoes: [],
      rodape: { horario: '06:00–10:50 · 4h50', planejado: '3h10 de 4h50 planejadas' },
    },
    {
      periodo: 'tarde',
      nome: 'Tarde',
      agora: false,
      tarefas: [
        { titulo: 'Fundamentos da termologia', detalhe: 'Aula + 10 questões · Ferretto', materia: fisica, duracao: '2h30', estado: 'pendente' },
      ],
      revisoes: [
        'Estequiometria · 4 erros no último simulado',
        'Questão 12, razão e proporção · pendente há 3 dias',
        'Dilatação linear · vista semana passada',
      ],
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
      revisoes: [],
      rodape: { horario: '19:00–21:00 · 2h00', planejado: '1h40 de 2h00 planejadas' },
    },
  ],
};
