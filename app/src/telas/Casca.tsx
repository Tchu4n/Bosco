import { ActionIcon, Alert, AppShell, Badge, Indicator, NavLink, ScrollArea, Text } from '@mantine/core';
import {
  ArrowUUpLeftIcon,
  ArrowUUpRightIcon,
  BellIcon,
  CalendarDotsIcon,
  ChartLineUpIcon,
  ExamIcon,
  FlagBannerIcon,
  GearIcon,
  HouseIcon,
  ListIcon,
  type Icon,
} from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import a from '../componentes/adesivo.module.css';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import c from './Hoje.module.css';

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
  /** As pílulas da barra superior, à esquerda. */
  pilulas: [string, Icon][];
  naoLidas: number;
  /** Os atalhos Mês e Metas da semana; a tela sem plano não os tem. */
  atalhos?: boolean;
  /** O botão Desfazer do rodapé do menu. */
  aoDesfazer?: () => void;
  /** O botão Refazer do rodapé do menu. */
  aoRefazer?: () => void;
  /** Erro de leitura ou gravação, mostrado no topo da coluna. */
  aviso?: string;
  children?: ReactNode;
};

/** A casca das telas: menu lateral, barra superior e a coluna central de 920. */
export function Casca({ pilulas, naoLidas, atalhos = true, aoDesfazer, aoRefazer, aviso, children }: Props) {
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
                {atalhos && <BotaoAdesivo selo={<SeloImagem src={calendarioCor} />}>Mês</BotaoAdesivo>}
                {atalhos && <BotaoAdesivo selo={<SeloImagem src={metasCor} />}>Metas da semana</BotaoAdesivo>}
                <Indicator
                  label={naoLidas}
                  disabled={naoLidas === 0}
                  size={14}
                  offset={3}
                  color="var(--alerta-cor)"
                  className={c.sino}
                  data-quieto={naoLidas === 0 || undefined}
                  classNames={{ indicator: c.sinoContador }}
                >
                  <BotaoRedondo rotulo={`Notificações, ${naoLidas} não lidas`} Icone={BellIcon} cor="var(--selo-pendencia)" tamanho={28} icone={16} />
                </Indicator>
              </div>
            </header>

            {aviso && (
              <Alert className={c.aviso} title="Algo deu errado">
                {aviso}
              </Alert>
            )}

            {children}
          </div>
        </ScrollArea>
      </AppShell.Main>
    </AppShell>
  );
}
