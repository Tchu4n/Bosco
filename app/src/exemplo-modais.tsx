// Página de exemplo (exemplo-modais.html): Novo assunto e Colar lista com os comandos trocados por
// um falso (mockIPC), para o teste de interação do Playwright. Fica fora do app.
// `?rascunho` liga o modo rascunho (aoSalvar), em que nenhum comando de gravação é chamado.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { ColarLista } from './telas/modais/ColarLista';
import { NovoAssunto } from './telas/modais/NovoAssunto';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[]; __salvos: unknown[] };
janela.__chamadas = [];
janela.__salvos = [];

// O falso do núcleo: só o que o teste precisa (`linhas_da_lista` imita a regra do núcleo).
const consulta = new URLSearchParams(window.location.search);
mockIPC(async (cmd, args) => {
  janela.__chamadas.push({ cmd, args: args as Record<string, unknown> });
  if (cmd === 'linhas_da_lista') {
    const texto = String((args as { texto: string }).texto);
    if (consulta.has('falha-lista') && texto !== '') throw 'falhou de propósito';
    if (consulta.has('lento') && texto !== '') await new Promise((r) => setTimeout(r, 600));
    return texto
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter((l) => l !== '');
  }
  return null;
});

const materias = [
  { id: 1, nome: 'Física' },
  { id: 2, nome: 'Química' },
];
const rascunho = consulta.has('rascunho');

function Pagina() {
  const [aberto, setAberto] = useState<'assunto' | 'lista' | null>(null);
  const fechar = () => setAberto(null);
  return (
    <div style={{ padding: 24, display: 'flex', gap: 12 }}>
      <button type="button" onClick={() => setAberto('assunto')}>
        Abrir Novo assunto
      </button>
      <button type="button" onClick={() => setAberto('lista')}>
        Abrir Colar lista
      </button>
      <NovoAssunto aberto={aberto === 'assunto'} materias={materias} materia={2} aoFechar={fechar} aoSalvar={rascunho ? (a) => janela.__salvos.push(a) : undefined} />
      <ColarLista aberto={aberto === 'lista'} materia={materias[0]} aoFechar={fechar} aoSalvar={rascunho ? (linhas, blocos) => janela.__salvos.push({ linhas, blocos }) : undefined} />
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
