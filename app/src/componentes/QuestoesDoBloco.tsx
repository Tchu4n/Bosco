import { Paper, Text } from '@mantine/core';
import { BellIcon, CaretDownIcon, CaretRightIcon } from '@phosphor-icons/react';
import { useState, type ComponentPropsWithoutRef, type FocusEvent, type ReactNode } from 'react';

import type { LinhaDePendencia_Serialize as Linha } from '../bindings';
import type { Pendente } from '../telas/PendenciasContexto';
import { usarLinhaFocada } from '../telas/linha-focada';
import type { DadosListas, DadosQuestoes, DadosRevisoes } from '../telas/tipos';
import a from './adesivo.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { CirculoDeConcluir, ErreiDeNovo } from './LinhaDePendencia';
import { PilulaMateria } from './PilulaMateria';
import c from './QuestoesDoBloco.module.css';
import t from './Tarefa.module.css';

/** O que tinha o foco: em qual lista da tela, e nela uma linha das abertas ou das respondidas, ou um botão do pé. */
type Alvo = { chave: string; id?: string; indice: number; lista?: string };

/** D22 do plano 12 no Hoje: a linha que sai passa o foco à próxima da mesma lista ou, sem ela, a "respondidas hoje";
 *  a que só muda de lugar leva o foco junto. */
function focar({ chave, id, indice, lista }: Alvo, semNada: () => void) {
  const raiz = document.querySelector(`[data-lista-do-hoje="${chave}"]`);
  const linhas = (nome: string) => Array.from(raiz?.querySelectorAll<HTMLElement>(`[data-lista="${nome}"] > li`) ?? []);
  const [abertas, respondidas] = [linhas('abertas'), linhas('respondidas')];
  const dela = (ls: HTMLElement[]) => ls.find((li) => li.dataset.linha === id);
  const botao = raiz?.querySelector<HTMLElement>('[data-respondidas]');
  const daLista = lista === 'abertas' ? (dela(abertas) ?? abertas[indice]) : lista === 'respondidas' ? (dela(respondidas) ?? dela(abertas) ?? respondidas[indice] ?? respondidas.at(-1)) : undefined;
  const alvo = daLista?.querySelector<HTMLElement>('input') ?? botao ?? abertas.at(-1)?.querySelector<HTMLElement>('input');
  if (alvo) alvo.focus();
  else semNada();
}

/** As listas do Hoje que se respondem (questões e revisões) e o que se faz com elas. Mora na tela, e não no bloco:
 *  a lista muda de bloco ao longo do dia, aberta como estava e com o foco. O foco é um só para todas, para não
 *  pular de uma para outra. `semNada` recebe o foco quando não sobra onde pô-lo. */
export function usarListasDoHoje(p: Pendente | undefined, blocos: { revisao: boolean }[], semNada: () => void): { questoes?: DadosQuestoes; revisoes: Map<number, DadosRevisoes> } {
  const noHoje = p?.pendencias?.no_hoje ?? undefined;
  // a lista é de uma matéria ou a do bloco de Revisão: é o que não muda quando ela troca de bloco
  const revisoes = (p?.pendencias?.revisoes ?? []).map((noBloco) => ({
    noBloco,
    chave: blocos[noBloco.bloco]?.revisao ? 'revisao' : String((noBloco.abertas[0] ?? noBloco.respondidas[0]).materia.id),
  }));
  const [abertas, setAbertas] = useState<string[]>([]);
  // sem respondidas o botão some: a próxima volta fechada
  const comRespondidas = [...(noHoje?.respondidas.length ? ['questoes'] : []), ...revisoes.filter((r) => r.noBloco.respondidas.length > 0).map((r) => r.chave)];
  if (abertas.some((x) => !comRespondidas.includes(x))) setAbertas(abertas.filter((x) => comRespondidas.includes(x)));
  const mostradas = JSON.stringify([
    noHoje && [noHoje.bloco, noHoje.mais, noHoje.abertas.map((l) => l.id), noHoje.respondidas.map((l) => [l.id, l.estado])],
    revisoes.map(({ noBloco: r }) => [r.bloco, r.abertas.map((l) => l.assunto), r.respondidas.map((l) => [l.assunto, l.resposta?.resposta])]),
  ]);
  const focada = usarLinhaFocada<Alvo>('[data-lista-do-hoje]', mostradas, (alvo) => focar(alvo, semNada));
  if (!p) return { revisoes: new Map() };
  const lista = (chave: string): DadosListas => ({
    aberto: abertas.includes(chave),
    aoAbrir: () => setAbertas((x) => (x.includes(chave) ? x.filter((y) => y !== chave) : [...x, chave])),
    aoFocar: (e: FocusEvent) => {
      const li = e.target.closest('li');
      const ul = li?.parentElement;
      focada.current = li && ul ? { chave, id: li.dataset.linha, indice: Array.from(ul.children).indexOf(li), lista: ul.dataset.lista } : { chave, indice: 0 };
    },
  });
  return {
    questoes: noHoje && {
      ...lista('questoes'),
      noHoje,
      aoMarcar: (linha, errou) => void p.marcar(linha, errou),
      aoDesmarcar: (linha) => void p.desmarcar(linha),
      aoAbrirPagina: p.abrirPagina,
    },
    revisoes: new Map(
      revisoes.map(({ noBloco, chave }) => [
        noBloco.bloco,
        { ...lista(chave), chave, noBloco, aoResponder: (linha, resposta) => void p.responder(linha, resposta), aoDesmarcar: (linha) => void p.desmarcarRevisao(linha) },
      ]),
    ),
  };
}

type PropsDaLinha = {
  id: number;
  respondida: boolean;
  texto: string;
  detalhe: string;
  /** O nome do círculo para o leitor de tela. */
  rotulo: string;
  materia?: { nome: string; icone: string; cor: string } | null;
  aoAlternar: () => void;
  /** Os botões da linha aberta. */
  children?: ReactNode;
};

/** Uma linha que se responde no bloco: o círculo, o texto com o detalhe embaixo, a matéria e os botões. */
export function LinhaDoHoje({ id, respondida, texto, detalhe, rotulo, materia, aoAlternar, children }: PropsDaLinha) {
  return (
    <Paper component="li" className={[t.tarefa, c.questao, respondida ? undefined : a.adesivo].filter(Boolean).join(' ')} data-estado={respondida ? 'feita' : 'pendente'} data-linha={id}>
      <CirculoDeConcluir feito={respondida} rotulo={rotulo} aoAlternar={aoAlternar} />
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
      {materia && <PilulaMateria nome={materia.nome} icone={materia.icone} cor={materia.cor} />}
      {children}
    </Paper>
  );
}

type PropsDaLista = Omit<ComponentPropsWithoutRef<'div'>, 'onFocus'> &
  DadosListas & {
    abertas: ReactNode[];
    respondidas: ReactNode[];
    /** De quais são as respondidas, para o leitor de tela; só quando o bloco tem as duas listas. */
    deQuais?: string;
    /** O que vai no pé antes das respondidas. */
    noPe?: ReactNode;
  };

/** As abertas, o pé com "N respondidas hoje" e, abertas por ele, as respondidas. `children` é o título. */
export function ListaDoHoje({ abertas, respondidas, aberto, aoAbrir, aoFocar, deQuais, noPe, children, ...raiz }: PropsDaLista) {
  const quantas = respondidas.length === 1 ? '1 respondida hoje' : `${respondidas.length} respondidas hoje`;
  return (
    <div {...raiz} className={c.questoes} role="group" onFocus={aoFocar}>
      {children}
      {abertas.length > 0 && (
        <ul className={c.lista} data-lista="abertas">
          {abertas}
        </ul>
      )}
      {(noPe || respondidas.length > 0) && (
        <div className={c.pe}>
          {noPe}
          {respondidas.length > 0 && (
            <BotaoAdesivo type="button" Icone={aberto ? CaretDownIcon : CaretRightIcon} tamanhoSelo={22} aria-expanded={aberto} aria-label={deQuais && `${quantas}, ${deQuais}`} data-respondidas onClick={aoAbrir}>
              {quantas}
            </BotaoAdesivo>
          )}
        </div>
      )}
      {aberto && (
        <ul className={c.lista} data-lista="respondidas">
          {respondidas}
        </ul>
      )}
    </div>
  );
}

/** As questões dentro do bloco de Revisão: até cinco, o que não coube e as respondidas hoje. Só desenha. */
export function QuestoesDoBloco({ noHoje: { abertas, mais, respondidas }, aoMarcar, aoDesmarcar, aoAbrirPagina, ...lista }: DadosQuestoes & { deQuais?: string }) {
  const linha = (l: Linha, respondida: boolean) => {
    const { texto, referencia } = l.lembrete;
    const resultado = respondida ? (l.estado === 'ErrouDeNovo' ? 'errei de novo' : 'refeita') : '';
    return (
      <LinhaDoHoje
        key={l.id}
        id={l.id}
        respondida={respondida}
        texto={texto}
        // o resultado vem antes: é a referência, comprida, que se corta
        detalhe={[resultado, referencia].filter(Boolean).join(' · ')}
        rotulo={[texto, resultado, l.materia?.nome ?? 'questão'].filter(Boolean).join(', ')}
        materia={l.materia}
        aoAlternar={() => (respondida ? aoDesmarcar(l) : aoMarcar(l, false))}
      >
        {!respondida && <ErreiDeNovo texto={texto} aoErrar={() => aoMarcar(l, true)} />}
      </LinhaDoHoje>
    );
  };
  return (
    <ListaDoHoje
      {...lista}
      data-lista-do-hoje="questoes"
      data-questoes
      aria-label="Questões para refazer"
      abertas={abertas.map((l) => linha(l, false))}
      respondidas={respondidas.map((l) => linha(l, true))}
      noPe={
        mais > 0 &&
        aoAbrirPagina && (
          <BotaoAdesivo type="button" Icone={BellIcon} tamanhoSelo={22} onClick={aoAbrirPagina}>
            {`mais ${mais} em Pendências`}
          </BotaoAdesivo>
        )
      }
    />
  );
}
