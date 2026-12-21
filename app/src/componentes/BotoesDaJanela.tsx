import { CopyIcon, MinusIcon, SquareIcon, XIcon } from '@phosphor-icons/react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect, useState } from 'react';

import { BotaoRedondo } from './BotaoRedondo';

type Janela = { minimize: () => unknown; toggleMaximize: () => unknown; close: () => unknown };

export function BotoesView({ janela, maximizada }: { janela: Janela; maximizada: boolean }) {
  return (
    <>
      <BotaoRedondo rotulo="Minimizar" Icone={MinusIcon} tamanho={28} icone={16} aoClicar={() => void janela.minimize()} />
      <BotaoRedondo rotulo={maximizada ? 'Restaurar' : 'Maximizar'} Icone={maximizada ? CopyIcon : SquareIcon} tamanho={28} icone={16} aoClicar={() => void janela.toggleMaximize()} />
      <BotaoRedondo rotulo="Fechar" Icone={XIcon} tamanho={28} icone={16} aoClicar={() => void janela.close()} />
    </>
  );
}

/** Minimizar, maximizar e fechar no lugar dos botões do Windows (a janela não tem moldura). */
export function BotoesDaJanela() {
  const [maximizada, setMaximizada] = useState(false);
  const teste = import.meta.env.MODE === 'teste'; // as telas de exemplo foram desenhadas sem estes botões (D8)

  useEffect(() => {
    if (teste) return;
    let vivo = true;
    let soltar: (() => void) | undefined;
    try {
      const janela = getCurrentWindow();
      const ler = () => janela.isMaximized().then((m) => vivo && setMaximizada(m));
      void ler().catch(() => undefined);
      void janela
        .onResized(() => void ler().catch(() => undefined))
        .then((f) => (vivo ? (soltar = f) : f()))
        .catch(() => undefined);
    } catch {
      /* sem janela do Tauri (navegador) */
    }
    return () => {
      vivo = false;
      soltar?.();
    };
  }, [teste]);

  if (teste) return null;
  let janela: Janela;
  try {
    janela = getCurrentWindow();
  } catch {
    return null;
  }
  return <BotoesView janela={janela} maximizada={maximizada} />;
}
