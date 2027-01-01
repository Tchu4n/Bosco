// Página de exemplo (exemplo-modais.html): Novo assunto e Colar lista com os comandos trocados por
// um falso (mockIPC), para o teste de interação do Playwright. Fica fora do app.
// `?rascunho` liga o modo rascunho (aoSalvar), em que nenhum comando de gravação é chamado.
// `?fila` liga o modo da Configuração (naFila), com uma linha de cada situação para editar;
// `?ontem` faz o núcleo recusar com `ontem_sem_resposta`. `?falha=<código>` faz só a gravação falhar;
// `?lento-gravar`, `?lento-efeito`, `?lento-fila` atrasam; `?falha-fila` e `?falha-reler` falham.
// `?lembretes`: as janelas Novo lembrete e Categorias, no mesmo provedor do app. `?sem-revisao`: não há
// bloco de Revisão à frente. `?recusa=<código>` faz o núcleo recusar o lembrete. `__iaApagaMateria(id)`,
// `__iaApagaCategoria(id)`, `__iaMudaLembrete(id, texto, vez?)` e `__iaApagaLembrete(id)`: a IA grava com a
// janela aberta. `__iaFalhaMaterias()`: daí em diante a leitura das matérias falha
// (`?sem-materias`: desde o começo) e `__iaVoltaMaterias()` a conserta. `?lento-pendencias` atrasa.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode, useContext, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { usarAtalhosDeHistorico } from './atalhos';
import type { Categoria, DadosDoLembrete_Serialize, EfeitoNaFila_Serialize, LinhaDaFila, LinhaDePendencia_Serialize, Mostrado_Serialize, MudancaNaFila_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { ColarLista } from './telas/modais/ColarLista';
import { NovoAssunto } from './telas/modais/NovoAssunto';
import { usarHoje } from './telas/hoje-do-banco';
import { semPendencias } from './telas/pendencias-exemplo';
import { AvisoDaTela, PendenciasContexto, ProvedorDePendencias } from './telas/PendenciasContexto';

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

// Os lembretes: uma isolada de toda sexta, um de matéria já apagada e uma questão, em 06/01/2027.
const linhaDoLembrete = (id: number, texto: string, materia: number | null, tipo: LinhaDePendencia_Serialize['lembrete']['tipo'], vez: string, referencia = ''): LinhaDePendencia_Serialize => ({
  id,
  lembrete: { texto, referencia, materia, criado: '2027-01-04', tipo, apagado: null },
  materia: materia === null ? null : (materias.find((m) => m.id === materia) ?? { id: materia, nome: 'Antiga', icone: 'atom', cor: 'materia/bio' }),
  vez,
  estado: 'Aberta',
  aberta_ha: 2,
});
let linhas = [
  linhaDoLembrete(1, 'Isolada de humanas', 2, { Tarefa: { categoria: 3, desde: '2027-01-08', repete: 'TodaSemana', ate: '2027-08-31' } }, '2027-01-08'),
  linhaDoLembrete(3, 'Simulado antigo', 9, { Tarefa: { categoria: 1, desde: '2027-01-20', repete: 'Nao', ate: '2027-01-20' } }, '2027-01-20'),
  linhaDoLembrete(2, 'Questão 12, razão e proporção', 1, 'Questao', '2027-01-06', 'PDF, página 4'),
  // séries que já andaram: o começo delas não é a vez
  linhaDoLembrete(4, 'Redação da semana', null, { Tarefa: { categoria: 1, desde: '2027-01-01', repete: 'TodaSemana', ate: null } }, '2027-01-08'),
  linhaDoLembrete(5, 'Revisar o resumo', null, { Tarefa: { categoria: 1, desde: '2027-01-31', repete: 'TodoMes', ate: null } }, '2027-02-28'),
];
let categorias = [
  { id: 1, nome: 'Aula', icone: 'book-open' },
  { id: 2, nome: 'Anki', icone: 'arrows-clockwise' },
  { id: 3, nome: 'Isolada', icone: 'file-text' },
];
let ativas = materias;
let versao = 0;
let semMaterias = new URLSearchParams(window.location.search).has('sem-materias');
const pendencias = () => {
  const questoes = linhas.filter((l) => l.lembrete.tipo === 'Questao');
  return { ...semPendencias, categorias: categorias.map((c) => ({ ...c, abertas: 0, feitas_hoje: false })), hoje: linhas.filter((l) => l.lembrete.tipo !== 'Questao'), questoes, questoes_abertas: questoes.length };
};
Object.assign(window, {
  __iaApagaMateria: (id: number) => void (ativas = ativas.filter((m) => m.id !== id)),
  __iaApagaCategoria: (id: number) => {
    categorias = categorias.filter((c) => c.id !== id);
    versao++; // a tela relê, como com a gravação de outra conexão
  },
  __iaMudaLembrete: (id: number, texto: string, vez?: string) => void (linhas = linhas.map((l) => (l.id === id ? { ...l, vez: vez ?? l.vez, lembrete: { ...l.lembrete, texto } } : l))),
  __iaApagaLembrete: (id: number) => void (linhas = linhas.filter((l) => l.id !== id)),
  __iaFalhaMaterias: () => void (semMaterias = true),
  __iaVoltaMaterias: () => void (semMaterias = false),
});

// O falso do núcleo: só o que o teste precisa (`linhas_da_lista` imita a regra do núcleo).
const consulta = new URLSearchParams(window.location.search);
const atraso = async (nome: string) => {
  if (consulta.has(`lento-${nome}`)) await new Promise((r) => setTimeout(r, 1000));
};
mockIPC(async (cmd, args) => {
  janela.__chamadas.push({ cmd, args: args as Record<string, unknown> });
  if (cmd === 'pendencias') {
    await atraso('pendencias');
    return consulta.has('lembretes') ? pendencias() : semPendencias;
  }
  if (cmd === 'hoje') return { situacao: 'DiaDeEstudo', blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' };
  if (cmd === 'versao_dados') return String(versao);
  if (cmd === 'volta_na_revisao') return consulta.has('sem-revisao') ? null : { dia: '2027-01-15', bloco: 'Noite' };
  if (cmd === 'mes') {
    const { ano, mes } = args as { ano: number; mes: number };
    const dia = (d: number) => `${ano}-${String(mes).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
    return { dias: Array.from({ length: new Date(ano, mes, 0).getDate() }, (_, i) => ({ dia: dia(i + 1), dourado: false, hoje: false, cores: [] })), anterior: false, seguinte: true };
  }
  if (cmd === 'salvar_lembrete') {
    const { mostrado, dados, agora } = args as { mostrado: Mostrado_Serialize | null; dados: DadosDoLembrete_Serialize; agora: string };
    await atraso('gravar');
    const recusa = consulta.get('recusa');
    if (recusa !== null) throw recusa;
    // como o núcleo, e na mesma ordem
    const antes = mostrado && linhas.find((l) => l.id === mostrado.id);
    if (mostrado && JSON.stringify(antes?.lembrete) !== JSON.stringify(mostrado.lembrete)) throw 'lembrete_mudou';
    if (dados.materia !== null && dados.materia !== antes?.lembrete.materia && !ativas.some((m) => m.id === dados.materia)) throw 'materia_inexistente';
    let { tipo } = dados;
    if (tipo !== 'Questao') {
      const { desde, repete } = tipo.Tarefa;
      if (desde < agora.slice(0, 10) && desde !== mostrado?.vez) throw 'prazo_invalido';
      // prazo e repetição como a janela mostrava mantêm o começo da série
      const serie = antes && antes.lembrete.tipo !== 'Questao' ? antes.lembrete.tipo.Tarefa : undefined;
      if (serie && desde === mostrado?.vez && repete === serie.repete) tipo = { Tarefa: { ...tipo.Tarefa, desde: serie.desde } };
    }
    if (tipo !== 'Questao' && !categorias.some((c) => c.id === tipo.Tarefa.categoria)) throw 'categoria_inexistente';
    if (antes && JSON.stringify({ ...antes.lembrete, ...dados, tipo }) === JSON.stringify(antes.lembrete)) throw 'lote_vazio';
    versao++;
    return null;
  }
  if (cmd === 'salvar_categoria') {
    const { id, categoria } = args as { id: number | null; categoria: Categoria };
    await atraso('gravar');
    const nome = categoria.nome.trim().toLowerCase();
    if (nome === 'questão' || categorias.some((c) => c.id !== id && c.nome.toLowerCase() === nome)) throw 'nome_de_categoria_repetido';
    const novo = id ?? 10 + categorias.length;
    categorias = id === null ? [...categorias, { id: novo, ...categoria }] : categorias.map((c) => (c.id === id ? { id, ...categoria } : c));
    versao++;
    return novo;
  }
  if (cmd === 'desfazer') return true;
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
    if (consulta.has('falha-fila') || semMaterias) throw 'falhou de propósito';
    return { nome: 'Plano ENEM 2027', inicio: '2027-01-04', reta_final: '2027-09-01', limite: '2027-11-07', materias: ativas, materia, linhas: filas[materia] };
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

function BotoesDosLembretes() {
  const p = useContext(PendenciasContexto);
  const lidas = [...(p?.pendencias?.hoje ?? []), ...(p?.pendencias?.questoes ?? [])];
  return (
    <div style={{ padding: 24, display: 'flex', flexWrap: 'wrap', gap: 12 }}>
      <button type="button" onClick={() => p?.abrirLembrete?.()}>
        Abrir Novo lembrete
      </button>
      <button type="button" onClick={() => p?.abrirLembrete?.({ materia: 2 })}>
        Anotar questão de Química
      </button>
      <button type="button" onClick={() => p?.abrirLembrete?.({ materia: 9 })}>
        Anotar questão de matéria apagada
      </button>
      {lidas.map((l) => (
        <button key={l.id} type="button" onClick={() => p?.abrirLembrete?.({ linha: l })}>
          Editar {l.lembrete.texto}
        </button>
      ))}
      <button type="button" onClick={() => p?.abrirCategorias?.()}>
        Abrir Categorias
      </button>
    </div>
  );
}

function Lembretes() {
  const estado = usarHoje();
  usarAtalhosDeHistorico(
    () => void estado.desfazer(),
    () => void estado.refazer(),
  );
  return (
    <ProvedorDePendencias estado={estado} desfazer={estado.desfazer} aoGravar={async () => undefined}>
      <BotoesDosLembretes />
      <AvisoDaTela aoFechar={() => undefined} />
    </ProvedorDePendencias>
  );
}

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        {consulta.has('lembretes') ? <Lembretes /> : <Pagina />}
      </MantineProvider>
    </StrictMode>,
  );
}
