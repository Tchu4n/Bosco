// A tela Hoje lida do banco: o dia vem do comando `hoje`, relido quando `versao_dados` muda
// (outra conexão, como a IA pelo bosco-mcp, gravou). Nada é calculado aqui além do formato.
import { useCallback, useEffect, useRef, useState } from 'react';

import { commands, type Hoje, type Situacao, type TarefaDeHoje } from '../bindings';
import { coresDaMateria, iconeDaMateria } from '../componentes/materia';
import { tiposDeAssunto } from './modais/formulario';
import type { DadosHoje, Periodo } from './tipos';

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
function titulo(data: string): string {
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
};

// shortcut: o selo (sol, pôr do sol, lua) usa cortes fixos 12h e 18h; trocar quando o plano tiver blocos de horário incomum.
// O período (o selo do bloco) vem da hora em que o bloco começa; o nome é o que a pessoa deu.
const periodo = (inicio: string): Periodo => (Number(inicio.slice(0, 2)) < 12 ? 'manha' : Number(inicio.slice(0, 2)) < 18 ? 'tarde' : 'noite');
const hora = (t: string) => t.slice(0, 5);

type Acoes = { alternar: (t: TarefaDeHoje) => void; adicionar?: (materia: { id: number; nome: string }) => void };

/** O dia do núcleo no formato da tela; `data` é o dia (AAAA-MM-DD) em que ele foi lido. */
export function dadosDoDia(hoje: Hoje, data: string, acoes?: Acoes): DadosHoje {
  return {
    naoLidas: 0,
    data: titulo(data),
    frase:
      hoje.situacao === 'AntesDoInicio' && hoje.inicio_do_plano
        ? `Seu plano começa ${titulo(hoje.inicio_do_plano).replace(/^./, (c) => c.toLowerCase())}.`
        : FRASES[hoje.situacao],
    blocos: hoje.blocos.map((bloco) => ({
      periodo: periodo(bloco.inicio),
      nome: bloco.nome,
      agora: bloco.agora,
      revisoes: [],
      rodape: { horario: `${hora(bloco.inicio)}–${hora(bloco.fim)}` },
      semAssuntos: bloco.sem_assuntos,
      aoAdicionarAssuntos: acoes?.adicionar,
      tarefas: bloco.tarefas.map((t) => {
        const cores = coresDaMateria(t.materia_cor);
        return {
          titulo: t.blocos > 1 ? `${t.nome} (parte ${t.parte} de ${t.blocos})` : t.nome,
          detalhe: tiposDeAssunto.find((x) => x.valor === t.tipo)?.rotulo ?? '',
          materia: { nome: t.materia, cor: cores.fundo, corTexto: cores.texto, Icone: iconeDaMateria(t.materia_icone) },
          duracao: '',
          estado: t.estado === 'Atual' ? 'atual' : t.estado === 'Feita' ? 'feita' : t.estado === 'Atrasada' ? 'atrasada' : 'pendente',
          chave: `${t.bloco}-${t.assunto}-${t.parte}`,
          aoAlternar: acoes && (() => acoes.alternar(t)),
        };
      }),
    })),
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

/** Relê quando os dados mudam (`versao_dados`) ou o minuto vira (o bloco de agora, a meia-noite). */
export const chaveDeLeitura = (versao: string, agora: string) => `${versao}|${agora.slice(0, 16)}`;

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** O dia de agora, sempre atual: consulta `versao_dados` a cada 500 ms (o único efeito). */
export function usarHoje() {
  // o dia (`dia`) é o da mesma leitura que trouxe os blocos: título e blocos nunca discordam.
  const [lido, setLido] = useState<{ hoje: Hoje; dia: string }>({ hoje: { situacao: 'SemPlano', blocos: [], inicio_do_plano: null, arrastadas: [], dia_completo: false }, dia: dataLocal() });
  const [aviso, setAviso] = useState<{ texto: string }>();
  // a `versao_dados` logo depois da nossa gravação; se mudar, outra conexão gravou e o aviso perde o sentido
  const versaoDoAviso = useRef<string | undefined>(undefined);
  const ocupado = useRef(false);
  const [carregado, setCarregado] = useState(false);
  const [erro, setErro] = useState<string>();

  const reler = useCallback(async () => {
    try {
      const agora = new Date();
      setLido({ hoje: await commands.hoje(agoraLocal(agora)), dia: dataLocal(agora) });
      setCarregado(true);
      setErro(undefined);
    } catch (e) {
      setErro(mensagem(e));
    }
  }, []);

  useEffect(() => {
    let versao: string | undefined;
    let ocupado = false;
    const consultar = async () => {
      if (ocupado) return;
      ocupado = true;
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
        ocupado = false;
      }
    };
    void consultar();
    const id = setInterval(() => void consultar(), 500);
    return () => clearInterval(id);
  }, [reler]);

  // a gravação desta conexão não muda `versao_dados`: relê na hora. A falha da gravação
  // sobrevive à releitura (que apaga `erro`) e fica na tela.
  const voltar = useCallback(
    async (comando: () => Promise<boolean>) => {
      setAviso(undefined);
      versaoDoAviso.current = undefined;
      let falha: string | undefined;
      try {
        await comando();
      } catch (e) {
        falha = `Não deu para desfazer ou refazer: ${mensagem(e)}`;
      }
      await reler();
      if (falha) setErro(falha);
    },
    [reler],
  );
  const desfazer = useCallback(() => voltar(commands.desfazer), [voltar]);
  const refazer = useCallback(() => voltar(commands.refazer), [voltar]);

  const alternarTarefa = useCallback(
    async (t: TarefaDeHoje) => {
      if (ocupado.current) return; // clique duplo: `t.feita` é do render antigo e repetiria o comando
      ocupado.current = true;
      try {
        const texto = await alternar(commands, lido.dia, t, agoraLocal());
        versaoDoAviso.current = await commands.versaoDados();
        setAviso({ texto });
      } catch (e) {
        setAviso(undefined);
        await reler();
        setErro(`Não deu para marcar a tarefa: ${mensagem(e)}`);
        return;
      } finally {
        ocupado.current = false;
      }
      await reler();
    },
    [lido.dia, reler],
  );
  const fecharAviso = useCallback(() => setAviso(undefined), []);

  return { hoje: lido.hoje, dia: lido.dia, carregado, erro, aviso, fecharAviso, alternarTarefa, desfazer, refazer, reler };
}
