// A tela Hoje lida do banco: o dia vem do comando `hoje`, relido quando `versao_dados` muda
// (outra conexão, como a IA pelo bosco-mcp, gravou). Nada é calculado aqui além do formato.
import { BookOpenIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useState } from 'react';

import { commands, type Hoje } from '../bindings';
import type { DadosHoje, Materia, Periodo } from './tipos';

// shortcut: o período (manhã, tarde, noite) vem da posição do bloco e a cor e o ícone da matéria
// são neutros aqui; o redesenho da tela com os dados do núcleo é da Tarefa 9 do Plano 2.
const PERIODOS: Periodo[] = ['manha', 'tarde', 'noite'];
const materia = (nome: string): Materia => ({ nome, cor: 'var(--ligado)', corTexto: 'var(--texto-primario)', Icone: BookOpenIcon });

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

/** O dia do núcleo no formato da tela. */
export function dadosDoDia(hoje: Hoje, data: string): DadosHoje {
  return {
    naoLidas: 0,
    data: titulo(data),
    blocos: hoje.blocos.slice(0, PERIODOS.length).map((bloco, i) => ({
      periodo: PERIODOS[i],
      nome: bloco.nome,
      agora: false,
      revisoes: [],
      tarefas: bloco.tarefas.map((t) => ({
        titulo: t.blocos > 1 ? `${t.nome} (parte ${t.parte} de ${t.blocos})` : t.nome,
        detalhe: '',
        materia: materia(t.materia),
        duracao: '',
        estado: t.feita ? 'feita' : 'pendente',
      })),
    })),
  };
}

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** O dia de agora, sempre atual: consulta `versao_dados` a cada 500 ms (o único efeito). */
export function usarHoje() {
  const [hoje, setHoje] = useState<Hoje>({ situacao: 'SemPlano', blocos: [] });
  const [carregado, setCarregado] = useState(false);
  const [erro, setErro] = useState<string>();

  const reler = useCallback(async () => {
    try {
      setHoje(await commands.hoje(agoraLocal()));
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
        const agora = await commands.versaoDados();
        if (agora !== versao) {
          versao = agora;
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

  return { hoje, carregado, erro, desfazer, refazer, reler };
}
