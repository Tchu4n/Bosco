import { useElementSize } from '@mantine/hooks';
import { ChartLineUpIcon } from '@phosphor-icons/react';
import { useState, type KeyboardEvent, type PointerEvent } from 'react';

import type { CategoriaLida_Serialize as Categoria } from '../bindings';
import b from './Bloco.module.css';
import g from './GraficoDeAcertos.module.css';
import { coresDaMateria } from './materia';
import { afastarRotulos, nomeDoPonto, textoDoPonto } from './rotulos-do-grafico';
import { Selo } from './Selo';

const ALTURA = 240; // de 0 a 100%
const TOPO = 12;
const ESQUERDA = 44; // os números do eixo Y
const EMBAIXO = 52; // o nome de cada prova
const ROTULO = 18;

/** Série e ponto, pela posição nas listas. */
type Onde = [serie: number, ponto: number];

/** A evolução de uma categoria (docs/specs/2027-01-01-simulados-design.md). As porcentagens e a posição vêm do núcleo. */
export function GraficoDeAcertos({ categoria }: { categoria: Categoria }) {
  const { ref, width } = useElementSize();
  // a área e a prova do ponto: um Desfazer ou a IA mudam a posição dele
  const [ativo, setAtivo] = useState<string>(); // onde o Tab entra
  const [sobre, setSobre] = useState<string>();
  const [focado, setFocado] = useState<string>();

  const areas = categoria.categoria.formato.Areas;
  const series = categoria.evolucao.map((s) => {
    const area = areas?.find((x) => x.id === s.area);
    // a prova inteira é dado geral: a cor dos gráficos, e não a de uma matéria
    return { ...s, nome: area?.nome ?? 'Acertos', cor: area ? coresDaMateria(area.cor).fundo : 'var(--grafico-serie)' };
  });
  if (series.length === 0) return null;

  const pontos = series.flatMap((s) => s.pontos);
  const colunas = Math.max(...pontos.map((p) => p.posicao)) + 1;
  const calha = areas ? 220 : 130; // os nomes no fim das linhas
  const largura = Math.max(width - ESQUERDA - calha, 0);
  const coluna = largura / colunas;
  const x = (posicao: number) => ESQUERDA + coluna * (posicao + 0.5);
  const y = (porCento: number) => TOPO + ALTURA * (1 - porCento / 100);
  const fins = series.map((s) => s.pontos[s.pontos.length - 1]);
  const alturas = afastarRotulos(
    fins.map((p) => y(p.placar.por_cento) - TOPO),
    ROTULO,
    ALTURA,
  ).map((a) => a + TOPO);

  const chave = (s: number, p: number) => `${series[s].area}|${nomeDoPonto(series[s].pontos[p])}`;
  const lugares = series.flatMap((s, i) => s.pontos.map((_, j): Onde => [i, j]));
  const lugar = (qual: string | undefined) => lugares.find(([s, p]) => chave(s, p) === qual);
  const ponto = (qual: string | undefined) => {
    const onde = lugar(qual);
    return onde && series[onde[0]].pontos[onde[1]];
  };
  // um ponto que saiu (Desfazer, gravação da IA) não leva junto a entrada do Tab
  const [serieDoTab, pontoDoTab] = lugar(ativo) ?? [0, 0];
  if (focado !== undefined && !lugar(focado)) setFocado(undefined); // o foco saiu com ele, sem `blur`

  const dito = ponto(sobre) ?? ponto(focado);
  // com o mouse, os que estão um em cima do outro só podem ser ditos juntos; no teclado, só o focado
  const frases = series.flatMap((s) =>
    s.pontos.filter((p) => (ponto(sobre) ? p.posicao === dito?.posicao && p.placar.por_cento === dito.placar.por_cento : p === dito)).map((p) => textoDoPonto(p, s.nome)),
  );

  /** O ponto mais perto do mouse: o alvo de cada um tem 32 de diâmetro, mesmo com vizinhos juntos. */
  const aoMover = (e: PointerEvent<SVGSVGElement>) => {
    const caixa = e.currentTarget.getBoundingClientRect();
    let perto: string | undefined;
    let menor = 16;
    series.forEach((s, i) =>
      s.pontos.forEach((p, j) => {
        const longe = Math.hypot(e.clientX - caixa.left - x(p.posicao), e.clientY - caixa.top - y(p.placar.por_cento));
        if (longe < menor) [perto, menor] = [chave(i, j), longe];
      }),
    );
    setSobre(perto);
  };

  // esquerda e direita andam na linha; cima e baixo trocam de linha, na prova mais perto
  const aoTeclar = (e: KeyboardEvent<SVGSVGElement>) => {
    if (e.key === 'Escape') {
      setSobre(undefined);
      setFocado(undefined);
      return;
    }
    const passo = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] }[e.key];
    if (!passo) return;
    e.preventDefault(); // a página não rola
    const [s, p] = [serieDoTab, pontoDoTab]; // o focado é sempre a entrada do Tab
    let destino: Onde = [s, p + passo[1]];
    if (passo[0] !== 0) {
      const outra = series[s + passo[0]];
      if (!outra) return;
      const posicao = series[s].pontos[p].posicao;
      const longe = outra.pontos.map((x) => Math.abs(x.posicao - posicao));
      destino = [s + passo[0], longe.indexOf(Math.min(...longe))];
    }
    e.currentTarget.querySelector<SVGElement>(`[data-ponto="${destino[0]}-${destino[1]}"]`)?.focus();
  };

  const titulo = areas ? 'Acertos por área' : 'Acertos';
  const idDoTitulo = 'titulo-acertos';

  return (
    <section className={`${b.bloco} ${g.cartao}`} aria-labelledby={idDoTitulo}>
      <h2 className={`${b.etiqueta} ${g.titulo}`} id={idDoTitulo}>
        <Selo Icone={ChartLineUpIcon} cor="var(--selo-metas)" />
        {titulo}
      </h2>
      <div ref={ref} className={g.area}>
        {width > 0 && (
          <svg
            className={g.grafico}
            width={width}
            height={TOPO + ALTURA + EMBAIXO}
            role="group"
            aria-label={`${titulo}, em porcentagem. As setas andam pelos pontos.`}
            onPointerMove={aoMover}
            onPointerLeave={() => setSobre(undefined)}
            onKeyDown={aoTeclar}
          >
            <g aria-hidden>
              {[0, 25, 50, 75, 100].map((v) => (
                <g key={v}>
                  <line className={v === 0 ? g.eixo : g.grade} data-grade={v} x1={ESQUERDA} x2={ESQUERDA + largura} y1={y(v)} y2={y(v)} />
                  <text className={g.numero} data-eixo-y x={ESQUERDA - 8} y={y(v) + 4}>
                    {v}%
                  </text>
                </g>
              ))}
              <line className={g.eixo} x1={ESQUERDA} x2={ESQUERDA} y1={TOPO} y2={TOPO + ALTURA} />
            </g>
            {Array.from({ length: colunas }, (_, posicao) => {
              const prova = pontos.find((p) => p.posicao === posicao);
              return (
                prova && (
                  <foreignObject key={posicao} x={x(posicao) - coluna / 2} y={TOPO + ALTURA + 6} width={coluna} height={EMBAIXO - 6}>
                    <div className={g.prova} data-eixo-x title={prova.prova}>
                      <span>{prova.prova}</span>
                      {prova.vez > 1 && <b>{prova.vez}ª vez</b>}
                    </div>
                  </foreignObject>
                )
              );
            })}
            {/* as guias até o nome ficam por baixo das linhas, para não passar por dado */}
            {fins.map((p, i) => (
              <path key={series[i].area ?? 0} className={g.guia} d={`M${x(p.posicao)} ${y(p.placar.por_cento)}L${ESQUERDA + largura} ${alturas[i]}H${ESQUERDA + largura + 10}`} />
            ))}
            {series.map((s, i) => {
              const traco = s.pontos.map((p, j) => `${j === 0 ? 'M' : 'L'}${x(p.posicao)} ${y(p.placar.por_cento)}`).join('');
              return (
                <g key={s.area ?? 0} data-serie={s.area ?? 0}>
                  {s.pontos.length > 1 && (
                    <>
                      <path className={g.contorno} d={traco} />
                      <path className={g.traco} data-traco d={traco} style={{ stroke: s.cor }} />
                    </>
                  )}
                  {s.pontos.map((p, j) => (
                    <g
                      key={nomeDoPonto(p)}
                      className={g.ponto}
                      data-ponto={`${i}-${j}`}
                      role="img"
                      aria-label={textoDoPonto(p, s.nome)}
                      tabIndex={i === serieDoTab && j === pontoDoTab ? 0 : -1}
                      onFocus={() => {
                        setAtivo(chave(i, j));
                        setFocado(chave(i, j));
                      }}
                      onBlur={() => setFocado(undefined)}
                    >
                      <circle className={g.anel} cx={x(p.posicao)} cy={y(p.placar.por_cento)} r={11} />
                      <circle className={g.marca} data-marca cx={x(p.posicao)} cy={y(p.placar.por_cento)} r={dito === p ? 7 : 5} style={{ fill: s.cor }} />
                    </g>
                  ))}
                </g>
              );
            })}
            {series.map((s, i) => (
              <foreignObject key={s.area ?? 0} x={ESQUERDA + largura + 10} y={alturas[i] - ROTULO / 2} width={calha - 10} height={ROTULO}>
                <div className={g.rotulo} data-rotulo title={s.nome}>
                  <i style={{ background: s.cor }} />
                  <span>{s.nome}</span>
                  <b>{fins[i].placar.por_cento}%</b>
                </div>
              </foreignObject>
            ))}
          </svg>
        )}
        {dito && (
          <div
            className={g.dica}
            data-dica
            aria-hidden
            // ao lado do ponto, para o lado com mais espaço; na altura, desliza para dentro na proporção do lugar dele
            style={{
              left: x(dito.posicao),
              top: y(dito.placar.por_cento),
              transform: `translate(${x(dito.posicao) < width / 2 ? '14px' : 'calc(-100% - 14px)'}, ${(-100 * y(dito.placar.por_cento)) / (TOPO + ALTURA + EMBAIXO)}%)`,
            }}
          >
            {frases.map((f) => (
              <p key={f}>{f}</p>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
