import type { Icon } from '@phosphor-icons/react';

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
  /** Identidade estável (bloco, assunto, parte) para a chave da lista. */
  chave?: string;
};

export type Periodo = 'manha' | 'tarde' | 'noite';

export type DadosBloco = {
  periodo: Periodo;
  nome: string;
  agora: boolean;
  tarefas: DadosTarefa[];
  revisoes: string[];
  rodape?: { horario: string; planejado?: string; excesso?: boolean };
  /** Matérias que a grade põe neste bloco e que não têm assunto na fila. */
  semAssuntos?: { id: number; nome: string }[];
  /** "Adicionar assuntos" da matéria; sem ele, o botão não aparece. */
  aoAdicionarAssuntos?: (materia: { id: number; nome: string }) => void;
};

/** O que vem só do design (pílulas, saudação, citação, relógio) é opcional: o modelo ainda não
 *  tem esses dados, e a tela lida do banco os deixa de fora. */
export type DadosHoje = {
  pilulas?: { semana: string; bloco: string; retaFinal: string; /** O selo da pílula do bloco; sol por padrão. */ periodo?: Periodo };
  naoLidas: number;
  data: string;
  saudacao?: string;
  mensagem?: string;
  citacao?: { texto: string; autor: string };
  relogio?: string;
  /** O nome da pessoa (`perfil.nome`), para a janela do dia completo; vazio se ela não disse. */
  nome?: string;
  blocos: DadosBloco[];
  /** Dia sem blocos (livre, antes do início, depois do limite): a frase no lugar deles. */
  frase?: string;
};
