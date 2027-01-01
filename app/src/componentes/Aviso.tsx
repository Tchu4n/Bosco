import { ArrowUUpLeftIcon, BellIcon, CheckCircleIcon, WarningIcon, type Icon } from '@phosphor-icons/react';
import { useEffect } from 'react';

import a from './adesivo.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import c from './Aviso.module.css';

export type DadosAviso = {
  texto: string;
  aoDesfazer?: () => void;
  /** Já desfeito: um segundo clique gravaria um lote vazio. */
  desfeito?: boolean;
  /** Outro botão, no lugar do Desfazer: o aviso lembra, e não conta uma mudança. */
  acao?: { rotulo: string; Icone: Icon; aoClicar: () => void };
  /** Nada foi gravado: o triângulo no lugar do certo. */
  falha?: boolean;
};

const SEGUNDOS = 8;

/** O aviso de uma mudança, com Desfazer ou outra ação. A região existe sempre, para o leitor de tela anunciar o
 *  texto que entra (`aria-live="polite"`). Não usa `@mantine/notifications`: não está instalado. */
export function Aviso({ aviso, aoFechar }: { aviso?: DadosAviso; aoFechar: () => void }) {
  useEffect(() => {
    if (!aviso) return;
    const id = setTimeout(aoFechar, SEGUNDOS * 1000);
    return () => clearTimeout(id);
  }, [aviso, aoFechar]);
  const { Icone, rotulo, aoClicar } = aviso?.acao ?? { Icone: ArrowUUpLeftIcon, rotulo: 'Desfazer', aoClicar: aviso?.aoDesfazer };
  const Marca = aviso?.falha ? WarningIcon : aviso?.acao ? BellIcon : CheckCircleIcon; // o certo é só do que foi gravado
  return (
    <div className={c.regiao} role="status" aria-live="polite">
      {aviso && (
        <div className={[a.adesivo, c.aviso].join(' ')}>
          <Marca size={20} aria-hidden />
          <span className={c.texto}>{aviso.texto}</span>
          {aoClicar && (
            <BotaoAdesivo type="button" tipo="destaque" selo={<Icone size={16} />} onClick={aoClicar} disabled={aviso.desfeito}>
              {rotulo}
            </BotaoAdesivo>
          )}
        </div>
      )}
    </div>
  );
}
