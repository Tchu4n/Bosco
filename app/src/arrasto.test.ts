import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import { recusarArrastos, TIPO_DO_DIA } from './arrasto';

/** Dispara o evento num documento falso com a recusa ligada, com os tipos que o arrasto carrega. */
function disparar(evento: 'dragover' | 'drop', types: string[]) {
  const documento = new EventTarget();
  recusarArrastos(documento);
  const dataTransfer = { types, dropEffect: 'copy' };
  const e = Object.assign(new Event(evento, { cancelable: true }), { dataTransfer });
  documento.dispatchEvent(e);
  return { recusado: e.defaultPrevented, dropEffect: dataTransfer.dropEffect };
}

describe('recusarArrastos (D5)', () => {
  it('um arquivo solto no documento é recusado: a janela não abre o arquivo', () => {
    expect(disparar('drop', ['Files']).recusado).toBe(true);
    expect(disparar('dragover', ['Files'])).toEqual({ recusado: true, dropEffect: 'none' });
  });

  it('texto ou link arrastado também é recusado; o dia que sai da alça, não', () => {
    expect(disparar('drop', ['text/uri-list', 'text/plain']).recusado).toBe(true);
    expect(disparar('dragover', [TIPO_DO_DIA])).toEqual({ recusado: false, dropEffect: 'copy' });
    expect(disparar('drop', [TIPO_DO_DIA]).recusado).toBe(false);
  });

  it('a janela do Tauri deixa o arrasto para a página (no Windows, o WebView o engoliria)', () => {
    const conf = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8')) as { app: { windows: { dragDropEnabled?: boolean }[] } };
    expect(conf.app.windows.map((w) => w.dragDropEnabled)).toEqual([false]);
  });
});
