// Gerado por scripts/gerar-tema.ts a partir de docs/design/tokens.dtcg.json. Não edite.
import { createTheme } from '@mantine/core';

import a from '../componentes/adesivo.module.css';

export const tema = createTheme({
  primaryColor: 'contorno',
  colors: {
    contorno: ['#edeef1', '#d2d5dc', '#b0b5c1', '#8e95a7', '#6c758d', '#46516f', '#1D2B4F', '#192543', '#141e37', '#10182b'],
  },
  black: '#1D2B4F',
  white: '#FFFFFF',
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
    Autocomplete: { classNames: { option: `${a.adesivo} ${a.liso} ${a.opcao}` } },
    Menu: { classNames: { item: `${a.adesivo} ${a.liso}` } },
    Modal: { classNames: { close: `${a.adesivo} ${a.liso}` } },
    NumberInput: { classNames: { control: `${a.adesivo} ${a.vazado}` } }, // dentro do campo: só se desloca
    Select: { classNames: { option: `${a.adesivo} ${a.liso} ${a.opcao}` } },
  },
});

// Fundo e texto do app saem dos tokens, pelo resolvedor de variáveis do Mantine.
export const variaveisMantine = () => ({
  variables: {},
  light: { '--mantine-color-body': 'var(--fundo-app)', '--mantine-color-text': 'var(--texto-primario)' },
  dark: {},
});
