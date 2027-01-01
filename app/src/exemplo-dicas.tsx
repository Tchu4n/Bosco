// Página de exemplo (exemplo-dicas.html): o "?" da tela (`?painel=` troca o painel) e as palavras
// marcadas soltas, numa janela e no canto da tela, para o teste de interação do Playwright. Fica fora do app.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider, Modal, Radio } from '@mantine/core';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { AjudaDaTela } from './dicas/AjudaDaTela';
import { Palavra, Trilha } from './dicas/Palavra';
import type { IdDoPainel } from './dicas/textos';
import { tema, variaveisMantine } from './tema/mantine';

const painel = (new URLSearchParams(location.search).get('painel') ?? 'calendario') as IdDoPainel;

function Pagina() {
  const [aberta, setAberta] = useState(false);
  const [comPalavra, setComPalavra] = useState(true);
  return (
    <div style={{ padding: 24 }}>
      <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
        <h1>Calendário</h1>
        <AjudaDaTela painel={painel} />
      </div>
      <label>
        Campo <input />
      </label>
      <p data-solta="">
        Escolha <Palavra id="alcance">até quando vale</Palavra> a troca.
      </p>
      {/* como dentro de uma caixa: `bloco` já está aberta, `fila` não */}
      <p data-na-trilha="">
        <Trilha value={['bloco']}>
          <Palavra id="bloco">bloco</Palavra> e <Palavra id="fila">fila</Palavra>
        </Trilha>
      </p>
      <button type="button" onClick={() => setAberta(true)}>
        Abrir a janela
      </button>
      {/* a caixa da folga tem duas palavras vizinhas: fila e tempo livre planejado */}
      <p>
        <Palavra id="folga">Folga</Palavra>
      </p>
      <Modal opened={aberta} onClose={() => setAberta(false)} title="Aplicar a troca" closeButtonProps={{ 'aria-label': 'Fechar' }}>
        <Radio name="alcance" label="Só esta semana" defaultChecked />
        <Radio name="alcance" label="Daqui pra frente" />
        <p>{comPalavra && <Palavra id="alcance">Até quando vale cada opção?</Palavra>}</p>
        <button type="button" onClick={() => setComPalavra(false)}>
          Tirar a palavra
        </button>
      </Modal>
      <p style={{ position: 'fixed', right: 8, bottom: 8, margin: 0 }}>
        <Palavra id="data-limite">data limite</Palavra>
      </p>
    </div>
  );
}

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <Pagina />
      </MantineProvider>
    </StrictMode>,
  );
}
