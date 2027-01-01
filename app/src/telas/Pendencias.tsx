import { Text, Title } from '@mantine/core';
import { useMergedRef } from '@mantine/hooks';
import { BellIcon, BookmarkSimpleIcon, CalendarBlankIcon, CaretDownIcon, CaretRightIcon, CheckIcon, ClockCounterClockwiseIcon, FunnelIcon, InfoIcon, PencilSimpleIcon, PlusIcon, type Icon } from '@phosphor-icons/react';
import { useContext, useEffect, useRef, useState, type Ref } from 'react';

import { usarAtalhosDeHistorico } from '../atalhos';
import type { CategoriaId, LinhaDePendencia_Serialize as Linha } from '../bindings';
import bloco from '../componentes/Bloco.module.css';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { LinhaDePendencia } from '../componentes/LinhaDePendencia';
import { Selo } from '../componentes/Selo';
import { AjudaDaTela } from '../dicas/AjudaDaTela';
import d from '../dicas/dicas.module.css';
import { Casca, type ItemDoMenu } from './Casca';
import { usarLinhaFocada } from './linha-focada';
import v from './HojeVazio.module.css';
import c from './Pendencias.module.css';
import { AvisoDaTela, PendenciasContexto } from './PendenciasContexto';
import { categoriaDaLinha, iconeDaCategoria, pilulasDePendencias } from './pendencias-do-banco';
import s from './Semana.module.css';

const CARTOES: ['hoje' | 'questoes' | 'esta_semana' | 'longo', string, Icon, string][] = [
  ['hoje', 'Para hoje', BellIcon, 'var(--selo-pendencia)'],
  ['questoes', 'Questões para refazer', BookmarkSimpleIcon, 'var(--selo-noite)'],
  ['esta_semana', 'Esta semana', CalendarBlankIcon, 'var(--selo-calendario)'],
  ['longo', 'Com prazo longo', ClockCounterClockwiseIcon, 'var(--selo-metas)'],
];

const MENU = '[aria-haspopup="menu"]';
const nada = () => undefined;

type Filtro = 'todas' | 'questao' | CategoriaId;
/** Uma linha que tinha o foco, e o lugar dela entre as da tela. */
type Alvo = { id: string; indice: number };

type Props = {
  /** O plano ainda não existe (`hoje` diz `SemPlano`). */
  semPlano: boolean;
  /** "Montar o plano", sem plano: volta ao Hoje vazio, que tem o caminho para o assistente. */
  aoMontarPlano: () => void;
  aoNavegar: (item: ItemDoMenu) => void;
  /** O título, que recebe o foco quando a pessoa chega à página. */
  refDoTitulo?: Ref<HTMLHeadingElement>;
  aoDesfazer: () => void;
  aoRefazer: () => void;
  aviso?: string;
};

/** A página Pendências (docs/design/telas/Pendências*.png). Os cartões, a ordem e as contagens vêm do núcleo. */
export function Pendencias({ semPlano, aoMontarPlano, aoNavegar, refDoTitulo, aoDesfazer, aoRefazer, aviso }: Props) {
  const p = useContext(PendenciasContexto);
  const lidas = semPlano ? undefined : p?.pendencias;
  const categorias = lidas?.categorias ?? [];
  const [filtro, setFiltro] = useState<Filtro>('todas');
  const [verEncerrados, setVerEncerrados] = useState(false);
  usarAtalhosDeHistorico(aoDesfazer, aoRefazer);
  // a categoria escolhida deixou de existir (desfazer da criação dela)
  if (typeof filtro === 'number' && lidas && !categorias.some((x) => x.id === filtro)) setFiltro('todas');

  const passa = (l: Linha) => filtro === 'todas' || (filtro === 'questao' ? l.lembrete.tipo === 'Questao' : categoriaDaLinha(l, categorias)?.id === filtro);
  const cartoes = CARTOES.map(([chave, ...resto]) => [(lidas?.[chave] ?? []).filter(passa), ...resto] as const).filter(([linhas]) => linhas.length > 0);
  const encerrados = (lidas?.encerrados ?? []).filter(passa);
  const vazio = semPlano || (lidas !== undefined && CARTOES.every(([chave]) => lidas[chave].length === 0));

  // O foco (D22 do plano 12): a linha que some o passa à seguinte, senão à anterior, senão ao título.
  const titulo = useRef<HTMLHeadingElement>(null);
  const refs = useMergedRef(titulo, refDoTitulo);
  const lista = useRef<HTMLDivElement>(null);
  const naTela = () => Array.from(lista.current?.querySelectorAll<HTMLElement>('[data-linha]') ?? []);
  const alvoDe = (l: Linha): Alvo => ({ id: String(l.id), indice: naTela().findIndex((li) => li.dataset.linha === String(l.id)) });
  const focar = ({ id, indice }: Alvo, noMenu = false) => {
    const todas = naTela();
    const mesma = todas.find((li) => li.dataset.linha === id);
    const li = mesma ?? todas[indice] ?? todas.at(-1);
    const controle = (noMenu ? mesma?.querySelector<HTMLElement>(MENU) : null) ?? li?.querySelector<HTMLElement>(`input, ${MENU}`);
    (controle ?? titulo.current)?.focus();
  };
  // o que tinha o foco saiu da tela: apagada (o menu dela sai junto), mudada noutro lugar ou o "Errei de novo".
  // Com o cartão: a linha que muda de cartão é outro elemento, e o foco dela cai no `body`
  const mostradas = [...cartoes.flatMap(([linhas, nome]) => linhas.map((l) => `${nome}${l.id}${l.estado}`)), ...(verEncerrados ? encerrados : []).map((l) => `${l.id}${l.estado}`)].join();
  const focada = usarLinhaFocada<Alvo>('[data-linha]', mostradas, focar);
  // a janela aberta daqui fechou: o que a abriu pode ter saído, ou mudado de cartão
  const voltar = useRef<Alvo | 'quadro'>(undefined);
  const janelaAberta = p?.janelaAberta;
  useEffect(() => {
    const alvo = voltar.current;
    if (janelaAberta || !alvo) return;
    voltar.current = undefined;
    // depois do `returnFocus` do Mantine (10 ms)
    const id = setTimeout(() => {
      if (alvo !== 'quadro') return focar(alvo, true);
      const f = document.activeElement;
      if (!f || f === document.body || f.closest('[aria-modal="true"]')) titulo.current?.focus();
    }, 50);
    return () => clearTimeout(id);
  }, [janelaAberta]);

  const filtros: [Filtro, string, Icon, number][] = lidas
    ? [
        ['todas', 'Todas', FunnelIcon, lidas.abertas],
        ['questao', 'Questão', BookmarkSimpleIcon, lidas.questoes_abertas],
        ...categorias.filter((x) => x.abertas > 0 || x.feitas_hoje || x.id === filtro).map((x): [Filtro, string, Icon, number] => [x.id, x.nome, iconeDaCategoria(x.icone), x.abertas]),
      ]
    : [];

  const linha = (l: Linha, encerrada?: boolean) => {
    const feita = l.estado === 'Feita' || l.estado === 'ErrouDeNovo';
    return (
      <LinhaDePendencia
        key={l.id}
        linha={l}
        categorias={categorias}
        hoje={p?.hoje ?? ''}
        aoAlternar={encerrada ? undefined : () => void (feita ? p?.desmarcar(l) : p?.marcar(l, false))}
        aoErrar={l.lembrete.tipo === 'Questao' && l.estado === 'Aberta' ? () => void p?.marcar(l, true) : undefined}
        aoEditar={() => {
          voltar.current = alvoDe(l);
          p?.abrirLembrete?.({ linha: l });
        }}
        aoApagar={() => void p?.apagar(l)}
        aoFocar={(li) => (focada.current = { id: String(l.id), indice: naTela().indexOf(li) })}
      />
    );
  };
  const maisUm = (aoClicar: () => void) => (
    <BotaoAdesivo type="button" tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} onClick={aoClicar}>
      Lembrete
    </BotaoAdesivo>
  );
  const { abrirLembrete, abrirCategorias } = p ?? {};

  return (
    <>
      <Casca
        larga
        ativo="Pendências"
        aoNavegar={aoNavegar}
        pilulas={semPlano ? [['Plano ainda não criado', InfoIcon]] : lidas ? pilulasDePendencias(lidas) : []}
        atalhos={false}
        acoes={!semPlano && abrirLembrete ? maisUm(() => abrirLembrete()) : undefined}
        aoDesfazer={aoDesfazer}
        aoRefazer={aoRefazer}
        aviso={aviso}
      >
        <div className={d.comTitulo}>
          <Title order={1} className={`${s.titulo} foco`} ref={refs} tabIndex={-1}>
            Pendências
          </Title>
          {!semPlano && <AjudaDaTela painel="pendencias" />}
        </div>
        {lidas && (
          <div className={c.barra}>
            <div className={c.filtros} role="group" aria-label="Filtros">
              {filtros.map(([chave, nome, Icone, quantas]) => (
                <BotaoAdesivo
                  key={chave}
                  type="button"
                  Icone={Icone}
                  tamanhoSelo={22}
                  tipo={filtro === chave ? 'ligado' : 'normal'}
                  aria-pressed={filtro === chave}
                  onClick={() => {
                    focada.current = undefined; // trocar o filtro não é a linha sumir
                    setFiltro(chave);
                  }}
                >
                  {`${nome} · ${quantas}`}
                </BotaoAdesivo>
              ))}
            </div>
            {abrirCategorias && (
              <BotaoAdesivo type="button" className={c.categorias} tipo="aceitar" Icone={PencilSimpleIcon} tamanhoSelo={22} onClick={abrirCategorias}>
                Categorias
              </BotaoAdesivo>
            )}
          </div>
        )}
        {vazio && (
          <section className={`${v.cartao} ${c.vazio}`}>
            <div className={v.icone}>
              <BellIcon size={44} />
            </div>
            <Title order={2} className={v.chamada}>
              Nada pendente
            </Title>
            <div className={v.botoes}>
              {semPlano ? (
                <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} onClick={aoMontarPlano}>
                  Montar o plano
                </BotaoAdesivo>
              ) : (
                abrirLembrete &&
                maisUm(() => {
                  voltar.current = 'quadro';
                  abrirLembrete();
                })
              )}
            </div>
          </section>
        )}
        {/* o filtro sem nada não deixa a página em branco */}
        {lidas && !vazio && cartoes.length === 0 && encerrados.length === 0 && <Text className={c.semNada}>{`Nada pendente em ${filtros.find(([chave]) => chave === filtro)?.[1]}`}</Text>}
        <div ref={lista} className={c.cartoes}>
          {cartoes.map(([linhas, nome, Icone, cor]) => (
            <section key={nome} className={bloco.bloco} aria-label={nome}>
              <h2 className={bloco.etiqueta}>
                <Selo Icone={Icone} cor={cor} />
                {nome}
              </h2>
              <ul className={c.lista}>{linhas.map((l) => linha(l))}</ul>
            </section>
          ))}
          {encerrados.length > 0 && (
            <>
              <BotaoAdesivo type="button" className={c.encerradosBotao} Icone={verEncerrados ? CaretDownIcon : CaretRightIcon} tamanhoSelo={22} aria-expanded={verEncerrados} onClick={() => setVerEncerrados((x) => !x)}>
                {`Encerrados · ${encerrados.length}`}
              </BotaoAdesivo>
              {verEncerrados && (
                <section className={`${bloco.bloco} ${c.semEtiqueta}`} aria-label="Encerrados">
                  <ul className={c.lista}>{encerrados.map((l) => linha(l, true))}</ul>
                </section>
              )}
            </>
          )}
        </div>
      </Casca>
      <AvisoDaTela aoFechar={nada} />
    </>
  );
}
