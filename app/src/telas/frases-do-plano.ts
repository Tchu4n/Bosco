// Os textos dos cartões Plano e Blocos e dias. Só formato; os números vêm do núcleo.
import type { DadosDoPlano_Serialize, EfeitoNoPlano_Serialize, EfeitoNosHorarios_Serialize, HojeNaoDa, Reta } from '../bindings';
import { lista } from './assistente/itens-do-resumo';
import { diaMarcado, fraseDaFalha } from './frases-da-fila';
import { diaComData, planoTermina } from './frases-da-rotina';
import { frasesDaFila } from './frases-do-efeito';
import { comBloco, data } from './modais/aplicar-a-troca';
import { somarDias } from './semana-do-banco';

// Cartão Plano

export type LinhaDoEfeito = { texto: string; vermelha?: boolean; titulo?: boolean };

/** As linhas do efeito de "Mudar datas"; `datas` é o que foi pedido e `antes`, o gravado. */
export function frasesDasDatas(
  antes: DadosDoPlano_Serialize,
  datas: { inicio: string; limite: string; reta_final: Reta },
  e: EfeitoNoPlano_Serialize,
  hoje: string,
  naoTerminam: boolean,
): LinhaDoEfeito[] {
  const dia = (iso: string | null) => (iso ? data(iso, hoje) : 'Sem');
  const linhas: LinhaDoEfeito[] = [];
  const mudou = (rotulo: string, de: string | null, para: string | null) => de !== para && linhas.push({ texto: `${rotulo}: ${dia(de)} → ${dia(para)}`, titulo: true });
  mudou('Início', antes.inicio, datas.inicio);
  mudou('Data limite', antes.limite, datas.limite);
  if (datas.reta_final === 'Junto' && e.reta && e.reta_antes && e.reta !== e.reta_antes) linhas.push({ texto: `A reta final vai junto: começa em ${dia(e.reta)}, em vez de ${dia(e.reta_antes)}.` });
  else mudou('Reta final', e.reta_antes, e.reta);
  if (e.so_reta_final) linhas.push({ texto: 'As semanas novas são de reta final. Para voltar a receber assuntos, mude a data dela.' });
  // com matéria que não termina, a data do núcleo não é a do plano
  const termina = naoTerminam || e.efeitos.some((x) => !x.termina && !x.vazia) ? null : e.termina;
  // com a reta final em curso, nenhum dia recebe
  if (e.ultimo_dia)
    linhas.push({
      texto: `O plano recebe assuntos até ${dia(e.ultimo_dia)}.${termina ? ` No ritmo atual, termina em ${dia(termina)}.` : ''}`,
      vermelha: termina !== null && termina > e.ultimo_dia,
    });
  linhas.push(...frasesDaFila(e.efeitos, hoje));
  const fases = e.fases_que_saem;
  if (fases.length > 0) linhas.push({ texto: fases.length === 1 ? `A fase ${fases[0]} sai do plano.` : `As fases ${lista(fases)} saem do plano.` });
  if (e.soltas > 0) linhas.push({ texto: e.soltas === 1 ? '1 tarefa com dia marcado volta para a fila.' : `${e.soltas} tarefas com dia marcado voltam para a fila.` });
  const dias = e.dias_que_saem;
  if (dias > 0) linhas.push({ texto: dias === 1 ? '1 dia de folga, simulado ou revisão deixa de estar marcado.' : `${dias} dias de folga, simulado ou revisão deixam de estar marcados.` });
  for (const [a, b] of e.trocas_que_param) {
    const motivo = e.reta && e.reta <= b ? 'a reta final entra nessa semana' : 'o plano muda nessa semana';
    linhas.push({ texto: `A troca de ${diaMarcado(a, hoje)} com ${diaMarcado(b, hoje)} deixa de valer: ${motivo}.` });
  }
  if (e.semanas !== null) {
    const quantas = e.semanas === 0 ? 'não chega a 1 semana' : e.semanas === 1 ? 'é 1 semana' : `são ${e.semanas} semanas`;
    linhas.push({ texto: `De ${dia(datas.inicio)} a ${dia(datas.limite)} ${quantas}. Dá para seguir; o Bosco avisa quando uma matéria não couber.`, vermelha: true });
  }
  return linhas;
}

const RECUSAS_DO_PLANO: Record<string, string> = {
  nome_do_plano_invalido: 'O nome do plano precisa ter de 1 a 40 caracteres.',
  plano_ja_comecou: 'O plano já começou.',
  sem_tempo_antes_da_reta_final: 'Não sobra tempo antes da reta final. Escolha outra data para ela ou desligue.',
  reta_final_invalida: 'A reta final precisa começar de amanhã até a véspera da data limite, depois do início.',
  limite_antes_do_inicio: 'A data limite precisa ser depois do início.',
  limite_longe_demais: 'A data limite pode ir até 31 de dezembro de 2150.',
  dia_passado: 'Escolha um dia de hoje em diante.',
};

/** A frase de uma recusa do cartão Plano. */
export const fraseDaRecusaDoPlano = (codigo: string, semFrase?: string) => RECUSAS_DO_PLANO[codigo] ?? fraseDaFalha(codigo, semFrase);

// Cartão Blocos e dias

// shortcut: só manhã, tarde e noite ganham "a"; o outro nome fica "o bloco <nome>"
const feminino = (bloco: string) => /^(manhã|tarde|noite)(\s|$)/i.test(bloco);
const aNoite = (bloco: string) => (feminino(bloco) ? `a ${bloco}` : `o ${comBloco(bloco)}`);
const daNoite = (bloco: string) => (feminino(bloco) ? `da ${bloco}` : `do ${comBloco(bloco)}`);

export const fraseDeHojeNaoDa = (motivo: HojeNaoDa) =>
  motivo === 'SemBloco' ? 'Hoje ficaria sem nenhum bloco.' : `${aNoite(motivo.ComFeito).replace(/^./, (l) => l.toUpperCase())} de hoje já tem tarefa feita.`;

/** As linhas do efeito de uma mudança nos blocos, dias e tempo livre. */
export function frasesDosHorarios(e: EfeitoNosHorarios_Serialize, hoje: string, naoTerminam: boolean): { texto: string; vermelha: boolean }[] {
  const linha = (texto: string) => ({ texto, vermelha: false });
  if (e.desde === null) return [linha('Só o nome muda.')];
  const termina = naoTerminam ? undefined : planoTermina(e, hoje);
  const porComecar = e.desde > somarDias(hoje, 1);
  // duas partes do mesmo assunto dizem a mesma coisa
  const pulos = new Set(
    e.pulam.map((p) => (p.para === null ? `${p.nome} fica sem outro bloco hoje e aparece no "Ficou de ontem" de amanhã.` : `${p.nome} passa ${daNoite(p.de)} para ${aNoite(p.para)}.`)),
  );
  return [
    linha(porComecar ? `Vale desde o começo do plano, ${diaComData(e.desde, hoje)}.` : 'Os dias que já passaram ficam como estão.'),
    ...frasesDaFila(e.efeitos, hoje),
    ...(termina ? [linha(termina)] : []),
    ...[...pulos].map(linha),
    ...e.voltam.map((v) => linha(`${v.quantas === 1 ? '1 tarefa marcada' : `${v.quantas} tarefas marcadas`} para ${aNoite(v.bloco)} ${v.quantas === 1 ? 'volta' : 'voltam'} para a fila.`)),
    ...(e.tempo_livre_desde ? [linha(`O tempo livre novo vale de ${diaComData(e.tempo_livre_desde, hoje)}.`)] : []),
  ];
}

/** O aviso de quem salvou: o bloco criado nasce sem matéria, e o próximo passo é a Grade. */
export function avisoDosHorarios(criados: string[]): string {
  if (criados.length === 0) return 'Blocos e dias salvos';
  const quais = criados.length === 1 ? `${comBloco(criados[0]).replace(/^b/, 'B')} criado` : `Blocos ${lista(criados)} criados`;
  return `${quais}, ainda sem matéria. Escolha na Grade semanal.`;
}
