import { useCallback, useMemo, useState } from 'react';

import { Aviso } from '../componentes/Aviso';
import { usarAtalhosDeHistorico } from '../atalhos';
import { Hoje } from './Hoje';
import { dadosDoDia, type usarHoje } from './hoje-do-banco';
import { AdicionarAssuntos } from './modais/AdicionarAssuntos';
import type { OpcaoMateria } from './modais/formulario';

type Props = {
  /** O que `usarHoje` devolve: o dia lido do banco e as ações sobre ele. */
  estado: ReturnType<typeof usarHoje>;
};

/** O Hoje de verdade: o dia do núcleo, marcar tarefa com aviso e Desfazer, atalhos e modais. */
export function HojeDoBanco({ estado }: Props) {
  const { hoje, dia, erro, aviso, fecharAviso, alternarTarefa, desfazer, refazer, reler } = estado;
  const [adicionando, setAdicionando] = useState<OpcaoMateria>();
  const desfazerSemEspera = useCallback(() => void desfazer(), [desfazer]);
  const refazerSemEspera = useCallback(() => void refazer(), [refazer]);
  usarAtalhosDeHistorico(desfazerSemEspera, refazerSemEspera);
  // estável entre renders: um objeto novo reiniciaria o prazo do aviso
  const dadosDoAviso = useMemo(() => aviso && { texto: aviso.texto, aoDesfazer: desfazerSemEspera }, [aviso, desfazerSemEspera]);
  const dados = dadosDoDia(hoje, dia, {
    alternar: (t) => void alternarTarefa(t),
    adicionar: setAdicionando,
  });
  return (
    <>
      <Hoje dados={dados} aoDesfazer={desfazerSemEspera} aoRefazer={refazerSemEspera} aviso={erro} />
      <Aviso aviso={dadosDoAviso} aoFechar={fecharAviso} />
      <AdicionarAssuntos materia={adicionando} aoFechar={() => setAdicionando(undefined)} aoGravado={reler} />
    </>
  );
}
