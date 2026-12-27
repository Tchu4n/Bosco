import { useCallback, useMemo, useState, type Ref } from 'react';

import { Aviso } from '../componentes/Aviso';
import { usarAtalhosDeHistorico } from '../atalhos';
import { Hoje } from './Hoje';
import { fraseDoDia } from './frases';
import { dadosDoDia, titulo, type usarHoje } from './hoje-do-banco';
import { FicouDeOntem } from './modais/FicouDeOntem';
import { DiaCompleto } from './modais/DiaCompleto';
import { AdicionarAssuntos } from './modais/AdicionarAssuntos';
import type { OpcaoMateria } from './modais/formulario';
import type { ItemDoMenu } from './Casca';

type Props = {
  /** O que `usarHoje` devolve: o dia lido do banco e as ações sobre ele. */
  estado: ReturnType<typeof usarHoje>;
  aoNavegar: (item: ItemDoMenu) => void;
  /** Um dia escolhido no Mês: abre a Semana dele. */
  aoEscolherDia: (dia: string) => void;
  /** O título do Hoje, que o App foca quando a pessoa volta pelo menu. */
  refDoTitulo: Ref<HTMLHeadingElement>;
};

/** O Hoje de verdade: o dia do núcleo, marcar tarefa com aviso e Desfazer, atalhos e modais. */
export function HojeDoBanco({ estado, aoNavegar, aoEscolherDia, refDoTitulo }: Props) {
  const { hoje, dia, agora, erro, aviso, fecharAviso, arrasto, prender, fecharArrasto, completo, fecharCompleto, ficou, fecharFicou, alternarTarefa, alternarAtividade, desfazer, refazer, reler, perguntarDeNovo } = estado;
  const [adicionando, setAdicionando] = useState<OpcaoMateria>();
  const desfazerSemEspera = useCallback(() => void desfazer(), [desfazer]);
  const refazerSemEspera = useCallback(() => void refazer(), [refazer]);
  usarAtalhosDeHistorico(desfazerSemEspera, refazerSemEspera);
  // estável entre renders: um objeto novo reiniciaria o prazo do aviso
  const dadosDoAviso = useMemo(() => aviso && { texto: aviso.texto, aoDesfazer: desfazerSemEspera }, [aviso, desfazerSemEspera]);
  // o toast do arrasto espera a vez do aviso da marcação e a resposta do "Ficou de ontem"
  const dadosDoArrasto = useMemo(() => arrasto && { texto: arrasto.texto, desfeito: arrasto.desfeito, aoDesfazer: () => void prender(arrasto) }, [arrasto, prender]);
  const dados = dadosDoDia(
    hoje,
    dia,
    {
      alternar: (t) => void alternarTarefa(t),
      alternarAtividade: (a) => void alternarAtividade(a),
      adicionar: setAdicionando,
    },
    agora,
  );
  return (
    <>
      <Hoje dados={dados} aoNavegar={aoNavegar} aoEscolherDia={aoEscolherDia} refDoTitulo={refDoTitulo} aoDesfazer={desfazerSemEspera} aoRefazer={refazerSemEspera} aviso={erro} comJanela={ficou !== undefined} />
      <Aviso aviso={dadosDoAviso ?? (ficou ? undefined : dadosDoArrasto)} aoFechar={dadosDoAviso ? fecharAviso : fecharArrasto} />
      <DiaCompleto nome={hoje.nome} aberto={completo !== undefined} frase={fraseDoDia(completo ?? dia)} dia={titulo(completo ?? dia)} aoFechar={fecharCompleto} />
      {ficou && (
        <FicouDeOntem
          key={`${ficou.dia}-${ficou.tarefas.length}`}
          dados={ficou}
          aoResolvido={() => {
            fecharFicou();
            void reler();
          }}
        />
      )}
      <AdicionarAssuntos
        materia={adicionando}
        aoFechar={() => {
          setAdicionando(undefined);
          // aqui a recusa `ontem_sem_resposta` não tem "Ir para o Hoje": a pergunta é refeita ao fechar (o núcleo só a devolve se vale)
          perguntarDeNovo();
          void reler();
        }}
        aoGravado={async () => void (await reler())}
      />
    </>
  );
}
