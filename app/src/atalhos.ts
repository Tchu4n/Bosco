import { useEffect } from 'react';

type Tecla = { key: string; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; emCampo: boolean };

/** Ctrl+Z desfaz, Ctrl+Shift+Z refaz; num campo de texto vale o desfazer do próprio campo. */
export function acaoDoAtalho(t: Tecla): 'desfazer' | 'refazer' | undefined {
  if (t.emCampo || !(t.ctrlKey || t.metaKey) || t.key.toLowerCase() !== 'z') return undefined;
  return t.shiftKey ? 'refazer' : 'desfazer';
}

const CAMPO = 'input:not([type="checkbox"], [type="radio"], [type="button"], [type="submit"]), textarea, select, [contenteditable=""], [contenteditable="true"], [role="dialog"]';

export function usarAtalhosDeHistorico(desfazer: () => void, refazer: () => void) {
  useEffect(() => {
    const ouvir = (e: KeyboardEvent) => {
      // com uma janela aberta, desfazer mudaria o plano por baixo dela. O foco não basta para saber:
      // gravando, o botão desabilita e ele cai no `body`. Os balões têm `role="dialog"`, mas não `aria-modal`.
      if (document.querySelector('[aria-modal="true"]')) return;
      const alvo = e.target instanceof Element ? e.target : null;
      const acao = acaoDoAtalho({ key: e.key, ctrlKey: e.ctrlKey, metaKey: e.metaKey, shiftKey: e.shiftKey, emCampo: alvo?.closest(CAMPO) != null });
      if (!acao) return;
      e.preventDefault();
      (acao === 'desfazer' ? desfazer : refazer)();
    };
    window.addEventListener('keydown', ouvir);
    return () => window.removeEventListener('keydown', ouvir);
  }, [desfazer, refazer]);
}
