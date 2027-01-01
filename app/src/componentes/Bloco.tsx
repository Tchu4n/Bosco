import { Paper, Pill, Text } from '@mantine/core';
import { MoonIcon, PlusIcon, SunHorizonIcon, SunIcon, WarningIcon, XIcon } from '@phosphor-icons/react';

import type { DadosBloco, Periodo } from '../telas/tipos';
import a from './adesivo.module.css';
import { BotaoAdesivo } from './BotaoAdesivo';
import { QuestoesDoBloco } from './QuestoesDoBloco';
import c from './Bloco.module.css';
import { Selo } from './Selo';
import { Tarefa } from './Tarefa';

export const seloDoPeriodo: Record<Periodo, { Icone: typeof SunIcon; cor: string }> = {
  manha: { Icone: SunIcon, cor: 'var(--selo-manha)' },
  tarde: { Icone: SunHorizonIcon, cor: 'var(--selo-tarde)' },
  noite: { Icone: MoonIcon, cor: 'var(--selo-noite)' },
};

/** Bloco do dia: card com a Etiqueta saindo da borda, as tarefas, as questões, a revisão sugerida e o rodapé. */
export function Bloco({ periodo, nome, agora, revisao, tarefas, questoes, revisoes, rodape, semAssuntos = [], aoAdicionarAssuntos }: DadosBloco) {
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
        {questoes && <QuestoesDoBloco {...questoes} />}
      </div>
      {revisoes.length > 0 && (
        <div className={c.revisoes}>
          <Text className={c.revisaoTitulo}>Revisão sugerida</Text>
          {revisoes.map((r) => (
            <Pill
              key={r}
              className={[a.adesivo, c.revisao].join(' ')}
              withRemoveButton
              removeButtonProps={{ 'aria-label': `Recusar: ${r}`, icon: <XIcon size={14} /> }}
              classNames={{ remove: c.revisaoRecusar, label: c.revisaoTexto }}
              vars={() => ({ root: { '--pill-height': '32px', '--pill-fz': '12px' } })}
            >
              {r}
            </Pill>
          ))}
        </div>
      )}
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
