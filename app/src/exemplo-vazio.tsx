// Página de exemplo (exemplo-vazio.html): a tela Hoje vazio com dados fixos, para o teste visual.
// Fica fora do app: o app (index.html) só lê o banco.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { HojeVazio } from './telas/HojeVazio';

const parcial = new URLSearchParams(window.location.search).has('rascunho');
const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <HojeVazio temRascunho={parcial} etapa={{ atual: 3, total: 5 }} aoEscolher={() => undefined} aoContinuar={() => undefined} />
      </MantineProvider>
    </StrictMode>,
  );
}
