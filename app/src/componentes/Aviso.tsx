import { ArrowUUpLeftIcon, CheckCircleIcon } from '@phosphor-icons/react';
import { useEffect } from 'react';

import a from './adesivo.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import c from './Aviso.module.css';

export type DadosAviso = { texto: string; aoDesfazer: () => void; /** Já desfeito: um segundo clique gravaria um lote vazio. */ desfeito?: boolean };

const SEGUNDOS = 8;

/** O aviso de uma mudança, com Desfazer. A região existe sempre, para o leitor de tela anunciar o
 *  texto que entra (`aria-live="polite"`). Não usa `@mantine/notifications`: não está instalado. */
export function Aviso({ aviso, aoFechar }: { aviso?: DadosAviso; aoFechar: () => void }) {
  useEffect(() => {
    if (!aviso) return;
    const id = setTimeout(aoFechar, SEGUNDOS * 1000);
    return () => clearTimeout(id);
  }, [aviso, aoFechar]);
  return (
    <div className={c.regiao} role="status" aria-live="polite">
      {aviso && (
        <div className={[a.adesivo, c.aviso].join(' ')}>
          <CheckCircleIcon size={20} aria-hidden />
          <span className={c.texto}>{aviso.texto}</span>
          <BotaoAdesivo type="button" tipo="destaque" selo={<ArrowUUpLeftIcon size={16} />} onClick={aviso.aoDesfazer} disabled={aviso.desfeito}>
            Desfazer
          </BotaoAdesivo>
        </div>
      )}
    </div>
  );
}
