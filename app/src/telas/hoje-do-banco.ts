// A tela Hoje lida do banco: o dia vem do comando `hoje`, relido quando `versao_dados` muda
// (outra conexão, como a IA pelo bosco-mcp, gravou). Nada é calculado aqui além do formato.
import { useCallback, useEffect, useRef, useState } from 'react';

import { commands, type Arrasto, type AtividadeDeHoje, type FicouDeOntem_Serialize, type Hoje, type Pendencias_Serialize, type Simulados_Serialize, type Situacao, type TarefaDeHoje } from '../bindings';
import { coresDaMateria, iconeDaMateria } from '../componentes/materia';
import { fraseDoDia } from './frases';
import { fraseDaFalha } from './frases-da-fila';
import { tiposDeAssunto } from './modais/formulario';
import type { DadosHoje, DadosQuestoes, DadosRevisoes, DadosTarefa, Periodo } from './tipos';

const dois = (n: number) => String(n).padStart(2, '0');

/** A data local de hoje no formato do comando (AAAA-MM-DD). */
export function dataLocal(agora = new Date()): string {
  return `${agora.getFullYear()}-${dois(agora.getMonth() + 1)}-${dois(agora.getDate())}`;
}

/** A data e a hora locais de agora no formato do comando (AAAA-MM-DDTHH:MM:SS). */
export function agoraLocal(agora = new Date()): string {
  return `${dataLocal(agora)}T${dois(agora.getHours())}:${dois(agora.getMinutes())}:${dois(agora.getSeconds())}`;
}

/** "Segunda, 11 de janeiro", a partir de AAAA-MM-DD. */
export function titulo(data: string): string {
  const [ano, mes, dia] = data.split('-').map(Number);
  const d = new Date(ano, mes - 1, dia);
  const semana = d.toLocaleDateString('pt-BR', { weekday: 'long' }).replace('-feira', '');
  return `${semana.charAt(0).toUpperCase()}${semana.slice(1)}, ${d.toLocaleDateString('pt-BR', { day: 'numeric', month: 'long' })}`;
}

const FRASES: Partial<Record<Situacao, string>> = {
  DiaLivre: 'Hoje é dia livre: nada planejado. Aproveite para descansar.',
  AntesDoInicio: 'Seu plano ainda não começou.',
  DepoisDoLimite: 'A data limite do plano já passou.',
  SoSimulados: 'Reta final: hoje é dia de simulados.',
  Folga: 'Hoje é folga: nada planejado. Aproveite para descansar.',
  Simulado: 'Hoje é dia de simulado.',
  Revisao: 'Hoje é dia de revisão.',
};

// shortcut: o selo (sol, pôr do sol, lua) usa cortes fixos 12h e 18h; trocar quando o plano tiver blocos de horário incomum.
// O período (o selo do bloco) vem da hora em que o bloco começa; o nome é o que a pessoa deu.
export const periodo = (inicio: string): Periodo => (Number(inicio.slice(0, 2)) < 12 ? 'manha' : Number(inicio.slice(0, 2)) < 18 ? 'tarde' : 'noite');
const hora = (t: string) => t.slice(0, 5);

/** Minutos desde a meia-noite de "HH:MM…" (ou de "AAAA-MM-DDTHH:MM…"). */
const minutosDoDia = (t: string) => {
  const [h, m] = t.slice(t.indexOf('T') + 1).split(':').map(Number);
  return h * 60 + m;
};
/** "4h50", "2h00"; abaixo de uma hora, "20 min". */
export const duracao = (min: number) => (min < 60 ? `${min} min` : `${Math.floor(min / 60)}h${dois(min % 60)}`);
/** "0:05": o tempo decorrido da pílula da Atual. */
const decorrido = (min: number) => `${Math.floor(min / 60)}:${dois(min % 60)}`;

type Acoes = {
  alternar: (t: TarefaDeHoje) => void;
  alternarAtividade: (a: AtividadeDeHoje) => void;
  adicionar?: (materia: { id: number; nome: string }) => void;
  /** "Anotar questão errada", com a matéria da tarefa. */
  anotar?: (materia: number, assunto: string) => void;
  /** Abre a página Simulados com a janela de registrar. */
  registrarSimulado?: () => void;
};

/** A linha da atividade fixa: não é tarefa, só o nome, a duração do bloco e o círculo. */
const linhaDaAtividade = (a: AtividadeDeHoje, acoes?: Acoes): DadosTarefa => ({
  titulo: a.nome,
  detalhe: 'Atividade fixa',
  duracao: duracao(a.minutos),
  estado: a.feita ? 'feita' : 'pendente',
  chave: `atividade-${a.bloco}`,
  aoAlternar: acoes && (() => acoes.alternarAtividade(a)),
});

/** O dia do núcleo no formato da tela; `data` é o dia (AAAA-MM-DD) em que ele foi lido. Sem `revisoes`, as listas
 *  ainda não foram lidas, e o dia de revisão não diz que está vazio. */
export function dadosDoDia(hoje: Hoje, data: string, acoes?: Acoes, agora?: string, questoes?: DadosQuestoes, revisoes?: Map<number, DadosRevisoes>): DadosHoje {
  const frase = fraseDoDia(data);
  const nadaParaRevisar = hoje.situacao === 'Revisao' && !questoes && revisoes?.size === 0;
  return {
    data: titulo(data),
    nome: hoje.nome,
    saudacao: hoje.saudacao,
    mensagem: hoje.mensagem,
    citacao: { texto: `“${frase.texto}”`, autor: `— ${frase.autor}` },
    frase:
      hoje.situacao === 'AntesDoInicio' && hoje.inicio_do_plano
        ? `Seu plano começa ${titulo(hoje.inicio_do_plano).replace(/^./, (c) => c.toLowerCase())}.`
        : nadaParaRevisar
          ? `${FRASES.Revisao} Nada para revisar hoje.`
          : FRASES[hoje.situacao],
    aoRegistrarSimulado: hoje.situacao === 'Simulado' || hoje.situacao === 'SoSimulados' ? acoes?.registrarSimulado : undefined,
    blocos: hoje.blocos.map((bloco, numero) => {
      const anotar = acoes?.anotar;
      const tempo = minutosDoDia(bloco.fim) - minutosDoDia(bloco.inicio);
      const excesso = bloco.minutos_planejados - tempo;
      const horario = `${hora(bloco.inicio)}–${hora(bloco.fim)}`;
      return {
        periodo: periodo(bloco.inicio),
        nome: bloco.nome,
        agora: bloco.agora,
        revisao: bloco.revisao,
        questoes: bloco.revisao && questoes?.noHoje.bloco === numero ? questoes : undefined,
        revisoes: revisoes?.get(numero),
        rodape:
          excesso > 0
            ? { horario, planejado: `${duracao(bloco.minutos_planejados)} de ${duracao(tempo)} — ${duracao(excesso)} a mais`, excesso: true }
            : { horario },
        semAssuntos: bloco.sem_assuntos,
        aoAdicionarAssuntos: acoes?.adicionar,
        simulado: bloco.simulado,
        aoRegistrarSimulado: bloco.simulado ? acoes?.registrarSimulado : undefined,
        tarefas: bloco.tarefas.map((t): DadosTarefa => {
          const cores = coresDaMateria(t.materia_cor);
          return {
            titulo: t.blocos > 1 ? `${t.nome} (parte ${t.parte} de ${t.blocos})` : t.nome,
            detalhe:
              t.estado === 'Atrasada' && t.origem
                ? `Atrasada de ${t.origem} · ${duracao(t.minutos)}`
                : (tiposDeAssunto.find((x) => x.valor === t.tipo)?.rotulo ?? ''),
            materia: { nome: t.materia, cor: cores.fundo, corTexto: cores.texto, Icone: iconeDaMateria(t.materia_icone) },
            duracao: '',
            estado: t.estado === 'Atual' ? 'atual' : t.estado === 'Feita' ? 'feita' : t.estado === 'Atrasada' ? 'atrasada' : 'pendente',
            // a Atual conta desde o começo do bloco (D5); passado o tempo da tarefa, continua contando
            cronometro:
              t.estado === 'Atual' && bloco.cronometro_desde && agora
                ? `${decorrido(Math.max(0, minutosDoDia(agora) - minutosDoDia(bloco.cronometro_desde)))} de ${duracao(t.minutos)}`
                : undefined,
            chave: `${t.bloco}-${t.assunto}-${t.parte}`,
            aoAlternar: acoes && (() => acoes.alternar(t)),
            anotar: anotar && { assunto: t.nome, aoClicar: () => anotar(t.materia_id, t.nome) },
          };
        }).concat(bloco.atividade ? [linhaDaAtividade(bloco.atividade, acoes)] : []),
      };
    }),
  };
}

type Marcador = Pick<typeof commands, 'marcarFeita' | 'desmarcarFeita'>;

/** Marca a tarefa, ou a desmarca se já estava feita; devolve o texto do aviso. */
export async function alternar(c: Marcador, dia: string, t: TarefaDeHoje, agora: string): Promise<string> {
  const id = { dia, bloco: t.bloco, assunto: t.assunto, parte: t.parte };
  if (t.feita) {
    await c.desmarcarFeita(id, agora);
    return `Desmarcada: ${t.nome}`;
  }
  await c.marcarFeita(id, agora);
  return `Feita: ${t.nome}`;
}

/** O mesmo para a atividade fixa. */
export async function alternarFixa(c: Pick<typeof commands, 'marcarAtividade' | 'desmarcarAtividade'>, dia: string, a: AtividadeDeHoje, agora: string): Promise<string> {
  if (a.feita) {
    await c.desmarcarAtividade(dia, a.bloco, agora);
    return `Desmarcada: ${a.nome}`;
  }
  await c.marcarAtividade(dia, a.bloco, agora);
  return `Feita: ${a.nome}`;
}

export type AvisoDeArrasto = { chave: string; texto: string; arrasto: Arrasto; desfeito?: boolean };

const chaveDoArrasto = ({ tarefa: t }: Arrasto) => `${t.dia}|${t.bloco}|${t.assunto}|${t.parte}`;

/** Os arrastos que ainda não viraram toast; cada tarefa avisa uma vez só (`vistos` guarda as chaves). */
export function novosArrastos(arrastadas: Arrasto[], vistos: ReadonlySet<string>): AvisoDeArrasto[] {
  return arrastadas
    .map((arrasto) => ({
      chave: chaveDoArrasto(arrasto),
      texto: `${arrasto.de} não terminou · ${arrasto.nome} foi para ${arrasto.para}`,
      arrasto,
    }))
    .filter((a) => !vistos.has(a.chave));
}

/** A fila de toasts sem os arrastos que o núcleo não manda mais (outra gravação os resolveu);
 *  o já desfeito fica até fechar, para mostrar o botão desabilitado. */
export function arrastosVigentes(fila: AvisoDeArrasto[], arrastadas: Arrasto[]): AvisoDeArrasto[] {
  const vigentes = new Set(arrastadas.map(chaveDoArrasto));
  return fila.filter((a) => a.desfeito || vigentes.has(a.chave));
}

/** Liga ou desliga o `desfeito` do aviso de `chave`; falhou, o Desfazer volta a valer. */
export const marcarDesfeito = (fila: AvisoDeArrasto[], chave: string, desfeito: boolean): AvisoDeArrasto[] => fila.map((x) => (x.chave === chave ? { ...x, desfeito } : x));

/** O Desfazer do toast: prende a tarefa no bloco de onde saiu (a célula de origem, sem mudar nada). */
export async function prenderArrasto(c: Pick<typeof commands, 'prenderNoBloco'>, a: Arrasto): Promise<void> {
  await c.prenderNoBloco(a.tarefa);
}

/** A marcação desta tarefa fechou o dia (o núcleo gravou o dourado no mesmo lote): a janela abre uma vez. */
export const fechouODia = (antes: Hoje, depois: Hoje, t: TarefaDeHoje) => !t.feita && !antes.dia_completo && depois.dia_completo;

/** O "Ficou de ontem" (D4) abre ao abrir o app e quando a data muda com ele aberto: pergunta ao núcleo só nessas vezes. */
export async function ficouAoMudarODia(c: Pick<typeof commands, 'ficouDeOntem'>, ultimoDia: string | undefined, agora: string): Promise<{ dia: string; ficou: FicouDeOntem_Serialize | null } | undefined> {
  const dia = agora.slice(0, 10);
  return dia === ultimoDia ? undefined : { dia, ficou: await c.ficouDeOntem(agora) };
}

/** Relê quando os dados mudam (`versao_dados`) ou o minuto vira (o bloco de agora, a meia-noite). */
export const chaveDeLeitura = (versao: string, agora: string) => `${versao}|${agora.slice(0, 16)}`;

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** O dia de agora, sempre atual: consulta `versao_dados` a cada 500 ms (o único efeito). */
export function usarHoje() {
  // o dia (`dia`) é o da mesma leitura que trouxe os blocos: título e blocos nunca discordam.
  const [lido, setLido] = useState<{ hoje: Hoje; pendencias?: Pendencias_Serialize; diaDasPendencias?: string; simulados?: Simulados_Serialize; dia: string; agora: string }>({ hoje: { situacao: 'SemPlano', blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false, nome: '', saudacao: '', mensagem: '' }, dia: dataLocal(), agora: agoraLocal() });
  const vistos = useRef(new Set<string>());
  const [fila, setFila] = useState<AvisoDeArrasto[]>([]);
  const [completo, setCompleto] = useState<string>(); // o dia (AAAA-MM-DD) da janela "Dia completo!" aberta
  // um lugar só para as marcações do Hoje e dos lembretes: quem grava troca o aviso do outro (D17 do plano 12)
  const [aviso, setAviso] = useState<{ texto: string; de: 'dia' | 'lembrete' | 'falha' }>();
  const [ficou, setFicou] = useState<FicouDeOntem_Serialize>(); // a janela "Ficou de ontem" aberta
  const diaConsultado = useRef<string | undefined>(undefined); // o dia em que o "Ficou de ontem" foi consultado por último
  const [doDia, setDoDia] = useState(false); // o aviso do que há para hoje, até ele sair da tela
  const diaAvisado = useRef<string | undefined>(undefined);
  // a `versao_dados` logo depois da nossa gravação; se mudar, outra conexão gravou e o aviso perde o sentido
  const versaoDoAviso = useRef<string | undefined>(undefined);
  // as gravações em fila: cada uma espera a anterior e a releitura dela; vazia, não há fila
  const emCurso = useRef<Promise<unknown>>(undefined);
  const esperando = useRef(0); // as de lembrete ainda por gravar
  const recusada = useRef<string>(undefined); // a recusa de uma delas: o sucesso da seguinte não a cobre
  const [carregado, setCarregado] = useState(false);
  const [erro, setErro] = useState<string>();

  const reler = useCallback(async () => {
    try {
      const agora = new Date();
      // separadas: a falha dos lembretes ou dos simulados não esconde o dia, e deixa os da leitura anterior
      const [doHoje, lembretes, dosSimulados] = await Promise.allSettled([commands.hoje(agoraLocal(agora)), commands.pendencias(agoraLocal(agora)), commands.simulados()]);
      if (doHoje.status === 'rejected') throw doHoje.reason;
      const hoje = doHoje.value;
      const pendencias = lembretes.status === 'fulfilled' ? lembretes.value : undefined;
      const simulados = dosSimulados.status === 'fulfilled' ? dosSimulados.value : undefined;
      setLido((antes) => ({ hoje, ...(pendencias ? { pendencias, diaDasPendencias: dataLocal(agora) } : { pendencias: antes.pendencias, diaDasPendencias: antes.diaDasPendencias }), simulados: simulados ?? antes.simulados, dia: dataLocal(agora), agora: agoraLocal(agora) }));
      // a falha do "Ficou de ontem" fica na tela; a consulta se repete na próxima leitura
      let falhaDoFicou: string | undefined;
      try {
        const f = await ficouAoMudarODia(commands, diaConsultado.current, agoraLocal(agora));
        if (f) {
          diaConsultado.current = f.dia;
          setFicou(f.ficou ?? undefined);
        }
      } catch (e) {
        falhaDoFicou = mensagem(e);
      }
      // uma vez por dia aberto, e só depois da pergunta do "Ficou de ontem" daquele dia (D12 do plano 12)
      if (pendencias && diaConsultado.current === dataLocal(agora) && diaAvisado.current !== dataLocal(agora)) {
        diaAvisado.current = dataLocal(agora);
        setDoDia(true);
      }
      // sem nada para hoje não há o que avisar, nem depois: o que a pessoa criar agora ela já sabe
      if (pendencias?.sino.numero === 0) setDoDia(false);
      // cada tarefa arrastada vira um toast, uma vez só; o que não está mais arrastado sai da fila
      const novos = novosArrastos(hoje.arrastadas, vistos.current);
      novos.forEach((n) => vistos.current.add(n.chave));
      setFila((f) => [...arrastosVigentes(f, hoje.arrastadas), ...novos]);
      setCarregado(true);
      const falha = [lembretes, dosSimulados].find((x) => x.status === 'rejected');
      setErro(falhaDoFicou ?? (falha ? mensagem(falha.reason) : undefined));
      return hoje;
    } catch (e) {
      setErro(mensagem(e));
      return undefined;
    }
  }, []);

  useEffect(() => {
    let versao: string | undefined;
    let consultando = false;
    const consultar = async () => {
      if (consultando) return;
      consultando = true;
      try {
        const atual = await commands.versaoDados();
        if (versaoDoAviso.current !== undefined && atual !== versaoDoAviso.current) {
          versaoDoAviso.current = undefined;
          setAviso(undefined);
        }
        const chave = chaveDeLeitura(atual, agoraLocal());
        if (chave !== versao) {
          versao = chave;
          await reler();
        }
      } catch (e) {
        setErro(mensagem(e));
      } finally {
        consultando = false;
      }
    };
    void consultar();
    const id = setInterval(() => void consultar(), 500);
    return () => clearInterval(id);
  }, [reler]);

  const perguntarDeNovo = useCallback(() => {
    diaConsultado.current = undefined;
  }, []);
  /** Roda `f` depois da gravação em curso, mesmo que ela falhe. */
  const naVez = useCallback(<T>(f: () => Promise<T>) => {
    const feito = (emCurso.current ?? Promise.resolve()).then(f);
    const fim: Promise<void> = feito.then(soltar, soltar);
    function soltar() {
      if (emCurso.current === fim) emCurso.current = undefined;
    }
    emCurso.current = fim;
    return feito;
  }, []);

  // a gravação desta conexão não muda `versao_dados`: relê na hora. A falha da gravação
  // sobrevive à releitura (que apaga `erro`) e fica na tela. Na fila: desfaz o que foi pedido antes dele.
  const voltar = useCallback(
    (comando: () => Promise<boolean>) => {
      setAviso(undefined);
      versaoDoAviso.current = undefined;
      return naVez(async () => {
        // o que estava na fila avisou depois do toque: o Desfazer dele já seria de outra gravação
        setAviso((a) => (a?.de === 'falha' ? a : undefined));
        versaoDoAviso.current = undefined;
        perguntarDeNovo(); // Desfazer o "Ficou de ontem" traz a janela de volta
        let falha: string | undefined;
        try {
          await comando();
        } catch (e) {
          falha = `Não deu para desfazer ou refazer: ${mensagem(e)}`;
        }
        await reler();
        if (falha) setErro(falha);
      });
    },
    [reler, perguntarDeNovo, naVez],
  );
  const desfazer = useCallback(() => voltar(commands.desfazer), [voltar]);
  const refazer = useCallback(() => voltar(commands.refazer), [voltar]);

  /** Grava uma marcação, avisa com Desfazer e devolve o dia relido; `oQue` entra na frase da falha. */
  const marcar = useCallback(
    async (oQue: string, gravar: () => Promise<string>) => {
      if (emCurso.current) return undefined; // clique duplo: o `feita` é do render antigo e repetiria o comando
      // o Desfazer de um aviso de antes passaria a desfazer esta gravação
      setAviso(undefined);
      versaoDoAviso.current = undefined;
      return naVez(async () => {
        try {
          const texto = await gravar();
          const versao = await commands.versaoDados();
          // com um lembrete na fila, o Desfazer daqui desfaria o dele
          if (esperando.current === 0) {
            versaoDoAviso.current = versao;
            setAviso({ texto, de: 'dia' });
          }
          return await reler();
        } catch (e) {
          setAviso(undefined);
          await reler();
          const falha = `Não deu para marcar ${oQue}: ${mensagem(e)}`;
          // a releitura do lembrete na fila apagaria o `erro`: a frase vai no aviso dele
          if (esperando.current > 0) recusada.current = falha;
          else setErro(falha);
          return undefined;
        }
      });
    },
    [reler, naVez],
  );
  const alternarTarefa = useCallback(
    async (t: TarefaDeHoje) => {
      const depois = await marcar('a tarefa', () => alternar(commands, lido.dia, t, agoraLocal()));
      if (depois && fechouODia(lido.hoje, depois, t)) setCompleto(lido.dia);
    },
    [lido.dia, lido.hoje, marcar],
  );
  const alternarAtividade = useCallback((a: AtividadeDeHoje) => marcar('a atividade', () => alternarFixa(commands, lido.dia, a, agoraLocal())), [lido.dia, marcar]);
  const fecharAviso = useCallback(() => setAviso(undefined), []);
  const fecharDoDia = useCallback(() => setDoDia(false), []);

  /** Grava num lembrete e relê o Hoje; com `texto`, avisa com Desfazer. A recusa vira aviso, em qualquer
   *  tela, ou vai para `aoRecusar`, para quem a mostra no próprio lugar. `depois` é o resto do app que a
   *  gravação atinge: não segura a próxima marcação, e não pode rejeitar. Com outra gravação em curso,
   *  espera a vez. Devolve se gravou; não rejeita. */
  const gravarLembrete = useCallback(
    (gravar: () => Promise<unknown>, texto: string | undefined, depois: () => Promise<unknown>, aoRecusar?: (codigo: string) => void) => {
      // o Desfazer de um aviso de antes passaria a desfazer esta gravação
      setAviso(undefined);
      versaoDoAviso.current = undefined;
      esperando.current++;
      return naVez(async () => {
        let gravou = false;
        try {
          await gravar();
          gravou = true;
        } catch (e) {
          if (aoRecusar) aoRecusar(mensagem(e));
          else recusada.current = fraseDaFalha(mensagem(e));
        }
        esperando.current--;
        // sem a versão, o aviso só não fecha sozinho quando outra conexão grava
        const versao = gravou && texto ? await commands.versaoDados().catch(() => undefined) : undefined;
        // só a última da fila avisa
        if (esperando.current === 0) {
          const falha = recusada.current;
          recusada.current = undefined;
          versaoDoAviso.current = falha ? undefined : versao;
          setAviso(falha ? { texto: falha, de: 'falha' } : gravou && texto ? { texto, de: 'lembrete' } : undefined);
        }
        if (gravou) void depois();
        await reler();
        return gravou;
      });
    },
    [reler, naVez],
  );

  // o Desfazer do toast do arrasto: prende a tarefa no bloco de origem e desabilita o botão
  const prender = useCallback(
    async (a: AvisoDeArrasto) => {
      setFila((f) => marcarDesfeito(f, a.chave, true));
      try {
        await prenderArrasto(commands, a.arrasto);
      } catch (e) {
        setFila((f) => marcarDesfeito(f, a.chave, false));
        setErro(`Não deu para prender a tarefa: ${mensagem(e)}`);
      }
      await reler();
    },
    [reler],
  );
  const fecharArrasto = useCallback(() => setFila((f) => f.slice(1)), []);
  const fecharCompleto = useCallback(() => setCompleto(undefined), []);
  const fecharFicou = useCallback(() => setFicou(undefined), []);

  return { hoje: lido.hoje, pendencias: lido.pendencias, diaDasPendencias: lido.diaDasPendencias ?? lido.dia, simulados: lido.simulados, dia: lido.dia, agora: lido.agora, carregado, erro, aviso, fecharAviso, doDia, fecharDoDia, gravarLembrete, arrasto: fila[0], prender, fecharArrasto, completo, fecharCompleto, ficou, fecharFicou, alternarTarefa, alternarAtividade, desfazer, refazer, reler, perguntarDeNovo };
}
