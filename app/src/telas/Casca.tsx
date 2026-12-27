import { Alert, AppShell, Badge, Indicator, NavLink, ScrollArea, Text, Tooltip } from '@mantine/core';
import { useLocalStorage } from '@mantine/hooks';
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
import { BotaoRedondo } from '../componentes/BotaoRedondo';
import { BotoesDaJanela } from '../componentes/BotoesDaJanela';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { CalendarioDoMes } from '../componentes/CalendarioDoMes';
import { MarcaDoItem } from '../componentes/MarcaDoItem';
import m from '../componentes/MarcaDoItem.module.css';
import { commands } from '../bindings';
import { dataLocal } from './hoje-do-banco';
import c from './Hoje.module.css';

// Os 2 ícones coloridos desenhados à mão vêm do FigCraft, exportados pelo dono.
const calendarioCor = new URL('../assets/icones/calendario-cor.svg', import.meta.url).href;
const metasCor = new URL('../assets/icones/metas-cor.svg', import.meta.url).href;

/** Os itens do menu que já abrem uma tela; os outros chegam com as próximas fatias. */
export type ItemDoMenu = 'Hoje' | 'Calendário' | 'Configuração';
const navegavel = (rotulo: string): rotulo is ItemDoMenu => rotulo === 'Hoje' || rotulo === 'Calendário' || rotulo === 'Configuração';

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

type Props = {
  /** As pílulas da barra superior, à esquerda. */
  pilulas: [string, Icon][];
  naoLidas: number;
  /** Os atalhos Mês e Metas da semana; a tela sem plano não os tem. */
  atalhos?: boolean;
  /** As ações da barra da tela (antes do sino); quando vêm, substituem os atalhos do Hoje. */
  acoes?: ReactNode;
  /** O item do menu da tela aberta (padrão: Hoje). */
  ativo?: ItemDoMenu;
  /** Clicar em Hoje, Calendário ou Configuração no menu; os outros itens não fazem nada. */
  aoNavegar?: (item: ItemDoMenu) => void;
  /** Clicar num dia do Mês do Hoje: abre a Semana desse dia. */
  aoEscolherDia?: (dia: string) => void;
  /** A coluna estica na largura da janela (Semana); sem isto fica em 920, como no Hoje. */
  larga?: boolean;
  /** O botão Desfazer do rodapé do menu. */
  aoDesfazer?: () => void;
  /** O botão Refazer do rodapé do menu. */
  aoRefazer?: () => void;
  /** Erro de leitura ou gravação, mostrado no topo da coluna. */
  aviso?: string;
  children?: ReactNode;
};

/** A casca das telas. O menu recolhido vale para todas e fica guardado neste computador, fora do Desfazer: não muda o plano. */
export function Casca(props: Props) {
  const [recolhido, setRecolhido] = useLocalStorage({ key: 'bosco.menu-recolhido', defaultValue: false, getInitialValueInEffect: false });
  return <CascaView {...props} recolhido={recolhido} aoRecolher={() => setRecolhido(!recolhido)} />;
}

/** Menu lateral, barra superior e a coluna central de 920 (ou larga). */
export function CascaView({ recolhido, aoRecolher, pilulas, naoLidas, atalhos = true, acoes, ativo = 'Hoje', aoNavegar, aoEscolherDia, larga, aoDesfazer, aoRefazer, aviso, children }: Props & { recolhido: boolean; aoRecolher: () => void }) {
  return (
    // o Mantine anima o recuo do conteúdo; a largura do menu e o resto vão junto pelo Hoje.module.css
    <AppShell className={c.casca} navbar={{ width: recolhido ? 72 : 232, breakpoint: 0 }} transitionDuration={200} transitionTimingFunction="ease-out" withBorder={false}>
      <AppShell.Navbar className={c.menu} data-recolhido={recolhido || undefined}>
        <div className={c.marca} data-tauri-drag-region>
          <div className={c.nome}>
            <Text className={c.logo}>Bosco</Text>
            <Text className={c.lema}>Tudo por amor, nada por força.</Text>
          </div>
          <BotaoRedondo rotulo={recolhido ? 'Abrir o menu' : 'Recolher o menu'} Icone={ListIcon} icone={24} aoClicar={aoRecolher} />
        </div>
        <nav className={c.itens}>
          {menu.map(([rotulo, Icone]) => (
            <Tooltip key={rotulo} label={rotulo} position="right" disabled={!recolhido} events={{ hover: true, focus: true, touch: false }}>
              <NavLink
                href="#"
                label={rotulo}
                active={rotulo === ativo}
                aria-current={rotulo === ativo ? 'page' : undefined}
                onClick={
                  navegavel(rotulo)
                    ? (e: { preventDefault: () => void }) => {
                        e.preventDefault();
                        aoNavegar?.(rotulo);
                      }
                    : undefined
                }
                leftSection={
                  <>
                    {rotulo === ativo && <MarcaDoItem />}
                    <Icone size={22} />
                  </>
                }
                className={[c.item, m.item, rotulo === ativo ? a.adesivo : navegavel(rotulo) ? `${a.adesivo} ${a.liso}` : undefined].filter(Boolean).join(' ')}
                classNames={{ body: c.itemCorpo, label: c.itemRotulo, section: c.itemIcone }}
                vars={() => ({ root: { '--nl-bg': 'transparent', '--nl-color': 'var(--texto-primario)', '--nl-hover': 'transparent' }, children: {} })}
              />
            </Tooltip>
          ))}
        </nav>
        <div className={c.historico}>
          <span>
            <BotaoRedondo rotulo="Desfazer" Icone={ArrowUUpLeftIcon} aoClicar={aoDesfazer} />
          </span>
          <span>
            <BotaoRedondo rotulo="Refazer" Icone={ArrowUUpRightIcon} aoClicar={aoRefazer} />
          </span>
        </div>
      </AppShell.Navbar>

      <AppShell.Main>
        <ScrollArea className={c.rolagem} classNames={{ scrollbar: c.barra, thumb: c.polegar }} scrollbarSize={6} type="auto">
          <div className={[c.coluna, larga ? c.larga : undefined].filter(Boolean).join(' ')}>
            <header className={c.topo} data-tauri-drag-region>
              <div className={c.pilulas}>
                {pilulas.map(([texto, Icone]) => (
                  <Badge key={texto} className={c.pilula} leftSection={<Icone size={14} />} vars={() => ({ root: { '--badge-bd': '0 solid transparent', '--badge-section-margin': '5px' } })}>
                    {texto}
                  </Badge>
                ))}
              </div>
              <div className={c.acoes}>
                {acoes ??
                  (atalhos && (
                    <>
                      <CalendarioDoMes hoje={dataLocal()} carregar={commands.mes} selo={<SeloImagem src={calendarioCor} />} aoEscolherDia={aoEscolherDia} />
                      <BotaoAdesivo selo={<SeloImagem src={metasCor} />}>Metas da semana</BotaoAdesivo>
                    </>
                  ))}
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
                <BotoesDaJanela />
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
