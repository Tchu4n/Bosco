import { ActionIcon, Alert, AppShell, Badge, Indicator, NavLink, Paper, ScrollArea, Text, Title } from '@mantine/core';
import {
  ArrowUUpLeftIcon,
  ArrowUUpRightIcon,
  BellIcon,
  CalendarBlankIcon,
  CalendarDotsIcon,
  ChartLineUpIcon,
  ExamIcon,
  FlagBannerIcon,
  GearIcon,
  HouseIcon,
  ListIcon,
  SunIcon,
  TimerIcon,
  type Icon,
} from '@phosphor-icons/react';

import a from '../componentes/adesivo.module.css';
import { Bloco } from '../componentes/Bloco';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import c from './Hoje.module.css';
import type { DadosHoje } from './tipos';

// Os 2 ícones coloridos desenhados à mão vêm do FigCraft, exportados pelo dono.
const calendarioCor = new URL('../assets/icones/calendario-cor.svg', import.meta.url).href;
const metasCor = new URL('../assets/icones/metas-cor.svg', import.meta.url).href;

const menu: [string, Icon][] = [
  ['Hoje', HouseIcon],
  ['Calendário', CalendarDotsIcon],
  ['Planejamento', FlagBannerIcon],
  ['Pendências', BellIcon],
  ['Simulados', ExamIcon],
  ['Desempenho', ChartLineUpIcon],
  ['Configuração', GearIcon],
];

function SeloImagem({ src }: { src: string }) {
  return (
    <span className={c.seloImagem}>
      <img src={src} alt="" width={14} height={14} />
    </span>
  );
}

type PropsRedondo = { rotulo: string; Icone: Icon; cor?: string; tamanho?: number; icone?: number; aoClicar?: () => void };

function BotaoRedondo({ rotulo, Icone, cor = 'var(--fundo-superficie)', tamanho = 34, icone = 20, aoClicar }: PropsRedondo) {
  return (
    <ActionIcon
      onClick={aoClicar}
      className={[a.adesivo, c.redondo].join(' ')}
      aria-label={rotulo}
      radius="xl"
      vars={() => ({
        root: {
          '--ai-size': `${tamanho}px`,
          '--ai-bg': cor,
          '--ai-hover': cor,
          '--ai-color': 'var(--contorno)',
          '--ai-hover-color': 'var(--contorno)',
          '--ai-bd': '0 solid transparent',
        },
      })}
    >
      <Icone size={icone} />
    </ActionIcon>
  );
}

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
        [dados.pilulas.bloco, SunIcon],
        [dados.pilulas.retaFinal, TimerIcon],
      ]
    : [];
  return (
    <AppShell navbar={{ width: 232, breakpoint: 0 }} withBorder={false}>
      <AppShell.Navbar className={c.menu}>
        <div className={c.marca}>
          <div>
            <Text className={c.logo}>Bosco</Text>
            <Text className={c.lema}>Tudo por amor, nada por força.</Text>
          </div>
          <BotaoRedondo rotulo="Recolher o menu" Icone={ListIcon} icone={24} />
        </div>
        <nav className={c.itens}>
          {menu.map(([rotulo, Icone], i) => (
            <NavLink
              key={rotulo}
              href="#"
              label={rotulo}
              active={i === 0}
              leftSection={<Icone size={22} />}
              className={[c.item, i === 0 ? a.adesivo : undefined].filter(Boolean).join(' ')}
              classNames={{ label: c.itemRotulo, section: c.itemIcone }}
              vars={() => ({ root: { '--nl-bg': 'var(--fundo-superficie)', '--nl-color': 'var(--texto-primario)', '--nl-hover': 'transparent' }, children: {} })}
            />
          ))}
        </nav>
        <div className={c.historico}>
          <BotaoRedondo rotulo="Desfazer" Icone={ArrowUUpLeftIcon} aoClicar={aoDesfazer} />
          <BotaoRedondo rotulo="Refazer" Icone={ArrowUUpRightIcon} aoClicar={aoRefazer} />
        </div>
      </AppShell.Navbar>

      <AppShell.Main>
        <ScrollArea className={c.rolagem} classNames={{ scrollbar: c.barra, thumb: c.polegar }} scrollbarSize={6} type="always">
          <div className={c.coluna}>
            <header className={c.topo}>
              <div className={c.pilulas}>
                {pilulas.map(([texto, Icone]) => (
                  <Badge key={texto} className={c.pilula} leftSection={<Icone size={14} />} vars={() => ({ root: { '--badge-bd': '0 solid transparent', '--badge-section-margin': '5px' } })}>
                    {texto}
                  </Badge>
                ))}
              </div>
              <div className={c.acoes}>
                <BotaoAdesivo selo={<SeloImagem src={calendarioCor} />}>Mês</BotaoAdesivo>
                <BotaoAdesivo selo={<SeloImagem src={metasCor} />}>Metas da semana</BotaoAdesivo>
                <Indicator
                  label={dados.naoLidas}
                  disabled={dados.naoLidas === 0}
                  size={14}
                  offset={3}
                  color="var(--alerta-cor)"
                  className={c.sino}
                  data-quieto={dados.naoLidas === 0 || undefined}
                  classNames={{ indicator: c.sinoContador }}
                >
                  <BotaoRedondo rotulo={`Notificações, ${dados.naoLidas} não lidas`} Icone={BellIcon} cor="var(--selo-pendencia)" tamanho={28} icone={16} />
                </Indicator>
              </div>
            </header>

            {aviso && (
              <Alert className={c.aviso} title="Algo deu errado">
                {aviso}
              </Alert>
            )}

            <div className={c.cabecalho}>
              <div>
                <Title order={1} className={c.data}>
                  {dados.data}
                </Title>
                {dados.saudacao && (
                  <Text className={c.saudacao}>
                    <strong>{dados.saudacao}</strong> {dados.mensagem}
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
          </div>
        </ScrollArea>
      </AppShell.Main>
    </AppShell>
  );
}
