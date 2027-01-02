// Página de exemplo (exemplo-configuracao.html): o app inteiro (main.tsx) com os comandos trocados por
// um falso (mockIPC), para o teste do Playwright chegar à Configuração pelo menu. Fica fora do app.
// `?longa`: 40 concluídos antes da linha amarela, e a Física só com 60 concluídos; `?abertos=150`: mais abertos no
// fim da Química; `?materias`: 18 matérias; `?nomelongo`: a matéria com um nome de 24 letras; `?parte`: o 4º
// tem parte feita; `?recusa=codigo`: o núcleo recusa a mudança na fila; `?ianomeio`: a IA grava entre a
// gravação da fila e a releitura. `?historico`: o Histórico já vem com 4 linhas; `?muitas`: com 64;
// `?lento`: o Desfazer de uma linha demora; `?lento-gravar`: a mudança na fila e na rotina demora; `?lenta-fila`: a
// leitura da Física demora.
// `window.__ia()`: a IA grava um assunto e mexe na Estequiometria (outra conexão: `versao_dados` muda).
// `window.__ia(true)`: o mesmo, sem a versão mudar ainda, como se a pessoa clicasse antes da releitura.
// `window.__iaEdita()`: a IA troca o nome e os blocos da Estequiometria; `window.__iaTira()`: ela apaga a
// Estequiometria; `window.__iaParte()`: a Estequiometria ganha parte feita.
// Na rotina, `?recusa=codigo` também recusa o efeito e a gravação; `?sem-feitas`: a matéria apagada não tem
// feitas; `?unica`: nenhuma matéria pode ser apagada. `window.__iaMateria()`: a IA cria um assunto na matéria
// que se ia apagar; `window.__iaRenomeia()`: ela troca o nome da Física.
// `?lento-efeito`: o efeito na rotina demora; `?lenta-releitura`: a releitura depois de gravar demora;
// `?sem-sugestao`: a sugestão de ícone e cor falha. `window.__falhar(cmd, sim)`: o comando passa a falhar (ou volta);
// `window.__iaPerfil(nome)`: a IA troca o nome da pessoa.
// Na grade: `?continua` uma troca do Calendário continua por cima; `?fim=passa|nao|vazio|limite` muda o "Quando
// termina"; `?reta` nenhuma célula abre; `?sem-data` só o sábado à noite não abre; `?falha-gravar=codigo` só o
// `mudar_rotina` recusa; `?releitura-falha`: a rotina não é relida depois de gravar; `?sem-fila`: não há fila, e a
// tela relê tudo a cada 500 ms.
// Com o menu aberto: `window.__iaCelula(dia, bloco, conteudo, quieta)` a IA muda a célula; `window.__iaFecha(dia,
// bloco)` a célula deixa de abrir (ou volta); `window.__iaApaga(id)` a IA apaga a matéria.
// Nos blocos e dias: `?recusa`, `?falha-gravar`, `?lento-efeito` e `?lento-gravar` valem também; `?hoje-nao-da=feito|vazio`
// apaga o "Hoje" (`window.__hojeNaoDa()` faz o mesmo com a tela aberta); `?terminou` o plano já acabou;
// `window.__iaBlocos()`: a IA troca o nome do primeiro bloco.
// No cartão Plano: `?inicio=`, `?limite=` e `?reta-em=` (AAAA-MM-DD, ou `sem`) são as datas gravadas;
// `?efeito-tudo`: o efeito traz fase, tarefas, dias e troca que saem; `?recusa` recusa o efeito e a gravação,
// `?falha-gravar` só o `mudar_plano`, e `?lento-gravar` o atrasa. `window.__iaPlano(dados)`: a IA muda o plano.
// `?lembretes`: dois para hoje, no sino; marcar entra no Histórico.
// `?janela`: há uma janela do Tauri, e `window.__fechar()` é o sistema pedindo para fechá-la (Alt+F4).
import { emit } from '@tauri-apps/api/event';
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';

import type { Acao_Serialize, Configuracao_Serialize, Conteudo, DadosDoPlano_Serialize, EfeitoNaRotina_Serialize, EfeitoNoPlano_Serialize, EfeitoNosHorarios_Serialize, MudancaNoPlano, Hoje_Serialize, Horarios_Serialize, PedidoDeHorarios_Serialize, LinhaDaFila, LinhaDoHistorico_Serialize, Lugar, MateriaDaRotina_Serialize, MateriaId, MudancaNaFila_Serialize, MudancaNaRotina_Serialize, Rotina_Serialize } from './bindings';
import { diasEntre } from './telas/assistente/formato-data';
import { configuracaoExemplo } from './telas/configuracao-exemplo';
import { criarFalso } from './telas/pendencias-exemplo';
import { semanaExemplo } from './telas/semana-exemplo';

type Chamada = { cmd: string; args: Record<string, unknown> };
const janela = window as unknown as { __hojeNaoDa: () => void; __iaBlocos: () => void; __iaPlano: (dados: Partial<{ nome: string; limite: string }>) => void; __iaCelula: (dia: number, bloco: number, conteudo: Conteudo, quieta?: boolean) => void; __iaFecha: (dia: number, bloco: number) => void; __iaApaga: (id: number) => void; __chamadas: Chamada[]; __ia: (quieta?: boolean) => void; __iaEdita: () => void; __iaTira: () => void; __iaParte: () => void; __iaMateria: () => void; __iaRenomeia: () => void; __iaPerfil: (nome: string) => void; __falhar: (cmd: string, sim: boolean) => void; __fechar: () => Promise<void> };
janela.__chamadas = [];
const falhando = new Set<string>();
janela.__falhar = (cmd, sim) => void (sim ? falhando.add(cmd) : falhando.delete(cmd));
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

const apagadas = new Set<MateriaId>(); // pela IA
// sem matéria pedida, a da tarefa atual (Química); as outras não têm assuntos
let intervalos = configuracaoExemplo.intervalos;
const configuracao = (materia: MateriaId | null): Configuracao_Serialize => {
  // como o núcleo: apagada pela IA, a fila mostrada passa a ser a de outra
  const vivas = materias.filter((m) => !apagadas.has(m.id));
  const id = [materia, QUIMICA].find((x) => vivas.some((m) => m.id === x)) ?? vivas[0].id;
  return { ...configuracaoExemplo, intervalos, materias: vivas, materia: id, linhas: id === QUIMICA ? daQuimica : id === FISICA ? doFisica : [] };
};

// o Histórico (da mais nova para a mais velha) e o Desfazer do falso: cada lote gravado guarda a fila de antes
// (e, na rotina, como voltar a ela)
let versao = 1;
let iaNoMeio = false;
let lotes: { linha: LinhaDoHistorico_Serialize; antes?: LinhaDaFila[]; desfez?: number; voltar?: () => void }[] = [];
const gravarLote = (acao: Acao_Serialize, autor: LinhaDoHistorico_Serialize['autor'] = 'Pessoa', antes: LinhaDaFila[] | undefined = daQuimica, desfez?: number, voltar?: () => void) => {
  const lote = (lotes[0]?.linha.lote ?? 0) + 1;
  lotes = [{ linha: { lote, autor, quando: new Date(2027, 0, 11, 8, lote % 60).toISOString(), acao, impedimento: null }, antes, desfez, voltar }, ...lotes];
};

// a rotina que os cartões Perfil e Matérias leem; só o que eles usam vem preenchido
let perfil: Rotina_Serialize['perfil'] = { nome: 'Fulana', aniversario: null };
const daRotinaNova = (m: { id: number; nome: string; icone: string; cor: string }, blocos: number): MateriaDaRotina_Serialize => ({ ...m, blocos_por_semana: blocos, sem_assuntos: blocos === 0, termina: null, passa: false, pode_apagar: !consulta.has('unica') });
let daRotina = materias.map((m) => daRotinaNova(m, 3));
let assuntosQueSaem = 12;
// de segunda a domingo, um conteúdo por bloco; o domingo não é dia de estudo
const materia = (id: number): Conteudo => ({ Materia: id });
let grade = (
  [
    [materia(1), materia(2), { AtividadeFixa: 'Treino' }],
    [materia(1), materia(3), materia(2)],
    [materia(1), 'Revisao', materia(2)],
    [materia(1), materia(2), materia(3)],
    [materia(1), materia(3), 'Livre'],
    ['Simulado', 'Simulado', 'Livre'],
    ['Livre', 'Livre', 'Livre'],
  ] satisfies Conteudo[][]
).flatMap((dia, d) => dia.map((conteudo: Conteudo, bloco) => ({ dia: d + 1, bloco, conteudo })));
// `?atividadelonga`: na sexta de manhã, uma atividade com mais de 24 letras, como as do assistente
if (consulta.has('atividadelonga')) grade = grade.map((c) => (c.dia === 5 && c.bloco === 0 ? { ...c, conteudo: { AtividadeFixa: 'Provas isoladas de Matemática' } } : c));
const fechadas = new Set<string>(); // as que a IA fez deixar de abrir
const TERMINA: Record<number, string> = { 1: '2027-08-12', 2: '2027-07-03', 3: '2027-07-20' };
function rotina(): Rotina_Serialize {
  const fim = consulta.get('fim');
  const base = { evento: 'RetaFinal' as const, ultimo_dia: '2027-08-31', termina: '2027-08-12', dias: -19, passam: [], nao_terminam: [] };
  const fins: Record<string, Rotina_Serialize['fim']> = {
    passa: { ...base, termina: '2027-09-08', dias: 8, passam: ['Química'] },
    passam: { ...base, termina: '2027-09-08', dias: 8, passam: ['Química', 'Física'] },
    'nao-passa': { ...base, termina: '2027-09-08', dias: 8, passam: ['Física'], nao_terminam: ['Química'] },
    ultimo: { ...base, termina: '2027-08-31', dias: 0 },
    nao: { ...base, nao_terminam: ['Química'] },
    vazio: { ...base, termina: null, dias: 0 },
    limite: { ...base, evento: 'DataLimite', ultimo_dia: '2027-11-07', dias: -87 },
  };
  const materias = daRotina.map((m) => {
    if (fim === 'vazio') return { ...m, sem_assuntos: true };
    if (m.id === QUIMICA && (fim === 'nao' || fim === 'nao-passa')) return m;
    if (fins[fim ?? '']?.passam.includes(m.nome)) return { ...m, termina: '2027-09-08', passa: true };
    return { ...m, termina: m.sem_assuntos ? null : (TERMINA[m.id] ?? '2027-08-02') };
  });
  // a célula do bloco é a da linha dele; a do bloco novo nasce livre
  const porBloco = [1, 2, 3, 4, 5, 6, 7].flatMap((dia) => horarios.blocos.map((b, bloco) => ({ dia, bloco, conteudo: grade.find((c) => c.dia === dia && c.bloco === b.linha)?.conteudo ?? ('Livre' as Conteudo) })));
  const celulas = porBloco.map((c) => ({ ...c, de_estudo: c.dia !== 7, abre: c.dia !== 7 && !consulta.has('reta') && !(consulta.has('sem-data') && c.dia === 6 && c.bloco === 2) && !fechadas.has(`${c.dia}:${c.bloco}`) }));
  const atividades = [...new Set(grade.flatMap((c) => (typeof c.conteudo === 'object' && c.conteudo.AtividadeFixa !== undefined ? [c.conteudo.AtividadeFixa] : [])))];
  return { perfil, blocos: horarios.blocos.map((b) => b.bloco.nome), celulas, materias, atividades, fim: fins[fim ?? ''] ?? base, nada_abre: consulta.has('reta') };
}
const naFila = (materia: number, nome: string, antes: string, termina: string) => ({ materia, nome, antes, termina, vazia: false, evento: 'RetaFinal' as const, vermelho: false });
// como o núcleo: o que as células já têm é `lote_vazio`
function mudaAGrade({ celulas, conteudo }: NonNullable<MudancaNaRotina_Serialize['Grade']>) {
  const nova = grade.map((c) => (celulas.some((x) => x.dia === c.dia && x.bloco === c.bloco) ? { ...c, conteudo } : c));
  if (JSON.stringify(nova) === JSON.stringify(grade)) throw 'lote_vazio';
  return nova;
}
// como o Histórico do núcleo: uma célula que muda é "virou"; mais de uma, "Pôs … na grade em N dias"
function acaoDaGrade({ celulas, conteudo }: NonNullable<MudancaNaRotina_Serialize['Grade']>, antes: typeof grade): Acao_Serialize {
  const mudam = celulas.filter((x) => JSON.stringify(antes.find((c) => c.dia === x.dia && c.bloco === x.bloco)?.conteudo) !== JSON.stringify(conteudo));
  const materia = typeof conteudo === 'object' && conteudo.Materia !== undefined ? (daRotina.find((m) => m.id === conteudo.Materia)?.nome ?? null) : null;
  if (mudam.length > 1) return { PosNaGrade: { conteudo, materia, dias: mudam.length } };
  return { MudouRotina: { dia: mudam[0].dia, bloco: ['Manhã', 'Tarde', 'Noite'][mudam[0].bloco], conteudo, materia } };
}
/** Quem estava na célula perde uma semana; a matéria escolhida ganha. */
function efeitosNaGrade({ celulas: [{ dia, bloco }], conteudo }: NonNullable<MudancaNaRotina_Serialize['Grade']>) {
  const de = (c: Conteudo | undefined) => (typeof c === 'object' && c.Materia !== undefined ? daRotina.find((m) => m.id === c.Materia) : undefined);
  const sai = de(grade.find((c) => c.dia === dia && c.bloco === bloco)?.conteudo);
  const entra = de(conteudo);
  if (typeof conteudo === 'object' && conteudo.Materia !== undefined && !entra) throw 'materia_inexistente';
  return [...(sai ? [naFila(sai.id, sai.nome, '2027-08-12', '2027-08-19')] : []), ...(entra ? [naFila(entra.id, entra.nome, '2027-07-03', '2027-06-26')] : [])];
}
const efeitoNaGrade = (m: NonNullable<MudancaNaRotina_Serialize['Grade']>): EfeitoNaRotina_Serialize => (mudaAGrade(m), {
  desde: `2027-01-${10 + m.celulas[0].dia + (m.celulas[0].dia === 1 && m.celulas[0].bloco === 2 && new Date().getHours() >= 18 ? 7 : 0)}`,
  efeitos: efeitosNaGrade(m),
  // uma por célula, como o núcleo
  continuam: consulta.has('continua') ? m.celulas.map(() => ({ conteudo: materia(4), materia: 'Biologia', ate: { Dia: '2027-01-19' }, desde: '2027-01-19' })) : [],
  termina_antes: '2027-08-12',
  termina: '2027-08-19',
  saem: null,
});
const efeitoNaRotina = (m: MudancaNaRotina_Serialize): EfeitoNaRotina_Serialize => (m.Grade ? efeitoNaGrade(m.Grade) : {
  desde: null,
  efeitos: [{ materia: 1, nome: 'Matemática', antes: '2027-08-12', termina: '2027-08-05', vazia: false, evento: 'RetaFinal', vermelho: false }],
  continuam: [],
  termina_antes: null,
  termina: null,
  saem: { assuntos: assuntosQueSaem, blocos: 3, feitas: consulta.has('sem-feitas') ? 0 : 5 },
});
// como o núcleo, só o bastante para os testes: os mesmos códigos de recusa
function mudarRotina(m: MudancaNaRotina_Serialize): MateriaId | null {
  const [perfilDeAntes, materiasDeAntes, gradeDeAntes] = [perfil, daRotina, grade];
  const voltar = () => ([perfil, daRotina, grade] = [perfilDeAntes, materiasDeAntes, gradeDeAntes]);
  const conferirNome = (nome: string, id?: number) => {
    if (nome.trim() === '' || [...nome.trim()].length > 24) throw 'nome_de_materia_invalido';
    if (daRotina.some((x) => x.id !== id && x.nome.toLowerCase() === nome.trim().toLowerCase())) throw 'nome_de_materia_repetido';
  };
  let criada: MateriaId | null = null;
  let acao: Acao_Serialize = 'Outra';
  if (m.Perfil) {
    const { nome, aniversario } = m.Perfil;
    if ([...nome].length > 40) throw 'nome_longo';
    if (aniversario && aniversario.dia > [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][aniversario.mes - 1]) throw 'aniversario_invalido';
    const novo = { nome: nome.trim(), aniversario };
    if (JSON.stringify(novo) === JSON.stringify(perfil)) throw 'lote_vazio';
    perfil = novo;
  } else if (m.CriarMateria) {
    conferirNome(m.CriarMateria.nome);
    criada = Math.max(...daRotina.map((x) => x.id)) + 1;
    daRotina = [...daRotina, daRotinaNova({ id: criada, ...m.CriarMateria, nome: m.CriarMateria.nome.trim() }, 0)];
  } else if (m.EditarMateria) {
    const { id, nome, icone, cor } = m.EditarMateria;
    conferirNome(nome, id);
    if (daRotina.some((x) => x.id === id && x.nome === nome.trim() && x.icone === icone && x.cor === cor)) throw 'lote_vazio';
    daRotina = daRotina.map((x) => (x.id === id ? { ...x, nome: nome.trim(), icone, cor } : x));
  } else if (m.ApagarMateria) {
    const { id } = m.ApagarMateria;
    daRotina = daRotina.filter((x) => x.id !== id);
  } else if (m.Grade) {
    grade = mudaAGrade(m.Grade);
    acao = acaoDaGrade(m.Grade, gradeDeAntes);
  }
  gravarLote(acao, 'Pessoa', daQuimica, undefined, voltar);
  return criada;
}
janela.__iaPerfil = (nome) => {
  perfil = { ...perfil, nome };
  versao++;
};
const impedir = (lote: number, impedimento: LinhaDoHistorico_Serialize['impedimento']) => (lotes = lotes.map((x) => (x.linha.lote === lote ? { ...x, linha: { ...x.linha, impedimento } } : x)));
for (let i = 1; consulta.has('muitas') && i <= 60; i++) gravarLote({ CriouAssunto: { nome: `Antigo ${i}`, materia: 'Química' } }, 'Pessoa', undefined);
if (consulta.has('historico') || consulta.has('muitas')) {
  gravarLote({ Concluiu: { nome: 'Substâncias e misturas' } }, 'Pessoa', undefined);
  gravarLote({ ReordenouFila: { materia: 'Química' } }, 'Pessoa', undefined);
  gravarLote({ CriouAssunto: { nome: 'Estequiometria', materia: 'Química' } }, 'Pessoa', undefined);
  gravarLote({ MudouDia: { dia: '2027-01-09', tipo: 'Folga', livre: false } }, 'Pessoa', undefined);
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

janela.__iaMateria = () => {
  assuntosQueSaem++;
  gravarLote({ CriouAssunto: { nome: 'Assunto da IA', materia: 'Química' } }, 'IaMcp');
  versao++;
};

janela.__iaRenomeia = () => {
  daRotina = daRotina.map((x) => (x.id === FISICA ? { ...x, nome: 'Física da IA' } : x));
  gravarLote('Outra', 'IaMcp');
  versao++;
};

janela.__iaCelula = (dia, bloco, conteudo, quieta) => {
  grade = grade.map((c) => (c.dia === dia && c.bloco === bloco ? { ...c, conteudo } : c));
  if (!quieta) versao++;
};

janela.__iaFecha = (dia, bloco) => {
  const chave = `${dia}:${bloco}`;
  if (!fechadas.delete(chave)) fechadas.add(chave);
  versao++;
};

janela.__iaApaga = (id) => {
  apagadas.add(id);
  daRotina = daRotina.filter((x) => x.id !== id);
  versao++;
};

// como o núcleo: só a mais nova sai; desfazer o "Desfez" libera a linha que ele tinha marcado
const desfazer = () => {
  const [ultimo, ...resto] = lotes;
  if (!ultimo) return false;
  daQuimica = ultimo.antes ?? daQuimica;
  ultimo.voltar?.();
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

// os blocos e dias (Plano 7, tarefa 8): como o núcleo, só o bastante para os testes
const blocoDoFalso = (linha: number, nome: string, inicio: string, fim: string) => ({ linha, bloco: { nome, inicio: `${inicio}:00`, fim: `${fim}:00` } });
let horarios: Horarios_Serialize = {
  blocos: [blocoDoFalso(0, 'Manhã', '06:00', '10:50'), blocoDoFalso(1, 'Tarde', '14:00', '18:00'), blocoDoFalso(2, 'Noite', '19:00', '21:00')],
  dias_ativos: [1, 2, 3, 4, 5, 6],
  tempo_livre_minutos_semana: 240,
  terminou: consulta.has('terminou') ? '2027-11-07' : null,
};
let hojeNaoDa: EfeitoNosHorarios_Serialize['hoje_nao_da'] = consulta.get('hoje-nao-da') === 'feito' ? { ComFeito: 'Noite' } : consulta.get('hoje-nao-da') === 'vazio' ? 'SemBloco' : null;
const maisDias = (iso: string, n: number) => new Date(Date.parse(`${iso}T00:00:00Z`) + n * 86_400_000).toISOString().slice(0, 10);
const emOrdem = (p: PedidoDeHorarios_Serialize) => p.blocos.toSorted((a, b) => a.bloco.inicio.localeCompare(b.bloco.inicio));
function efeitoNosHorarios(p: PedidoDeHorarios_Serialize, agora: string): EfeitoNosHorarios_Serialize {
  const blocos = emOrdem(p);
  if (blocos.length === 0) throw 'sem_bloco';
  if (blocos.some((b) => b.bloco.fim <= b.bloco.inicio)) throw 'bloco_invalido';
  if (blocos.some((b, i) => i > 0 && b.bloco.inicio < blocos[i - 1].bloco.fim)) throw 'blocos_sobrepostos';
  if (p.dias_ativos.length === 0) throw 'sem_dia';
  const horas = (x: typeof blocos) => JSON.stringify(x.map((b) => [b.linha, b.bloco.inicio, b.bloco.fim]));
  const mudouBlocos = horas(blocos) !== horas(horarios.blocos);
  const mudouTempo = p.tempo_livre_minutos_semana !== horarios.tempo_livre_minutos_semana;
  const soNomes = !mudouBlocos && !mudouTempo && JSON.stringify(p.dias_ativos) === JSON.stringify(horarios.dias_ativos);
  if (soNomes && JSON.stringify(blocos) === JSON.stringify(horarios.blocos)) throw 'lote_vazio';
  const comHoje = mudouBlocos && p.desde === 'Hoje';
  if (comHoje && hojeNaoDa) throw 'hoje_nao_da';
  const dia = agora.slice(0, 10);
  const sairam = horarios.blocos.filter((a) => !blocos.some((b) => b.linha === a.linha));
  return {
    desde: soNomes ? null : maisDias(dia, comHoje ? 0 : 1),
    pergunta: mudouBlocos,
    hoje_nao_da: hojeNaoDa,
    efeitos: soNomes ? [] : [naFila(1, 'Matemática', '2027-08-12', '2027-08-26')],
    termina_antes: '2027-08-12',
    termina: '2027-08-12',
    pulam: comHoje && sairam.some((b) => b.bloco.nome === 'Tarde') ? [{ nome: 'Cálculo mental', de: 'Tarde', para: 'Noite' }] : [],
    voltam: sairam.map((b) => ({ bloco: b.bloco.nome, quantas: 2 })),
    // a segunda que vem
    tempo_livre_desde: mudouTempo ? maisDias(dia, 7 - ((new Date(`${dia}T00:00:00Z`).getUTCDay() + 6) % 7)) : null,
    sem_materia: p.blocos.filter((b) => b.linha === null).map((b) => b.bloco.nome),
  };
}
function mudarHorarios(p: PedidoDeHorarios_Serialize) {
  const antes = horarios;
  let livre = Math.max(...antes.blocos.map((b) => b.linha ?? 0)) + 1;
  horarios = { ...antes, blocos: emOrdem(p).map((b) => ({ ...b, linha: b.linha ?? livre++ })), dias_ativos: p.dias_ativos, tempo_livre_minutos_semana: p.tempo_livre_minutos_semana };
  gravarLote('Outra', 'Pessoa', daQuimica, undefined, () => (horarios = antes));
}
// como `revisao::definir_intervalos`
function definirIntervalos(dias: number[]) {
  if (dias.length > 6 || dias.some((d, i) => !Number.isInteger(d) || d < 1 || d > 365 || d <= (dias[i - 1] ?? 0))) throw 'intervalos_invalidos';
  if (JSON.stringify(dias) === JSON.stringify(intervalos)) throw 'lote_vazio';
  const antes = intervalos;
  intervalos = dias;
  gravarLote({ MudouIntervalos: { intervalos: dias } }, 'Pessoa', daQuimica, undefined, () => (intervalos = antes));
  return null;
}
janela.__hojeNaoDa = () => {
  hojeNaoDa = { ComFeito: 'Noite' };
  versao++;
};
janela.__iaBlocos = () => {
  horarios = { ...horarios, blocos: horarios.blocos.map((b, i) => (i === 0 ? { ...b, bloco: { ...b.bloco, nome: 'Cedo' } } : b)) };
  gravarLote('Outra', 'IaMcp');
  versao++;
};

const hoje: Hoje_Serialize = { situacao: 'DiaDeEstudo', blocos: [], inicio_do_plano: '2027-01-04', arrastadas: [], dia_completo: false, nome: '', saudacao: 'Bom dia', mensagem: '' };

// Cartão Plano: como `datas::mudar`, só o bastante para os testes
let doPlano = {
  nome: 'ENEM 2027',
  inicio: consulta.get('inicio') ?? '2027-01-04',
  limite: consulta.get('limite') ?? '2027-11-07',
  reta_final: consulta.get('reta-em') === 'sem' ? null : (consulta.get('reta-em') ?? '2027-09-05'),
};
const somar = (iso: string, dias: number) => new Date(Date.parse(iso) + dias * 86_400_000).toISOString().slice(0, 10);
const dadosDoPlano = (hoje: string): DadosDoPlano_Serialize => ({ ...doPlano, inicio_abre: hoje < doPlano.inicio, limite_abre: hoje <= doPlano.limite, reta_abre: hoje < doPlano.limite });
function planoNovo(m: MudancaNoPlano, hoje: string): typeof doPlano {
  if (m.Nome !== undefined) {
    const nome = m.Nome.trim();
    if (nome === doPlano.nome) throw 'lote_vazio';
    if (nome === '' || [...nome].length > 40) throw 'nome_do_plano_invalido';
    return { ...doPlano, nome };
  }
  const { inicio, limite, reta_final: pedida } = m.Datas;
  let reta = doPlano.reta_final;
  if (pedida === 'Sem') reta = null;
  else if (pedida !== 'Junto') reta = pedida.Em;
  else if (reta && reta > hoje) {
    reta = somar(reta, diasEntre(doPlano.limite, limite));
    if (reta <= hoje || reta <= inicio) throw 'sem_tempo_antes_da_reta_final';
  }
  return { ...doPlano, inicio, limite, reta_final: reta };
}
function efeitoNoPlano(m: MudancaNoPlano, hoje: string): EfeitoNoPlano_Serialize {
  const novo = planoNovo(m, hoje);
  const tudo = consulta.has('efeito-tudo');
  return {
    reta_antes: doPlano.reta_final,
    reta: novo.reta_final,
    ultimo_dia: !novo.reta_final ? novo.limite : novo.reta_final > hoje ? somar(novo.reta_final, -1) : null,
    efeitos: tudo ? [{ ...naFila(1, 'Matemática', '2027-08-12', '2027-09-30'), vermelho: true }] : [],
    termina_antes: '2027-08-12',
    termina: '2027-08-12',
    fases_que_saem: tudo ? ['2º semestre'] : [],
    trocas_que_param: tudo ? [['2027-01-13', '2027-01-15']] : [],
    soltas: tudo ? 2 : 0,
    dias_que_saem: tudo ? 1 : 0,
    so_reta_final: tudo,
    semanas: tudo ? 3 : null,
  };
}
function mudarPlano(m: MudancaNoPlano, hoje: string) {
  const antes = doPlano;
  doPlano = planoNovo(m, hoje);
  gravarLote('Outra', 'Pessoa', daQuimica, undefined, () => (doPlano = antes));
}
janela.__iaPlano = (dados) => {
  doPlano = { ...doPlano, ...dados };
  versao++;
};

const lembretes = criarFalso({
  quantas: consulta.has('lembretes') ? 2 : 0,
  gravou: (texto, voltar) => gravarLote({ ConcluiuLembrete: { texto, questao: false, errou: false } }, 'Pessoa', daQuimica, undefined, voltar),
});

if (consulta.has('janela')) mockWindows('main');
janela.__fechar = () => emit('tauri://close-requested');

mockIPC(async (cmd, args) => {
  const a = (args ?? {}) as Record<string, unknown>;
  janela.__chamadas.push({ cmd, args: a });
  if (falhando.has(cmd)) throw `falha em ${cmd}`;
  switch (cmd) {
    case 'semana':
      return semanaExemplo;
    case 'hoje':
      if (iaNoMeio) janela.__ia();
      iaNoMeio = false;
      return hoje;
    case 'pendencias':
      return lembretes.ler(a.agora as string);
    case 'marcar_lembrete':
      return lembretes.marcar(a as { id: number; vez: string }, true);
    case 'desmarcar_lembrete':
      return lembretes.marcar(a as { id: number; vez: string }, false);
    case 'versao_dados':
      return String(versao);
    case 'configuracao':
      if (a.materia === FISICA && consulta.has('lenta-fila')) await new Promise((r) => setTimeout(r, 1000));
      return consulta.has('sem-fila') ? null : configuracao(a.materia as MateriaId | null);
    case 'historico':
      return { linhas: lotes.slice(0, a.quantas as number).map((l) => l.linha), tem_mais: lotes.length > (a.quantas as number) };
    case 'efeito_na_fila':
    case 'mudar_fila': {
      if (cmd === 'mudar_fila' && consulta.has('lento-gravar')) await new Promise((r) => setTimeout(r, 1500));
      const recusa = consulta.get('recusa');
      if (recusa) throw recusa;
      const m = a.mudanca as MudancaNaFila_Serialize;
      if (apagadas.has(m.Importar?.materia ?? (m.Criar ?? m.Editar)?.dados.materia ?? 0)) throw 'materia_inexistente';
      return cmd === 'mudar_fila' ? mudarFila(m) : [];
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
    case 'rotina':
      // `?lenta-releitura`: a releitura depois de uma gravação demora
      if (consulta.has('lenta-releitura') && lotes.length > 0) await new Promise((r) => setTimeout(r, 1500));
      if (consulta.has('releitura-falha') && lotes.length > 0) throw 'io';
      return structuredClone(rotina()); // como o IPC: cada leitura é um objeto novo
    case 'sugestao_de_materia':
      if (consulta.has('sem-sugestao')) throw 'io';
      return { icone: 'globe', cor: 'materia/hum' };
    case 'efeito_na_rotina':
    case 'mudar_rotina': {
      if (cmd === 'mudar_rotina' && consulta.has('lento-gravar')) await new Promise((r) => setTimeout(r, 1500));
      if (cmd === 'efeito_na_rotina' && consulta.has('lento-efeito')) await new Promise((r) => setTimeout(r, 1500));
      const recusa = consulta.get('recusa') ?? (cmd === 'mudar_rotina' ? consulta.get('falha-gravar') : null);
      if (recusa) throw recusa;
      return cmd === 'mudar_rotina' ? mudarRotina(a.mudanca as MudancaNaRotina_Serialize) : efeitoNaRotina(a.mudanca as MudancaNaRotina_Serialize);
    }
    case 'horarios':
      return structuredClone(horarios);
    case 'bloco_novo': {
      const blocos = a.blocos as Horarios_Serialize['blocos'][number]['bloco'][];
      const inicio = blocos.at(-1)?.fim ?? '08:00:00';
      return { nome: `Bloco ${blocos.length + 1}`, inicio, fim: `${String(Number(inicio.slice(0, 2)) + 1).padStart(2, '0')}${inicio.slice(2)}` };
    }
    case 'efeito_nos_horarios':
    case 'mudar_horarios': {
      if (consulta.has(cmd === 'mudar_horarios' ? 'lento-gravar' : 'lento-efeito')) await new Promise((r) => setTimeout(r, 1500));
      const recusa = consulta.get('recusa') ?? (cmd === 'mudar_horarios' ? consulta.get('falha-gravar') : null);
      if (recusa) throw recusa;
      const pedido = a.pedido as PedidoDeHorarios_Serialize;
      return cmd === 'mudar_horarios' ? mudarHorarios(pedido) : efeitoNosHorarios(pedido, a.agora as string);
    }
    case 'definir_intervalos': {
      if (consulta.has('lento-gravar')) await new Promise((r) => setTimeout(r, 1500));
      const recusa = consulta.get('falha-gravar');
      if (recusa) throw recusa;
      return definirIntervalos(a.intervalos as number[]);
    }
    case 'dados_do_plano':
      return dadosDoPlano((a.agora as string).slice(0, 10));
    case 'efeito_no_plano':
    case 'mudar_plano': {
      if (cmd === 'mudar_plano' && consulta.has('lento-gravar')) await new Promise((r) => setTimeout(r, 1500));
      const recusa = consulta.get('recusa') ?? (cmd === 'mudar_plano' ? consulta.get('falha-gravar') : null);
      if (recusa) throw recusa;
      const m = a.mudanca as MudancaNoPlano;
      const hoje = (a.agora as string).slice(0, 10);
      return cmd === 'mudar_plano' ? mudarPlano(m, hoje) : efeitoNoPlano(m, hoje);
    }
    case 'linhas_da_lista':
      return linhasDaLista(a.texto as string);
    case 'desfazer':
      return desfazer();
    default:
      return null;
  }
}, { shouldMockEvents: consulta.has('janela') });

void import('./main');
