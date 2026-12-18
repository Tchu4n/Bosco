// Página de exemplo (exemplo.html): a tela Hoje com os dados do FigCraft, para o teste visual.
// Fica fora do app: o app (index.html) só lê o banco.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { Hoje } from './telas/Hoje';
import { hojeExemplo } from './telas/hoje-exemplo';

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <Hoje dados={hojeExemplo} />
      </MantineProvider>
    </StrictMode>,
  );
}
