import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode, useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { commands, type Modelo, type Rascunho_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { Assistente } from './telas/assistente/Assistente';
import { Casca } from './telas/Casca';
import { escolherTela } from './telas/escolher-tela';
import { Hoje } from './telas/Hoje';
import { dadosDoDia, dataLocal, usarHoje } from './telas/hoje-do-banco';
import { HojeVazio } from './telas/HojeVazio';

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

// shortcut: a data é a de quando o app abriu; virar o dia com o app aberto pede reabrir.
function App() {
  const [data] = useState(dataLocal);
  const { hoje, carregado, erro, desfazer, refazer, reler } = usarHoje();
  // O rascunho do assistente: `lido` espera a primeira resposta de `rascunho()` (o cartão do Hoje vazio
  // depende dele); `assistente` é o rascunho com que o assistente está aberto.
  const [rascunho, setRascunho] = useState<{ lido: boolean; valor?: Rascunho_Serialize }>({ lido: false });
  const [assistente, setAssistente] = useState<Rascunho_Serialize>();
  const [erroDoAssistente, setErroDoAssistente] = useState<string>();

  const tela = escolherTela({ carregado, erro, situacao: hoje.situacao, rascunhoLido: rascunho.lido, assistenteAberto: assistente !== undefined });

  // O rascunho só importa sem plano. Lê uma vez; ao sair do assistente o app já tem o rascunho gravado.
  // Falha na leitura = sem rascunho.
  useEffect(() => {
    if (!carregado || tela === 'hoje' || rascunho.lido) return;
    let vivo = true;
    commands.rascunho().then(
      (r) => vivo && setRascunho({ lido: true, valor: r ?? undefined }),
      () => vivo && setRascunho({ lido: true }),
    );
    return () => {
      vivo = false;
    };
  }, [carregado, tela, rascunho.lido]);

  async function escolher(modelo: Modelo) {
    setErroDoAssistente(undefined);
    try {
      setAssistente(await commands.novoRascunho(modelo, dataLocal()));
    } catch (e) {
      setErroDoAssistente(`Não deu para abrir o assistente: ${mensagem(e)}`);
    }
  }

  switch (tela) {
    case 'espera':
      return null;
    case 'so-aviso':
      return <Casca pilulas={[]} naoLidas={0} atalhos={false} aviso={erro} />;
    case 'assistente':
      return (
        assistente && (
          <Assistente
            rascunho={assistente}
            aoSair={(r) => {
              setRascunho({ lido: true, valor: r });
              setAssistente(undefined);
            }}
            aoComecar={async () => {
              await reler();
              setRascunho({ lido: true });
              setAssistente(undefined);
            }}
          />
        )
      );
    case 'hoje-vazio':
      return (
        <HojeVazio
          temRascunho={rascunho.valor !== undefined}
          etapa={rascunho.valor === undefined ? undefined : { atual: Math.min(rascunho.valor.passo, 5), total: 5 }}
          aoEscolher={(modelo) => void escolher(modelo)}
          aoContinuar={() => setAssistente(rascunho.valor)}
          aoDesfazer={() => void desfazer()}
          aoRefazer={() => void refazer()}
          aviso={erroDoAssistente ?? erro}
        />
      );
    case 'hoje':
      return <Hoje dados={dadosDoDia(hoje, data)} aoDesfazer={() => void desfazer()} aoRefazer={() => void refazer()} aviso={erro} />;
  }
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
