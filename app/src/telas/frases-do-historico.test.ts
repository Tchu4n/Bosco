import { CheckIcon, XIcon } from '@phosphor-icons/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { Acao, Ate, Impedimento } from '../bindings';
import { Linha } from '../componentes/HistoricoDeAlteracoes';
import { fraseDaAcao, fraseDoImpedimento, quemEQuando } from './frases-do-historico';

const HOJE = '2027-01-11';
const grade = (ate: Ate, materia: string | null = 'Física', fase: string | null = null): Acao => ({
  MudouGrade: { mudanca: { Celula: { desde: '2027-01-12', ate, bloco: 1, conteudo: materia ? { Materia: 2 } : 'Revisao' } }, materia, bloco: 'Tarde', fase },
});
const dias = (ate: Ate, fase: string | null = null): Acao => ({ MudouGrade: { mudanca: { Troca: { desde: '2027-01-12', ate, a: 2, b: 4 } }, materia: null, bloco: null, fase } });

describe('fraseDaAcao', () => {
  const casos: [Acao, string][] = [
    ['CriouPlano', 'Criou o plano'],
    [{ CriouAssunto: { nome: 'Estequiometria', materia: 'Química' } }, 'Criou Estequiometria em Química'],
    [{ ImportouAssuntos: { quantos: 44, materia: 'Física' } }, 'Importou 44 assuntos em Física'],
    [{ ImportouAssuntos: { quantos: 1, materia: 'Física' } }, 'Importou 1 assunto em Física'],
    [{ ReordenouFila: { materia: 'Química' } }, 'Reordenou a fila de Química'],
    [{ EditouAssunto: { nome: 'Estequiometria' } }, 'Editou Estequiometria'],
    [{ MudouDeMateria: { nome: 'Gases', materia: 'Física' } }, 'Mudou Gases para Física'],
    [{ ApagouAssunto: { nome: 'Gases', materia: 'Química' } }, 'Apagou Gases de Química'],
    [{ Concluiu: { nome: 'Razão e proporção' } }, 'Concluiu Razão e proporção'],
    [{ Desmarcou: { nome: 'Razão e proporção' } }, 'Desmarcou Razão e proporção'],
    [{ FezAtividade: { nome: 'Treino' } }, 'Fez Treino'],
    [{ DesmarcouAtividade: { nome: 'Treino' } }, 'Desmarcou Treino'],
    [grade('Sempre'), 'Toda terça à tarde virou Física'],
    [grade({ Dia: '2027-01-12' }), 'Terça 12 à tarde virou Física'],
    [grade({ FimDaFase: { inicio: '2027-01-04', fim: '2027-06-27' } }, null, 'Base'), 'Terça à tarde virou Revisão até o fim da fase "Base"'],
    [dias('Sempre'), 'Toda terça troca com a quinta'],
    [dias({ Dia: '2027-01-14' }), 'Terça e quinta trocaram de lugar na semana de 12 jan'],
    [{ MudouDia: { dia: '2027-01-26', tipo: 'Folga', livre: false } }, 'Terça 26 virou folga'],
    [{ MudouDia: { dia: '2027-02-06', tipo: 'Simulado', livre: false } }, 'Sábado 6 fev virou simulado'],
    [{ MudouDia: { dia: '2028-01-08', tipo: 'Normal', livre: false } }, 'Sábado 8 jan 2028 voltou a ser dia normal'],
    [{ MudouDia: { dia: '2027-01-10', tipo: 'Normal', livre: true } }, 'Domingo 10 voltou a ser dia livre'],
    [{ MudouDia: { dia: '2027-01-10', tipo: 'Folga', livre: true } }, 'Domingo 10 virou folga'],
    [{ MudouDia: { dia: '2027-01-10', tipo: 'Revisao', livre: true } }, 'Domingo 10 virou dia de revisão'],
    ['RespondeuOntem', 'Respondeu o que ficou de ontem'],
    [{ PlanejouDia: { dia: '2027-01-30' } }, 'Planejou sábado 30'],
    [{ PlanejouDia: { dia: '2026-12-26' } }, 'Planejou sábado 26 dez 2026'],
    [{ Desfez: { PlanejouDia: { dia: '2027-01-30' } } }, 'Desfez: Planejou sábado 30'],
    [{ PrendeuTarefa: { nome: 'Gases', dia: '2027-01-16' } }, 'Marcou Gases para sábado 16'],
    [{ Desfez: { MudouDia: { dia: '2027-01-09', tipo: 'Folga', livre: false } } }, 'Desfez: Sábado 9 virou folga'],
    ['MudouPerfil', 'Mudou o perfil'],
    [{ CriouMateria: { nome: 'Redação' } }, 'Criou a matéria Redação'],
    [{ EditouMateria: { nome: 'Redação' } }, 'Editou a matéria Redação'],
    [{ ApagouMateria: { nome: 'Redação' } }, 'Apagou a matéria Redação'],
    [{ MudouRotina: { dia: 2, bloco: 'Tarde', conteudo: { Materia: 2 }, materia: 'Física' } }, 'Terça à tarde virou Física, toda semana'],
    [{ MudouRotina: { dia: 7, bloco: 'Manhã', conteudo: { AtividadeFixa: 'Treino' }, materia: null } }, 'Domingo de manhã virou Treino, toda semana'],
    [{ MudouRotina: { dia: 2, bloco: '', conteudo: { Materia: 2 }, materia: 'Física' } }, 'Mudou um bloco de terça para Física'],
    [{ PosNaGrade: { conteudo: { AtividadeFixa: 'Treino' }, materia: null, dias: 3 } }, 'Pôs Treino na grade em 3 dias'],
    [{ PosNaGrade: { conteudo: { Materia: 2 }, materia: 'Física', dias: 1 } }, 'Pôs Física na grade em 1 dia'],
    [{ Desfez: 'MudouPerfil' }, 'Desfez: Mudou o perfil'],
    ['MudouNomeDoPlano', 'Mudou o nome do plano'],
    ['MudouDatas', 'Mudou as datas do plano'],
    ['MudouBlocos', 'Mudou os blocos e dias'],
    [{ Desfez: 'MudouBlocos' }, 'Desfez: Mudou os blocos e dias'],
    [{ CriouLembrete: { texto: 'Lista', questao: false } }, 'Criou o lembrete Lista'],
    [{ CriouLembrete: { texto: 'Questão 12', questao: true } }, 'Anotou a questão Questão 12'],
    [{ EditouLembrete: { texto: 'Lista' } }, 'Editou Lista'],
    [{ ApagouLembrete: { texto: 'Lista' } }, 'Apagou Lista'],
    [{ ConcluiuLembrete: { texto: 'Lista', questao: false, errou: false } }, 'Concluiu Lista'],
    [{ ConcluiuLembrete: { texto: 'Questão 12', questao: true, errou: false } }, 'Refez Questão 12'],
    [{ ConcluiuLembrete: { texto: 'Questão 12', questao: true, errou: true } }, 'Errou de novo Questão 12'],
    [{ DesmarcouLembrete: { texto: 'Lista' } }, 'Desmarcou Lista'],
    [{ CriouCategoria: { nome: 'Anki' } }, 'Criou a categoria Anki'],
    [{ EditouCategoria: { nome: 'Anki' } }, 'Editou a categoria Anki'],
    [{ Desfez: { ConcluiuLembrete: { texto: 'Questão 12', questao: true, errou: false } } }, 'Desfez: Concluiu Questão 12'],
    [{ Desfez: { Desfez: { ConcluiuLembrete: { texto: 'Questão 12', questao: true, errou: false } } } }, 'Refez: Concluiu Questão 12'],
    [{ Desfez: { ConcluiuLembrete: { texto: 'Questão 12', questao: true, errou: true } } }, 'Desfez: Errou de novo Questão 12'],
    [{ RespondeuRevisao: { nome: 'Gases', resposta: 'Revisou' } }, 'Revisou Gases'],
    [{ RespondeuRevisao: { nome: 'Gases', resposta: 'VaiRever' } }, 'Vai rever Gases'],
    [{ RespondeuRevisao: { nome: 'Gases', resposta: 'Dispensou' } }, 'Dispensou a revisão de Gases'],
    [{ DesmarcouRevisao: { nome: 'Gases' } }, 'Desmarcou a revisão de Gases'],
    [{ MudouIntervalos: { intervalos: [7, 30] } }, 'Mudou os intervalos das revisões para 7 e 30 dias'],
    [{ MudouIntervalos: { intervalos: [1, 7, 15, 30] } }, 'Mudou os intervalos das revisões para 1, 7, 15 e 30 dias'],
    [{ MudouIntervalos: { intervalos: [7] } }, 'Mudou os intervalos das revisões para 7 dias'],
    [{ MudouIntervalos: { intervalos: [1] } }, 'Mudou os intervalos das revisões para 1 dia'],
    [{ MudouIntervalos: { intervalos: [] } }, 'Tirou os intervalos das revisões'],
    [{ Desfez: { RespondeuRevisao: { nome: 'Gases', resposta: 'Revisou' } } }, 'Desfez: Revisou Gases'],
    [{ RegistrouSimulado: { prova: 'ENEM 2011' } }, 'Registrou ENEM 2011'],
    [{ EditouSimulado: { prova: 'ENEM 2011' } }, 'Editou ENEM 2011'],
    [{ ApagouSimulado: { prova: 'ENEM 2011' } }, 'Apagou ENEM 2011'],
    [{ CriouCategoriaDeSimulado: { nome: 'Fuvest' } }, 'Criou a categoria de simulado Fuvest'],
    ['CriouCategoriasDoEnem', 'Criou as categorias de simulado do ENEM'],
    [{ EditouCategoriaDeSimulado: { nome: 'Fuvest' } }, 'Editou a categoria de simulado Fuvest'],
    [{ ApagouCategoriaDeSimulado: { nome: 'Fuvest' } }, 'Apagou a categoria de simulado Fuvest'],
    [{ Desfez: { ApagouSimulado: { prova: 'ENEM 2011' } } }, 'Desfez: Apagou ENEM 2011'],
    [{ Desfez: 'CriouCategoriasDoEnem' }, 'Desfez: Criou as categorias de simulado do ENEM'],
    ['Outra', 'Outra mudança'],
    [{ Desfez: { Desfez: { ReordenouFila: { materia: 'Química' } } } }, 'Refez: Reordenou a fila de Química'],
    [{ Desfez: { Desfez: { Desfez: { ReordenouFila: { materia: 'Química' } } } } }, 'Desfez: Reordenou a fila de Química'],
  ];
  it.each(casos)('%j', (acao, frase) => expect(fraseDaAcao(acao, HOJE)).toBe(frase));

  it('a mudança de um dia só diz a data dela, com o mês e o ano quando não são os de hoje', () => {
    const celula = (desde: string): Acao => ({ MudouGrade: { mudanca: { Celula: { desde, ate: { Dia: desde }, bloco: 1, conteudo: { Materia: 2 } } }, materia: 'Física', bloco: 'Tarde', fase: null } });
    const troca = (desde: string): Acao => ({ MudouGrade: { mudanca: { Troca: { desde, ate: { Dia: desde }, a: 2, b: 4 } }, materia: null, bloco: null, fase: null } });
    expect(fraseDaAcao(celula('2027-01-19'), HOJE)).toBe('Terça 19 à tarde virou Física');
    expect(fraseDaAcao(celula('2027-02-02'), HOJE)).toBe('Terça 2 fev à tarde virou Física');
    expect(fraseDaAcao(troca('2027-02-01'), HOJE)).toBe('Terça e quinta trocaram de lugar na semana de 1º fev');
    expect(fraseDaAcao(troca('2028-01-11'), HOJE)).toBe('Terça e quinta trocaram de lugar na semana de 11 jan 2028');
  });

  it('o dia 1 é "1º", de outro mês ou deste', () => {
    const celula: Acao = { MudouGrade: { mudanca: { Celula: { desde: '2027-06-01', ate: { Dia: '2027-06-01' }, bloco: 1, conteudo: { Materia: 2 } } }, materia: 'Física', bloco: 'Tarde', fase: null } };
    expect(fraseDaAcao(celula, HOJE)).toBe('Terça 1º jun à tarde virou Física');
    expect(fraseDaAcao(celula, '2027-06-10')).toBe('Terça 1º à tarde virou Física');
  });

  it('sem o nome do bloco ou da matéria, a frase continua inteira', () => {
    const celula = (ate: Ate, materia: string | null, bloco: string | null): Acao => ({ MudouGrade: { mudanca: { Celula: { desde: '2027-01-12', ate, bloco: 1, conteudo: { Materia: 2 } } }, materia, bloco, fase: null } });
    expect(fraseDaAcao(celula('Sempre', null, 'Tarde'), HOJE)).toBe('Toda terça à tarde virou outra matéria');
    expect(fraseDaAcao(celula('Sempre', 'Física', null), HOJE)).toBe('Mudou um bloco de terça para Física');
    expect(fraseDaAcao(celula({ Dia: '2027-01-12' }, null, null), HOJE)).toBe('Mudou um bloco de terça 12 para outra matéria');
  });
});

// a linha é função pura: o selo é o primeiro filho dela
it.each([[false, CheckIcon], [true, XIcon]])('o ícone da questão respondida, com "Errei de novo" %s', (errou, icone) => {
  const acao: Acao = { ConcluiuLembrete: { texto: 'Questão 12', questao: true, errou } };
  const linha = Linha({ linha: { lote: 7, autor: 'Pessoa', quando: '2027-01-09T11:12:00Z', acao, impedimento: null }, frase: '', hoje: HOJE, aoDesfazer: vi.fn() });
  const [selo] = (linha.props as { children: { props: { Icone: unknown } }[] }).children;
  expect(selo.props.Icone).toBe(icone);
});

it.each([['Revisou', CheckIcon], ['VaiRever', XIcon], ['Dispensou', XIcon]] as const)('o ícone da revisão respondida com %s', (resposta, icone) => {
  const acao: Acao = { RespondeuRevisao: { nome: 'Gases', resposta } };
  const linha = Linha({ linha: { lote: 7, autor: 'Pessoa', quando: '2027-01-09T11:12:00Z', acao, impedimento: null }, frase: '', hoje: HOJE, aoDesfazer: vi.fn() });
  const [selo] = (linha.props as { children: { props: { Icone: unknown } }[] }).children;
  expect(selo.props.Icone).toBe(icone);
});

describe('fraseDoImpedimento (D7)', () => {
  const casos: [Impedimento, string][] = [
    ['AssuntoMudou', 'Este assunto mudou depois'],
    [{ ParteFeita: { quantos: 1, de: 1 } }, 'Este assunto já tem parte feita'],
    [{ ParteFeita: { quantos: 3, de: 44 } }, '3 destes assuntos já têm parte feita'],
    [{ ParteFeita: { quantos: 1, de: 44 } }, '1 destes assuntos já tem parte feita'],
    ['TarefaMudou', 'Esta tarefa mudou depois'],
    ['DiaMudou', 'Este dia mudou depois'],
    ['GradeMudou', 'A grade mudou depois'],
    ['JaPassou', 'Este dia já passou'],
    ['BlocoComecou', 'Este bloco já começou'],
    ['FilaMudou', 'A fila mudou depois'],
    ['JaDesfeita', 'Já foi desfeita'],
    ['CriouOPlano', 'Esta mudança criou o plano'],
    ['MateriaMudou', 'Esta matéria mudou depois'],
    ['MateriaEmUso', 'Esta matéria já está em uso'],
    ['MateriaApagada', 'A matéria foi apagada'],
    ['NomeDeMateriaRepetido', 'Já existe outra matéria com este nome'],
    ['PerfilMudou', 'O perfil mudou depois'],
    ['PlanoMudou', 'O plano mudou depois'],
    ['BlocosMudaram', 'Os blocos mudaram depois'],
    ['JaValendo', 'Já começou a valer'],
    ['LembreteMudou', 'Este lembrete mudou depois'],
    ['VezDesmarcada', 'Esta marcação já foi desfeita'],
    ['MateriaSaiu', 'A matéria de antes saiu do plano'],
    ['CategoriaSaiu', 'A categoria de antes saiu do plano'],
    ['CategoriaMudou', 'Esta categoria mudou depois'],
    ['CategoriaEmUso', 'Esta categoria está em uso'],
    ['NomeDeCategoriaRepetido', 'Já existe outra categoria com este nome'],
    ['RevisaoMudou', 'Esta revisão mudou depois'],
    ['IntervalosMudaram', 'Os intervalos mudaram depois'],
    ['SimuladoMudou', 'Este simulado mudou depois'],
    ['CategoriaDeSimuladoMudou', 'Esta categoria mudou depois'],
    ['CategoriaDeSimuladoEmUso', 'Esta categoria está em uso'],
    ['CategoriaDeSimuladoSaiu', 'A categoria deste simulado foi apagada'],
    ['NomeDeCategoriaDeSimuladoRepetido', 'Já existe outra categoria com este nome'],
    ['AreaSaiu', 'A área de antes saiu da categoria'],
  ];
  it.each(casos)('%j', (i, frase) => expect(fraseDoImpedimento(i)).toBe(frase));
});

describe('quemEQuando: o instante em UTC na hora do computador', () => {
  afterEach(() => vi.unstubAllEnvs());
  // fuso fixo: numa máquina em UTC, sem ele o teste passaria mesmo sem conversão
  it('converte para o fuso, e o dia pode virar', () => {
    vi.stubEnv('TZ', 'America/Sao_Paulo');
    expect(quemEQuando('Pessoa', '2027-01-09T01:30:00Z', HOJE)).toBe('você · sex 8, 22:30');
  });
  // montado a partir da hora local, para o teste valer em qualquer fuso
  const em = (a: number, m: number, d: number, h: number, min: number) => new Date(a, m - 1, d, h, min).toISOString();
  it('a pessoa e a IA', () => {
    expect(quemEQuando('Pessoa', em(2027, 1, 9, 8, 12), HOJE)).toBe('você · sáb 9, 08:12');
    expect(quemEQuando('IaMcp', em(2027, 1, 8, 21, 40), HOJE)).toBe('IA via MCP · sex 8, 21:40');
  });
  it('outro mês leva o mês; outro ano, o ano', () => {
    expect(quemEQuando('Pessoa', em(2027, 2, 6, 9, 5), HOJE)).toBe('você · sáb 6 fev, 09:05');
    expect(quemEQuando('Pessoa', em(2026, 12, 24, 9, 5), HOJE)).toBe('você · qui 24 dez 2026, 09:05');
  });
});
