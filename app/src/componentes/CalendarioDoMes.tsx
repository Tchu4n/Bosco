import { ActionIcon, Popover, Text } from '@mantine/core';
import { useLocalStorage } from '@mantine/hooks';
import { CalendarBlankIcon, CaretLeftIcon, CaretRightIcon } from '@phosphor-icons/react';
import { useEffect, useState, type CSSProperties, type ReactNode } from 'react';

import type { Mes } from '../bindings';
import { BotaoAdesivo } from './BotaoAdesivo';
import { BotaoRedondo } from './BotaoRedondo';
import { CaixaDeMarcar } from './CaixaDeMarcar';
import a from './adesivo.module.css';
import c from './CalendarioDoMes.module.css';
import deslize from './deslize.module.css';
import { coresDaMateria } from './materia';
import h from '../telas/Hoje.module.css';

// Nomes e letras são apresentação; quais dias são dourados, hoje ou coloridos vem de `mes`.
const MESES = ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'];
const LETRAS = ['S', 'T', 'Q', 'Q', 'S', 'S', 'D'];

/** Esc fecha, o Tab fica dentro do calendário (ele abre num portal) e o foco volta para o botão Mês. */
export const PROPS_DO_POPOVER = { closeOnEscape: true, trapFocus: true, returnFocus: true } as const;

type Carregado = { ano: number; mes: number; dados: Mes; sentido?: 'antes' | 'depois' };

/** O mês que chegou, com o lado de onde os dias entram; sem lado ao abrir e ao reler o mesmo mês. */
export function comSentido(antes: Carregado | undefined, novo: Carregado): Carregado {
  const passo = antes ? novo.ano * 12 + novo.mes - (antes.ano * 12 + antes.mes) : 0;
  return passo === 0 ? novo : { ...novo, sentido: passo > 0 ? 'depois' : 'antes' };
}

type GradeProps = {
  ano: number;
  mes: number;
  dados: Mes;
  /** Hoje, AAAA-MM-DD: os dias antes dele ficam apagados. */
  hoje: string;
  /** O lado para onde a pessoa andou: os dias entram deslizando dele. */
  sentido?: 'antes' | 'depois';
  /** Pede o mês vizinho (já com o ano ajustado). */
  aoMudar: (ano: number, mes: number) => void;
  /** Modo escolher: cada dia vira botão e clicar chama isto com AAAA-MM-DD. Sem isto, só leitura. */
  aoEscolher?: (dia: string) => void;
  /** Modo escolher: dias que não podem ser escolhidos (ficam desabilitados). */
  desabilitado?: (dia: string) => boolean;
};

function nomeDoDia(numero: number, mes: number, d: { dourado: boolean; hoje: boolean; cores: string[] }) {
  const partes = [`${numero} de ${MESES[mes - 1] ?? ''}`];
  if (d.dourado) partes.push('dourado');
  if (d.hoje) partes.push('hoje');
  if (d.cores.length > 0) partes.push(`${d.cores.length} ${d.cores.length === 1 ? 'matéria' : 'matérias'}`);
  return partes.join(', ');
}

/** O miolo do calendário: título, setas, letras e dias (docs/design/telas/Hoje — calendário aberto.png). */
export function GradeDoMes({ ano, mes, dados, hoje, sentido, aoMudar, aoEscolher, desabilitado }: GradeProps): ReactNode {
  const antes: [number, number] = mes === 1 ? [ano - 1, 12] : [ano, mes - 1];
  const depois: [number, number] = mes === 12 ? [ano + 1, 1] : [ano, mes + 1];
  // semana de segunda a domingo: Date.getDay() dá domingo = 0
  const nome = MESES[mes - 1] ?? '';
  const vazios = (new Date(ano, mes - 1, 1).getDay() + 6) % 7;
  return (
    <div className={c.grade}>
      <div className={c.topo}>
        <Text className={c.titulo}>
          {nome.charAt(0).toUpperCase() + nome.slice(1)} {ano}
        </Text>
        <BotaoRedondo rotulo="Mês anterior" Icone={CaretLeftIcon} tamanho={22} icone={14} desabilitado={!dados.anterior} aoClicar={() => aoMudar(...antes)} />
        <BotaoRedondo rotulo="Mês seguinte" Icone={CaretRightIcon} tamanho={22} icone={14} desabilitado={!dados.seguinte} aoClicar={() => aoMudar(...depois)} />
      </div>
      <div className={c.semana}>
        {LETRAS.map((l, i) => (
          <span key={i} className={c.letra} data-letra={i} aria-hidden="true">
            {l}
          </span>
        ))}
      </div>
      <div className={c.quadro} style={{ '--linhas': Math.ceil((vazios + new Date(ano, mes, 0).getDate()) / 7) } as CSSProperties}>
        {/* a chave refaz os dias a cada mês: a entrada recomeça mesmo clicando rápido */}
        <div key={`${ano}-${mes}`} className={`${c.semana} ${deslize.deslize}`} data-dias="" data-sentido={sentido}>
          {Array.from({ length: vazios }, (_, i) => (
            <span key={`v${i}`} data-vazio="" />
          ))}
          {dados.dias.map((d, i) => {
            const passado = d.dia < hoje;
            const miolo = (
              <>
                <span aria-hidden="true">{i + 1}</span>
                <span className={c.pontos} aria-hidden="true">
                  {d.cores.map((cor) => (
                    <i key={cor} data-ponto="" className={c.ponto} style={{ background: coresDaMateria(cor).fundo }} />
                  ))}
                </span>
              </>
            );
            const comum = {
              className: c.dia,
              'aria-label': nomeDoDia(i + 1, mes, d),
              'data-dia': d.dia,
              'data-dourado': d.dourado,
              'data-hoje': d.hoje,
              'data-passado': passado || undefined,
              // o dourado não apaga: é a conquista daquele dia
              style: { '--dia-fundo': d.dourado ? 'var(--ouro)' : passado ? 'transparent' : 'var(--calendario-dia)' } as CSSProperties,
            };
            return aoEscolher ? (
              <button key={d.dia} {...comum} className={`${c.dia} ${a.adesivo} ${a.liso}`} type="button" disabled={desabilitado?.(d.dia) ?? false} onClick={() => aoEscolher(d.dia)}>
                {miolo}
              </button>
            ) : (
              <span key={d.dia} {...comum} role="img">
                {miolo}
              </span>
            );
          })}
        </div>
      </div>
    </div>
  );
}

const mesDe = (dia: string): [number, number] => [Number(dia.slice(0, 4)), Number(dia.slice(5, 7))];

type Props = {
  /** Hoje, AAAA-MM-DD: o calendário abre no mês dele, ou no último visto se a pessoa marcou a caixinha. */
  hoje: string;
  carregar: (ano: number, mes: number, hoje: string) => Promise<Mes>;
  /** O selo do botão Mês. */
  selo: ReactNode;
  /** Clicar num dia: abre a Semana dele (D9). Sem isto, os dias são só leitura. */
  aoEscolherDia?: (dia: string) => void;
};

/** O Popover do botão Mês; clicar num dia fecha o calendário e abre a Semana desse dia. */
export function CalendarioDoMes({ hoje, carregar, selo, aoEscolherDia }: Props) {
  const [aberto, setAberto] = useState(false);
  // ao escolher um dia o foco vai para o título "Semana N", não volta para o botão Mês
  const [devolverFoco, setDevolverFoco] = useState(true);
  const [vista, setVista] = useState<[number, number]>(mesDe(hoje));
  const [carregado, setCarregado] = useState<Carregado>();
  const [erro, setErro] = useState<string>();
  const [ano, mes] = vista;

  useEffect(() => {
    if (!aberto) return;
    let vivo = true;
    setErro(undefined);
    carregar(ano, mes, hoje).then(
      (m) => vivo && setCarregado((antes) => comSentido(antes, { ano, mes, dados: m })),
      (e: unknown) => vivo && setErro(`Não deu para abrir o mês: ${e instanceof Error ? e.message : String(e)}`),
    );
    return () => {
      vivo = false;
    };
  }, [aberto, ano, mes, hoje, carregar]);

  // ficam neste computador, fora do Desfazer, como o menu recolhido: não mudam o plano
  const [lembrar, setLembrar] = useLocalStorage({ key: 'bosco.lembrar-o-mes', defaultValue: false, getInitialValueInEffect: false });
  const [ultimo, setUltimo] = useLocalStorage<[number, number] | null>({ key: 'bosco.ultimo-mes', defaultValue: null, getInitialValueInEffect: false });
  function irPara(m: [number, number]) {
    setVista(m);
    setUltimo(m);
  }

  // abre sem o retrato da vez anterior
  function alternar() {
    if (!aberto) {
      setVista((lembrar && ultimo) || mesDe(hoje));
      setCarregado(undefined);
      setDevolverFoco(true);
    }
    setAberto(!aberto);
  }

  return (
    <Popover opened={aberto} onChange={setAberto} position="bottom" withArrow={false} {...PROPS_DO_POPOVER} returnFocus={devolverFoco} classNames={{ dropdown: c.popover }}>
      <Popover.Target>
        <BotaoAdesivo type="button" selo={selo} onClick={alternar}>
          Mês
        </BotaoAdesivo>
      </Popover.Target>
      <Popover.Dropdown aria-label="Calendário do mês">
        {erro && <Text className={c.erro}>{erro}</Text>}
        {/* o mês de antes fica, com o seu título, até o novo chegar: sem ele a janela some e volta */}
        {!erro && carregado && (
          <GradeDoMes
            {...carregado}
            hoje={hoje}
            aoMudar={(a, m) => irPara([a, m])}
            aoEscolher={
              aoEscolherDia &&
              ((d) => {
                setDevolverFoco(false);
                setAberto(false);
                aoEscolherDia(d);
              })
            }
          />
        )}
        <CaixaDeMarcar
          rotulo="Lembrar o último mês"
          marcada={lembrar}
          aoMarcar={(sim) => {
            setLembrar(sim);
            // desmarcar já volta ao mês de hoje
            irPara(sim ? vista : mesDe(hoje));
          }}
        />
      </Popover.Dropdown>
    </Popover>
  );
}


export const ROTULO_ESCOLHER = 'Escolher no calendário';

type PropsEscolher = {
  /** Hoje, AAAA-MM-DD: o calendário abre no mês dele e dias antes dele não servem. */
  hoje: string;
  /** A data limite do plano (do núcleo): dias depois dela não servem. */
  limite: string;
  carregar: (ano: number, mes: number, hoje: string) => Promise<Mes>;
  aoEscolher: (dia: string) => void;
};

/** O botão de calendário do campo de data: abre o mesmo calendário do Mês num Popover para escolher o dia. */
export function EscolherNoCalendario({ hoje, limite, carregar, aoEscolher }: PropsEscolher) {
  const [aberto, setAberto] = useState(false);
  const [vista, setVista] = useState<[number, number]>(mesDe(hoje));
  const [carregado, setCarregado] = useState<Carregado>();
  const [erro, setErro] = useState<string>();
  const [ano, mes] = vista;

  useEffect(() => {
    if (!aberto) return;
    let vivo = true;
    setErro(undefined);
    carregar(ano, mes, hoje).then(
      (m) => vivo && setCarregado((antes) => comSentido(antes, { ano, mes, dados: m })),
      (e: unknown) => vivo && setErro(`Não deu para abrir o mês: ${e instanceof Error ? e.message : String(e)}`),
    );
    return () => {
      vivo = false;
    };
  }, [aberto, ano, mes, hoje, carregar]);

  return (
    <Popover opened={aberto} onChange={setAberto} position="bottom" withArrow={false} {...PROPS_DO_POPOVER} classNames={{ dropdown: c.popover }}>
      <Popover.Target>
        <ActionIcon
          className={[a.adesivo, h.redondo].join(' ')}
          aria-label={ROTULO_ESCOLHER}
          radius="xl"
          vars={() => ({ root: { '--ai-size': '34px', '--ai-bg': 'var(--fundo-superficie)', '--ai-hover': 'var(--fundo-superficie)', '--ai-color': 'var(--contorno)', '--ai-hover-color': 'var(--contorno)', '--ai-bd': '0 solid transparent' } })}
          onClick={() => {
            if (!aberto) {
              setVista(mesDe(hoje));
              setCarregado(undefined);
            }
            setAberto(!aberto);
          }}
        >
          <CalendarBlankIcon size={20} />
        </ActionIcon>
      </Popover.Target>
      {/* o Esc fecha só o calendário: o evento sobe pelo portal até a janela, que o trataria como "fechar" */}
      <Popover.Dropdown aria-label="Escolher o dia" onKeyDown={(e) => e.key === 'Escape' && e.stopPropagation()}>
        {erro && <Text className={c.erro}>{erro}</Text>}
        {/* o mês de antes fica, com o seu título, até o novo chegar: sem ele a janela some e volta */}
        {!erro && carregado && (
          <GradeDoMes
            {...carregado}
            hoje={hoje}
            aoMudar={(x, m) => setVista([x, m])}
            desabilitado={(d) => d < hoje || d > limite}
            aoEscolher={(d) => {
              setAberto(false);
              aoEscolher(d);
            }}
          />
        )}
      </Popover.Dropdown>
    </Popover>
  );
}
