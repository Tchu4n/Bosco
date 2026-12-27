import { Text, Tooltip } from '@mantine/core';
import { CalendarBlankIcon, CheckIcon, PlusIcon, TimerIcon, WarningIcon, XIcon } from '@phosphor-icons/react';
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, type Ref } from 'react';

import { commands, type Conteudo, type EfeitoNaRotina_Serialize, type MateriaId, type MudancaNaRotina_Deserialize, type Rotina_Serialize } from '../bindings';
import { Palavra } from '../dicas/Palavra';
import c from '../telas/Configuracao.module.css';
import { data } from '../telas/modais/aplicar-a-troca';
import { Recusa } from '../telas/modais/NaFila';
import { fraseDaFalha } from '../telas/frases-da-fila';
import { fraseDaAcao } from '../telas/frases-do-historico';
import { nomeDoDia, valeDesde } from '../telas/frases-da-rotina';
import { recusaDaFila } from '../telas/frases-do-efeito';
import { agoraLocal } from '../telas/hoje-do-banco';
import { pilulaDo } from '../telas/semana-do-banco';
import a from './adesivo.module.css';
import blocoCss from './Bloco.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { EfeitoDaGrade } from './EfeitoDaGrade';
import { MenuDaCelula } from './MenuDaCelula';
import { PilulaMateria } from './PilulaMateria';
import { Selo } from './Selo';

const DIAS = [1, 2, 3, 4, 5, 6, 7];
const SEM_DATA = 'sem-data-para-a-celula';
const DIA_LIVRE = 'dia-livre';
const SEM_DIA = 'Não há mais um dia em que essa mudança valeria.';
/** `reabre`: o menu volta já na confirmação, depois da "Nova matéria". */
type Escolha = { dia: number; bloco: number; conteudo: Conteudo; reabre?: boolean };
const chaveDe = (x: { dia: number; bloco: number }) => `${x.dia}:${x.bloco}`;
const mudancaDe = ({ dia, bloco, conteudo }: Escolha): MudancaNaRotina_Deserialize => ({ Grade: { celulas: [{ dia, bloco }], conteudo } });
const igual = (a: Conteudo | undefined, b: Conteudo) => JSON.stringify(a) === JSON.stringify(b);
const focar = (tabela: HTMLElement | null, chave: string) => tabela?.querySelector<HTMLElement>(`[data-celula="${chave}"]`)?.focus();

type Props = {
  rotina: Rotina_Serialize;
  /** Hoje (AAAA-MM-DD): as datas levam o ano quando não é o deste. */
  hoje: string;
  /** A versão e o minuto da leitura: o efeito é pedido de novo mesmo que a rotina fique igual. */
  versao: string | undefined;
  /** Grava a célula, com o aviso do Desfazer; devolve o código da recusa (ou `lote_vazio`). */
  aoTrocar: (mudanca: MudancaNaRotina_Deserialize, aviso: string) => Promise<string | undefined>;
  /** Abre "Nova matéria"; o id da criada, ou nada se a pessoa desistiu. */
  aoNovaMateria: () => Promise<MateriaId | undefined>;
  /** Abre "Nova atividade fixa" (com o dia e o bloco da célula); resolve quando ela fecha. */
  aoNovaAtividade: (onde?: { dia: number; bloco: number }) => Promise<void>;
  /** Relê tudo e devolve a rotina de agora. */
  aoReler: () => Promise<Rotina_Serialize | undefined>;
  /** A gravação falhou com o menu ou o cartão já fora da tela. */
  aoFalharFora: (frase: string | undefined) => void;
  aoIrParaOHoje: () => void;
  ref?: Ref<HTMLElement>;
};

/** O cartão "Grade semanal": o que cada bloco recebe toda semana e quando o plano termina.
 *  Só desenha; o que abre, o efeito e as datas vêm do núcleo. */
export function CartaoGrade({ rotina, hoje, versao, aoTrocar, aoNovaMateria, aoNovaAtividade, aoReler, aoFalharFora, aoIrParaOHoje, ref }: Props) {
  const tabela = useRef<HTMLTableElement>(null);
  const [aberta, setAberta] = useState<string>(); // a célula com o menu
  // fica depois de fechar: o menu não volta às opções enquanto some
  const [escolha, setEscolha] = useState<Escolha>();
  const [naJanela, setNaJanela] = useState<string>(); // a célula cujo menu abriu uma janela
  // o efeito vale para a escolha e os dados que o pediram. Pelo conteúdo: sem fila, a tela relê sem parar
  const dados = JSON.stringify([versao, hoje, rotina]);
  const [lido, setLido] = useState<{ de: Escolha; dados: string; efeito?: EfeitoNaRotina_Serialize; erro?: string }>();
  const [gravando, setGravando] = useState(false);
  const travado = useRef(false); // vale já no segundo Enter, antes de o botão redesenhar
  const doMenu = useRef<string>(undefined); // a célula com o menu à vista; nada, se o cartão saiu da tela
  const aberturas = useRef(0); // quantas vezes a pessoa abriu uma célula
  const [recusa, setRecusa] = useState<string>();
  const [recado, setRecado] = useState<string>(); // o que o cartão diz quando o menu fecha sozinho
  const [perdida, setPerdida] = useState<{ chave: string }>(); // a célula que deixou de abrir com o menu
  const id = useId();

  const existe = (k: Conteudo) => typeof k !== 'object' || k.Materia === undefined || rotina.materias.some((x) => x.id === k.Materia);
  if (aberta && rotina.celulas.some((x) => chaveDe(x) === aberta && !x.abre)) {
    // o dia passou ou veio a reta final: o menu fecha e não volta sozinho
    setAberta(undefined);
    setEscolha(undefined);
    setPerdida({ chave: aberta });
  } else if (escolha && aberta === chaveDe(escolha) && !gravando && !existe(escolha.conteudo)) {
    setAberta(undefined);
    setRecado(fraseDaFalha('materia_inexistente'));
  }
  useEffect(() => {
    if (perdida) focar(tabela.current, perdida.chave);
  }, [perdida]);
  useLayoutEffect(() => {
    doMenu.current = aberta;
    return () => void (doMenu.current = undefined);
  }, [aberta]);

  /** O núcleo diz que não há o que mudar: fecha, relê e só avisa se a célula não ficou como a pessoa quer. */
  const semMudanca = useCallback(
    async ({ dia, bloco, conteudo }: Escolha) => {
      const antes = aberturas.current;
      setAberta(undefined);
      const nova = await aoReler();
      // aberta outra célula na espera, o recado desta já não interessa
      if (aberturas.current === antes && !igual(nova?.celulas.find((x) => x.dia === dia && x.bloco === bloco)?.conteudo, conteudo)) setRecado(SEM_DIA);
    },
    [aoReler],
  );

  useEffect(() => {
    // gravando, a releitura já traz a célula trocada; o que já foi lido destes dados não se pede de novo
    if (!escolha || aberta !== chaveDe(escolha) || gravando || (lido?.de === escolha && lido.dados === dados)) return;
    let atual = true;
    commands.efeitoNaRotina(mudancaDe(escolha), agoraLocal()).then(
      (efeito) => {
        if (!atual) return;
        setRecusa(undefined);
        setLido({ de: escolha, dados, efeito });
      },
      (e: unknown) => {
        if (!atual) return;
        if (String(e) === 'lote_vazio') return void semMudanca(escolha);
        setRecusa(undefined); // o erro de agora não fica atrás da recusa antiga
        setLido({ de: escolha, dados, erro: String(e) });
      },
    );
    return () => void (atual = false);
  }, [escolha, aberta, dados, gravando, lido, semMudanca]);

  // o menu encolhe ao virar confirmação: o segundo clique de um duplo na opção cairia fora dele ou num botão
  const trocouDeTela = escolha !== undefined && !escolha.reabre && aberta === chaveDe(escolha);
  useLayoutEffect(() => {
    if (!trocouDeTela) return;
    const parar = () => {
      clearTimeout(prazo);
      window.removeEventListener('mousedown', engolir, true);
      window.removeEventListener('click', engolir, true);
    };
    const engolir = (e: MouseEvent) => {
      if (e.detail < 2) return parar(); // um clique novo: o duplo já passou
      e.preventDefault();
      e.stopPropagation();
      if (e.type === 'click') parar();
    };
    const prazo = setTimeout(parar, 500);
    window.addEventListener('mousedown', engolir, true);
    window.addEventListener('click', engolir, true);
    return parar;
  }, [trocouDeTela]);

  const abrir = (chave: string) => {
    if (gravando) return;
    aberturas.current++;
    setRecado(undefined);
    aoFalharFora(undefined); // o aviso do alto era da troca anterior
    setRecusa(undefined);
    setEscolha(undefined);
    setAberta(chave);
  };
  const fechar = () => {
    if (!gravando) setAberta(undefined);
  };

  async function novaMateria(dia: number, bloco: number) {
    const chave = chaveDe({ dia, bloco });
    setAberta(undefined);
    setNaJanela(chave);
    const id = await aoNovaMateria();
    setNaJanela(undefined);
    requestAnimationFrame(() => {
      // o "+" sumiu com o menu: o foco vai para a célula antes de ele reabrir, para o Popover devolvê-lo ali
      focar(tabela.current, chave);
      if (id === undefined) return;
      setEscolha({ dia, bloco, conteudo: { Materia: id }, reabre: true });
      setAberta(chave);
    });
  }

  async function novaAtividade(dia: number, bloco: number) {
    const chave = chaveDe({ dia, bloco });
    setAberta(undefined);
    setNaJanela(chave);
    await aoNovaAtividade({ dia, bloco });
    setNaJanela(undefined);
    requestAnimationFrame(() => focar(tabela.current, chave)); // o item do menu sumiu com ele
  }

  /** A pílula do conteúdo; `—` no bloco livre. */
  const desenho = (conteudo: Conteudo) => {
    const { nome, icone, cor } = pilulaDo(conteudo, rotina.materias);
    if (conteudo === 'Livre') return <span className={c.blocoLivre}>—</span>;
    const fixa = typeof conteudo === 'object' && conteudo.AtividadeFixa !== undefined;
    return (
      // o nome inteiro no hover (DESIGN)
      <span className={c.pilulaDaGrade} title={nome}>
        {typeof conteudo === 'object' && !fixa ? (
          <PilulaMateria nome={nome} icone={icone} cor={cor} />
        ) : (
          <span className={c.marca} data-tipo={fixa ? 'fixa' : conteudo}>
            {fixa && <TimerIcon size={16} />}
            <span>{nome}</span>
          </span>
        )}
      </span>
    );
  };

  function confirmacao({ dia, bloco, conteudo, reabre }: Escolha, atual: Conteudo, cabeca: string) {
    if (!existe(conteudo)) return <></>; // fechando: nunca "Química → " vazio
    const para = pilulaDo(conteudo, rotina.materias).nome;
    // dados novos, o efeito velho some (gravando, fica: a releitura é a da própria troca)
    const lida = lido?.de === escolha && (gravando || lido?.dados === dados) ? lido : undefined;
    const efeito = lida?.efeito;
    const aberto = aberta === chaveDe({ dia, bloco });
    // a recusa que o app conhece pede ação fora daqui; a falha do banco deixa tentar de novo
    const pode = aberto && efeito !== undefined && !gravando && (recusa === undefined || recusaDaFila(recusa, '') === '');
    const descricao = `${id}troca ${id}vale`;
    const codigo = recusa ?? lida?.erro;
    async function trocar() {
      if (!pode || travado.current) return;
      travado.current = true;
      setGravando(true);
      setRecusa(undefined);
      const materia = typeof conteudo === 'object' && conteudo.Materia !== undefined ? para : null;
      const aviso = fraseDaAcao({ MudouRotina: { dia, bloco: rotina.blocos[bloco] ?? null, conteudo, materia } }, hoje);
      const falha = await aoTrocar(mudancaDe({ dia, bloco, conteudo }), aviso);
      travado.current = false;
      setGravando(false);
      // o menu já não está (a célula deixou de abrir, ou o cartão saiu): a falha vai para o aviso da página
      if (doMenu.current !== chaveDe({ dia, bloco })) return falha === undefined || falha === 'lote_vazio' ? undefined : aoFalharFora(fraseDaFalha(falha));
      if (falha === 'lote_vazio') return semMudanca({ dia, bloco, conteudo });
      if (falha !== undefined) return setRecusa(falha);
      setAberta(undefined);
    }
    return (
      <div className={c.confirmacao}>
        <Text className={c.troca} id={`${id}troca`}>
          {cabeca}: {pilulaDo(atual, rotina.materias).nome} → {para}
        </Text>
        {efeito?.desde && (
          <Text className={c.dica} id={`${id}vale`}>
            {valeDesde(efeito.desde, hoje)}
          </Text>
        )}
        <EfeitoDaGrade efeito={efeito} hoje={hoje} naoTerminam={rotina.fim.nao_terminam.length > 0} />
        {codigo !== undefined && <Recusa codigo={codigo} falha={recusa === undefined ? 'Não deu para calcular o efeito.' : fraseDaFalha(codigo)} aoIrParaOHoje={aoIrParaOHoje} />}
        <div className={c.botoes}>
          {/* no lugar das opções, o foco é do `autoFocus`; reaberto, do `data-autofocus` do Popover, que
              anota antes para onde devolvê-lo (com `autoFocus`, anotaria o próprio "Cancelar") */}
          <BotaoAdesivo type="button" tipo="cancelar" Icone={XIcon} autoFocus={!reabre} data-autofocus aria-describedby={descricao} aria-disabled={gravando || undefined} data-disabled={gravando || undefined} onClick={fechar}>
            Cancelar
          </BotaoAdesivo>
          {/* só com o efeito à vista; desligado sem `disabled`, para o foco (e o Esc) não sair do menu */}
          <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} aria-describedby={descricao} aria-disabled={!pode || undefined} data-disabled={!pode || undefined} onClick={() => void trocar()}>
            Trocar
          </BotaoAdesivo>
        </div>
      </div>
    );
  }

  const { fim } = rotina;
  const passa = fim.dias > 0;
  const quanto = fim.dias === 0 ? 'no último dia' : `${Math.abs(fim.dias)} ${Math.abs(fim.dias) === 1 ? 'dia' : 'dias'} ${passa ? 'depois' : 'antes'}`;
  const dataDoFim = (iso: string, vermelha: boolean) => (
    <strong data-vermelha={vermelha || undefined}>
      {vermelha && <WarningIcon size={14} weight="bold" aria-hidden />}
      {data(iso, hoje)}
    </strong>
  );
  // uma linha por situação: quem precisa de atenção vem primeiro
  const comData = rotina.materias.filter((x) => !x.sem_assuntos && x.termina);
  const situacoes = [
    { rotulo: 'Não terminam: faltam blocos na grade', quais: rotina.materias.filter((x) => !x.sem_assuntos && !x.termina) },
    { rotulo: 'Terminam depois', quais: comData.filter((x) => x.passa) },
    { rotulo: 'Terminam a tempo', quais: comData.filter((x) => !x.passa) },
    { rotulo: 'Sem assuntos', quais: rotina.materias.filter((x) => x.sem_assuntos) },
  ].filter((s) => s.quais.length > 0);

  return (
    <section className={`${blocoCss.bloco} ${c.cartao} ${c.cartaoDaGrade} foco`} aria-labelledby="titulo-grade" ref={ref} tabIndex={-1}>
      <h2 className={blocoCss.etiqueta} id="titulo-grade">
        <Selo Icone={CalendarBlankIcon} cor="var(--selo-calendario)" />
        <Palavra id="grade">Grade semanal</Palavra>
      </h2>
      <div className={c.topoDaGrade}>
        {rotina.nada_abre && (
          <Text className={c.dica} id={`${id}topo`}>
            Não há mais dias de conteúdo: a grade não muda mais.
          </Text>
        )}
        <BotaoAdesivo type="button" tipo="aceitar" Icone={PlusIcon} tamanhoSelo={22} aria-disabled={rotina.nada_abre || undefined} data-disabled={rotina.nada_abre || undefined} aria-describedby={rotina.nada_abre ? `${id}topo` : undefined} onClick={() => !rotina.nada_abre && void aoNovaAtividade()}>
          Atividade fixa
        </BotaoAdesivo>
      </div>
      <div className={c.dica} role="status">
        {recado}
      </div>
      <table className={c.tabela} aria-labelledby="titulo-grade" ref={tabela}>
        <colgroup>
          <col className={c.colunaDosBlocos} />
          {DIAS.map((dia) => (
            <col key={dia} />
          ))}
        </colgroup>
        <thead>
          <tr>
            <td />
            {DIAS.map((dia) => (
              <th key={dia} scope="col" aria-label={nomeDoDia(dia)}>
                {nomeDoDia(dia).slice(0, 3)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rotina.blocos.map((nomeDoBloco, bloco) => (
            <tr key={bloco}>
              <th scope="row" title={nomeDoBloco}>
                <span className={c.corte}>{nomeDoBloco}</span>
              </th>
              {DIAS.map((dia) => {
                const x = rotina.celulas.find((y) => y.dia === dia && y.bloco === bloco);
                if (!x) return <td key={dia} />;
                const chave = chaveDe(x);
                const rotulo = `${nomeDoDia(dia)}, ${nomeDoBloco}: ${pilulaDo(x.conteudo, rotina.materias).nome}`;
                const cabeca = `${nomeDoDia(dia)} · ${nomeDoBloco}`;
                return (
                  <td key={dia}>
                    {x.abre ? (
                      <MenuDaCelula
                        dia={String(dia)}
                        celula={{ bloco, conteudo: x.conteudo, tarefas: [] }}
                        bloco={nomeDoBloco}
                        materias={rotina.materias}
                        atividades={rotina.atividades}
                        aberto={aberta === chave}
                        editando={naJanela === chave}
                        aoAbrir={() => abrir(chave)}
                        aoFechar={fechar}
                        aoEscolher={(conteudo) => {
                          // o que a célula já tem só fecha
                          if (igual(x.conteudo, conteudo)) return setAberta(undefined);
                          setEscolha({ dia, bloco, conteudo });
                        }}
                        aoNovaMateria={() => void novaMateria(dia, bloco)}
                        aoNovaAtividade={() => void novaAtividade(dia, bloco)}
                        grade={{
                          cabeca,
                          rotulo,
                          classe: `${c.celulaDaGrade} ${a.adesivo} ${a.rente} ${a.vazado}`,
                          confirmacao: escolha && chaveDe(escolha) === chave ? confirmacao(escolha, x.conteudo, cabeca) : undefined,
                        }}
                      >
                        {desenho(x.conteudo)}
                      </MenuDaCelula>
                    ) : (
                      <Tooltip label={x.de_estudo ? 'Não há mais dias de conteúdo para este bloco.' : 'Dia livre'} events={{ hover: true, focus: true, touch: false }}>
                        <button type="button" className={`${c.celulaDaGrade} foco`} data-celula={chave} aria-label={rotulo} aria-disabled aria-describedby={x.de_estudo ? SEM_DATA : DIA_LIVRE}>
                          {desenho(x.conteudo)}
                        </button>
                      </Tooltip>
                    )}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
      {/* escondidos, mas descrevem as células que não abrem com a dica fechada */}
      <span id={DIA_LIVRE} hidden>
        Dia livre
      </span>
      <span id={SEM_DATA} hidden>
        Não há mais dias de conteúdo para este bloco.
      </span>
      <div className={c.quando} role="group" aria-label="Quando termina">
        <dl>
          <div>
            <dt>Assuntos até</dt>
            <dd>
              <strong>{data(fim.ultimo_dia, hoje)}</strong>, {fim.evento === 'RetaFinal' ? 'véspera da reta final' : 'data limite'}
            </dd>
          </div>
          {/* com matéria que não termina, não há data do plano */}
          {fim.nao_terminam.length === 0 && fim.termina && (
            <div>
              <dt>
                <Palavra id="ritmo">No ritmo atual</Palavra>, termina em
              </dt>
              <dd>
                {dataDoFim(fim.termina, passa)}, {quanto}
              </dd>
            </div>
          )}
          {situacoes.map(({ rotulo, quais }) => (
            <div key={rotulo}>
              <dt>{rotulo}</dt>
              <dd>
                <ul>
                  {quais.map((x) => (
                    <li key={x.id}>
                      {x.nome}
                      {x.termina && !x.sem_assuntos && <> {dataDoFim(x.termina, x.passa)}</>}
                    </li>
                  ))}
                </ul>
              </dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}
