import { Paper, Text, Title } from '@mantine/core';
import type { Ref } from 'react';
import { CalendarBlankIcon, MoonIcon, PlusIcon, SunHorizonIcon, SunIcon, TimerIcon, type Icon } from '@phosphor-icons/react';

import { Bloco } from '../componentes/Bloco';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { AjudaDaTela } from '../dicas/AjudaDaTela';
import d from '../dicas/dicas.module.css';
import { Casca, type ItemDoMenu } from './Casca';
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
  /** O menu: Hoje ou Calendário. */
  aoNavegar?: (item: ItemDoMenu) => void;
  /** Um dia escolhido no Mês: abre a Semana dele. */
  aoEscolherDia?: (dia: string) => void;
  /** O título (a data), que recebe o foco quando a pessoa volta pelo menu. */
  refDoTitulo?: Ref<HTMLHeadingElement>;
  /** A janela "Ficou de ontem" está aberta por cima da tela. */
  comJanela?: boolean;
};

/** Tela Hoje (docs/design/telas/Hoje.png). Só mostra o que recebe; nada é calculado aqui. */
export function Hoje({ dados, aoDesfazer, aoRefazer, aviso, aoNavegar, aoEscolherDia, refDoTitulo, comJanela }: Props) {
  const pilulas: [string, Icon][] = dados.pilulas
    ? [
        [dados.pilulas.semana, CalendarBlankIcon],
        [dados.pilulas.bloco, { manha: SunIcon, tarde: SunHorizonIcon, noite: MoonIcon }[dados.pilulas.periodo ?? 'manha']],
        [dados.pilulas.retaFinal, TimerIcon],
      ]
    : [];
  return (
    <Casca pilulas={pilulas} aoNavegar={aoNavegar} aoEscolherDia={aoEscolherDia} aoDesfazer={aoDesfazer} aoRefazer={aoRefazer} aviso={aviso}>
      <div className={c.cabecalho}>
        <div>
          <div className={d.comTitulo}>
            <Title order={1} className={`${c.data} foco`} ref={refDoTitulo} tabIndex={-1}>
              {dados.data}
            </Title>
            {/* a `key` fecha o painel aberto quando a janela aparece sozinha: senão ele fica por cima dela */}
            <AjudaDaTela key={String(comJanela)} painel="hoje" />
          </div>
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
        {dados.blocos.map((b, i) => (
          // a ordem é fixa; o período se repete com dois blocos depois das 18h
          <Bloco key={i} {...b} />
        ))}
      </div>
      {dados.frase && (
        <Text className={c.frase}>
          {dados.frase}
          {dados.aoRegistrarSimulado && (
            <BotaoAdesivo type="button" Icone={PlusIcon} ml={12} onClick={dados.aoRegistrarSimulado}>
              Registrar simulado
            </BotaoAdesivo>
          )}
        </Text>
      )}
    </Casca>
  );
}
