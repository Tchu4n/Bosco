// Página de exemplo (exemplo-hoje.html): o Hoje do banco com os comandos trocados por um falso
// (mockIPC), para o teste de interação do Playwright. Fica fora do app.
// `?situacao=DiaLivre` (ou AntesDoInicio, DepoisDoLimite, SoSimulados) mostra o dia sem blocos.
// `?ficou`: abre com o "Ficou de ontem" e uma tarefa arrastada da Manhã; responder a janela tira o arrasto.
// `?ficoufalha`: o comando do "Ficou de ontem" falha.
// `__iaDesfaz()`: a IA desfaz a resposta com a página aberta; a pergunta volta a valer e o núcleo recusa a fila.
const ficouFalha = new URLSearchParams(window.location.search).has('ficoufalha');
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import type { Arrasto, BlocoDoDia, FicouDeOntem_Serialize, Hoje, MudancaNaFila_Serialize, Situacao, TarefaDeHoje } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { HojeDoBanco } from './telas/HojeDoBanco';
import { usarHoje } from './telas/hoje-do-banco';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[] };
janela.__chamadas = [];

// O falso do núcleo: a tarefa 1 (Manhã) começa feita; marcar/desmarcar grava num histórico que
// `desfazer` e `refazer` percorrem, como o de verdade.
const situacao = (new URLSearchParams(window.location.search).get('situacao') ?? 'DiaDeEstudo') as Situacao;
const feitas = new Set<number>([1]);
// o Treino (atividade fixa da Noite) entra no mesmo histórico, com o número 0
const TREINO = 0;
let versao = 0;
// `?lento` atrasa a gravação; `__gravarFora()` imita a IA gravando de outra conexão (a versão muda).
const lento = new URLSearchParams(window.location.search).has('lento');
(window as unknown as { __gravarFora: () => void }).__gravarFora = () => void versao++;
(window as unknown as { __iaDesfaz: () => void }).__iaDesfaz = () => {
  ficouAberto = true;
  versao++;
};
// Os assuntos de Física que a pessoa criou ou colou; como no núcleo, gravar não muda `versao_dados`.
const novos: string[] = [];
const desfeitos: [number, boolean][] = [];
let ficouAberto = new URLSearchParams(window.location.search).has('ficou');
const ontem = { dia: '2026-12-20', bloco: 0, assunto: 9, parte: 1 };
const ficou: FicouDeOntem_Serialize = {
  dia: ontem.dia,
  tarefas: [{ tarefa: ontem, nome: 'Funções', materia: 'Matemática', materia_cor: 'materia/mat', minutos: 290, padrao: 'FilaAnda', tempo_livre: null }],
  tempo_livre: null,
  // de 2027 em diante a rotina é outra: sem a Tarde
  blocos: [
    { desde: '2026-12-21', nomes: ['Manhã', 'Tarde', 'Noite', 'Madrugada'] },
    { desde: '2027-01-01', nomes: ['Manhã', 'Noite', 'Madrugada'] },
  ],
  blocos_acabados: [],
  limite: '2027-08-08',
};
const arrasto: Arrasto = { tarefa: { dia: '2026-12-21', bloco: 0, assunto: 2, parte: 1 }, nome: 'Porcentagem', de: 'Manhã', para: 'Tarde' };
const historico: [number, boolean][] = [];

const t = (assunto: number, nome: string, materia: string, cor: string): TarefaDeHoje => ({
  bloco: 0, assunto, nome, materia, materia_cor: cor, materia_icone: 'sigma', tipo: 'Aula', parte: 1, blocos: 1,
  feita: feitas.has(assunto), estado: feitas.has(assunto) ? 'Feita' : 'Pendente', origem: null, minutos: 0,
});
const dia = (): Hoje => {
  if (situacao !== 'DiaDeEstudo') return { situacao, blocos: [], inicio_do_plano: situacao === 'AntesDoInicio' ? '2026-12-21' : null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' };
  const manha = [t(1, 'Razão e proporção', 'Matemática', 'materia/mat'), t(2, 'Porcentagem', 'Matemática', 'materia/mat'), t(3, 'Leitura livre', 'Antiga', '')];
  const atual = manha.find((x) => !x.feita);
  if (atual) atual.estado = 'Atual';
  const bloco = (nome: string, inicio: string, fim: string, extra: Partial<BlocoDoDia> = {}): BlocoDoDia => ({ nome, inicio, fim, agora: false, tarefas: [], atividade: null, sem_assuntos: [], cronometro_desde: null, minutos_planejados: 0, minutos_feitos: 0, ...extra });
  return {
    situacao,
    inicio_do_plano: null, arrastadas: ficouAberto ? [arrasto] : [], dia_completo: false, nome: '', saudacao: '', mensagem: '',
    blocos: [
      bloco('Manhã', '06:00:00', '10:50:00', { agora: true, tarefas: manha }),
      bloco('Tarde', '14:00:00', '18:00:00', {
        tarefas: novos.map((nome, i) => ({ ...t(100 + i, nome, 'Física', 'materia/fis'), bloco: 1 })),
        sem_assuntos: novos.length > 0 ? [] : [{ id: 7, nome: 'Física' }],
      }),
      bloco('Noite', '19:00:00', '21:00:00', { atividade: { bloco: 2, nome: 'Treino', minutos: 120, feita: feitas.has(TREINO) } }),
      bloco('Madrugada', '22:00:00', '23:30:00'),
    ],
  };
};
const gravar = (assunto: number, feita: boolean) => {
  if (feita) feitas.add(assunto);
  else feitas.delete(assunto);
  historico.push([assunto, feita]);
  desfeitos.length = 0;
};
const passo = ([assunto, feita]: [number, boolean]) => (feita ? feitas.add(assunto) : feitas.delete(assunto));

mockIPC(async (cmd, args) => {
  const a = (args ?? {}) as Record<string, unknown>;
  janela.__chamadas.push({ cmd, args: a });
  const alvo = (a.t as { assunto: number } | undefined)?.assunto ?? 0;
  switch (cmd) {
    case 'hoje':
      return dia();
    case 'versao_dados':
      return String(versao);
    case 'marcar_feita':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      if (feitas.has(alvo)) throw 'TarefaJaFeita'; // como o núcleo
      return gravar(alvo, true) ?? null;
    case 'desmarcar_feita':
      return gravar(alvo, false) ?? null;
    case 'marcar_atividade':
      if (lento) await new Promise((r) => setTimeout(r, 500));
      if (feitas.has(TREINO)) throw 'atividade_ja_feita'; // como o núcleo
      return gravar(TREINO, true) ?? null;
    case 'desmarcar_atividade':
      return gravar(TREINO, false) ?? null;
    case 'desfazer': {
      const p = historico.pop();
      if (!p) return false;
      desfeitos.push(p);
      passo([p[0], !p[1]]);
      return true;
    }
    case 'refazer': {
      const p = desfeitos.pop();
      if (!p) return false;
      historico.push(p);
      passo(p);
      return true;
    }
    case 'mudar_fila': {
      if (ficouAberto) throw 'ontem_sem_resposta'; // como o núcleo, para o assunto que troca as perguntas
      const { Criar, Importar } = a.mudanca as MudancaNaFila_Serialize;
      if (Criar) novos.push(Criar.dados.nome);
      if (Importar) novos.push(...Importar.texto.split(/\r?\n/).map((l) => l.trim()).filter((l) => l !== ''));
      return [];
    }
    case 'ficou_de_ontem':
      if (ficouFalha) throw 'o banco não pôde ser lido';
      return ficouAberto ? ficou : null;
    case 'efeito':
      return { efeitos: [{ materia: 1, nome: 'Matemática', dias: 0, blocos: 0, termina: null, passa_do_limite: false, passa_do_evento: true, apertada: false, perde: false }], tempo_livre: { escolhidos: 70, ja_ocupados: 0, total: 240, passa: false } };
    case 'mes': {
      const [ano, mes] = [Number(a.ano), Number(a.mes)];
      const n = new Date(ano, mes, 0).getDate();
      const dia = (d: number) => `${ano}-${String(mes).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
      return { dias: Array.from({ length: n }, (_, i) => ({ dia: dia(i + 1), dourado: i + 1 === 16, hoje: dia(i + 1) === a.hoje, cores: i + 1 === 14 ? ['materia/mat'] : [] })), anterior: dia(1) > String(a.hoje), seguinte: true };
    }
    case 'bloco_cheio':
      return false;
    case 'resolver_ficou_de_ontem':
      ficouAberto = false;
      return null;
    case 'linhas_da_lista':
      return String(a.texto).split(/\r?\n/).map((l) => l.trim()).filter((l) => l !== '');
    default:
      return null;
  }
});

function Pagina() {
  const estado = usarHoje();
  return <HojeDoBanco estado={estado} aoNavegar={() => undefined} aoEscolherDia={() => undefined} refDoTitulo={null} />;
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
