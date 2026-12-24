// Página de exemplo (exemplo-configuracao.html): o app inteiro (main.tsx) com os comandos trocados por
// um falso (mockIPC), para o teste do Playwright chegar à Configuração pelo menu. Fica fora do app.
// `?longa`: 40 concluídos antes da linha amarela, e a Física só com 60 concluídos; `?abertos=150`: mais abertos no
// fim da Química; `?materias`: 18 matérias; `?nomelongo`: a matéria com um nome de 24 letras; `?parte`: o 4º
// tem parte feita; `?recusa=codigo`: o núcleo recusa a mudança na fila; `?ianomeio`: a IA grava entre a
// gravação da fila e a releitura. `?historico`: o Histórico já vem com 4 linhas; `?muitas`: com 64;
// `?lento`: o Desfazer de uma linha demora; `?lento-gravar`: a mudança na fila demora; `?lenta-fila`: a
// leitura da Física demora.
// `window.__ia()`: a IA grava um assunto e mexe na Estequiometria (outra conexão: `versao_dados` muda).
// `window.__ia(true)`: o mesmo, sem a versão mudar ainda, como se a pessoa clicasse antes da releitura.
// `window.__iaEdita()`: a IA troca o nome e os blocos da Estequiometria; `window.__iaTira()`: ela apaga a
// Estequiometria; `window.__iaParte()`: a Estequiometria ganha parte feita.
import { mockIPC } from '@tauri-apps/api/mocks';

import type { Acao_Serialize, Configuracao_Serialize, Hoje_Serialize, LinhaDaFila, LinhaDoHistorico_Serialize, Lugar, MateriaId, MudancaNaFila_Serialize } from './bindings';
import { configuracaoExemplo } from './telas/configuracao-exemplo';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __chamadas: Chamada[]; __ia: (quieta?: boolean) => void; __iaEdita: () => void; __iaTira: () => void; __iaParte: () => void };
janela.__chamadas = [];
const consulta = new URLSearchParams(window.location.search);
const QUIMICA = configuracaoExemplo.materia;
const FISICA = 2;

const muitos = (n: number, de: number, nome: string, situacao: LinhaDaFila['situacao']): LinhaDaFila[] =>
  Array.from({ length: n }, (_, i) => ({ assunto: de + i, nome: `${nome} ${i + 1}`, tipo: 'Aula', blocos: 1, situacao, minimo_de_blocos: 1, solto: situacao === 'Espera' }));
const concluido = { Concluido: { dia: '2027-01-04' } };
const longa = consulta.has('longa');
const doFisica = longa ? muitos(60, 200, 'Física antiga', concluido) : [];
let daQuimica = [...(longa ? muitos(40, 100, 'Assunto antigo', concluido) : []), ...configuracaoExemplo.linhas, ...muitos(Number(consulta.get('abertos') ?? 0), 1000, 'Assunto novo', 'Espera')];
if (consulta.has('parte')) daQuimica = daQuimica.map((l) => (l.assunto === 4 ? { ...l, blocos: 3, situacao: { EmParte: { feitos: 1 } }, solto: false } : l));
const doExemplo = configuracaoExemplo.materias.map((m) => (m.id === QUIMICA && consulta.has('nomelongo') ? { ...m, nome: 'Literatura Luso-Africana' } : m));
const materias = consulta.has('materias') ? [...doExemplo, ...Array.from({ length: 15 }, (_, i) => ({ id: 10 + i, nome: `Matéria ${i + 1}`, icone: 'atom', cor: 'materia/fis' }))] : doExemplo;

// sem matéria pedida, a da tarefa atual (Química); as outras não têm assuntos
const configuracao = (materia: MateriaId | null): Configuracao_Serialize => {
  const id = materia ?? QUIMICA;
  return { ...configuracaoExemplo, materias, materia: id, linhas: id === QUIMICA ? daQuimica : id === FISICA ? doFisica : [] };
};

// o Histórico (da mais nova para a mais velha) e o Desfazer do falso: cada lote gravado guarda a fila de antes
let versao = 1;
let iaNoMeio = false;
let lotes: { linha: LinhaDoHistorico_Serialize; antes?: LinhaDaFila[]; desfez?: number }[] = [];
const gravarLote = (acao: Acao_Serialize, autor: LinhaDoHistorico_Serialize['autor'] = 'Pessoa', antes: LinhaDaFila[] | undefined = daQuimica, desfez?: number) => {
  const lote = (lotes[0]?.linha.lote ?? 0) + 1;
  lotes = [{ linha: { lote, autor, quando: new Date(2027, 0, 11, 8, lote % 60).toISOString(), acao, impedimento: null }, antes, desfez }, ...lotes];
};
const impedir = (lote: number, impedimento: LinhaDoHistorico_Serialize['impedimento']) => (lotes = lotes.map((x) => (x.linha.lote === lote ? { ...x, linha: { ...x.linha, impedimento } } : x)));
for (let i = 1; consulta.has('muitas') && i <= 60; i++) gravarLote({ CriouAssunto: { nome: `Antigo ${i}`, materia: 'Química' } }, 'Pessoa', undefined);
if (consulta.has('historico') || consulta.has('muitas')) {
  gravarLote({ Concluiu: { nome: 'Substâncias e misturas' } }, 'Pessoa', undefined);
  gravarLote({ ReordenouFila: { materia: 'Química' } }, 'Pessoa', undefined);
  gravarLote({ CriouAssunto: { nome: 'Estequiometria', materia: 'Química' } }, 'Pessoa', undefined);
  gravarLote({ MudouDia: { dia: '2027-01-09', tipo: 'Folga' } }, 'Pessoa', undefined);
}

let proximo = 9000;
const nova = (nome: string): LinhaDaFila => ({ assunto: ++proximo, nome, tipo: 'Aula', blocos: 1, situacao: 'Espera', minimo_de_blocos: 1, solto: true });
janela.__ia = (quieta) => {
  lotes = lotes.map((x) => {
    const { acao } = x.linha;
    return typeof acao === 'object' && acao.CriouAssunto?.nome === 'Estequiometria' ? { ...x, linha: { ...x.linha, impedimento: 'AssuntoMudou' as const } } : x;
  });
  gravarLote({ CriouAssunto: { nome: 'Assunto da IA', materia: 'Química' } }, 'IaMcp');
  daQuimica = [...daQuimica, nova('Assunto da IA')];
  gravarLote({ EditouAssunto: { nome: 'Estequiometria' } }, 'IaMcp');
  if (!quieta) versao++;
};

janela.__iaEdita = () => {
  gravarLote({ EditouAssunto: { nome: 'Nome da IA' } }, 'IaMcp');
  daQuimica = daQuimica.map((l) => (l.nome === 'Estequiometria' ? { ...l, nome: 'Nome da IA', blocos: 5 } : l));
  versao++;
};

janela.__iaTira = () => {
  gravarLote({ ApagouAssunto: { nome: 'Estequiometria', materia: 'Química' } }, 'IaMcp');
  daQuimica = daQuimica.filter((l) => l.nome !== 'Estequiometria');
  versao++;
};

janela.__iaParte = () => {
  daQuimica = daQuimica.map((l) => (l.nome === 'Estequiometria' ? { ...l, blocos: 3, situacao: { EmParte: { feitos: 1 } }, solto: false, minimo_de_blocos: 2 } : l));
  versao++;
};

// como o núcleo: só a mais nova sai; desfazer o "Desfez" libera a linha que ele tinha marcado
const desfazer = () => {
  const [ultimo, ...resto] = lotes;
  if (!ultimo) return false;
  daQuimica = ultimo.antes ?? daQuimica;
  lotes = resto;
  if (ultimo.desfez !== undefined) impedir(ultimo.desfez, null);
  return true;
};
const linhasDaLista = (texto: string) =>
  texto
    .split('\n')
    .map((l) => l.trim())
    .filter((l) => l !== '');
function mover(assunto: number, lugar: Lugar) {
  const movido = daQuimica.find((l) => l.assunto === assunto);
  if (!movido) throw 'assunto_inexistente';
  const resto = daQuimica.filter((l) => l !== movido);
  const onde =
    lugar === 'Fim' ? resto.length : lugar === 'Comeco' ? resto.findIndex((l) => typeof l.situacao !== 'object' || !('Concluido' in l.situacao)) : resto.findIndex((l) => l.assunto === lugar.DepoisDe) + 1;
  daQuimica = resto.toSpliced(onde, 0, movido);
}
function mudarFila(m: MudancaNaFila_Serialize) {
  const antes = daQuimica;
  if (m.Mover) {
    mover(m.Mover.assunto, m.Mover.lugar);
    gravarLote({ ReordenouFila: { materia: 'Química' } }, 'Pessoa', antes);
    iaNoMeio = consulta.has('ianomeio');
  } else if (m.Criar) {
    daQuimica = [...daQuimica, nova(m.Criar.dados.nome)];
    gravarLote({ CriouAssunto: { nome: m.Criar.dados.nome, materia: 'Química' } }, 'Pessoa', antes);
  } else if (m.Editar) {
    const { assunto, dados, lugar } = m.Editar;
    daQuimica = daQuimica.map((l) => (l.assunto === assunto ? { ...l, nome: dados.nome, tipo: dados.tipo, blocos: dados.blocos } : l));
    if (lugar) mover(assunto, lugar);
    // mudou de matéria: sai da fila da Química
    if (dados.materia !== QUIMICA) daQuimica = daQuimica.filter((l) => l.assunto !== assunto);
    gravarLote({ EditouAssunto: { nome: dados.nome } }, 'Pessoa', antes);
  } else if (m.Apagar) {
    const { assunto } = m.Apagar;
    daQuimica = daQuimica.filter((l) => l.assunto !== assunto);
    gravarLote({ ApagouAssunto: { nome: 'um assunto', materia: 'Química' } }, 'Pessoa', antes);
  } else if (m.Importar) {
    const nomes = linhasDaLista(m.Importar.texto);
    daQuimica = [...daQuimica, ...nomes.map(nova)];
    gravarLote({ ImportouAssuntos: { quantos: nomes.length, materia: 'Química' } }, 'Pessoa', antes);
  }
  return [];
}

const hoje: Hoje_Serialize = { situacao: 'DiaDeEstudo', blocos: [], inicio_do_plano: '2027-01-04', arrastadas: [], dia_completo: false, nome: '', saudacao: 'Bom dia', mensagem: '' };

mockIPC(async (cmd, args) => {
  const a = (args ?? {}) as Record<string, unknown>;
  janela.__chamadas.push({ cmd, args: a });
  switch (cmd) {
    case 'hoje':
      if (iaNoMeio) janela.__ia();
      iaNoMeio = false;
      return hoje;
    case 'versao_dados':
      return String(versao);
    case 'configuracao':
      if (a.materia === FISICA && consulta.has('lenta-fila')) await new Promise((r) => setTimeout(r, 1000));
      return configuracao(a.materia as MateriaId | null);
    case 'historico':
      return { linhas: lotes.slice(0, a.quantas as number).map((l) => l.linha), tem_mais: lotes.length > (a.quantas as number) };
    case 'efeito_na_fila':
    case 'mudar_fila': {
      if (cmd === 'mudar_fila' && consulta.has('lento-gravar')) await new Promise((r) => setTimeout(r, 1500));
      const recusa = consulta.get('recusa');
      if (recusa) throw recusa;
      return cmd === 'mudar_fila' ? mudarFila(a.mudanca as MudancaNaFila_Serialize) : [];
    }
    case 'desfazer_lote': {
      if (consulta.has('lento')) await new Promise((r) => setTimeout(r, 1500));
      const alvo = lotes.find((l) => l.linha.lote === a.lote);
      if (!alvo || alvo.linha.impedimento) throw 'nao_desfaz';
      if (alvo === lotes[0]) desfazer();
      else {
        impedir(alvo.linha.lote, 'JaDesfeita');
        gravarLote({ Desfez: alvo.linha.acao }, 'Pessoa', daQuimica, alvo.linha.lote);
      }
      return null;
    }
    case 'linhas_da_lista':
      return linhasDaLista(a.texto as string);
    case 'desfazer':
      return desfazer();
    default:
      return null;
  }
});

void import('./main');
