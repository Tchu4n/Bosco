import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { tema } from '../src/tema/mantine';

const ler = (caminho: string) => readFileSync(new URL(caminho, import.meta.url), 'utf8');

type No = { $value?: unknown; [chave: string]: unknown };

// Caminhos de todos os tokens do DTCG, sem a raiz "Tema": ["texto", "primario"], …
function caminhos(no: No, prefixo: string[] = []): string[][] {
  if ('$value' in no) return [prefixo];
  return Object.entries(no)
    .filter(([chave]) => !chave.startsWith('$'))
    .flatMap(([chave, filho]) => caminhos(filho as No, [...prefixo, chave]));
}

describe('tema', () => {
  it('tema_cobre_todos_os_tokens', () => {
    const dtcg = JSON.parse(ler('../../docs/design/tokens.dtcg.json')) as { Tema: No };
    const css = ler('../src/tema/variaveis.css');
    const tokens = caminhos(dtcg.Tema);
    expect(tokens.length).toBeGreaterThan(0);
    const faltando = tokens.map((c) => `--${c.join('-')}:`).filter((v) => !css.includes(v));
    expect(faltando).toEqual([]);
  });

  it('tema_respeita_prefers_reduced_motion', () => {
    expect(tema.respectReducedMotion).toBe(true);
  });
});
