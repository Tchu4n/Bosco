import { Modal, Text } from '@mantine/core';
import { CheckIcon, StarIcon } from '@phosphor-icons/react';

import { BotaoAdesivo } from '../../componentes/BotaoAdesivo';
import { Selo } from '../../componentes/Selo';
import type { Frase } from '../frases';
import c from './Modais.module.css';

type Props = {
  aberto: boolean;
  /** O nome da pessoa; vazio, a janela parabeniza sem nome. */
  nome?: string;
  frase: Frase;
  /** O dia por extenso, como o título do Hoje: "Segunda, 11 de janeiro". */
  dia: string;
  aoFechar: () => void;
};

/** "Dia completo!" (docs/design/telas/Hoje — dia completo.png): abre uma vez, na marcação que fecha o dia. */
export function DiaCompleto({ aberto, nome, frase, dia, aoFechar }: Props) {
  return (
    <Modal
      opened={aberto}
      onClose={aoFechar}
      centered
      withCloseButton={false}
      title={
        <span className={c.completoTitulo}>
          <Selo Icone={StarIcon} cor="var(--fundo-superficie)" tamanho={52} />
          Dia completo!
        </span>
      }
      classNames={{ header: c.completoTopo, title: c.completoTituloCaixa, body: c.completoCorpo }}
    >
      <Text className={c.completoParabens}>Parabéns{nome ? `, ${nome}` : ''}. Você fez tudo o que estava planejado para hoje.</Text>
      <div className={c.completoFrase}>
        <Text className={c.completoFraseTexto}>“{frase.texto}”</Text>
        <Text className={c.completoFraseAutor}>— {frase.autor}</Text>
      </div>
      <Text className={c.completoDourado}>{dia} ficou dourado no calendário.</Text>
      <BotaoAdesivo type="button" tipo="aceitar" Icone={CheckIcon} onClick={aoFechar}>
        Fechar
      </BotaoAdesivo>
    </Modal>
  );
}
