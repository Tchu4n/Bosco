import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import { recusarArrastos, TIPO_DO_DIA } from './arrasto';

/** Dispara o evento num documento falso com a recusa ligada, com os tipos que o arrasto carrega. */
function disparar(evento: 'dragover' | 'drop', types: string[], aceito = false) {
  const documento = new EventTarget();
  // a coluna aceita antes de o evento chegar ao documento
  if (aceito) documento.addEventListener(evento, (e) => e.preventDefault());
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

  it('texto ou link arrastado também é recusado, mesmo com o tipo do dia junto', () => {
    expect(disparar('drop', ['text/uri-list', 'text/plain']).recusado).toBe(true);
    expect(disparar('dragover', [TIPO_DO_DIA, 'text/uri-list'])).toEqual({ recusado: true, dropEffect: 'none' });
    expect(disparar('drop', [TIPO_DO_DIA, 'Files']).recusado).toBe(true);
  });

  it('o arrasto que uma coluna já aceitou fica como está', () => {
    expect(disparar('dragover', [TIPO_DO_DIA], true).dropEffect).toBe('copy');
  });

  it('a janela do Tauri deixa o arrasto para a página (no Windows, o WebView o engoliria)', () => {
    const conf = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8')) as { app: { windows: { dragDropEnabled?: boolean }[] } };
    expect(conf.app.windows.map((w) => w.dragDropEnabled)).toEqual([false]);
  });
});
