import { BookOpenIcon, ExamIcon, SparkleIcon, WarningIcon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import type { Fase_Serialize, Previa_Serialize, Rascunho_Serialize } from '../../bindings';
import { coresDaMateria } from '../../componentes/materia';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import c from './Previa.module.css';
import { diasEntre, mesDoRotulo, rotuloCurto, tituloDoDia } from './formato-data';
import { horas, idDaMateria, lista, rotuloDias } from './itens-do-resumo';
import { frasesDoFim } from './textos';

const INICIAIS = ['S', 'T', 'Q', 'Q', 'S', 'S', 'D'];

function Secao({ titulo, destaque, children }: { titulo?: string; destaque: boolean; children: ReactNode }) {
  return (
    <section className={c.secao} data-destaque={destaque || undefined}>
      {titulo && <div className={c.titulo}>{titulo}</div>}
      {children}
    </section>
  );
}

/** A saudação pela hora do dia: o núcleo escreve sempre "Bom dia" (a hora é da tela). */
const saudar = (saudacao: string, hora: number) => saudacao.replace(/^Bom dia/, hora < 12 ? 'Bom dia' : hora < 18 ? 'Boa tarde' : 'Boa noite');

/** Os rótulos dos meses sob a faixa: um por mês, na posição do dia 1 (o primeiro, no começo). */
function marcasDosMeses(inicio: string, limite: string): { rotulo: string; esquerda: number }[] {
  const total = diasEntre(inicio, limite);
  const [a, m] = inicio.split('-').map(Number);
  const rotulo = (mes: number) => mesDoRotulo(mes).replace(/^./, (x) => x.toUpperCase());
  const marcas = [{ rotulo: rotulo(m), esquerda: 0 }];
  for (let k = 1; k < 40; k++) {
    const mes = ((m - 1 + k) % 12) + 1;
    const ano = a + Math.floor((m - 1 + k) / 12);
    const dia1 = `${ano}-${String(mes).padStart(2, '0')}-01`;
    const dias = diasEntre(inicio, dia1);
    if (dias > total) break;
    marcas.push({ rotulo: rotulo(mes), esquerda: (dias / total) * 100 });
  }
  return marcas;
}

function Faixa({ fases, r }: { fases: Fase_Serialize[]; r: Rascunho_Serialize }) {
  if (!r.limite) return null;
  const marcas = marcasDosMeses(r.inicio, r.limite);
  return (
    <>
      <div className={c.titulo}>{[r.nome_plano.trim(), `${rotuloCurto(r.inicio)} – ${rotuloCurto(r.limite)}`].filter(Boolean).join(' · ')}</div>
      <div className={c.fases}>
        {fases.map((f) => {
          const Icone = f.tipo === 'SoSimulados' ? ExamIcon : BookOpenIcon;
          return (
            <div key={f.nome + f.inicio} className={c.fase} style={{ flexGrow: diasEntre(f.inicio, f.fim) + 1 }}>
              <Icone size={16} className={c.faseIcone} />
              <div className={c.faseTexto}>
                <div className={c.faseNome}>{f.nome}</div>
                <div className={c.faseDatas}>
                  {rotuloCurto(f.inicio)} – {rotuloCurto(f.fim)}
                </div>
              </div>
            </div>
          );
        })}
      </div>
      <div className={c.meses}>
        {marcas.map((m, i) => (
          <span key={i} style={{ left: `${m.esquerda}%` }}>
            {m.rotulo}
          </span>
        ))}
      </div>
    </>
  );
}

function Semana({ previa, r }: { previa: Previa_Serialize; r: Rascunho_Serialize }) {
  const celula = (dia: number, bloco: number) => previa.semana.find((x) => x.dia_semana === dia && x.bloco === bloco)?.conteudo;
  const fundo = (conteudo: ReturnType<typeof celula>) => {
    if (conteudo === undefined || conteudo === 'Livre') return 'var(--calendario-dia)';
    if (conteudo === 'Revisao') return 'var(--ligado-claro)';
    if (conteudo === 'Simulado') return 'var(--ligado)';
    const id = idDaMateria(conteudo);
    return id === undefined ? 'var(--calendario-dia)' : coresDaMateria(previa.materias[id - 1]?.cor ?? '').fundo;
  };
  const tempo = r.tempo_livre_minutos_semana > 0 ? ` · ${horas(r.tempo_livre_minutos_semana)} livres` : '';
  return (
    <>
      <div className={c.titulo}>{`Sua semana · ${lista(r.blocos.map((b) => b.nome))}, ${rotuloDias(r.dias_ativos)}${tempo}`}</div>
      <div className={c.semana} role="img" aria-label="Sua semana, um traço por bloco de cada dia">
        {INICIAIS.map((letra, d) => (
          <div key={d} className={c.coluna}>
            <span className={c.letra}>{letra}</span>
            {r.blocos.map((_, b) => (
              <span key={b} className={c.traco} style={{ background: fundo(r.dias_ativos.includes(d + 1) ? celula(d + 1, b) : undefined) }} />
            ))}
          </div>
        ))}
      </div>
    </>
  );
}

/** A caixa vermelha do "não cabe" (avisa, não bloqueia), na prévia e no Resumo; `children` é o botão do Resumo. */
export function AvisoDoFim({ frases, children }: { frases: string[]; children?: ReactNode }) {
  return (
    <div className={c.naoCabe}>
      <WarningIcon size={18} weight="bold" className={c.iconeDoAviso} aria-hidden />
      <div className={c.frasesDoAviso}>
        {frases.map((f) => (
          <p key={f}>{f}</p>
        ))}
      </div>
      {children}
    </div>
  );
}

type Props = { previa?: Previa_Serialize; r: Rascunho_Serialize; /** O passo atual (1 a 5; 6 = Resumo, sem destaque). */ passo: number; hora: number };

/** A prévia do plano (coluna da direita): cresce a cada passo e destaca o trecho do passo atual.
 *  Nada nela é clicável. Tudo vem da resposta de `previa`; aqui só se desenha. */
export function Previa({ previa, r, passo, hora }: Props) {
  const naoCabe = frasesDoFim(previa?.fim, r);
  return (
    <aside className={c.previa} aria-label="Prévia do seu plano">
      <div className={c.cabeca}>
        <SparkleIcon size={16} /> Prévia do seu plano
      </div>
      {previa && (
        <>
          <Secao titulo="Saudação" destaque={passo === 1}>
            <div className={c.saudacao}>{saudar(previa.saudacao, hora)}</div>
            <div className={c.data}>{tituloDoDia(r.inicio)}</div>
          </Secao>
          {passo >= 2 && previa.fases.length > 0 && (
            <Secao destaque={passo === 2}>
              <Faixa fases={previa.fases} r={r} />
            </Secao>
          )}
          {passo >= 3 && previa.materias.length > 0 && (
            <Secao titulo={`${previa.materias.length} ${previa.materias.length === 1 ? 'matéria' : 'matérias'}`} destaque={passo === 3}>
              <div className={c.pilulas}>
                {previa.materias.map((m, i) => (
                  <PilulaMateria key={i} nome={m.nome} icone={m.icone} cor={m.cor} />
                ))}
              </div>
            </Secao>
          )}
          {passo >= 4 && previa.semana.length > 0 && (
            <Secao destaque={passo === 4}>
              <Semana previa={previa} r={r} />
            </Secao>
          )}
          {/* a região fica montada mesmo vazia, para o leitor de tela anunciar o que entrar nela */}
          <div role="status" className={c.status}>
            {(passo === 4 || passo === 5) && naoCabe.length > 0 && <AvisoDoFim frases={naoCabe} />}
          </div>
          {passo >= 5 && previa.assuntos_por_materia.length > 0 && (
            <Secao titulo="Assuntos" destaque={passo === 5}>
              <div className={c.assuntos}>
                {previa.materias.map((m, i) => {
                  const n = previa.assuntos_por_materia[i]?.[1] ?? 0;
                  return (
                    <div key={i} className={c.linhaDeAssunto}>
                      <PilulaMateria nome={m.nome} icone={m.icone} cor={m.cor} />
                      <span className={n > 0 ? c.contagem : c.depois}>{n > 0 ? `${n} ${n === 1 ? 'assunto' : 'assuntos'}` : 'depois'}</span>
                    </div>
                  );
                })}
              </div>
            </Secao>
          )}
        </>
      )}
    </aside>
  );
}
