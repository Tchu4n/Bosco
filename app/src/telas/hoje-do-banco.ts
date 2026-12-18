// A tela Hoje lida do banco: o dia vem do comando `hoje`, relido quando `versao_dados` muda
// (outra conexão, como a IA pelo bosco-mcp, gravou). Nada é calculado aqui além do formato.
import { BookOpenIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useState } from 'react';

import { commands, type TarefaDoDia } from '../bindings';
import type { DadosHoje, Materia, Periodo } from './tipos';

// shortcut: nomes dos 3 blocos e cor e ícone neutros da matéria fixos aqui, até o Bloco e a
// Matéria terem nome, horário, ícone e cor no modelo (Plano 2); tarefa de bloco 3 ou mais não aparece.
const BLOCOS: [Periodo, string][] = [
  ['manha', 'Manhã'],
  ['tarde', 'Tarde'],
  ['noite', 'Noite'],
];
const materia = (nome: string): Materia => ({ nome, cor: 'var(--ligado)', corTexto: 'var(--texto-primario)', Icone: BookOpenIcon });

/** A data local de hoje no formato do comando (AAAA-MM-DD). */
export function dataLocal(agora = new Date()): string {
  const dois = (n: number) => String(n).padStart(2, '0');
  return `${agora.getFullYear()}-${dois(agora.getMonth() + 1)}-${dois(agora.getDate())}`;
}

/** "Segunda, 11 de janeiro", a partir de AAAA-MM-DD. */
function titulo(data: string): string {
  const [ano, mes, dia] = data.split('-').map(Number);
  const d = new Date(ano, mes - 1, dia);
  const semana = d.toLocaleDateString('pt-BR', { weekday: 'long' }).replace('-feira', '');
  return `${semana.charAt(0).toUpperCase()}${semana.slice(1)}, ${d.toLocaleDateString('pt-BR', { day: 'numeric', month: 'long' })}`;
}

/** O dia do núcleo no formato da tela. */
export function dadosDoDia(tarefas: TarefaDoDia[], data: string): DadosHoje {
  return {
    naoLidas: 0,
    data: titulo(data),
    blocos: BLOCOS.map(([periodo, nome], bloco) => ({
      periodo,
      nome,
      agora: false,
      revisoes: [],
      tarefas: tarefas
        .filter((t) => t.bloco === bloco)
        .map((t) => ({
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

/** O dia de `data`, sempre atual: consulta `versao_dados` a cada 500 ms (o único efeito). */
export function usarHoje(data: string) {
  const [tarefas, setTarefas] = useState<TarefaDoDia[]>([]);
  const [erro, setErro] = useState<string>();

  const reler = useCallback(async () => {
    try {
      setTarefas(await commands.hoje(data));
      setErro(undefined);
    } catch (e) {
      setErro(mensagem(e));
    }
  }, [data]);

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

  return { tarefas, erro, desfazer, refazer };
}
