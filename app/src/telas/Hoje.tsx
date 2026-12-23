import { Paper, Text, Title } from '@mantine/core';
import { CalendarBlankIcon, MoonIcon, SunHorizonIcon, SunIcon, TimerIcon, type Icon } from '@phosphor-icons/react';

import { Bloco } from '../componentes/Bloco';
import { Casca } from './Casca';
import c from './Hoje.module.css';
import type { DadosHoje } from './tipos';

type Props = {
  dados: DadosHoje;
  /** O botão Desfazer do rodapé do menu. */
  aoDesfazer?: () => void;
  /** O botão Refazer do rodapé do menu. */
  aoRefazer?: () => void;
  /** Erro de leitura ou gravação, mostrado no topo da coluna. */
  aviso?: string;
};

/** Tela Hoje (docs/design/telas/Hoje.png). Só mostra o que recebe; nada é calculado aqui. */
export function Hoje({ dados, aoDesfazer, aoRefazer, aviso }: Props) {
  const pilulas: [string, Icon][] = dados.pilulas
    ? [
        [dados.pilulas.semana, CalendarBlankIcon],
        [dados.pilulas.bloco, { manha: SunIcon, tarde: SunHorizonIcon, noite: MoonIcon }[dados.pilulas.periodo ?? 'manha']],
        [dados.pilulas.retaFinal, TimerIcon],
      ]
    : [];
  return (
    <Casca pilulas={pilulas} naoLidas={dados.naoLidas} aoDesfazer={aoDesfazer} aoRefazer={aoRefazer} aviso={aviso}>
      <div className={c.cabecalho}>
        <div>
          <Title order={1} className={c.data}>
            {dados.data}
          </Title>
          {dados.saudacao && (
            <Text className={c.saudacao}>
              <strong>{dados.saudacao}</strong>{dados.mensagem && (
                <>
                  {' '}
                  <span className={c.mensagem}>{dados.mensagem}</span>
                </>
              )}
            </Text>
          )}
        </div>
        {dados.citacao && (
          <Paper className={c.citacao}>
            <Text className={c.citacaoTexto}>{dados.citacao.texto}</Text>
            <Text className={c.citacaoAutor}>{dados.citacao.autor}</Text>
          </Paper>
        )}
        {dados.relogio && (
          <Text className={c.relogio} aria-label={`Agora: ${dados.relogio}`}>
            {dados.relogio}
          </Text>
        )}
      </div>

      <div className={c.blocos}>
        {dados.blocos.map((b) => (
          <Bloco key={b.periodo} {...b} />
        ))}
      </div>
      {dados.frase && <Text className={c.frase}>{dados.frase}</Text>}
    </Casca>
  );
}
