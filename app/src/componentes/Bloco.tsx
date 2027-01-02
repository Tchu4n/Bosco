import { Paper, Text } from '@mantine/core';
import { MoonIcon, PlusIcon, SunHorizonIcon, SunIcon, WarningIcon } from '@phosphor-icons/react';

import type { DadosBloco, Periodo } from '../telas/tipos';
import { BotaoAdesivo } from './BotaoAdesivo';
import { QuestoesDoBloco } from './QuestoesDoBloco';
import c from './Bloco.module.css';
import { RevisoesDoBloco } from './RevisoesDoBloco';
import { Selo } from './Selo';
import { Tarefa } from './Tarefa';

export const seloDoPeriodo: Record<Periodo, { Icone: typeof SunIcon; cor: string }> = {
  manha: { Icone: SunIcon, cor: 'var(--selo-manha)' },
  tarde: { Icone: SunHorizonIcon, cor: 'var(--selo-tarde)' },
  noite: { Icone: MoonIcon, cor: 'var(--selo-noite)' },
};

/** Bloco do dia: card com a Etiqueta saindo da borda, as tarefas, as questões, os assuntos para revisar e o rodapé. */
export function Bloco({ periodo, nome, agora, revisao, tarefas, questoes, revisoes, rodape, semAssuntos = [], aoAdicionarAssuntos, simulado, aoRegistrarSimulado }: DadosBloco) {
  const partes = [nome, revisao && 'Revisão', agora && 'agora'].filter(Boolean);
  const rotulo = partes.join(' · ');
  return (
    <Paper component="section" className={c.bloco} data-agora={agora || undefined} aria-label={partes.join(', ')}>
      <div className={c.etiqueta}>
        <Selo {...seloDoPeriodo[periodo]} />
        {rotulo}
      </div>
      <div className={c.tarefas}>
        {tarefas.map((t, i) => (
          <Tarefa key={t.chave ?? `${i}-${t.titulo}`} {...t} />
        ))}
        {semAssuntos.map((m) => (
          <div key={m.id} className={c.semAssuntos}>
            <Text className={c.semAssuntosTexto}>{m.nome} · sem assuntos ainda</Text>
            {aoAdicionarAssuntos && (
              <BotaoAdesivo type="button" Icone={PlusIcon} onClick={() => aoAdicionarAssuntos(m)} aria-label={`Adicionar assuntos de ${m.nome}`}>
                Adicionar assuntos
              </BotaoAdesivo>
            )}
          </div>
        ))}
        {simulado && (
          // a mesma pílula da matéria sem assuntos
          <div className={c.semAssuntos}>
            <Text className={c.semAssuntosTexto}>Simulado</Text>
            {aoRegistrarSimulado && (
              <BotaoAdesivo type="button" Icone={PlusIcon} onClick={aoRegistrarSimulado} aria-label={`Registrar simulado do bloco ${nome}`}>
                Registrar simulado
              </BotaoAdesivo>
            )}
          </div>
        )}
        {questoes && <QuestoesDoBloco {...questoes} deQuais={revisoes && 'questões'} />}
        {revisoes && <RevisoesDoBloco {...revisoes} comMateria={revisao} deQuais={questoes && 'revisões'} />}
      </div>
      {rodape && (
        <Text className={c.rodape}>
          {rodape.horario}
          {rodape.planejado && (
            <>
              <span className={c.separador}>·</span>
              {rodape.excesso && <WarningIcon className={c.aviso} size={16} aria-label="Passou do planejado" />}
              <span className={rodape.excesso ? c.excesso : undefined}>{rodape.planejado}</span>
            </>
          )}
        </Text>
      )}
    </Paper>
  );
}
