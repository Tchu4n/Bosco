import type { Icon } from '@phosphor-icons/react';
import type { FocusEvent } from 'react';

import type { LinhaDePendencia_Serialize as Linha, LinhaDeRevisao_Serialize as LinhaDeRevisao, QuestoesDoHoje_Serialize, RespostaDaRevisao, RevisoesDoBloco_Serialize } from '../bindings';

/** A matéria é dado da pessoa: nome, ícone e cor chegam como propriedade (auditoria A-06). */
export type Materia = { nome: string; cor: string; corTexto: string; Icone: Icon };

export type EstadoTarefa = 'pendente' | 'atual' | 'feita' | 'atrasada';

export type DadosTarefa = {
  titulo: string;
  detalhe: string;
  /** Sem ela a linha é uma atividade fixa: o cronômetro no lugar da pílula. */
  materia?: Materia;
  duracao: string;
  estado: EstadoTarefa;
  /** Só na Atual: "0:32 de 1h10". */
  cronometro?: string;
  /** A caixa de marcar: sem ela, a tarefa só é mostrada. */
  aoAlternar?: () => void;
  /** O botão "Anotar questão errada em <assunto>"; a atividade fixa não o tem. */
  anotar?: { assunto: string; aoClicar: () => void };
  /** Identidade estável (bloco, assunto, parte) para a chave da lista. */
  chave?: string;
};

export type Periodo = 'manha' | 'tarde' | 'noite';

/** O que as listas que se respondem no bloco têm em comum. */
export type DadosListas = {
  /** A linha "N respondidas hoje" está aberta. */
  aberto: boolean;
  aoAbrir: () => void;
  aoFocar: (e: FocusEvent) => void;
};

/** As questões do bloco de Revisão de hoje, como o núcleo as manda, e o que se faz com elas. */
export type DadosQuestoes = DadosListas & {
  noHoje: QuestoesDoHoje_Serialize;
  aoMarcar: (linha: Linha, errou: boolean) => void;
  aoDesmarcar: (linha: Linha) => void;
  /** "mais N em Pendências"; sem ela, o botão não aparece. */
  aoAbrirPagina?: () => void;
};

/** Os assuntos para revisar num bloco de hoje. */
export type DadosRevisoes = DadosListas & {
  /** A matéria da lista, ou 'revisao' na do bloco de Revisão: não muda quando ela troca de bloco. */
  chave: string;
  noBloco: RevisoesDoBloco_Serialize;
  aoResponder: (linha: LinhaDeRevisao, resposta: RespostaDaRevisao) => void;
  aoDesmarcar: (linha: LinhaDeRevisao) => void;
};

export type DadosBloco = {
  periodo: Periodo;
  nome: string;
  agora: boolean;
  /** Bloco de Revisão: a etiqueta o diz. */
  revisao?: boolean;
  tarefas: DadosTarefa[];
  questoes?: DadosQuestoes;
  revisoes?: DadosRevisoes;
  rodape?: { horario: string; planejado?: string; excesso?: boolean };
  /** Matérias que a grade põe neste bloco e que não têm assunto na fila. */
  semAssuntos?: { id: number; nome: string }[];
  /** "Adicionar assuntos" da matéria; sem ele, o botão não aparece. */
  aoAdicionarAssuntos?: (materia: { id: number; nome: string }) => void;
  /** A grade do dia põe Simulado neste bloco. */
  simulado?: boolean;
  /** "Registrar simulado" do bloco; sem ele, o botão não aparece. */
  aoRegistrarSimulado?: () => void;
};

/** O que vem só do design (pílulas, saudação, citação, relógio) é opcional: o modelo ainda não
 *  tem esses dados, e a tela lida do banco os deixa de fora. */
export type DadosHoje = {
  pilulas?: { semana: string; bloco: string; retaFinal: string; /** O selo da pílula do bloco; sol por padrão. */ periodo?: Periodo };
  data: string;
  saudacao?: string;
  mensagem?: string;
  citacao?: { texto: string; autor: string };
  relogio?: string;
  /** O nome da pessoa (`perfil.nome`), para a janela do dia completo; vazio se ela não disse. */
  nome?: string;
  blocos: DadosBloco[];
  /** Dia sem blocos (livre, antes do início, depois do limite): a frase no lugar deles; no especial (folga, simulado, revisão), embaixo. */
  frase?: string;
  /** "Registrar simulado" junto da frase: dia marcado como simulado e reta final. */
  aoRegistrarSimulado?: () => void;
};
