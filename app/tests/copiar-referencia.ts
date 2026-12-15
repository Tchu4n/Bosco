import { copyFileSync, mkdirSync } from 'node:fs';

export default function copiarReferencia() {
  const destino = new URL('./.referencia/', import.meta.url);
  mkdirSync(destino, { recursive: true });
  copyFileSync(new URL('../../docs/design/telas/Hoje.png', import.meta.url), new URL('Hoje.png', destino));
}
