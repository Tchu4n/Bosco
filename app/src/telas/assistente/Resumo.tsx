import { CalendarBlankIcon, FlagBannerIcon, PencilSimpleIcon, SunIcon } from '@phosphor-icons/react';
import type { Icon } from '@phosphor-icons/react';
import { Text } from '@mantine/core';

import type { Previa_Serialize, Rascunho_Serialize } from '../../bindings';
import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import c from './Assistente.module.css';
import { AvisoDoFim } from './Previa';
import { frasesDoFim, mensagemDoErro, passoDoErro } from './textos';
import { resumoDaSemana, resumoDasFases, resumoDosBlocos } from './itens-do-resumo';

type Props = { r: Rascunho_Serialize; previa?: Previa_Serialize; /** Os erros da conferência de todos os passos. */ erros: string[]; aoAjustar: (passo: number) => void };

type Item = { titulo: string; texto: string; Icone: Icon; passo?: number };

/** Resumo: o que veio pronto, cada item com Ajustar (D6: volta ao passo do assistente). */
export function Resumo({ r, previa, erros, aoAjustar }: Props) {
  const itens: Item[] = [
    { titulo: 'Sua semana', texto: previa ? resumoDaSemana(previa, r.blocos) : '', Icone: CalendarBlankIcon, passo: 4 },
    { titulo: 'Fases', texto: previa ? resumoDasFases(previa) : '', Icone: FlagBannerIcon, passo: 2 },
    { titulo: 'Blocos', texto: resumoDosBlocos(r), Icone: SunIcon, passo: 4 },
  ];
  const naoCabe = frasesDoFim(previa?.fim, r);
  return (
    <div className={c.lista}>
      {[...new Set(erros)].map((codigo) => {
        const passo = passoDoErro(codigo);
        return (
          <section key={codigo} className={c.erroDoResumo} aria-label="Falta acertar">
            <Text className={c.erro}>{mensagemDoErro(codigo)}</Text>
            {passo !== undefined && (
              <BotaoAdesivo type="button" tamanhoSelo={22} Icone={PencilSimpleIcon} aria-label={`Ajustar: ${mensagemDoErro(codigo)}`} onClick={() => aoAjustar(passo)}>
                Ajustar
              </BotaoAdesivo>
            )}
          </section>
        );
      })}
      {naoCabe.length > 0 && (
        <section aria-label="Não cabe">
          <AvisoDoFim frases={naoCabe}>
            <BotaoAdesivo type="button" tamanhoSelo={22} Icone={PencilSimpleIcon} aria-label={`Ajustar: ${naoCabe[0]}`} onClick={() => aoAjustar(4)}>
              Ajustar
            </BotaoAdesivo>
          </AvisoDoFim>
        </section>
      )}
      {itens.map(({ titulo, texto, Icone, passo }) => (
        <section key={titulo} className={c.itemDoResumo} aria-label={titulo}>
          <Icone size={24} />
          <div className={c.textoDoResumo}>
            <div className={c.tituloDoResumo}>{titulo}</div>
            <div className={c.dica}>{texto}</div>
          </div>
          {passo !== undefined && (
            <BotaoAdesivo type="button" Icone={PencilSimpleIcon} aria-label={`Ajustar ${titulo}`} onClick={() => aoAjustar(passo)}>
              Ajustar
            </BotaoAdesivo>
          )}
        </section>
      ))}
    </div>
  );
}
