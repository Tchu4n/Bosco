import type { Icon } from '@phosphor-icons/react';

/** A matéria é dado da pessoa: nome, ícone e cor chegam como propriedade (auditoria A-06). */
export type Materia = { nome: string; cor: string; corTexto: string; Icone: Icon };

export type EstadoTarefa = 'pendente' | 'atual' | 'feita' | 'atrasada';

export type DadosTarefa = {
  titulo: string;
  detalhe: string;
  materia: Materia;
  duracao: string;
  estado: EstadoTarefa;
  /** Só na Atual: "0:32 de 1h10". */
  cronometro?: string;
};

export type Periodo = 'manha' | 'tarde' | 'noite';

export type DadosBloco = {
  periodo: Periodo;
  nome: string;
  agora: boolean;
  tarefas: DadosTarefa[];
  revisoes: string[];
  rodape?: { horario: string; planejado: string; excesso?: boolean };
};

/** O que vem só do design (pílulas, saudação, citação, relógio) é opcional: o modelo ainda não
 *  tem esses dados, e a tela lida do banco os deixa de fora. */
export type DadosHoje = {
  pilulas?: { semana: string; bloco: string; retaFinal: string };
  naoLidas: number;
  data: string;
  saudacao?: string;
  mensagem?: string;
  citacao?: { texto: string; autor: string };
  relogio?: string;
  blocos: DadosBloco[];
};
