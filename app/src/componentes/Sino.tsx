import { Indicator, Popover, Text } from '@mantine/core';
import { BellIcon, BookmarkSimpleIcon, CaretRightIcon, PlusIcon } from '@phosphor-icons/react';
import { useContext, useEffect, useRef, useState } from 'react';

import type { LinhaDePendencia_Serialize as Linha } from '../bindings';
import { chaveDaLinha, detalhesDaLinha, fraseDoSino, iconeDaLinha, linhasDoPainel, questoesParaRefazer } from '../telas/pendencias-do-banco';
import { PendenciasContexto, type Pendente } from '../telas/PendenciasContexto';
import a from './adesivo.module.css';
import bloco from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { BotaoRedondo } from './BotaoRedondo';
import { CirculoDeConcluir } from './LinhaDePendencia';
import { Selo } from './Selo';
import c from './Sino.module.css';

/** O sino do alto da tela: o número do que é para hoje e o painel. Sem provedor (os exemplos), fica quieto. */
export function Sino() {
  const p = useContext(PendenciasContexto);
  const botao = useRef<HTMLButtonElement>(null);
  const painel = useRef<HTMLDivElement>(null);
  const { numero, lembretes, questoes } = p?.pendencias?.sino ?? { numero: 0, lembretes: 0, questoes: 0 };
  // sem leitura não há o que afirmar
  const rotulo = p && !p.pendencias ? 'Notificações' : `Notificações: ${fraseDoSino({ lembretes, questoes })}`;

  // à mão, e não pelo `returnFocus`: quem abriu pode ter sido o "Ver" de um aviso que já saiu. No clique
  // fora, espera o foco ir para onde a pessoa clicou, e só o traz se ele se perdeu
  const fechar = () => {
    p?.fechar();
    p?.fecharDoDia(); // o dia pode ter virado com o painel aberto: ele já mostrou o que o aviso diria
    window.setTimeout(() => {
      const foco = document.activeElement;
      if (!foco || foco === document.body || painel.current?.contains(foco)) botao.current?.focus();
    });
  };

  const redondo = <BotaoRedondo ref={botao} rotulo={rotulo} Icone={BellIcon} cor="var(--selo-pendencia)" tamanho={28} icone={16} aoClicar={p && (p.aberto ? fechar : p.abrir)} />;
  return (
    <Indicator label={numero} disabled={numero === 0} size={14} offset={3} color="var(--alerta-cor)" className={c.sino} data-quieto={numero === 0 || undefined} classNames={{ indicator: c.contador }}>
      {p ? (
        <Popover opened={p.aberto} onChange={(o) => !o && fechar()} position="bottom-end" offset={{ mainAxis: 24, crossAxis: 11 }} width={400} trapFocus>
          <Popover.Target>{redondo}</Popover.Target>
          <Popover.Dropdown ref={painel} className={c.painel}>
            <Painel p={p} aoSair={() => botao.current?.focus()} />
          </Popover.Dropdown>
        </Popover>
      ) : (
        redondo
      )}
    </Indicator>
  );
}

/** O miolo do painel. Só existe com ele aberto: o que se concluiu ali se esquece ao fechar (D18). */
function Painel({ p, aoSair }: { p: Pendente; aoSair: () => void }) {
  const { pendencias, hoje, fechar, fecharDoDia, abrirLembrete, abrirPagina } = p;
  const [concluidas, setConcluidas] = useState<Linha[]>([]);
  const titulo = useRef<HTMLHeadingElement>(null);
  const lista = useRef<HTMLUListElement>(null);
  const focada = useRef(-1);
  const gravando = useRef(new Set<string>()); // as linhas à espera da gravação
  const linhas = linhasDoPainel(pendencias?.hoje ?? [], concluidas);
  const questoes = pendencias?.sino.questoes ?? 0;

  // a linha focada saiu (mudou noutro lugar): a seguinte, senão a anterior, senão o título (D22)
  const chaves = linhas.map(chaveDaLinha).join();
  useEffect(() => {
    if (focada.current < 0 || document.activeElement !== document.body) return;
    const caixas = lista.current?.querySelectorAll('input') ?? [];
    (caixas[focada.current] ?? caixas[caixas.length - 1] ?? titulo.current)?.focus();
  }, [chaves]);

  const alternar = async (l: Linha) => {
    const chave = chaveDaLinha(l);
    if (gravando.current.has(chave)) return; // a segunda seria recusada, e tiraria a linha do painel
    gravando.current.add(chave);
    const esquecer = () => setConcluidas((cs) => cs.filter((x) => chaveDaLinha(x) !== chave));
    if (l.estado === 'Feita') {
      if (await p.desmarcar(l)) esquecer();
    } else {
      // antes de gravar: a releitura já a traz riscada, e ela não pode sumir no meio
      setConcluidas((cs) => [...cs, l]);
      if (!(await p.marcar(l, false))) esquecer();
    }
    gravando.current.delete(chave);
  };
  /** O foco volta antes ao sino: é para lá que a janela o devolve ao fechar (D22). */
  const sairPara = (abrir: () => void) => () => {
    aoSair();
    fechar();
    fecharDoDia();
    abrir();
  };
  const refazer = (
    <>
      <Selo Icone={BookmarkSimpleIcon} cor="var(--fundo-superficie)" tamanho={28} />
      <span className={c.refazerTexto}>{questoesParaRefazer(questoes)}</span>
    </>
  );

  return (
    <>
      {/* o foco vai para o título, e não para a primeira caixa: o Espaço dela concluiria sem querer */}
      <h2 ref={titulo} className={[bloco.etiqueta, c.titulo].join(' ')} tabIndex={-1} data-autofocus>
        <Selo Icone={BellIcon} cor="var(--selo-pendencia)" />
        Notificações
      </h2>
      {linhas.length === 0 && questoes === 0 && <Text className={c.vazio}>{pendencias ? 'Nada para hoje' : 'Não deu para ler os lembretes'}</Text>}
      {linhas.length > 0 && (
        <ul ref={lista} className={c.lista}>
          {linhas.map((l, i) => {
            const detalhes = detalhesDaLinha(l, pendencias?.categorias ?? [], hoje);
            const Icone = iconeDaLinha(l, pendencias?.categorias ?? []);
            return (
              <li key={chaveDaLinha(l)} className={c.linha} data-estado={l.estado}>
                <CirculoDeConcluir feito={l.estado === 'Feita'} rotulo={`${l.lembrete.texto}, ${detalhes}`} aoAlternar={() => void alternar(l)} aoFocar={() => (focada.current = i)} />
                <div className={c.textos}>
                  <Text className={c.texto}>{l.lembrete.texto}</Text>
                  <Text className={c.detalhes} title={detalhes}>
                    <Icone size={14} aria-hidden /> {detalhes}
                  </Text>
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {questoes > 0 &&
        (abrirPagina ? (
          <button type="button" className={[a.adesivo, c.refazer].join(' ')} onClick={sairPara(abrirPagina)}>
            {refazer}
            <CaretRightIcon size={16} aria-hidden />
          </button>
        ) : (
          <div className={c.refazer}>{refazer}</div>
        ))}
      {pendencias?.tem_plano && (abrirLembrete || abrirPagina) && (
        <div className={c.acoes}>
          {abrirLembrete && (
            <BotaoAdesivo tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} onClick={sairPara(abrirLembrete)}>
              Lembrete
            </BotaoAdesivo>
          )}
          {abrirPagina && (
            <BotaoAdesivo Icone={CaretRightIcon} tamanhoSelo={22} onClick={sairPara(abrirPagina)}>
              Pendências
            </BotaoAdesivo>
          )}
        </div>
      )}
    </>
  );
}
