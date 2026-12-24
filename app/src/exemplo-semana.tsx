// Página de exemplo (exemplo-semana.html): a Semana do banco com os comandos trocados por um falso
// (mockIPC), para o teste de interação do Playwright. Fica fora do app.
// `?recusa=<código>`: `mudar_semana` recusa com esse código. `?semanas`: as setas andam (as vizinhas repetem a de 11/01).
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { recusarArrastos } from './arrasto';
import { commands, type Efeito_Serialize, type MudancaNaSemana, type OpcaoDeAlcance_Serialize, type Semana_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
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
  historico.push(t ? { ...agora(), dias: agora().dias.map((d) => (d.dia === t.dia ? { ...d, tipo: t.tipo } : d)) } : semanaTrocadaExemplo);
  return efeitos;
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
    case 'semana':
      return semanaDe(a.dia as string);
    case 'versao_dados':
      return '1';
    case 'alcances':
      return opcoes;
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

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <SemanaDoBanco loja={loja} voltar={loja.voltar} reorganizada={loja.reorganizada} semPlano={false} aoMontarGrade={nada} aoNavegar={nada} aoEscolherDia={nada} />
      </MantineProvider>
    </StrictMode>,
  );
}
