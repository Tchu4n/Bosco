import { Text, Title } from '@mantine/core';
import type { Ref } from 'react';
import { ArrowRightIcon, CheckIcon, ClockCounterClockwiseIcon, ConfettiIcon, InfoIcon, PencilSimpleIcon } from '@phosphor-icons/react';

import type { Modelo } from '../bindings';
import { BotaoAdesivo } from '../componentes/BotaoAdesivo';
import { Casca, type ItemDoMenu } from './Casca';
import c from './HojeVazio.module.css';

type Props = {
  /** Há um assistente começado e não terminado (o comando `rascunho` não devolveu nulo). */
  temRascunho: boolean;
  /** "Usar modelo ENEM" e "Criar do zero": abrem o assistente no modelo escolhido. */
  aoEscolher: (modelo: Modelo) => void;
  /** "Continuar configuração": reabre o assistente onde parou. */
  aoContinuar: () => void;
  /** A etapa em que a pessoa parou, para a frase do cartão; sem ela, a frase não cita a etapa. */
  etapa?: { atual: number; total: number };
  aoDesfazer?: () => void;
  aoRefazer?: () => void;
  aviso?: string;
  /** O menu: Hoje, Calendário ou Configuração. */
  aoNavegar?: (item: ItemDoMenu) => void;
  /** O item marcado no menu: o convite também é o da Configuração sem plano. */
  ativo?: ItemDoMenu;
  /** O título, que recebe o foco quando a pessoa chega pelo menu ou pelo "Montar grade". */
  refDoTitulo?: Ref<HTMLHeadingElement>;
};

/** Hoje sem plano (docs/design/telas/Hoje — vazio*.png). Só mostra o que recebe. */
export function HojeVazio({ temRascunho, aoEscolher, aoContinuar, etapa, aoDesfazer, aoRefazer, aviso, aoNavegar, ativo, refDoTitulo }: Props) {
  return (
    <Casca pilulas={[['Plano ainda não criado', InfoIcon]]} naoLidas={0} atalhos={false} ativo={ativo} aoNavegar={aoNavegar} aoDesfazer={aoDesfazer} aoRefazer={aoRefazer} aviso={aviso}>
      <Title order={1} className={`${c.titulo} foco`} ref={refDoTitulo} tabIndex={-1}>
        Boas-vindas ao Bosco
      </Title>
      <section className={c.cartao}>
        <div className={c.icone}>{temRascunho ? <ClockCounterClockwiseIcon size={44} /> : <ConfettiIcon size={44} />}</div>
        <Title order={2} className={c.chamada}>
          {temRascunho ? 'Seu plano está quase pronto' : 'Seu dia ainda está em branco'}
        </Title>
        <Text className={c.frase}>
          {temRascunho
            ? `${etapa ? `Você parou na etapa ${etapa.atual} de ${etapa.total}. ` : 'Você parou no meio da configuração. '}O que já respondeu está guardado.`
            : 'Comece pelo modelo ENEM: matérias, blocos e grade já vêm prontos. Dá para mudar tudo depois.'}
        </Text>
        <div className={c.botoes}>
          {temRascunho ? (
            <BotaoAdesivo tipo="aceitar" Icone={ArrowRightIcon} onClick={aoContinuar}>
              Continuar configuração
            </BotaoAdesivo>
          ) : (
            <>
              <BotaoAdesivo tipo="aceitar" Icone={CheckIcon} onClick={() => aoEscolher('Enem')}>
                Usar modelo ENEM
              </BotaoAdesivo>
              <BotaoAdesivo Icone={PencilSimpleIcon} onClick={() => aoEscolher('DoZero')}>
                Criar do zero
              </BotaoAdesivo>
            </>
          )}
        </div>
      </section>
    </Casca>
  );
}
