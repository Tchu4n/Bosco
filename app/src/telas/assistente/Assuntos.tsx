import { Text } from '@mantine/core';
import { ClockCounterClockwiseIcon, DownloadSimpleIcon, PencilSimpleIcon, SparkleIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { PilulaMateria } from '../../componentes/PilulaMateria';
import { ColarLista } from '../modais/ColarLista';
import { NovoAssunto } from '../modais/NovoAssunto';
import { rotuloAssuntos } from '../modais/formulario';
import c from './Assistente.module.css';
import { acrescentarAssuntos, limparAssuntos } from './edicao';
import type { PropsPasso } from './passo';

type Como = 'importar' | 'digitar';

/** Passo 5: de onde vêm os assuntos? Por matéria: Importar cronograma (lista colada), Digitar ou Depois. */
export function Assuntos({ r, mudar, previa }: PropsPasso) {
  const [aberto, setAberto] = useState<{ como: Como; i: number }>();
  const [ultimo, setUltimo] = useState<Record<number, Como>>({});
  // os modais pedem um id por matéria: o da lista são as posições no rascunho
  const marcadas = r.materias.flatMap((m, i) => (m.marcada ? [{ id: i, nome: m.nome }] : []));
  const meses = previa?.meses ?? 0; // contados pelo núcleo
  const longo = previa?.plano_longo ?? false; // o núcleo diz

  const fechar = () => setAberto(undefined);
  const guardar = (i: number, como: Como, nomes: string[]) => {
    setUltimo((u) => ({ ...u, [i]: como }));
    mudar((x) => acrescentarAssuntos(x, i, nomes));
  };

  return (
    <div className={c.campos}>
      <div className={c.assuntos}>
        {marcadas.map(({ id: i }) => {
          const m = r.materias[i];
          const n = m.assuntos.length;
          const como = ultimo[i] ?? 'importar';
          return (
            <div key={i} className={c.linhaDeAssuntos} role="group" aria-label={m.nome}>
              <div className={c.materiaDaLinha}>
                <PilulaMateria nome={m.nome} icone={m.icone} cor={m.cor} />
                {n > 0 && <Text className={c.dica}>{`${rotuloAssuntos(n)} ${como === 'digitar' ? 'digitado' : 'importado'}${n === 1 ? '' : 's'}`}</Text>}
              </div>
              <div className={c.opcoes}>
                <BotaoAdesivo type="button" Icone={DownloadSimpleIcon} aria-pressed={n > 0 && como === 'importar'} tipo={n > 0 && como === 'importar' ? 'ligado' : 'normal'} onClick={() => setAberto({ como: 'importar', i })}>
                  Importar cronograma
                </BotaoAdesivo>
                <BotaoAdesivo type="button" Icone={PencilSimpleIcon} aria-pressed={n > 0 && como === 'digitar'} tipo={n > 0 && como === 'digitar' ? 'ligado' : 'normal'} onClick={() => setAberto({ como: 'digitar', i })}>
                  Digitar
                </BotaoAdesivo>
                <BotaoAdesivo type="button" Icone={ClockCounterClockwiseIcon} aria-pressed={n === 0} tipo={n === 0 ? 'ligado' : 'normal'} onClick={() => mudar((x) => limparAssuntos(x, i))}>
                  Depois
                </BotaoAdesivo>
              </div>
            </div>
          );
        })}
      </div>

      <section className={c.cartaoIA} data-destaque={longo || undefined}>
        <span className={c.iconeIA}>
          <SparkleIcon size={22} />
        </span>
        <div>
          <div className={c.tituloIA}>Planejar com a sua IA</div>
          <Text className={c.textoIA}>
            {longo
              ? `Seu plano tem ${meses} meses. Planos longos têm centenas de assuntos: a sua IA (Claude, Gemini) monta as filas pelo conector do Bosco.`
              : 'Você também pode planejar com a sua IA, pelo conector do Bosco.'}
          </Text>
        </div>
      </section>

      {aberto && (
        <>
          <NovoAssunto
            aberto={aberto.como === 'digitar'}
            materias={marcadas}
            materia={aberto.i}
            aoFechar={fechar}
            aoSalvar={(a) => guardar(a.materia, 'digitar', [a.nome])}
          />
          <ColarLista aberto={aberto.como === 'importar'} materia={marcadas.find((m) => m.id === aberto.i) ?? marcadas[0]} aoFechar={fechar} aoSalvar={(linhas) => guardar(aberto.i, 'importar', linhas)} />
        </>
      )}
    </div>
  );
}
