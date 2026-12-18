import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode, useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { commands, type Modelo } from './bindings';
import { BotaoAdesivo } from './componentes/BotaoAdesivo';
import { tema, variaveisMantine } from './tema/mantine';
import { mostraHojeVazio } from './telas/escolher-tela';
import { Hoje } from './telas/Hoje';
import { dadosDoDia, dataLocal, usarHoje } from './telas/hoje-do-banco';
import { HojeVazio } from './telas/HojeVazio';

// shortcut: a data é a de quando o app abriu; virar o dia com o app aberto pede reabrir.
function App() {
  const [data] = useState(dataLocal);
  const { hoje, carregado, erro, desfazer, refazer } = usarHoje();
  // O assistente é da Tarefa 8; `modelo` é o que a pessoa escolheu (ausente ao continuar).
  const [assistente, setAssistente] = useState<{ modelo?: Modelo }>();
  const [passo, setPasso] = useState<number>();
  // Antes da primeira leitura `hoje` é um valor de partida: mostrar o Hoje vazio piscaria para quem tem plano.
  const semPlano = mostraHojeVazio(hoje.situacao) && (carregado || erro !== undefined);

  // O rascunho só importa sem plano; relê ao voltar do assistente. Falha na leitura = sem rascunho.
  useEffect(() => {
    if (!semPlano || assistente) return;
    let vivo = true;
    commands.rascunho().then(
      (r) => vivo && setPasso(r ? Math.min(r.passo, 5) : undefined),
      () => vivo && setPasso(undefined),
    );
    return () => {
      vivo = false;
    };
  }, [semPlano, assistente]);

  if (!carregado && erro === undefined) return null;
  if (semPlano && assistente) {
    return (
      <div>
        <p>Assistente (tarefa 8)</p>
        <BotaoAdesivo onClick={() => setAssistente(undefined)}>Voltar</BotaoAdesivo>
      </div>
    );
  }
  if (semPlano) {
    return (
      <HojeVazio
        temRascunho={passo !== undefined}
        etapa={passo === undefined ? undefined : { atual: passo, total: 5 }}
        aoEscolher={(modelo) => setAssistente({ modelo })}
        aoContinuar={() => setAssistente({})}
        aoDesfazer={() => void desfazer()}
        aoRefazer={() => void refazer()}
        aviso={erro}
      />
    );
  }
  return <Hoje dados={dadosDoDia(hoje, data)} aoDesfazer={() => void desfazer()}
      aoRefazer={() => void refazer()}
      aviso={erro} />;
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
