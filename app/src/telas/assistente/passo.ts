import type { Conferencia_Serialize, Rascunho_Serialize } from '../../bindings';

/** O que cada passo recebe do assistente. `mudar` aplica a mudança ao rascunho de agora e grava. */
export type PropsPasso = {
  r: Rascunho_Serialize;
  mudar: (f: (r: Rascunho_Serialize) => Rascunho_Serialize) => void;
  /** Os códigos de erro da conferência deste passo. */
  erros: string[];
  avisos: Conferencia_Serialize['avisos'];
  /** Campo com texto que ainda não vale (data pela metade): a tela espera. */
  marcar: (id: string, ruim: boolean) => void;
};
