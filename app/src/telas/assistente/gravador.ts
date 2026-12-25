import { getCurrentWindow } from '@tauri-apps/api/window';

import type { Conferencia_Serialize } from '../../bindings';

/**
 * Grava o rascunho a cada mudança sem fazer uma gravação por tecla: espera `atraso` ms de calma,
 * ou grava na hora com `descarregar` (trocar de passo, sair do campo, sair, começar). As
 * gravações saem em fila, e só a resposta da última vai para a tela. Depois de `encerrar` nada
 * mais é gravado, para que uma gravação atrasada não recrie o rascunho que o Começar apagou.
 */
export class Gravador<R> {
  private pendente?: { r: R };
  private temporizador?: ReturnType<typeof setTimeout>;
  private fila: Promise<unknown> = Promise.resolve();
  private ultima = 0;
  private encerrado = false;

  constructor(
    private readonly gravar: (r: R) => Promise<Conferencia_Serialize>,
    private readonly aoConferir: (c: Conferencia_Serialize) => void,
    private readonly aoFalhar: (e: unknown) => void,
    private readonly atraso = 300,
  ) {}

  agendar(r: R) {
    if (this.encerrado) return;
    this.pendente = { r };
    clearTimeout(this.temporizador);
    this.temporizador = setTimeout(() => void this.descarregar(), this.atraso);
  }

  /** Grava já o que estava esperando e devolve a conferência; `undefined` se não havia nada, falhou ou ficou velha. */
  descarregar(): Promise<Conferencia_Serialize | undefined> {
    clearTimeout(this.temporizador);
    const p = this.pendente;
    this.pendente = undefined;
    if (!p || this.encerrado) return this.fila.then(() => undefined);
    const numero = ++this.ultima;
    const envio = this.fila.then(async () => {
      if (this.encerrado) return undefined;
      try {
        const c = await this.gravar(p.r);
        if (numero !== this.ultima) return undefined;
        this.aoConferir(c);
        return c;
      } catch (e) {
        // a resposta não se perde: volta a esperar, a menos que já tenha saído uma mais nova
        if (numero === this.ultima) this.pendente ??= p;
        this.aoFalhar(e);
        return undefined;
      }
    });
    this.fila = envio;
    return envio;
  }

  encerrar() {
    this.encerrado = true;
    clearTimeout(this.temporizador);
    this.pendente = undefined;
  }
}

/** Ao fechar a janela: espera a gravação terminar, mas no máximo `limiteMs`, para não prender o app. */
export function esperarAntesDeFechar(descarregar: () => Promise<unknown>, limiteMs: number): Promise<void> {
  return Promise.race([descarregar().then(() => undefined, () => undefined), new Promise<void>((r) => setTimeout(r, limiteMs))]);
}

/** Fechar a janela espera `descarregar` terminar (no máximo 1,5 s); fora do Tauri não há janela para vigiar. Devolve como parar. */
export function gravarAoFechar(descarregar: () => Promise<unknown>): () => void {
  let soltar: (() => void) | undefined;
  let vivo = true;
  try {
    const janela = getCurrentWindow();
    void janela
      .onCloseRequested(async (e) => {
        e.preventDefault();
        await esperarAntesDeFechar(descarregar, 1500);
        await janela.destroy();
      })
      .then((f) => (vivo ? (soltar = f) : f()))
      .catch(() => undefined);
  } catch {
    /* sem janela do Tauri */
  }
  return () => {
    vivo = false;
    soltar?.();
  };
}
