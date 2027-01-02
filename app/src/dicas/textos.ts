// Todos os textos das dicas (docs/specs/2026-12-27-dicas-design.md). `{bloco:blocos}` é uma palavra
// marcada dentro do texto: o id e como ela aparece escrita.
export type IdDaPalavra = 'bloco' | 'fila' | 'assunto' | 'tempo-livre' | 'folga' | 'simulado' | 'dia-livre' | 'atividade-fixa' | 'grade' | 'ritmo' | 'alcance' | 'fase' | 'data-limite' | 'reta-final' | 'historico' | 'ontem' | 'revisao';

export const PALAVRAS: Record<IdDaPalavra, string> = {
  bloco: 'Um horário de estudo do seu dia. Ex.: Manhã, das 6:00 às 10:50. Cada bloco tem uma matéria. Quer duas na mesma tarde? Faça dois blocos menores.',
  fila: 'A lista de {assunto:assuntos} de uma matéria, na ordem de estudo. Em cada {bloco:bloco} da matéria, o Bosco coloca o próximo da lista.',
  assunto: 'O que você vai estudar: uma aula, um capítulo, uma lista de questões. Se for grande, pode ocupar vários {bloco:blocos}.',
  'tempo-livre': 'Horas que o Bosco deixa vazias no fim da semana, para o que atrasar. Ex.: com 4 horas, os últimos {bloco:blocos} ficam livres.',
  folga: 'Um dia de descanso que você marca. O que faltava nele volta para a {fila:fila}. Para atrasar menos, ela gasta o {tempo-livre:tempo livre planejado} da semana.',
  simulado: 'Um dia reservado para uma prova de treino. O que faltava fazer nele volta para a {fila:fila}. Anote os acertos na página Simulados.',
  'dia-livre': 'Um dia da semana em que você não estuda. Quer adiantar algo nele? No Calendário, clique no nome do dia e escolha "Estudar neste dia…".',
  'atividade-fixa': 'Um compromisso que se repete toda semana no mesmo {bloco:bloco}, como treino ou aula. O Bosco não planeja estudo nele.',
  grade: 'Sua semana padrão: a matéria de cada {bloco:bloco}, em cada dia. O que você muda nela se repete toda semana. Para mudar uma só, use o Calendário.',
  ritmo: 'O dia em que você termina os {assunto:assuntos} se seguir o plano como está. Mudou algo no plano? O Bosco refaz a conta.',
  alcance: 'Só esta semana: as próximas não mudam. Até o fim da fase: repete até a {fase:fase} acabar. Daqui pra frente: até o fim do plano. Dias passados não mudam.',
  fase: 'Uma parte do plano, com começo e fim. O Bosco já cria para você. Ex.: 1º semestre, 2º semestre e {reta-final:reta final}.',
  'data-limite': 'O último dia do plano. Ex.: o dia da prova. Se uma matéria não terminar a tempo, o Bosco avisa.',
  'reta-final': 'As últimas semanas antes da {data-limite:data limite}, só para simulados. Não entra {assunto:assunto} novo: tudo precisa terminar antes. Você escolhe se quer ter uma.',
  historico: 'A lista de tudo o que mudou no plano. Desfazer numa linha cancela só aquela mudança. Botão apagado? Pare o mouse nele para ver o motivo.',
  ontem: 'Tarefas que você não concluiu nos dias anteriores. Escolha para onde cada uma vai: um horário livre, um dia à sua escolha ou de volta para a {fila:fila}.',
  revisao: 'Voltar ao que já foi visto. O Bosco sugere assuntos no {bloco:bloco} da matéria. No de Revisão, vêm antes as questões que você errou.',
};

export type IdDoPainel = 'hoje' | 'calendario' | 'pendencias' | 'simulados' | 'perfil-e-plano' | 'rotina' | 'filas' | 'revisao' | 'passo-2' | 'passo-3' | 'passo-4' | 'passo-5';

/** O "?" de cada tela: o que a pessoa quer fazer e o gesto. Sem menu (o assistente), não há Desfazer a citar. */
export const PAINEIS: Record<IdDoPainel, { itens: [titulo: string, texto: string][]; comMenu: boolean }> = {
  hoje: {
    comMenu: true,
    itens: [
      ['Concluir uma tarefa:', 'clique no círculo dela.'],
      ['Não deu tempo?', 'Quando o {bloco:bloco} acaba, a tarefa vai para o próximo bloco de hoje, mesmo que ele seja de outra matéria.'],
      ['O dia acabou?', 'Na próxima vez que você abrir, o Bosco pergunta para onde vai o que sobrou.'],
      ['Para revisar:', 'o círculo é revisei, Rever de novo traz na semana seguinte e ✕ dispensa desta vez.'],
      ['Errou uma questão?', 'Clique no marcador da tarefa. Ela volta na {revisao:Revisão} da semana seguinte.'],
    ],
  },
  calendario: {
    comMenu: true,
    itens: [
      ['Trocar dois dias:', 'arraste um dia sobre o outro, de amanhã em diante.'],
      ['Trocar a matéria de um bloco:', 'clique no bloco, escolha outra e diga até quando vale.'],
      ['Marcar {folga:folga}, {simulado:simulado} ou dia de {revisao:revisão}:', 'clique no nome do dia. O de revisão só aparece num dia vazio.'],
      ['Estudar num {dia-livre:dia livre}:', 'clique no nome dele e escolha "Estudar neste dia…".'],
      ['Dia dourado, no Mês:', 'você concluiu tudo naquele dia.'],
    ],
  },
  pendencias: {
    comMenu: true,
    itens: [
      ['Errou uma questão?', 'Clique em +\u00a0Lembrete e escolha Refazer questão. Ela volta na {revisao:Revisão}.'],
      ['Tem data para fazer?', 'Crie um lembrete. O sino avisa no dia.'],
      ['Repete toda semana?', 'Escolha em Repetir. Se você pular uma vez, ela não acumula.'],
      ['Terminou?', 'Clique no círculo. Errou a questão outra vez? Clique em Errei de novo.'],
      ['Passou da validade?', 'Fica em Encerrados, no fim da página.'],
    ],
  },
  simulados: {
    comMenu: true,
    itens: [
      ['Fez uma prova?', 'Clique em Registrar simulado. Área em branco é área que não foi feita.'],
      ['Em dias diferentes?', 'Use o mesmo nome de prova: as áreas se juntam numa linha só.'],
      ['2ª vez:', 'a prova já tinha essa área. Clique na linha para ver cada registro.'],
      ['O gráfico:', 'o acerto de cada área, em %, da prova mais antiga para a mais nova.'],
      ['Nas listas:', 'com 75%, Dentro do tempo ou passou do tempo. Rápida: menos de 60% em menos de 5/8 da meta.'],
    ],
  },
  'perfil-e-plano': {
    comMenu: true,
    itens: [
      ['Mudar um nome:', 'escreva e clique fora do campo. Já fica salvo.'],
      ['Mudar a {data-limite:data limite} ou a {reta-final:reta final}:', 'escolha a data, veja o que muda e clique em Mudar datas.'],
    ],
  },
  rotina: {
    comMenu: true,
    itens: [
      ['Mudar seus horários:', 'ajuste os {bloco:blocos} e clique em Salvar. Vale para todos os dias de estudo.'],
      ['Estudar duas matérias na mesma tarde:', 'encurte o bloco da tarde e crie outro em +\u00a0Bloco.'],
      ['Trocar uma matéria em todas as semanas:', 'clique no lugar dela na {grade:grade semanal}.'],
      ['Trocar só numa semana:', 'faça isso no Calendário. Essa troca não aparece na grade.'],
      ['Reservar um horário fixo,', 'como treino: clique em {atividade-fixa:Atividade fixa}.'],
    ],
  },
  filas: {
    comMenu: true,
    itens: [
      ['Mudar a ordem de estudo:', 'arraste o {assunto:assunto} na {fila:fila}. O de cima vem primeiro.'],
      ['Acrescentar vários assuntos:', 'clique em Importar cronograma e cole a lista. A numeração sai sozinha.'],
      ['Acrescentar um só:', 'clique em Assunto.'],
      ['Cancelar uma mudança antiga:', 'no Histórico, clique em Desfazer na linha dela.'],
    ],
  },
  revisao: {
    comMenu: true,
    itens: [
      ['Cada número:', 'quantos dias depois de terminar o assunto o Bosco sugere revê-lo. Vale para toda matéria.'],
      ['7 dias?', 'É a semana seguinte: o que você terminou numa segunda aparece na outra segunda.'],
      ['Mudar:', 'ajuste os campos e clique em Salvar. Vale na hora, também para o que você já viu.'],
      ['Sem nenhum campo,', 'o Bosco só traz de volta o que você marcar com Rever de novo.'],
    ],
  },
  'passo-2': {
    comMenu: false,
    itens: [
      ['{data-limite:Data limite}:', 'o dia da prova, ou o último dia do plano.'],
      ['{reta-final:Reta final}:', 'as últimas semanas, só para simulados. Não quer? Desligue.'],
      ['Errou uma data?', 'A data limite e a reta final mudam depois, em Configuração > Plano. O início, só até o plano começar.'],
    ],
  },
  'passo-3': {
    comMenu: false,
    itens: [
      ['Escolher:', 'deixe marcado só o que você vai estudar. Falta alguma? Clique em +\u00a0Matéria.'],
      ['Mudar nome, ícone ou cor:', 'clique no lápis.'],
      ['Criou uma matéria nova?', 'No modelo ENEM ela começa sem horário. Escolha um depois, em Configuração > {grade:Grade semanal}.'],
    ],
  },
  'passo-4': {
    comMenu: false,
    itens: [
      ['Seus {bloco:blocos}:', 'os horários em que você estuda. Cada um tem uma matéria.'],
      ['Duas matérias na mesma tarde?', 'Clique nas setas ao lado da lixeira para dividir o bloco.'],
      ['Dias de estudo:', 'marque os dias em que você estuda. Os outros ficam livres. No modelo ENEM, o domingo começa sem matéria.'],
    ],
  },
  'passo-5': {
    comMenu: false,
    itens: [
      ['Tem uma lista pronta?', 'Clique em Importar cronograma e cole tudo de uma vez.'],
      ['São poucos?', 'Clique em Digitar e escreva um por um.'],
      ['Ainda não sabe?', 'Deixe em Depois e acrescente em Configuração > Cursos e filas.'],
    ],
  },
};

/** O texto em pedaços: o que é comum e o que é palavra marcada. */
export function partes(texto: string): (string | { id: IdDaPalavra; escrita: string })[] {
  return Array.from(texto.matchAll(/\{([\w-]+):([^}]+)\}|[^{]+/g), ([tudo, id, escrita]) => (id ? { id: id as IdDaPalavra, escrita } : tudo));
}
