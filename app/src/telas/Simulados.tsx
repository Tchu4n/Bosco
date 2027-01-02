import { Menu, Title } from '@mantine/core';
import { useMergedRef } from '@mantine/hooks';
import {
  CaretDownIcon,
  CaretRightIcon,
  CheckCircleIcon,
  CheckIcon,
  DotsThreeVerticalIcon,
  ExamIcon,
  InfoIcon,
  LightningIcon,
  PencilSimpleIcon,
  PlusIcon,
  TimerIcon,
  TrashIcon,
  type Icon,
} from '@phosphor-icons/react';
import { useContext, useEffect, useRef, useState, type ReactNode, type Ref } from 'react';

import { usarAtalhosDeHistorico } from '../atalhos';
import { commands, type CategoriaLida_Serialize as Categoria, type LinhaDeSimulado_Serialize as Linha, type Placar, type RegistroLido_Serialize as Registro, type ResultadoDaLista, type Simulados_Serialize } from '../bindings';
import a from '../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { BotaoRedondo } from '../componentes/BotaoRedondo';
import { GraficoDeAcertos } from '../componentes/GraficoDeAcertos';
import { coresDaMateria } from '../componentes/materia';
import { AjudaDaTela } from '../dicas/AjudaDaTela';
import d from '../dicas/dicas.module.css';
import { Casca, type ItemDoMenu } from './Casca';
import menu from './Configuracao.module.css';
import { diaComMes } from './frases-da-fila';
import { agoraLocal } from './hoje-do-banco';
import v from './HojeVazio.module.css';
import { usarLinhaFocada } from './linha-focada';
import { umaVez } from './modais/aplicar-a-troca';
import { CategoriaDeSimulado } from './modais/CategoriaDeSimulado';
import { RegistrarSimulado, type Gravar } from './modais/RegistrarSimulado';
import { pilulaDaSemana } from './pendencias-do-banco';
import p from './Pendencias.module.css';
import { AvisoDaTela, PendenciasContexto } from './PendenciasContexto';
import s from './Semana.module.css';
import c from './Simulados.module.css';
import { nomeDaLinha, textoDoTempo } from './simulados-do-banco';

const RESULTADOS: Record<ResultadoDaLista, [string, Icon, string]> = {
  DentroDoTempo: ['Dentro do tempo', CheckCircleIcon, 'var(--semaforo-verde)'],
  PassouDoTempo: ['Acertou, passou do tempo', TimerIcon, 'var(--semaforo-amarelo)'],
  Rapida: ['Rápida, abaixo de 60%', LightningIcon, 'var(--semaforo-vermelho)'],
};

const nada = () => undefined;
const fracao = (x: Placar | null) => (x ? `${x.certas}/${x.questoes}` : '—');
const tempo = (minutos: number | null | undefined) => (minutos ? textoDoTempo(minutos) : '—');
const idsDe = (l: Linha) => l.registros.map((r) => r.id);
// o que focar, por ordem: a linha de um registro, ou o menu dele na linha aberta
const linhaDe = (id: number) => `[data-linha~="${id}"] [aria-expanded]`;
const menuDe = (id: number) => `[data-registro="${id}"] [aria-haspopup="menu"]`;

type Janela = { qual?: 'registrar' | 'categoria'; vez: number; registro?: Registro; categoria?: Categoria };

type Props = {
  /** `undefined` até a primeira leitura dar certo. */
  lidos?: Simulados_Serialize;
  /** Grava pela fila dos lembretes: o aviso com Desfazer, o clique duplo e a releitura são dela. */
  gravar: Gravar;
  /** Pedida já com a janela de registrar (o botão do Hoje). */
  registrar?: boolean;
  semPlano: boolean;
  aoMontarPlano: () => void;
  aoNavegar: (item: ItemDoMenu) => void;
  /** O título, que recebe o foco quando a pessoa chega à página. */
  refDoTitulo?: Ref<HTMLHeadingElement>;
  aoDesfazer: () => void;
  aoRefazer: () => void;
  aviso?: string;
};

/** A página Simulados (docs/specs/2027-01-01-simulados-design.md). Só desenha o que o núcleo devolve. */
export function Simulados({ lidos, gravar, registrar, semPlano, aoMontarPlano, aoNavegar, refDoTitulo, aoDesfazer, aoRefazer, aviso }: Props) {
  const contexto = useContext(PendenciasContexto);
  const hoje = contexto?.hoje ?? '';
  const categorias = semPlano ? [] : (lidos?.categorias ?? []);
  usarAtalhosDeHistorico(aoDesfazer, aoRefazer);

  const [escolhida, setEscolhida] = useState<number>();
  // a categoria escolhida deixou de existir (desfazer da criação dela)
  if (escolhida !== undefined && lidos && !categorias.some((x) => x.id === escolhida)) setEscolhida(undefined);
  const categoria = categorias.find((x) => x.id === escolhida) ?? categorias[0];
  const linhas = categoria?.linhas ?? [];

  const [janela, setJanela] = useState<Janela>({ vez: 0 });
  const abrirJanela = (qual: NonNullable<Janela['qual']>, inicial?: Pick<Janela, 'registro' | 'categoria'>) => {
    contexto?.fecharAviso(); // o Desfazer dele agiria por baixo da janela
    setJanela((j) => ({ qual, vez: j.vez + 1, ...inicial }));
  };
  // Num efeito, e não no estado inicial: o App põe o foco no título antes de a janela abrir, e é para
  // ele que ela o devolve. Sem categoria não há o que registrar: só a página, com o quadro.
  useEffect(() => {
    if (registrar && categorias.length > 0) abrirJanela('registrar');
  }, []);

  const [uma] = useState(() => umaVez((f: () => Promise<void>) => f()));

  // pelos números dos registros: a linha se refaz quando um muda ou sai, e continua aberta
  const [abertos, setAbertos] = useState<ReadonlySet<number>>(new Set());
  const estaAberta = (l: Linha) => l.registros.some((r) => abertos.has(r.id));
  const alternar = (l: Linha) => {
    // só os que existem agora: o apagado que um Desfazer devolve não reabre a linha
    const todas = categorias.flatMap((x) => x.linhas);
    setAbertos(new Set(todas.filter((x) => (x === l ? !estaAberta(x) : estaAberta(x))).flatMap(idsDe)));
  };

  // o que tinha o foco saiu da tela: o registro seguinte, senão a linha seguinte, senão o título
  const titulo = useRef<HTMLHeadingElement>(null);
  const refs = useMergedRef(titulo, refDoTitulo);
  const lista = useRef<HTMLDivElement>(null);
  const focar = (alvos: string[]) => (alvos.map((x) => lista.current?.querySelector<HTMLElement>(x)).find(Boolean) ?? titulo.current)?.focus();
  // sem o abrir e fechar: é a pessoa quem faz, e o foco fica onde ela o deixou
  const mostradas = `${categoria?.id} ${linhas.map((l) => idsDe(l).join(' ')).join()}`;
  const focada = usarLinhaFocada<string[]>('[data-linha], [data-registro]', mostradas, focar);
  const abrirCategoria = (id: number) => {
    focada.current = undefined; // trocar de categoria não é a linha sumir
    setEscolhida(id);
  };
  const seguintes = (i: number) => (linhas[i + 1] ? idsDe(linhas[i + 1]).map(linhaDe) : []);
  // Quem abriu a janela pode ter saído da tela (o botão do quadro, a linha que se refez): se, depois de
  // ela sair, o foco caiu no vazio, vai para a linha de antes ou o título. Num efeito, para rodar com ela
  // já fora; e a lista pode chegar depois disso: `focada` cuida.
  const fecharJanela = () => {
    focada.current ??= [];
    setJanela((j) => ({ ...j, qual: undefined }));
  };
  const [saidas, setSaidas] = useState(0);
  const janelaSaiu = () => setSaidas((n) => n + 1);
  useEffect(() => {
    if (saidas === 0) return;
    // o Mantine devolve o foco 10 ms depois de fechar, e sem animação a janela sai antes disso
    const espera = setTimeout(() => document.activeElement === document.body && focar(focada.current ?? []), 30);
    return () => clearTimeout(espera);
  }, [saidas]);

  const registrarSimulado = (
    <BotaoAdesivo type="button" tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} onClick={() => abrirJanela('registrar')}>
      Registrar simulado
    </BotaoAdesivo>
  );
  const novaCategoria = (
    <BotaoAdesivo type="button" tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} onClick={() => abrirJanela('categoria')}>
      Nova categoria
    </BotaoAdesivo>
  );
  const quadro = (chamada: string, botoes: ReactNode) => (
    <section className={`${v.cartao} ${p.vazio}`}>
      <div className={v.icone}>
        <ExamIcon size={44} />
      </div>
      <Title order={2} className={v.chamada}>
        {chamada}
      </Title>
      <div className={v.botoes}>{botoes}</div>
    </section>
  );

  const tabela = ({ categoria: { nome, formato } }: Categoria) => {
    const areas = formato.Areas;
    const comResultado = !!formato.Inteira?.meta;
    const colunas = areas ? areas.length + 3 : comResultado ? 6 : 5;
    const acertosDe = ({ simulado }: Registro) =>
      simulado.acertos.length === 0
        ? 'Só marcada como feita'
        : simulado.acertos.map((x) => [areas?.find((area) => area.id === x.area)?.nome, `${x.certas}/${x.questoes}`].filter(Boolean).join(' ')).join(' · ');
    return (
      <section className={c.cartao} aria-label={nome}>
        {/* para quem usa o teclado: as setas rolam a tabela */}
        <div className={`${c.rolagem} foco`} data-rolagem tabIndex={0} role="group" aria-label={`Tabela de ${nome}`}>
          <table className={c.tabela}>
            <thead>
              <tr>
                <th scope="col" className={c.prova}>
                  Prova
                </th>
                <th scope="col">Data</th>
                {areas ? (
                  <>
                    {areas.map((area) => {
                      const cores = coresDaMateria(area.cor);
                      return (
                        <th scope="col" key={area.id}>
                          <span className={c.area} style={{ background: cores.fundo, color: cores.texto }}>
                            {area.nome}
                          </span>
                        </th>
                      );
                    })}
                    <th scope="col">Total</th>
                  </>
                ) : (
                  <>
                    <th scope="col">Acertos</th>
                    <th scope="col">Acerto</th>
                    <th scope="col">Tempo</th>
                    {comResultado && <th scope="col">Resultado</th>}
                  </>
                )}
              </tr>
            </thead>
            {linhas.map((l, i) => {
              const aberta = estaAberta(l);
              const inteiro = nomeDaLinha(l.prova, l.vez);
              const resultado = l.resultado && RESULTADOS[l.resultado];
              const Seta = aberta ? CaretDownIcon : CaretRightIcon;
              return (
                <tbody key={l.registros[0].id}>
                  <tr className={c.linha} data-linha={idsDe(l).join(' ')} onClick={() => alternar(l)} onFocus={() => (focada.current = [...idsDe(l).map(linhaDe), ...seguintes(i)])}>
                    <th scope="row" className={c.prova}>
                      {/* o clique dele, também o do Enter e o do Espaço, chega à linha */}
                      <button type="button" className={`${a.adesivo} ${a.liso} ${c.abrir} foco`} aria-expanded={aberta} aria-label={inteiro}>
                        <Seta size={14} aria-hidden />
                        <span className={c.rotulo}>
                          <span className={c.nome} data-nome title={l.prova}>
                            {l.prova}
                          </span>
                          {l.vez > 1 && <span className={c.vez}>{inteiro.slice(l.prova.length)}</span>}
                        </span>
                      </button>
                    </th>
                    <td>{diaComMes(l.data, hoje)}</td>
                    {areas ? (
                      <>
                        {areas.map((area, n) => (
                          <td key={area.id}>{fracao(l.areas[n])}</td>
                        ))}
                        <td>{fracao(l.total)}</td>
                      </>
                    ) : (
                      <>
                        <td>{fracao(l.total)}</td>
                        <td>{l.total ? `${l.total.por_cento}%` : '—'}</td>
                        {/* na prova inteira a linha é um registro só */}
                        <td>{tempo(l.registros[0].simulado.minutos)}</td>
                        {comResultado && (
                          <td data-resultado={l.resultado ?? undefined}>
                            {resultado ? <Resultado texto={resultado[0]} Icone={resultado[1]} cor={resultado[2]} /> : '—'}
                          </td>
                        )}
                      </>
                    )}
                  </tr>
                  {aberta && (
                    <tr>
                      <td colSpan={colunas} className={c.detalhe}>
                        <div className={c.dentro}>
                          <p className={c.inteiro} data-inteiro>
                            {inteiro}
                          </p>
                          <ul className={c.registros}>
                            {l.registros.map((r, n) => {
                              const data = diaComMes(r.simulado.data, hoje);
                              return (
                                <li
                                  key={r.id}
                                  className={c.registro}
                                  data-registro={r.id}
                                  onFocus={() => (focada.current = [menuDe(r.id), linhaDe(r.id), ...idsDe(l).slice(n + 1).map(menuDe), ...seguintes(i)])}
                                >
                                  <span>{data}</span>
                                  <span className={c.acertos}>{acertosDe(r)}</span>
                                  <span>{r.simulado.minutos ? textoDoTempo(r.simulado.minutos) : ''}</span>
                                  <MenuDoRegistro
                                    rotulo={`Opções de ${l.prova}, ${data}`}
                                    aoEditar={() => abrirJanela('registrar', { registro: r })}
                                    aoApagar={() => void gravar(() => commands.apagarSimulado(r.id, agoraLocal()), `Apagado: ${l.prova}`)}
                                  />
                                </li>
                              );
                            })}
                          </ul>
                        </div>
                      </td>
                    </tr>
                  )}
                </tbody>
              );
            })}
          </table>
        </div>
      </section>
    );
  };

  const semana = contexto?.pendencias?.semana;

  return (
    <>
      <Casca
        larga
        ativo="Simulados"
        aoNavegar={aoNavegar}
        pilulas={semPlano ? [['Plano ainda não criado', InfoIcon]] : pilulaDaSemana(semana)}
        atalhos={false}
        acoes={categoria ? registrarSimulado : undefined}
        aoDesfazer={aoDesfazer}
        aoRefazer={aoRefazer}
        aviso={aviso}
      >
        <div className={d.comTitulo}>
          <Title order={1} className={`${s.titulo} foco`} ref={refs} tabIndex={-1}>
            Simulados
          </Title>
          {!semPlano && <AjudaDaTela painel="simulados" />}
        </div>
        {categoria && (
          <div className={p.barra}>
            <div className={p.filtros} role="group" aria-label="Categorias">
              {categorias.map((x) => (
                <BotaoAdesivo
                  key={x.id}
                  type="button"
                  Icone={x.categoria.formato.Inteira?.meta ? TimerIcon : ExamIcon}
                  tamanhoSelo={22}
                  tipo={x === categoria ? 'ligado' : 'normal'}
                  aria-pressed={x === categoria}
                  onClick={() => abrirCategoria(x.id)}
                >
                  {x.categoria.nome}
                </BotaoAdesivo>
              ))}
              {novaCategoria}
            </div>
            <BotaoRedondo rotulo={`Editar a categoria ${categoria.categoria.nome}`} Icone={PencilSimpleIcon} aoClicar={() => abrirJanela('categoria', { categoria })} />
          </div>
        )}
        <div ref={lista}>
          {semPlano
            ? quadro(
                'Nenhum simulado registrado',
                <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} onClick={aoMontarPlano}>
                  Montar o plano
                </BotaoAdesivo>,
              )
            : lidos &&
              !categoria &&
              quadro(
                'Nenhuma categoria de simulado',
                <>
                  <BotaoAdesivo
                    type="button"
                    tipo="aceitar"
                    Icone={CheckIcon}
                    onClick={() =>
                      // o segundo clique seria recusado, e a recusa cobriria o aviso
                      void uma(async () => {
                        // o quadro sai, e o botão com ele
                        if (await gravar(() => commands.usarCategoriasDoEnem(), 'Categorias do ENEM criadas')) titulo.current?.focus();
                      })
                    }
                  >
                    Usar as do ENEM
                  </BotaoAdesivo>
                  {novaCategoria}
                </>,
              )}
          {categoria && (linhas.length === 0 ? quadro('Nenhum simulado registrado', registrarSimulado) : tabela(categoria))}
          {categoria && <GraficoDeAcertos key={categoria.id} categoria={categoria} />}
        </div>
      </Casca>
      <AvisoDaTela aoFechar={nada} segura={janela.qual !== undefined} />
      <RegistrarSimulado aberto={janela.qual === 'registrar'} vez={janela.vez} inicial={janela.registro} categoria={categoria?.id} categorias={categorias} hoje={hoje} aoFechar={fecharJanela} aoSair={janelaSaiu} gravar={gravar} aoRegistrar={abrirCategoria} />
      <CategoriaDeSimulado
        aberto={janela.qual === 'categoria'}
        vez={janela.vez}
        inicial={janela.categoria}
        categorias={categorias}
        aoFechar={fecharJanela}
        aoSair={janelaSaiu}
        gravar={gravar}
        aoSalvar={abrirCategoria}
      />
    </>
  );
}

function Resultado({ texto, Icone, cor }: { texto: string; Icone: Icon; cor: string }) {
  return (
    <span className={c.resultado} style={{ background: cor }}>
      <Icone size={14} aria-hidden />
      {texto}
    </span>
  );
}

function MenuDoRegistro({ rotulo, aoEditar, aoApagar }: { rotulo: string; aoEditar: () => void; aoApagar: () => void }) {
  const [aberto, setAberto] = useState(false);
  return (
    <Menu opened={aberto} onChange={setAberto} position="bottom-end" classNames={{ dropdown: menu.menu, item: menu.menuItem }}>
      <Menu.Target>
        <BotaoRedondo rotulo={rotulo} Icone={DotsThreeVerticalIcon} tamanho={28} icone={18} aoClicar={() => setAberto((x) => !x)} />
      </Menu.Target>
      <Menu.Dropdown>
        <Menu.Item leftSection={<PencilSimpleIcon size={16} />} onClick={aoEditar}>
          Editar
        </Menu.Item>
        <Menu.Item leftSection={<TrashIcon size={16} />} onClick={aoApagar}>
          Apagar
        </Menu.Item>
      </Menu.Dropdown>
    </Menu>
  );
}
