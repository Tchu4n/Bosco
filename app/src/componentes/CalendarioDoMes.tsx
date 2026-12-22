import { Popover, Text } from '@mantine/core';
import { CaretLeftIcon, CaretRightIcon } from '@phosphor-icons/react';
import { useEffect, useState, type CSSProperties, type ReactNode } from 'react';

import type { Mes } from '../bindings';
import { BotaoAdesivo } from './BotaoAdesivo';
import { BotaoRedondo } from './BotaoRedondo';
import c from './CalendarioDoMes.module.css';
import { coresDaMateria } from './materia';

// Nomes e letras são apresentação; quais dias são dourados, hoje ou coloridos vem de `mes`.
const MESES = ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'];
const LETRAS = ['S', 'T', 'Q', 'Q', 'S', 'S', 'D'];

/** Esc fecha, o Tab fica dentro do calendário (ele abre num portal) e o foco volta para o botão Mês. */
export const PROPS_DO_POPOVER = { closeOnEscape: true, trapFocus: true, returnFocus: true } as const;

type Carregado = { ano: number; mes: number; dados: Mes };

/** Só os dados do mês que está na vista: nunca o mês anterior sob o título novo. */
export const dadosDaVista = (c: Carregado | undefined, ano: number, mes: number) => (c && c.ano === ano && c.mes === mes ? c.dados : undefined);

type GradeProps = {
  ano: number;
  mes: number;
  dados: Mes;
  /** Pede o mês vizinho (já com o ano ajustado). */
  aoMudar: (ano: number, mes: number) => void;
};

function nomeDoDia(numero: number, mes: number, d: { dourado: boolean; hoje: boolean; cores: string[] }) {
  const partes = [`${numero} de ${MESES[mes - 1] ?? ''}`];
  if (d.dourado) partes.push('dourado');
  if (d.hoje) partes.push('hoje');
  if (d.cores.length > 0) partes.push(`${d.cores.length} ${d.cores.length === 1 ? 'matéria' : 'matérias'}`);
  return partes.join(', ');
}

/** O miolo do calendário: título, setas, letras e dias (docs/design/telas/Hoje — calendário aberto.png). */
export function GradeDoMes({ ano, mes, dados, aoMudar }: GradeProps): ReactNode {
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
        {Array.from({ length: vazios }, (_, i) => (
          <span key={`v${i}`} data-vazio="" />
        ))}
        {dados.dias.map((d, i) => (
          <span
            key={d.dia}
            className={c.dia}
            role="img"
            aria-label={nomeDoDia(i + 1, mes, d)}
            data-dia={d.dia}
            data-dourado={d.dourado}
            data-hoje={d.hoje}
            style={{ '--dia-fundo': d.dourado ? 'var(--ouro)' : 'var(--calendario-dia)' } as CSSProperties}
          >
            <span aria-hidden="true">{i + 1}</span>
            <span className={c.pontos} aria-hidden="true">
              {d.cores.map((cor) => (
                <i key={cor} data-ponto="" className={c.ponto} style={{ background: coresDaMateria(cor).fundo }} />
              ))}
            </span>
          </span>
        ))}
      </div>
    </div>
  );
}

type Props = {
  /** Hoje, AAAA-MM-DD: o calendário abre no mês dele. */
  hoje: string;
  carregar: (ano: number, mes: number, hoje: string) => Promise<Mes>;
  /** O selo do botão Mês. */
  selo: ReactNode;
};

/** O Popover do botão Mês. Clicar num dia não faz nada por enquanto (na fatia 3 abre a Semana). */
export function CalendarioDoMes({ hoje, carregar, selo }: Props) {
  const [aberto, setAberto] = useState(false);
  const [vista, setVista] = useState<[number, number]>([Number(hoje.slice(0, 4)), Number(hoje.slice(5, 7))]);
  const [carregado, setCarregado] = useState<Carregado>();
  const [erro, setErro] = useState<string>();
  const [ano, mes] = vista;

  useEffect(() => {
    if (!aberto) return;
    let vivo = true;
    setErro(undefined);
    carregar(ano, mes, hoje).then(
      (m) => vivo && setCarregado({ ano, mes, dados: m }),
      (e: unknown) => vivo && setErro(`Não deu para abrir o mês: ${e instanceof Error ? e.message : String(e)}`),
    );
    return () => {
      vivo = false;
    };
  }, [aberto, ano, mes, hoje, carregar]);

  const dados = dadosDaVista(carregado, ano, mes);
  // sempre abre no mês de hoje, sem o retrato da vez anterior
  function alternar() {
    if (!aberto) {
      setVista([Number(hoje.slice(0, 4)), Number(hoje.slice(5, 7))]);
      setCarregado(undefined);
    }
    setAberto(!aberto);
  }

  return (
    <Popover opened={aberto} onChange={setAberto} position="bottom" withArrow={false} {...PROPS_DO_POPOVER} classNames={{ dropdown: c.popover }}>
      <Popover.Target>
        <BotaoAdesivo type="button" selo={selo} onClick={alternar}>
          Mês
        </BotaoAdesivo>
      </Popover.Target>
      <Popover.Dropdown aria-label="Calendário do mês">
        {erro && <Text className={c.erro}>{erro}</Text>}
        {dados && <GradeDoMes ano={ano} mes={mes} dados={dados} aoMudar={(a, m) => setVista([a, m])} />}
      </Popover.Dropdown>
    </Popover>
  );
}
