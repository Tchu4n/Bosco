// Página de exemplo (exemplo-modais.html): Novo assunto e Colar lista com os comandos trocados por
// um falso (mockIPC), para o teste de interação do Playwright. Fica fora do app.
// `?rascunho` liga o modo rascunho (aoSalvar), em que nenhum comando de gravação é chamado.
// `?fila` liga o modo da Configuração (naFila), com uma linha de cada situação para editar;
// `?ontem` faz o núcleo recusar com `ontem_sem_resposta`. `?falha=<código>` faz só a gravação falhar;
// `?lento-gravar`, `?lento-efeito`, `?lento-fila` atrasam; `?falha-fila` e `?falha-reler` falham.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import type { EfeitoNaFila_Serialize, LinhaDaFila, MudancaNaFila_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { ColarLista } from './telas/modais/ColarLista';
import { NovoAssunto } from './telas/modais/NovoAssunto';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[]; __salvos: unknown[] };
janela.__chamadas = [];
janela.__salvos = [];

const materias = [
  { id: 1, nome: 'Física', icone: 'atom', cor: 'materia/fis' },
  { id: 2, nome: 'Química', icone: 'flask', cor: 'materia/qui' },
];
const linha = (assunto: number, nome: string, e: Partial<LinhaDaFila> = {}): LinhaDaFila => ({ assunto, nome, tipo: 'Aula', blocos: 1, situacao: 'Espera', minimo_de_blocos: 1, solto: true, ...e });
const filas: Record<number, LinhaDaFila[]> = {
  1: [linha(10, 'Cinemática')],
  2: [
    linha(1, 'Mol e massa molar', { blocos: 2, minimo_de_blocos: 2, solto: false, situacao: { Concluido: { dia: '2027-01-05' } } }),
    linha(2, 'Soluções', { blocos: 3, minimo_de_blocos: 2, solto: false, situacao: { EmParte: { feitos: 2 } } }),
    linha(3, 'Gases'),
    linha(4, 'Estequiometria', { tipo: 'Questoes' }),
  ],
};
const efeito = (e: Partial<EfeitoNaFila_Serialize>): EfeitoNaFila_Serialize => ({ materia: 2, nome: 'Química', antes: '2027-08-25', termina: '2027-09-01', vazia: false, evento: 'RetaFinal', vermelho: false, ...e });
const semMudanca = (m: MudancaNaFila_Serialize) => {
  if (!m.Editar) return false;
  const { assunto, dados, lugar } = m.Editar;
  const l = filas[dados.materia]?.find((x) => x.assunto === assunto);
  return lugar === null && l?.nome === dados.nome && l.blocos === dados.blocos && l.tipo === dados.tipo;
};

// O falso do núcleo: só o que o teste precisa (`linhas_da_lista` imita a regra do núcleo).
const consulta = new URLSearchParams(window.location.search);
const atraso = async (nome: string) => {
  if (consulta.has(`lento-${nome}`)) await new Promise((r) => setTimeout(r, 1000));
};
mockIPC(async (cmd, args) => {
  janela.__chamadas.push({ cmd, args: args as Record<string, unknown> });
  if (cmd === 'linhas_da_lista') {
    const texto = String((args as { texto: string }).texto);
    if (consulta.has('falha-lista') && texto !== '') throw 'falhou de propósito';
    if (consulta.has('lento') && texto !== '') await new Promise((r) => setTimeout(r, 600));
    return texto
      .split(/\r?\n/)
      .map((l) => l.trim().replace(/^(Semana \d+ —|\d+[.)]) +/, ''))
      .filter((l) => l !== '');
  }
  if (cmd === 'configuracao') {
    const { materia } = args as { materia: number };
    await atraso('fila');
    if (consulta.has('falha-fila')) throw 'falhou de propósito';
    return { nome: 'Plano ENEM 2027', inicio: '2027-01-04', reta_final: '2027-09-01', limite: '2027-11-07', materias, materia, linhas: filas[materia] };
  }
  if (cmd === 'efeito_na_fila' || cmd === 'mudar_fila') {
    const { mudanca: m } = args as { mudanca: MudancaNaFila_Serialize };
    await atraso(cmd === 'mudar_fila' ? 'gravar' : 'efeito');
    const falha = consulta.get('falha');
    if (cmd === 'mudar_fila' && falha !== null) throw falha;
    if (consulta.has('ontem')) throw 'ontem_sem_resposta';
    if (semMudanca(m)) throw 'lote_vazio';
    if (cmd === 'mudar_fila') return [];
    if (m.Importar) return [efeito({ materia: 1, nome: 'Física', antes: null, termina: '2027-08-12' })];
    if (m.Apagar) return [efeito({ antes: '2027-09-01', termina: '2027-08-30' })];
    if (m.Criar?.dados.nome === 'devagar') {
      await new Promise((r) => setTimeout(r, 900));
      return [efeito({ termina: '2027-12-01' })];
    }
    if (m.Editar?.dados.materia === 1) return [efeito({ antes: '2027-09-01', termina: '2027-08-30' }), efeito({ materia: 1, nome: 'Física', vermelho: true })];
    return [efeito({})];
  }
  return null;
});

const rascunho = consulta.has('rascunho');
const naFila = consulta.has('fila');
const aoIrParaOHoje = () => janela.__salvos.push('hoje');
const aoGravado = consulta.has('falha-reler') ? () => Promise.reject(new Error('não releu')) : undefined;

function Pagina() {
  const [aberto, setAberto] = useState<'assunto' | 'lista' | null>(null);
  // a linha fica depois de fechar: a janela continua montada e devolve o foco a ela
  const [editar, setEditar] = useState<LinhaDaFila>();
  const abrirAssunto = (l?: LinhaDaFila) => {
    setEditar(l);
    setAberto('assunto');
  };
  const fechar = () => setAberto(null);
  return (
    <div style={{ padding: 24, display: 'flex', gap: 12 }}>
      <button type="button" onClick={() => abrirAssunto()}>
        Abrir Novo assunto
      </button>
      <button type="button" onClick={() => setAberto('lista')}>
        Abrir Colar lista
      </button>
      {naFila &&
        filas[2].map((l) => (
          <button key={l.assunto} type="button" onClick={() => abrirAssunto(l)}>
            Editar {l.nome}
          </button>
        ))}
      <NovoAssunto aberto={aberto === 'assunto'} materias={materias} materia={2} editar={editar} naFila={naFila} aoIrParaOHoje={aoIrParaOHoje} aoGravado={aoGravado} aoFechar={fechar} aoSalvar={rascunho ? (a) => janela.__salvos.push(a) : undefined} />
      <ColarLista aberto={aberto === 'lista'} materia={materias[0]} naFila={naFila} aoIrParaOHoje={aoIrParaOHoje} aoGravado={aoGravado} aoFechar={fechar} aoSalvar={rascunho ? (linhas, blocos) => janela.__salvos.push({ linhas, blocos }) : undefined} />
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
