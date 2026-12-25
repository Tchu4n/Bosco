import { Alert } from '@mantine/core';
import { InfoIcon, WarningIcon } from '@phosphor-icons/react';

import type { EfeitoNaRotina_Serialize } from '../bindings';
import { continuaNoCalendario, planoTermina } from '../telas/frases-da-rotina';
import { frasesDaFila } from '../telas/frases-do-efeito';
import m from '../telas/modais/Modais.module.css';

type Props = {
  efeito: EfeitoNaRotina_Serialize | undefined;
  hoje: string;
  /** Há matéria que não termina (`fim.nao_terminam`): a data do núcleo não é a do plano. */
  naoTerminam: boolean;
  /** O efeito de antes, esmaecido enquanto o novo não vem. */
  velho?: boolean;
};

/** O efeito de uma mudança na grade: na confirmação da célula e na "Nova atividade fixa". */
export function EfeitoDaGrade({ efeito, hoje, naoTerminam, velho }: Props) {
  const frases = efeito ? frasesDaFila(efeito.efeitos, hoje) : [];
  const plano = efeito && !naoTerminam && planoTermina(efeito, hoje);
  const vermelho = frases.some((f) => f.vermelha);
  return (
    <div className={m.efeito} role="status">
      {efeito && (
        <Alert role="none" className={m.ontemInfo} data-tipo="info" data-excede={vermelho || undefined} data-velho={velho || undefined} icon={vermelho ? <WarningIcon size={18} /> : <InfoIcon size={18} />}>
          {frases.map((f) => (
            <div key={f.texto} className={m.efeitoFrase} data-vermelha={f.vermelha || undefined}>
              {f.texto}
            </div>
          ))}
          {plano && <div>{plano}</div>}
          {/* dois dias com a mesma troca dizem a mesma coisa */}
          {[...new Set(efeito.continuam.map((t) => continuaNoCalendario(t, hoje)))].map((frase) => (
            <div key={frase}>{frase}</div>
          ))}
        </Alert>
      )}
    </div>
  );
}
