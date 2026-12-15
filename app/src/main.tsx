import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { Hoje } from './telas/Hoje';
import { dadosDoDia, dataLocal, usarHoje } from './telas/hoje-do-banco';

// shortcut: a data é a de quando o app abriu; virar o dia com o app aberto pede reabrir.
function App() {
  const [data] = useState(dataLocal);
  const { tarefas, erro, desfazer } = usarHoje(data);
  return <Hoje dados={dadosDoDia(tarefas, data)} aoDesfazer={() => void desfazer()} aviso={erro} />;
}

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <App />
      </MantineProvider>
    </StrictMode>,
  );
}
