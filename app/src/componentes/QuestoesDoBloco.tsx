import { Paper, Text } from '@mantine/core';
import { BellIcon, CaretDownIcon, CaretRightIcon } from '@phosphor-icons/react';
import { useState, type FocusEvent } from 'react';

import type { LinhaDePendencia_Serialize as Linha } from '../bindings';
import type { Pendente } from '../telas/PendenciasContexto';
import { usarLinhaFocada } from '../telas/linha-focada';
import type { DadosQuestoes } from '../telas/tipos';
import a from './adesivo.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { CirculoDeConcluir, ErreiDeNovo } from './LinhaDePendencia';
import { PilulaMateria } from './PilulaMateria';
import c from './QuestoesDoBloco.module.css';
import t from './Tarefa.module.css';

/** O que tinha o foco: uma linha de uma das duas listas, ou um dos botões do pé. */
type Alvo = { id?: string; indice: number; lista?: string };

/** D22 do plano 12 no Hoje: a questão que sai da lista passa o foco à próxima ou, sem ela, a "respondidas hoje";
 *  a que só muda de lugar leva o foco junto. */
function focar({ id, indice, lista }: Alvo, semNada: () => void) {
  const raiz = document.querySelector('[data-questoes]');
  const linhas = (nome: string) => Array.from(raiz?.querySelectorAll<HTMLElement>(`[data-lista="${nome}"] > li`) ?? []);
  const [abertas, respondidas] = [linhas('abertas'), linhas('respondidas')];
  const dela = (ls: HTMLElement[]) => ls.find((li) => li.dataset.linha === id);
  const botao = raiz?.querySelector<HTMLElement>('[data-respondidas]');
  const daLista = lista === 'abertas' ? (dela(abertas) ?? abertas[indice]) : lista === 'respondidas' ? (dela(respondidas) ?? dela(abertas) ?? respondidas[indice] ?? respondidas.at(-1)) : undefined;
  const alvo = daLista?.querySelector<HTMLElement>('input') ?? botao ?? abertas.at(-1)?.querySelector<HTMLElement>('input');
  if (alvo) alvo.focus();
  else semNada();
}

/** As questões do Hoje e o que se faz com elas. Mora na tela, e não no bloco: a lista muda de bloco ao longo do
 *  dia, aberta como estava e com o foco. `semNada` recebe o foco quando não sobra onde pô-lo. */
export function usarQuestoesDoHoje(p: Pendente | undefined, semNada: () => void): DadosQuestoes | undefined {
  const noHoje = p?.pendencias?.no_hoje ?? undefined;
  const [aberto, setAberto] = useState(false);
  // sem respondidas o botão some: a próxima volta fechada
  if (aberto && !noHoje?.respondidas.length) setAberto(false);
  const mostradas = noHoje ? JSON.stringify([noHoje.bloco, noHoje.mais, noHoje.abertas.map((l) => l.id), noHoje.respondidas.map((l) => [l.id, l.estado])]) : '';
  const focada = usarLinhaFocada<Alvo>('[data-questoes]', mostradas, (alvo) => focar(alvo, semNada));
  if (!p || !noHoje) return undefined;
  return {
    noHoje,
    aberto,
    aoAbrir: () => setAberto((x) => !x),
    aoFocar: (e: FocusEvent) => {
      const li = e.target.closest('li');
      const lista = li?.parentElement;
      focada.current = li && lista ? { id: li.dataset.linha, indice: Array.from(lista.children).indexOf(li), lista: lista.dataset.lista } : { indice: 0 };
    },
    aoMarcar: (linha, errou) => void p.marcar(linha, errou),
    aoDesmarcar: (linha) => void p.desmarcar(linha),
    aoAbrirPagina: p.abrirPagina,
  };
}

/** As questões dentro do bloco de Revisão: até cinco, o que não coube e as respondidas hoje. Só desenha. */
export function QuestoesDoBloco({ noHoje: { abertas, mais, respondidas }, aberto, aoAbrir, aoFocar, aoMarcar, aoDesmarcar, aoAbrirPagina }: DadosQuestoes) {
  const linha = (l: Linha, respondida: boolean) => {
    const { texto, referencia } = l.lembrete;
    const resultado = respondida ? (l.estado === 'ErrouDeNovo' ? 'errei de novo' : 'refeita') : '';
    // o resultado vem antes: é a referência, comprida, que se corta
    const detalhe = [resultado, referencia].filter(Boolean).join(' · ');
    return (
      <Paper component="li" key={l.id} className={[t.tarefa, c.questao, respondida ? undefined : a.adesivo].filter(Boolean).join(' ')} data-estado={respondida ? 'feita' : 'pendente'} data-linha={l.id}>
        <CirculoDeConcluir feito={respondida} rotulo={[texto, resultado, l.materia?.nome ?? 'questão'].filter(Boolean).join(', ')} aoAlternar={() => (respondida ? aoDesmarcar(l) : aoMarcar(l, false))} />
        <div className={t.textos}>
          <Text className={t.titulo} truncate="end" title={texto} data-texto>
            {texto}
          </Text>
          {detalhe && (
            <Text className={t.detalhe} truncate="end" title={detalhe} data-detalhe>
              {detalhe}
            </Text>
          )}
        </div>
        {l.materia && <PilulaMateria nome={l.materia.nome} icone={l.materia.icone} cor={l.materia.cor} />}
        {!respondida && <ErreiDeNovo texto={texto} aoErrar={() => aoMarcar(l, true)} />}
      </Paper>
    );
  };
  return (
    <div className={c.questoes} data-questoes onFocus={aoFocar}>
      {abertas.length > 0 && (
        <ul className={c.lista} data-lista="abertas">
          {abertas.map((l) => linha(l, false))}
        </ul>
      )}
      {((mais > 0 && aoAbrirPagina) || respondidas.length > 0) && (
        <div className={c.pe}>
          {mais > 0 && aoAbrirPagina && (
            <BotaoAdesivo type="button" Icone={BellIcon} tamanhoSelo={22} onClick={aoAbrirPagina}>
              {`mais ${mais} em Pendências`}
            </BotaoAdesivo>
          )}
          {respondidas.length > 0 && (
            <BotaoAdesivo type="button" Icone={aberto ? CaretDownIcon : CaretRightIcon} tamanhoSelo={22} aria-expanded={aberto} data-respondidas onClick={aoAbrir}>
              {respondidas.length === 1 ? '1 respondida hoje' : `${respondidas.length} respondidas hoje`}
            </BotaoAdesivo>
          )}
        </div>
      )}
      {aberto && (
        <ul className={c.lista} data-lista="respondidas">
          {respondidas.map((l) => linha(l, true))}
        </ul>
      )}
    </div>
  );
}
