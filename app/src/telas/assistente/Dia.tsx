import { commands } from '../../bindings';
import { CamposDoDia } from '../../componentes/CamposDoDia';
import type { PropsPasso } from './passo';

/** Passo 4: como é o seu dia de estudo? Blocos, dias e tempo livre. */
export function Dia({ r, mudar, erros, marcar, avisar }: PropsPasso) {
  return <CamposDoDia valores={r} mudar={mudar} novoBloco={commands.blocoNovo} erros={erros} marcar={marcar} avisar={avisar} />;
}
