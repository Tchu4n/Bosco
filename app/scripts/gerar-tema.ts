// Lê docs/design/tokens.dtcg.json e escreve src/tema/variaveis.css e src/tema/mantine.ts.
// Rode com `pnpm tema` depois que os tokens mudarem; o teste tema_cobre_todos_os_tokens cobra.
import { readFileSync, writeFileSync } from 'node:fs';

type No = { $value?: string; [chave: string]: unknown };

const raiz = new URL('../', import.meta.url);
const dtcg = JSON.parse(readFileSync(new URL('../docs/design/tokens.dtcg.json', raiz), 'utf8')) as {
  Tema: No;
};

const tokens: [string, string][] = [];
(function percorrer(no: No, caminho: string[]) {
  if (typeof no.$value === 'string') {
    tokens.push([caminho.join('-'), no.$value]);
    return;
  }
  for (const [chave, filho] of Object.entries(no)) {
    if (!chave.startsWith('$')) percorrer(filho as No, [...caminho, chave]);
  }
})(dtcg.Tema, []);

// "{Tema.texto.primario}" vira var(--texto-primario); o resto é a cor em hex.
const apelido = /^\{Tema\.(.+)\}$/;
const valorCss = (v: string) => v.replace(apelido, (_, c: string) => `var(--${c.replaceAll('.', '-')})`);
const hex = (nome: string): string => {
  const v = tokens.find(([n]) => n === nome)?.[1];
  if (v === undefined) throw new Error(`token ${nome} não existe`);
  const a = apelido.exec(v);
  return a ? hex(a[1].replaceAll('.', '-')) : v;
};

const css = `/* Gerado por scripts/gerar-tema.ts a partir de docs/design/tokens.dtcg.json. Não edite. */
@font-face {
  font-family: 'Nunito';
  src: url('../assets/fontes/Nunito.ttf') format('truetype');
  font-weight: 200 1000;
  font-display: block;
}

:root {
${tokens.map(([n, v]) => `  --${n}: ${valorCss(v)};`).join('\n')}
}
`;

// Escala de 10 tons para o Mantine: o token no tom 6 (o primaryShade padrão), clareando
// para o branco nos tons 0–5 e escurecendo para o preto nos tons 7–9.
function escala(base: string): string[] {
  const rgb = [1, 3, 5].map((i) => parseInt(base.slice(i, i + 2), 16));
  const misturar = (alvo: number, t: number) =>
    '#' + rgb.map((c) => Math.round(c + (alvo - c) * t).toString(16).padStart(2, '0')).join('');
  return [0.92, 0.8, 0.65, 0.5, 0.35, 0.18].map((t) => misturar(255, t))
    .concat(base.slice(0, 7), ...[0.15, 0.3, 0.45].map((t) => misturar(0, t)));
}

const lista = (cores: string[]) => `[${cores.map((c) => `'${c}'`).join(', ')}]`;

const mantine = `// Gerado por scripts/gerar-tema.ts a partir de docs/design/tokens.dtcg.json. Não edite.
import { createTheme } from '@mantine/core';

import a from '../componentes/adesivo.module.css';

export const tema = createTheme({
  primaryColor: 'contorno',
  colors: {
    contorno: ${lista(escala(hex('contorno')))},
  },
  black: '${hex('texto-primario')}',
  white: '${hex('fundo-superficie')}',
  fontFamily: 'Nunito, sans-serif',
  headings: { fontFamily: 'Nunito, sans-serif', fontWeight: '800' },
  // Régua do DESIGN.md: texto 12, 13, 15, 17, 20; cantos 4, 8, 12, 16, 22 (pílula e botão: 99).
  fontSizes: { xs: '12px', sm: '13px', md: '15px', lg: '17px', xl: '20px' },
  radius: { xs: '4px', sm: '8px', md: '12px', lg: '16px', xl: '22px' },
  defaultRadius: 'xl',
  // Foco do DESIGN.md (anel navy tracejado) em toda peça do Mantine; a regra fica em global.css.
  focusClassName: 'foco',
  // prefers-reduced-motion: Modal, Popover e afins ficam sem transição (HANDOFF), num lugar só.
  respectReducedMotion: true,
  // Tudo que se clica se move como botão (DESIGN.md): o que vem pronto do Mantine, num lugar só.
  components: {
    Menu: { classNames: { item: \`\${a.adesivo} \${a.liso}\` } },
    Modal: { classNames: { close: \`\${a.adesivo} \${a.liso}\` } },
    NumberInput: { classNames: { control: \`\${a.adesivo} \${a.vazado}\` } }, // dentro do campo: só se desloca
    Select: { classNames: { option: \`\${a.adesivo} \${a.liso} \${a.opcao}\` } },
  },
});

// Fundo e texto do app saem dos tokens, pelo resolvedor de variáveis do Mantine.
export const variaveisMantine = () => ({
  variables: {},
  light: { '--mantine-color-body': 'var(--fundo-app)', '--mantine-color-text': 'var(--texto-primario)' },
  dark: {},
});
`;

writeFileSync(new URL('src/tema/variaveis.css', raiz), css);
writeFileSync(new URL('src/tema/mantine.ts', raiz), mantine);
console.log(`${tokens.length} tokens → src/tema/variaveis.css e src/tema/mantine.ts`);
