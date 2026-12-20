import { TextInput } from '@mantine/core';

import c from './Assistente.module.css';
import { CampoDiaMes } from './Campos';
import { textoDiaMes } from './formato-data';
import type { PropsPasso } from './passo';
import { mensagemDoErro } from './textos';

/** Passo 1: como te chamamos? Nada obrigatório. */
export function Perfil({ r, mudar, erros, marcar }: PropsPasso) {
  const nomeLongo = erros.includes('nome_longo');
  return (
    <div className={c.linhaDeCampos}>
      <TextInput
        className={c.campoMeio}
        label="Nome"
        value={r.perfil.nome}
        error={nomeLongo ? mensagemDoErro('nome_longo') : undefined}
        onChange={(e) => {
          const nome = e.currentTarget.value;
          mudar((x) => ({ ...x, perfil: { ...x.perfil, nome } }));
        }}
      />
      <CampoDiaMes
        className={c.campoMeio}
        id="aniversario"
        rotulo="Aniversário"
        placeholder="dia / mês"
        valor={textoDiaMes(r.perfil.aniversario)}
        erro={erros.includes('aniversario_invalido') ? mensagemDoErro('aniversario_invalido') : undefined}
        marcar={marcar}
        aoLer={(aniversario) => mudar((x) => ({ ...x, perfil: { ...x.perfil, aniversario } }))}
      />
    </div>
  );
}
