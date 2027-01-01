// Página de exemplo (exemplo-assistente.html): o assistente com os comandos trocados por um falso
// (mockIPC), para o teste de interação e o teste visual do Playwright. Fica fora do app.
// Parâmetros: modelo=Enem|DoZero, passo=1..6, nome=, limite=AAAA-MM-DD|nenhum, falha-comecar,
// falha-salvar, sem-materias,
// segura-divisao, fim=passa|passam|nao-termina|misto|limite|longo (o que não cabe; com
// window.__cabe = true a próxima prévia volta sem nada).
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import type { Bloco, Celula_Serialize, Conferencia_Serialize, Fase_Serialize, FimDoPlano_Serialize, MateriaDoRascunho_Serialize, Previa_Serialize, Rascunho_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { Assistente } from './telas/assistente/Assistente';
import { semPendencias } from './telas/pendencias-exemplo';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[]; __saidas: Rascunho_Serialize[]; __comecou: number };
janela.__chamadas = [];
janela.__saidas = [];
janela.__comecou = 0;

const consulta = new URLSearchParams(window.location.search);
const modelo = consulta.get('modelo') === 'DoZero' ? 'DoZero' : 'Enem';
const enem: MateriaDoRascunho_Serialize[] = [
  ['Matemática', 'sigma', 'materia/mat'],
  ['Física', 'atom', 'materia/fis'],
  ['Química', 'flask', 'materia/qui'],
  ['Biologia', 'dna', 'materia/bio'],
  ['Linguagens', 'book-open-text', 'materia/lin'],
  ['Humanas', 'globe', 'materia/hum'],
].map(([nome, icone, cor], modelo) => ({ nome, icone, cor, marcada: true, modelo, assuntos: [] }));

const inicial: Rascunho_Serialize = {
  versao: 1,
  modelo,
  passo: Number(consulta.get('passo') ?? 1),
  perfil: { nome: consulta.get('nome') ?? '', aniversario: null },
  nome_plano: modelo === 'Enem' ? 'ENEM 2027' : '',
  inicio: '2027-01-04',
  limite: consulta.get('limite') === 'nenhum' ? null : (consulta.get('limite') ?? (modelo === 'Enem' ? '2027-11-07' : null)),
  reta_final: modelo === 'Enem' ? 'Padrao' : 'Sem',
  materias: consulta.has('materias')
    ? (consulta.get('materias') ?? '').split(',').map((nome) => ({ nome, icone: 'atom', cor: 'materia/fis', marcada: true, modelo: null, assuntos: [] }))
    : modelo === 'Enem' && !consulta.has('sem-materias')
      ? enem
      : [],
  blocos: [
    { nome: 'Manhã', inicio: '06:00:00', fim: '10:50:00' },
    { nome: 'Tarde', inicio: '14:00:00', fim: '18:00:00' },
    { nome: 'Noite', inicio: '19:00:00', fim: '21:00:00' },
  ],
  dias_ativos: [1, 2, 3, 4, 5, 6],
  tempo_livre_minutos_semana: modelo === 'Enem' ? 240 : 0,
  uso_do_periodo: 'Variado',
};

// O falso do núcleo: só as regras que o teste precisa, na forma que o núcleo devolve.
function conferir(r: Rascunho_Serialize): Conferencia_Serialize {
  const erros: string[] = [];
  const avisos: Conferencia_Serialize['avisos'] = [];
  const todos = r.passo < 1 || r.passo > 5;
  if ((todos || r.passo === 1) && r.perfil.nome.length > 40) erros.push('nome_longo');
  if (todos || r.passo === 2) {
    if (!r.limite) erros.push('sem_data_limite');
    else if (r.limite > '2150-12-31') erros.push('limite_longe_demais');
    else if (r.limite <= r.inicio) erros.push('limite_antes_do_inicio');
    else {
      const dias = (Date.parse(r.limite) - Date.parse(r.inicio)) / 86_400_000;
      if (Math.floor(dias / 7) < 4) avisos.push({ PlanoCurto: { semanas: Math.floor(dias / 7) } });
    }
  }
  if (todos || r.passo === 3) {
    const marcadas = r.materias.filter((m) => m.marcada);
    if (marcadas.length === 0) erros.push('sem_materia');
    const vistos = new Set<string>();
    for (const m of marcadas) {
      const n = m.nome.trim();
      if (n === '' || n.length > 24) erros.push('nome_de_materia_invalido');
      else if (vistos.has(n)) erros.push('nome_de_materia_repetido');
      vistos.add(n);
    }
  }
  if (todos || r.passo === 4) {
    if (r.blocos.length === 0) erros.push('sem_bloco');
    if (r.dias_ativos.length === 0) erros.push('sem_dia');
  }
  const materiasComErro: [number, string][] = [];
  if (todos || r.passo === 3) {
    const vistos = new Set<string>();
    r.materias.forEach((m, i) => {
      if (!m.marcada) return;
      const n = m.nome.trim();
      if (n === '' || n.length > 24) materiasComErro.push([i, 'nome_de_materia_invalido']);
      else if (vistos.has(n)) materiasComErro.push([i, 'nome_de_materia_repetido']);
      vistos.add(n);
    });
  }
  return { erros, avisos, materias_com_erro: materiasComErro };
}

// Grades fixas, copiadas de crates/bosco-nucleo/tests/modelos.rs: uma palavra por dia, de segunda a sábado. A regra fica
// só no núcleo; com outra quantidade de blocos, o que não está aqui fica livre.
const TRES_BLOCOS = ['125', '134', '162', '143', '15R', 'SS.'];
const CINCO_BLOCOS = {
  Variado: ['13265', '14324', '16342', '12636', '1R656', 'SSSS.'],
  UmaMateria: ['13335', '12223', '16662', '14446', '1R656', 'SSSS.'],
};
// a Noite dividida em 2 (Manhã, Tarde e duas noites)
const DUAS_NOITES = {
  Variado: ['1335', '1226', '1634', '1426', '1R65', 'SS..'],
  UmaMateria: ['1335', '1222', '1666', '1433', '1R65', 'SS..'],
};
const SEIS_BLOCOS = {
  Variado: ['153264', '114322', '116346', '112633', '11R656', 'SSSSS.'],
  UmaMateria: ['153333', '112222', '116666', '114443', '11R656', 'SSSSS.'],
};
// `fim=`: o que não cabe, em valores fixos (a conta é só do núcleo).
const FINS: Record<string, Partial<FimDoPlano_Serialize>> = {
  passa: { passam: ['Física'] },
  passam: { passam: ['Física', 'Química'] },
  'nao-termina': { nao_terminam: ['Humanas'] },
  misto: { passam: ['Física', 'Química'], nao_terminam: ['Humanas'] },
  limite: { evento: 'DataLimite', ultimo_dia: '2027-11-07', passam: ['Física'] },
  longo: { passam: ['W'.repeat(24), 'Literatura Portuguesa II'], nao_terminam: ['Atualidades e Geopolítica'] },
};
function previa(r: Rascunho_Serialize): Previa_Serialize {
  const marcadas = r.materias.filter((m) => m.marcada);
  const valido = r.limite !== null && r.limite > r.inicio;
  const fase = (nome: string, inicio: string, fim: string, tipo: Fase_Serialize['tipo']): Fase_Serialize => ({ nome, inicio, fim, tipo, grade: null });
  const longo = r.limite === '2027-11-07';
  const fases: Fase_Serialize[] = !valido
    ? []
    : r.modelo === 'Enem' && longo
      ? [fase('1º semestre', '2027-01-04', '2027-06-30', 'Conteudo'), fase('2º semestre', '2027-07-01', '2027-08-31', 'Conteudo'), fase('Reta final', '2027-09-01', '2027-11-07', 'SoSimulados')]
      : [fase('Conteúdo', r.inicio, r.limite ?? r.inicio, 'Conteudo')];
  const duasNoites = r.blocos.length === 4 && r.blocos.filter((b) => b.inicio >= '18').length === 2;
  const porUso = r.blocos.length === 5 ? CINCO_BLOCOS : r.blocos.length === 6 ? SEIS_BLOCOS : duasNoites ? DUAS_NOITES : undefined;
  const grade = porUso?.[r.uso_do_periodo] ?? TRES_BLOCOS;
  const semana: Celula_Serialize[] = [];
  r.dias_ativos.forEach((dia) =>
    r.blocos.forEach((_, bloco) => {
      const letra = grade[dia - 1]?.[bloco] ?? '.';
      const n = Number(letra);
      semana.push({ dia_semana: dia, bloco, conteudo: letra === 'S' ? 'Simulado' : letra === 'R' ? 'Revisao' : n >= 1 && n <= marcadas.length ? { Materia: n } : 'Livre' });
    }),
  );
  const reta = fases.find((f) => f.tipo === 'SoSimulados');
  const dias = reta && r.limite ? (Date.parse(r.limite) - Date.parse(reta.inicio)) / 86_400_000 : 0;
  return {
    plano_longo: valido && r.limite !== null && (Date.parse(r.limite) - Date.parse(r.inicio)) / (86_400_000 * 30.4) >= 6,
    meses: valido && r.limite ? Math.floor((Date.parse(r.limite) - Date.parse(r.inicio)) / (86_400_000 * 30.4)) : 0,
    semanas_da_reta_final: dias > 0 && dias % 7 === 0 ? dias / 7 : null,
    saudacao: r.perfil.nome === '' ? 'Bom dia' : `Bom dia, ${r.perfil.nome}`,
    fases,
    materias: marcadas,
    semana,
    assuntos_por_materia: marcadas.map((m) => [m.nome, m.assuntos.length]),
    // valor fixo (sem `fim=`, o de um plano sem assuntos): a conta de verdade é só do núcleo
    fim:
      r.limite === null || conferir({ ...r, passo: 0 }).erros.length > 0
        ? null
        : {
            evento: reta ? 'RetaFinal' : 'DataLimite',
            ultimo_dia: reta ? '2027-08-31' : r.limite,
            termina: null,
            dias: 0,
            passam: [],
            nao_terminam: [],
            ...((window as unknown as { __cabe?: boolean }).__cabe ? {} : FINS[consulta.get('fim') ?? '']),
          },
    // o núcleo compara as duas grades; aqui, só as fixas que mudam com o uso
    escolhe_uso: r.modelo === 'Enem' && porUso !== undefined,
  };
}

mockIPC(async (cmd, args) => {
  janela.__chamadas.push({ cmd, args: args as Record<string, unknown> });
  const r = (args as { r?: Rascunho_Serialize }).r;
  if (cmd === 'pendencias') return semPendencias;
  if (cmd === 'salvar_rascunho' && r) {
    if (consulta.has('falha-salvar') && (window as unknown as { __falhaSalvar?: boolean }).__falhaSalvar !== false) throw 'io';
    return conferir(r);
  }
  if (cmd === 'previa' && r) {
    if (consulta.has('falha-previa')) throw 'io';
    return previa(r);
  }
  if (consulta.has('falha-comando') && ['sugestao_de_materia', 'bloco_novo', 'data_da_reta_final'].includes(cmd)) throw 'io';
  if (cmd === 'sugestao_de_materia') {
    const i = Number((args as { posicao: number }).posicao) % 7;
    return { icone: ['sigma', 'atom', 'flask', 'dna', 'book-open-text', 'globe', 'leaf'][i], cor: ['mat', 'fis', 'qui', 'bio', 'lin', 'hum', 'nat'].map((c) => `materia/${c}`)[i] };
  }
  if (cmd === 'bloco_novo') {
    await new Promise((r) => setTimeout(r, 200));
    const blocos = (args as { blocos: { fim: string }[] }).blocos;
    const inicio = blocos.at(-1)?.fim ?? '08:00:00';
    return { nome: `Bloco ${blocos.length + 1}`, inicio, fim: `${String(Number(inicio.slice(0, 2)) + 1).padStart(2, '0')}${inicio.slice(2)}` };
  }
  if (cmd === 'dividir_bloco') {
    // segura-divisao: a resposta espera o teste chamar __soltar
    if (consulta.has('segura-divisao')) await new Promise<void>((solta) => ((window as unknown as { __soltar: () => void }).__soltar = solta));
    if (consulta.has('falha-comando')) throw 'io';
    const { bloco, partes } = args as { bloco: Bloco; partes: number };
    const minutos = (h: string) => Number(h.slice(0, 2)) * 60 + Number(h.slice(3, 5));
    const texto = (m: number) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}:00`;
    const passo = Math.floor((minutos(bloco.fim) - minutos(bloco.inicio)) / partes);
    return Array.from({ length: partes }, (_, i) => ({
      nome: `${bloco.nome} ${i + 1}`,
      inicio: texto(minutos(bloco.inicio) + i * passo),
      fim: i + 1 === partes ? bloco.fim : texto(minutos(bloco.inicio) + (i + 1) * passo),
    }));
  }
  if (cmd === 'data_da_reta_final') {
    const { limite, semanas } = args as { limite: string; semanas: number };
    return new Date(Date.parse(limite) - semanas * 7 * 86_400_000).toISOString().slice(0, 10);
  }
  if (cmd === 'comecar') {
    if (consulta.has('falha-comecar')) throw 'sem_materia';
    return null;
  }
  if (cmd === 'linhas_da_lista') {
    return String((args as { texto: string }).texto)
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter((l) => l !== '');
  }
  return null;
});

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <Assistente
          rascunho={inicial}
          hora={9}
          aoSair={(r) => {
            janela.__saidas.push(r);
          }}
          aoComecar={() => {
            janela.__comecou += 1;
          }}
        />
      </MantineProvider>
    </StrictMode>,
  );
}
