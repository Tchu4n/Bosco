// Página de exemplo (exemplo-semana.html): a Semana do banco com os comandos trocados por um falso
// (mockIPC), para o teste de interação do Playwright. Fica fora do app. No domingo 17 cabe um dia de revisão.
// `?recusa=<código>`: `mudar_semana` recusa com esse código. `?semanas`: as setas andam (as vizinhas repetem a de 11/01).
// "Estudar neste dia" (domingo 17): `?acabou` põe a manhã como já acabada; `?ontem` faz o dia pedir o "Ficou de ontem";
// `?fim` diz que os blocos do domingo já acabaram; `?travado` trava a manhã com duas tarefas; `?falha` faz a
// primeira leitura com escolha falhar; `?cai` derruba a primeira escolha quando chega a segunda (D5).
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { recusarArrastos } from './arrasto';
import { commands, type DiaLivre_Serialize, type Efeito_Serialize, type Escolha_Deserialize, type MateriaParaODia_Serialize, type MudancaNaSemana, type OpcaoDeAlcance_Serialize, type ParteDoAssunto_Serialize, type Semana_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { semPendencias } from './telas/pendencias-exemplo';
import { SemanaDoBanco } from './telas/Semana';
import { criarSemana } from './telas/semana-do-banco';
import { semanaExemplo, semanaTrocadaExemplo } from './telas/semana-exemplo';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[] };
janela.__chamadas = [];

const recusa = new URLSearchParams(window.location.search).get('recusa');
const efeitos: Efeito_Serialize[] = [{ materia: 3, nome: 'Química', dias: 7, blocos: 0, termina: '2027-08-20', passa_do_limite: false, passa_do_evento: false, apertada: false, perde: true }];
const opcoes: OpcaoDeAlcance_Serialize[] = [
  { alcance: 'SoEstaSemana', ate: '2027-01-14', fase: null, evento: 'RetaFinal', efeitos: [] },
  { alcance: 'AteOFimDaFase', ate: '2027-06-27', fase: 'Base', evento: 'RetaFinal', efeitos },
  { alcance: 'DaquiPraFrente', ate: '2027-11-07', fase: null, evento: 'RetaFinal', efeitos },
];

// O falso do núcleo: a troca de dias mostra a semana trocada; o tipo muda o dia; desfazer volta um passo.
const historico: Semana_Serialize[] = [semanaExemplo];
const agora = () => historico[historico.length - 1];
function mudar(m: MudancaNaSemana): Efeito_Serialize[] {
  if (recusa) throw recusa;
  const t = m.TipoDoDia;
  if (t && agora().dias.some((d) => d.dia === t.dia && d.tipo === t.tipo)) throw 'lote_vazio';
  historico.push(t ? { ...agora(), dias: agora().dias.map((d) => (d.dia === t.dia ? { ...d, tipo: t.tipo, estudar: t.tipo === 'Normal' && !d.de_estudo ? 'Sim' : 'Nao' } : d)) } : semanaTrocadaExemplo);
  return t?.tipo === 'Revisao' ? [] : efeitos; // num dia vazio, nada muda de data
}

// O falso de "Estudar neste dia": o que foi escolhido sai da lista, e gravar põe as tarefas no dia.
const assuntos = (materia: number, id: number, nomes: string[]): ParteDoAssunto_Serialize[] =>
  nomes.map((nome, i) => ({ assunto: id + i, nome, materia, parte: 1, partes: 1, quando: new Date(Date.UTC(2027, 0, 18 + i)).toISOString().slice(0, 10) }));
const LONGO = 'Leis de Newton: inércia, princípio fundamental da dinâmica, ação e reação em planos inclinados com atrito e polias';
const FISICA = assuntos(2, 2001, [LONGO, 'Termologia', 'Escalas termométricas', 'Dilatação linear', 'Calorimetria', 'Mudanças de fase', 'Gases ideais', 'Termodinâmica', 'Óptica geométrica', 'Espelhos planos', 'Lentes esféricas', 'Ondulatória']);
FISICA[1] = { ...FISICA[1], parte: 2, partes: 2 };
const MATEMATICA = assuntos(1, 1001, ['Razão e proporção', 'Porcentagem', 'Geometria plana']);
const PARA_O_DIA: MateriaParaODia_Serialize[] = [
  { materia: 2, nome: 'Física', termina: '2027-11-18', atrasada: true, assuntos: FISICA },
  { materia: 1, nome: 'Matemática', termina: '2027-08-20', atrasada: false, assuntos: MATEMATICA },
];
const consulta = new URLSearchParams(window.location.search);
const parteDe = (assunto: number | null | undefined) => [...FISICA, ...MATEMATICA].find((p) => p.assunto === assunto);

let falhou = false;

function diaLivre(dia: string, pedidas: Escolha_Deserialize[]): DiaLivre_Serialize {
  if (consulta.has('falha') && pedidas.length > 0 && !falhou) {
    falhou = true;
    throw 'sqlite';
  }
  const cairam = consulta.has('cai') && pedidas.length > 1 ? [pedidas[0].bloco] : [];
  const escolhas = pedidas.filter((e) => !cairam.includes(e.bloco));
  const d = agora().dias.find((x) => x.dia === dia);
  if (!d) throw 'dia_nao_trocavel';
  const postas = d.blocos.map((_, i) => {
    const e = escolhas.find((x) => x.bloco === i);
    const estava = d.celulas[i]?.tarefas[0]?.tarefa.assunto;
    return parteDe(e ? e.assunto : estava);
  });
  const muda = postas.some((p, i) => p?.assunto !== d.celulas[i]?.tarefas[0]?.tarefa.assunto);
  const ontem = consulta.has('ontem') && muda;
  const materias = PARA_O_DIA.map((m) => ({ ...m, assuntos: m.assuntos.filter((a) => !postas.includes(a)) }));
  const efeitos = muda && !ontem ? PARA_O_DIA.filter((m) => postas.some((p) => p?.materia === m.materia)).map((m) => ({ materia: m.materia, nome: m.nome, antes: m.termina, termina: m.materia === 2 ? '2027-11-13' : '2027-08-17', evento: 'RetaFinal' as const, vermelho: false, vazia: false })) : [];
  const blocos = d.blocos.map((bloco, i) => {
    const p = postas[i];
    const acabou = consulta.has('acabou') && i === 0;
    if (consulta.has('travado') && i === 0) return { bloco, estado: 'Travado' as const, tarefas: [FISICA[6], FISICA[7]] };
    return { bloco, estado: acabou ? ('JaAcabou' as const) : ('Aberto' as const), tarefas: p && !acabou ? [p] : [] };
  });
  return { dia, evento: 'RetaFinal', blocos, materias, efeitos, muda, cairam, ontem_sem_resposta: ontem };
}

function planejarDia(dia: string, escolhas: Escolha_Deserialize[]) {
  const lido = diaLivre(dia, escolhas);
  const tarefas = (i: number) =>
    lido.blocos[i].tarefas.map((p) => ({ tarefa: { dia, bloco: i, assunto: p.assunto, parte: p.parte }, nome: p.nome, materia: p.materia === 2 ? 'Física' : 'Matemática', materia_cor: p.materia === 2 ? 'materia/fis' : 'materia/mat', materia_icone: p.materia === 2 ? 'atom' : 'sigma', feita: false, presa: true }));
  historico.push({ ...agora(), dias: agora().dias.map((d) => (d.dia === dia ? { ...d, celulas: d.celulas.map((x, i) => ({ ...x, tarefas: tarefas(i) })) } : d)) });
  return lido.efeitos;
}

const variasSemanas = new URLSearchParams(window.location.search).has('semanas');
/** A semana do dia pedido, com os dias da de 11/01 deslocados. */
function semanaDe(dia: string): Semana_Serialize {
  const s = agora();
  const n = variasSemanas ? Math.floor((Date.parse(dia) - Date.parse(s.segunda)) / (7 * 864e5)) : 0;
  const mais = (iso: string) => new Date(Date.parse(iso) + n * 7 * 864e5).toISOString().slice(0, 10);
  return n === 0 ? s : { ...s, numero: s.numero + n, segunda: mais(s.segunda), dias: s.dias.map((d) => ({ ...d, dia: mais(d.dia), hoje: false })) };
}

mockIPC((cmd, args) => {
  const a = (args ?? {}) as Record<string, unknown>;
  janela.__chamadas.push({ cmd, args: a });
  switch (cmd) {
    case 'semana': {
      const s = semanaDe(a.dia as string);
      return consulta.has('fim') ? { ...s, dias: s.dias.map((d) => (d.estudar === 'Sim' ? { ...d, estudar: 'JaAcabou' } : d)) } : s;
    }
    case 'pendencias':
      return semPendencias;
    case 'versao_dados':
      return '1';
    case 'alcances':
      return opcoes;
    case 'dia_livre':
      return diaLivre(a.dia as string, a.escolhas as Escolha_Deserialize[]);
    case 'planejar_dia':
      return planejarDia(a.dia as string, a.escolhas as Escolha_Deserialize[]);
    case 'mudar_semana':
      return mudar(a.mudanca as MudancaNaSemana);
    case 'desfazer':
      return historico.length > 1 && historico.pop() !== undefined;
    default:
      return null;
  }
});

recusarArrastos(document);
const loja = criarSemana(commands);
const nada = () => undefined;
// a ida a outra tela fica anotada, para o teste de "Ir para o Hoje"
const navegar = (item: string) => void janela.__chamadas.push({ cmd: 'navegar', args: { item } });

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <SemanaDoBanco loja={loja} voltar={loja.voltar} reorganizada={loja.reorganizada} semPlano={false} aoMontarGrade={nada} aoNavegar={navegar} aoEscolherDia={nada} />
      </MantineProvider>
    </StrictMode>,
  );
}
