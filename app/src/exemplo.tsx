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
import { Aviso } from './componentes/Aviso';
import { hojeAtrasadaExemplo, hojeExemplo } from './telas/hoje-exemplo';

// `?cena=1405`: "Hoje — 14_05, manhã não terminou", com o toast do arrasto.
const cena1405 = new URLSearchParams(window.location.search).get('cena') === '1405';

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <Hoje dados={cena1405 ? hojeAtrasadaExemplo : hojeExemplo} />
        {cena1405 && <Aviso aviso={{ texto: 'Manhã não terminou · Cálculo mental foi para a tarde', aoDesfazer: () => undefined }} aoFechar={() => undefined} />}
      </MantineProvider>
    </StrictMode>,
  );
}
