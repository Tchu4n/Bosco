import { Badge, Checkbox, Paper, Text } from '@mantine/core';
import { BookmarkSimpleIcon, CheckIcon, PersonSimpleRunIcon, TimerIcon } from '@phosphor-icons/react';

import type { DadosTarefa } from '../telas/tipos';
import a from './adesivo.module.css';
import { BotaoRedondo } from './BotaoRedondo';
import { Selo } from './Selo';
import c from './Tarefa.module.css';

/** Tarefa (Estado × Matéria): a matéria chega como propriedade, nunca como variante. */
export function Tarefa({ titulo, detalhe, materia, duracao, estado, cronometro, aoAlternar, anotar }: DadosTarefa) {
  const atual = estado === 'atual';
  return (
    <Paper
      className={[c.tarefa, estado === 'feita' ? undefined : a.adesivo].filter(Boolean).join(' ')}
      data-estado={estado}
      style={atual && materia ? { '--cor-materia': materia.cor, '--cor-texto-materia': materia.corTexto } : undefined}
    >
      <Checkbox
        className={c.caixa}
        classNames={{ inner: estado === 'feita' && aoAlternar ? `${c.caixaInteira} ${a.adesivo} ${a.rente}` : undefined, input: c.caixaEntrada }}
        radius="xl"
        checked={estado === 'feita'}
        onChange={aoAlternar}
        readOnly={!aoAlternar}
        icon={({ className }) => <CheckIcon className={className} />}
        aria-label={`${titulo}, ${materia?.nome ?? detalhe.toLowerCase()}`}
        vars={() => ({
          root: {
            '--checkbox-size': '28px',
            '--checkbox-color': 'var(--cumprida-selo)',
            '--checkbox-icon-color': 'var(--texto-invertido)',
          },
        })}
      />
      <div className={c.textos}>
        <div className={c.linha}>
          {!materia && <Selo Icone={TimerIcon} cor="var(--selo-cronometro)" tamanho={22} />}
          {estado === 'atrasada' && <Selo Icone={PersonSimpleRunIcon} cor="var(--atrasada-selo)" tamanho={22} />}
          {atual && (
            <span className={c.atual}>
              <Selo Icone={TimerIcon} cor="var(--selo-cronometro)" tamanho={22} />
              <span className={c.atualRotulo}>ATUAL</span>
              {cronometro && <span className={c.atualTempo}>· {cronometro}</span>}
            </span>
          )}
          <Text className={c.titulo} truncate="end" title={titulo}>
            {titulo}
          </Text>
        </div>
        <Text className={c.detalhe}>{detalhe}</Text>
      </div>
      {materia && (
        <Badge
          className={c.materia}
          leftSection={<materia.Icone size={18} />}
          vars={() => ({
            root: {
              '--badge-bg': atual ? 'var(--fundo-superficie)' : materia.cor,
              // na Atual o selo é claro: o texto é a cor da matéria escurecida (Física, azul claro, lê escuro; Matemática segue roxa)
              '--badge-color': atual ? 'color-mix(in srgb, var(--cor-materia) 40%, var(--texto-primario))' : materia.corTexto,
              '--badge-bd': '0 solid transparent',
              '--badge-height': '27px',
              '--badge-padding-x': '8px',
              '--badge-section-margin': '5px',
              '--badge-fz': '13px',
            },
          })}
        >
          {materia.nome}
        </Badge>
      )}
      {materia && anotar && <BotaoRedondo rotulo={`Anotar questão errada em ${anotar.assunto}`} Icone={BookmarkSimpleIcon} tamanho={28} icone={16} aoClicar={anotar.aoClicar} />}
      {duracao && <Text className={c.duracao}>{duracao}</Text>}
    </Paper>
  );
}
