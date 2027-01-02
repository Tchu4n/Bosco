// O texto do Histórico: o que foi cada lote, por que não dá para desfazer (D7 do Plano 5), quem e quando.
// Só apresentação: os dados vêm do núcleo (`historico`).
import type { Acao, Autor, Conteudo, Impedimento, MudancaNaGrade, Troca } from '../bindings';
import { tituloDoDia } from './assistente/formato-data';
import { lista } from './assistente/itens-do-resumo';
import { dataLocal } from './hoje-do-banco';
import { data, noBloco, oQueMudou, toastDaTroca, virouTipo } from './modais/aplicar-a-troca';
import { pilulaDo } from './semana-do-banco';

const diaDaSemana = (iso: string) => tituloDoDia(iso).split(',')[0];
/** Uma data com aquele dia da semana ISO (1 = segunda), para as frases que só usam o nome dele: 1º de janeiro de 2024 foi segunda. */
const dataDoDia = (dia: number) => `2024-01-0${dia}`;
/** O que a célula virou: o nome da matéria ou o do conteúdo. */
const nomeDo = (conteudo: Conteudo, materia: string | null | undefined) => materia ?? (pilulaDo(conteudo, []).nome || 'outra matéria');

/** "Sábado 9", "Terça 1º"; fora do mês de hoje leva o mês, e fora do ano, o ano ("Sábado 8 jan 2028"). */
const comData = (semana: string, iso: string, hoje: string) => {
  const d = data(iso, hoje);
  return `${semana} ${iso.slice(0, 7) === hoje.slice(0, 7) ? d.split(' ')[0] : d}`;
};

/** A mudança na grade com as frases da Semana; a de um dia só leva a data, senão duas semanas diferentes ficam iguais. */
function fraseDaGrade(mudanca: MudancaNaGrade, materia: string | null, bloco: string | null, fase: string | null, hoje: string): string {
  const { ate } = mudanca.Celula ?? mudanca.Troca;
  const alcance = ate === 'Sempre' ? 'DaquiPraFrente' : ate.Dia !== undefined ? 'SoEstaSemana' : 'AteOFimDaFase';
  const troca: Troca = mudanca.Celula
    ? { Celula: { dia: mudanca.Celula.desde, bloco: mudanca.Celula.bloco, conteudo: mudanca.Celula.conteudo } }
    : { Dias: { a: dataDoDia(mudanca.Troca.a), b: dataDoDia(mudanca.Troca.b) } };
  if (!mudanca.Celula) {
    return alcance === 'SoEstaSemana' ? `${toastDaTroca(troca)} na semana de ${data(mudanca.Troca.desde, hoje)}` : oQueMudou(troca, { alcance, fase }, {});
  }
  const { desde, conteudo } = mudanca.Celula;
  const dia = diaDaSemana(desde);
  const diaDaMudanca = alcance === 'SoEstaSemana' ? comData(dia, desde, hoje) : dia;
  const para = nomeDo(conteudo, materia);
  if (!bloco) return `Mudou um bloco de ${diaDaMudanca.toLowerCase()} para ${para}`;
  if (alcance === 'SoEstaSemana') return `${diaDaMudanca} ${noBloco(bloco)} virou ${para}`;
  return oQueMudou(troca, { alcance, fase }, { bloco, para });
}

/** "Reordenou a fila de Química", "Sábado 9 virou folga", "Desfez: …". `desfeita`: a frase vem depois do "Desfez: ". */
export function fraseDaAcao(acao: Acao, hoje: string, desfeita = false): string {
  if (acao === 'CriouPlano') return 'Criou o plano';
  if (acao === 'RespondeuOntem') return 'Respondeu o que ficou de ontem';
  if (acao === 'MudouPerfil') return 'Mudou o perfil';
  if (acao === 'MudouNomeDoPlano') return 'Mudou o nome do plano';
  if (acao === 'MudouDatas') return 'Mudou as datas do plano';
  if (acao === 'MudouBlocos') return 'Mudou os blocos e dias';
  if (acao === 'CriouCategoriasDoEnem') return 'Criou as categorias de simulado do ENEM';
  if (acao === 'Outra') return 'Outra mudança';
  if (acao.CriouAssunto) return `Criou ${acao.CriouAssunto.nome} em ${acao.CriouAssunto.materia}`;
  if (acao.ImportouAssuntos) {
    const { quantos, materia } = acao.ImportouAssuntos;
    return `Importou ${quantos} ${quantos === 1 ? 'assunto' : 'assuntos'} em ${materia}`;
  }
  if (acao.ReordenouFila) return `Reordenou a fila de ${acao.ReordenouFila.materia}`;
  if (acao.EditouAssunto) return `Editou ${acao.EditouAssunto.nome}`;
  if (acao.MudouDeMateria) return `Mudou ${acao.MudouDeMateria.nome} para ${acao.MudouDeMateria.materia}`;
  if (acao.ApagouAssunto) return `Apagou ${acao.ApagouAssunto.nome} de ${acao.ApagouAssunto.materia}`;
  if (acao.Concluiu) return `Concluiu ${acao.Concluiu.nome}`;
  if (acao.Desmarcou) return `Desmarcou ${acao.Desmarcou.nome}`;
  if (acao.FezAtividade) return `Fez ${acao.FezAtividade.nome}`;
  if (acao.DesmarcouAtividade) return `Desmarcou ${acao.DesmarcouAtividade.nome}`;
  if (acao.MudouGrade) {
    const { mudanca, materia, bloco, fase } = acao.MudouGrade;
    return fraseDaGrade(mudanca, materia ?? null, bloco ?? null, fase ?? null, hoje);
  }
  if (acao.CriouMateria) return `Criou a matéria ${acao.CriouMateria.nome}`;
  if (acao.EditouMateria) return `Editou a matéria ${acao.EditouMateria.nome}`;
  if (acao.ApagouMateria) return `Apagou a matéria ${acao.ApagouMateria.nome}`;
  if (acao.MudouRotina) {
    const { dia, bloco, conteudo, materia } = acao.MudouRotina;
    const semana = diaDaSemana(dataDoDia(dia));
    const para = nomeDo(conteudo, materia);
    return bloco ? `${semana} ${noBloco(bloco)} virou ${para}, toda semana` : `Mudou um bloco de ${semana.toLowerCase()} para ${para}`;
  }
  if (acao.PosNaGrade) {
    const { conteudo, materia, dias } = acao.PosNaGrade;
    return `Pôs ${nomeDo(conteudo, materia)} na grade em ${dias} ${dias === 1 ? 'dia' : 'dias'}`;
  }
  if (acao.MudouDia) {
    const { dia, tipo, livre } = acao.MudouDia;
    return `${comData(diaDaSemana(dia), dia, hoje)} ${virouTipo(tipo, livre)}`;
  }
  if (acao.PlanejouDia) {
    const { dia } = acao.PlanejouDia;
    return `Planejou ${comData(diaDaSemana(dia).toLowerCase(), dia, hoje)}`;
  }
  if (acao.PrendeuTarefa) {
    const { nome, dia } = acao.PrendeuTarefa;
    return `Marcou ${nome} para ${comData(diaDaSemana(dia).toLowerCase(), dia, hoje)}`;
  }
  if (acao.CriouLembrete) {
    const { texto, questao } = acao.CriouLembrete;
    return questao ? `Anotou a questão ${texto}` : `Criou o lembrete ${texto}`;
  }
  if (acao.EditouLembrete) return `Editou ${acao.EditouLembrete.texto}`;
  if (acao.ApagouLembrete) return `Apagou ${acao.ApagouLembrete.texto}`;
  if (acao.ConcluiuLembrete) {
    const { texto, questao, errou } = acao.ConcluiuLembrete;
    if (errou) return `Errou de novo ${texto}`;
    // "Refez" depois de "Desfez: " ou "Refez: " confundiria os dois sentidos
    return questao && !desfeita ? `Refez ${texto}` : `Concluiu ${texto}`;
  }
  if (acao.DesmarcouLembrete) return `Desmarcou ${acao.DesmarcouLembrete.texto}`;
  if (acao.CriouCategoria) return `Criou a categoria ${acao.CriouCategoria.nome}`;
  if (acao.EditouCategoria) return `Editou a categoria ${acao.EditouCategoria.nome}`;
  if (acao.RespondeuRevisao) {
    const { nome, resposta } = acao.RespondeuRevisao;
    return `${{ Revisou: 'Revisou', VaiRever: 'Vai rever', Dispensou: 'Dispensou a revisão de' }[resposta]} ${nome}`;
  }
  if (acao.DesmarcouRevisao) return `Desmarcou a revisão de ${acao.DesmarcouRevisao.nome}`;
  if (acao.MudouIntervalos) {
    const { intervalos } = acao.MudouIntervalos;
    if (intervalos.length === 0) return 'Tirou os intervalos das revisões';
    return `Mudou os intervalos das revisões para ${lista(intervalos.map(String))} ${intervalos.at(-1) === 1 ? 'dia' : 'dias'}`;
  }
  if (acao.RegistrouSimulado) return `Registrou ${acao.RegistrouSimulado.prova}`;
  if (acao.EditouSimulado) return `Editou ${acao.EditouSimulado.prova}`;
  if (acao.ApagouSimulado) return `Apagou ${acao.ApagouSimulado.prova}`;
  if (acao.CriouCategoriaDeSimulado) return `Criou a categoria de simulado ${acao.CriouCategoriaDeSimulado.nome}`;
  if (acao.EditouCategoriaDeSimulado) return `Editou a categoria de simulado ${acao.EditouCategoriaDeSimulado.nome}`;
  if (acao.ApagouCategoriaDeSimulado) return `Apagou a categoria de simulado ${acao.ApagouCategoriaDeSimulado.nome}`;
  // desfazer um "Desfez" é refazer; no terceiro nível volta a ser desfazer
  const dentro = fraseDaAcao(acao.Desfez, hoje, true);
  return dentro.startsWith('Desfez: ') ? `Refez: ${dentro.slice(8)}` : `Desfez: ${dentro.replace(/^Refez: /, '')}`;
}

const IMPEDIMENTO: Record<Extract<Impedimento, string>, string> = {
  AssuntoMudou: 'Este assunto mudou depois',
  TarefaMudou: 'Esta tarefa mudou depois',
  DiaMudou: 'Este dia mudou depois',
  GradeMudou: 'A grade mudou depois',
  JaPassou: 'Este dia já passou',
  BlocoComecou: 'Este bloco já começou',
  FilaMudou: 'A fila mudou depois',
  JaDesfeita: 'Já foi desfeita',
  CriouOPlano: 'Esta mudança criou o plano',
  MateriaMudou: 'Esta matéria mudou depois',
  MateriaEmUso: 'Esta matéria já está em uso',
  MateriaApagada: 'A matéria foi apagada',
  NomeDeMateriaRepetido: 'Já existe outra matéria com este nome',
  PerfilMudou: 'O perfil mudou depois',
  PlanoMudou: 'O plano mudou depois',
  BlocosMudaram: 'Os blocos mudaram depois',
  JaValendo: 'Já começou a valer',
  LembreteMudou: 'Este lembrete mudou depois',
  VezDesmarcada: 'Esta marcação já foi desfeita',
  MateriaSaiu: 'A matéria de antes saiu do plano',
  CategoriaSaiu: 'A categoria de antes saiu do plano',
  CategoriaMudou: 'Esta categoria mudou depois',
  CategoriaEmUso: 'Esta categoria está em uso',
  NomeDeCategoriaRepetido: 'Já existe outra categoria com este nome',
  RevisaoMudou: 'Esta revisão mudou depois',
  IntervalosMudaram: 'Os intervalos mudaram depois',
  SimuladoMudou: 'Este simulado mudou depois',
  CategoriaDeSimuladoMudou: 'Esta categoria mudou depois',
  CategoriaDeSimuladoEmUso: 'Esta categoria está em uso',
  CategoriaDeSimuladoSaiu: 'A categoria deste simulado foi apagada',
  NomeDeCategoriaDeSimuladoRepetido: 'Já existe outra categoria com este nome',
  AreaSaiu: 'A área de antes saiu da categoria',
};

export function fraseDoImpedimento(i: Impedimento): string {
  if (typeof i === 'string') return IMPEDIMENTO[i];
  const { quantos, de } = i.ParteFeita;
  return de === 1 ? 'Este assunto já tem parte feita' : `${quantos} destes assuntos já ${quantos === 1 ? 'tem' : 'têm'} parte feita`;
}

/** "você · sáb 9, 08:12": o instante gravado (UTC) na hora do computador. */
export function quemEQuando(autor: Autor, quando: string, hoje: string): string {
  const d = new Date(quando);
  const iso = dataLocal(d);
  const hora = d.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
  return `${autor === 'IaMcp' ? 'IA via MCP' : 'você'} · ${comData(diaDaSemana(iso).slice(0, 3).toLowerCase(), iso, hoje)}, ${hora}`;
}
