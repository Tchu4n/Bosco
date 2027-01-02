import { useMergedRef } from '@mantine/hooks';
import { useCallback, useContext, useEffect, useMemo, useRef, useState, type Ref } from 'react';

import { usarAtalhosDeHistorico } from '../atalhos';
import { usarListasDoHoje } from '../componentes/QuestoesDoBloco';
import { Hoje } from './Hoje';
import { fraseDoDia } from './frases';
import { dadosDoDia, titulo, type usarHoje } from './hoje-do-banco';
import { FicouDeOntem } from './modais/FicouDeOntem';
import { DiaCompleto } from './modais/DiaCompleto';
import { AdicionarAssuntos } from './modais/AdicionarAssuntos';
import type { OpcaoMateria } from './modais/formulario';
import type { ItemDoMenu } from './Casca';
import { AvisoDaTela, PendenciasContexto } from './PendenciasContexto';

type Props = {
  /** O que `usarHoje` devolve: o dia lido do banco e as ações sobre ele. */
  estado: ReturnType<typeof usarHoje>;
  aoNavegar: (item: ItemDoMenu, pedido?: { registrar: true }) => void;
  /** Um dia escolhido no Mês: abre a Semana dele. */
  aoEscolherDia: (dia: string) => void;
  /** O título do Hoje, que o App foca quando a pessoa volta pelo menu. */
  refDoTitulo: Ref<HTMLHeadingElement>;
};

/** O Hoje de verdade: o dia do núcleo, marcar tarefa com aviso e Desfazer, atalhos e modais. */
export function HojeDoBanco({ estado, aoNavegar, aoEscolherDia, refDoTitulo }: Props) {
  const { hoje, dia, agora, erro, fecharAviso, arrasto, prender, fecharArrasto, completo, fecharCompleto, ficou, fecharFicou, alternarTarefa, alternarAtividade, desfazer, refazer, reler, perguntarDeNovo } = estado;
  const [adicionando, setAdicionando] = useState<OpcaoMateria>();
  const desfazerSemEspera = useCallback(() => void desfazer(), [desfazer]);
  const refazerSemEspera = useCallback(() => void refazer(), [refazer]);
  usarAtalhosDeHistorico(desfazerSemEspera, refazerSemEspera);
  const pendente = useContext(PendenciasContexto);
  const tituloDaTela = useRef<HTMLHeadingElement>(null);
  const refsDoTitulo = useMergedRef(tituloDaTela, refDoTitulo);
  const { questoes, revisoes } = usarListasDoHoje(pendente, hoje.blocos, () => tituloDaTela.current?.focus());
  const abrirLembrete = pendente?.abrirLembrete;
  // a janela do marcador fechou: se o botão saiu dali (a tarefa mudou de bloco ou o dia virou), o foco não fica no vazio
  const marcador = useRef<string>(undefined);
  const janelaAberta = pendente?.janelaAberta;
  useEffect(() => {
    const assunto = marcador.current;
    if (janelaAberta || assunto === undefined) return;
    marcador.current = undefined;
    // depois do `returnFocus` do Mantine (10 ms); a janela que ainda sai da tela pode ter o foco
    const id = setTimeout(() => {
      const f = document.activeElement;
      if (f && f !== document.body && !f.closest('[aria-modal="true"]')) return;
      const botao = document.querySelector<HTMLElement>(`[aria-label="${CSS.escape(`Anotar questão errada em ${assunto}`)}"]`);
      (botao ?? tituloDaTela.current)?.focus();
    }, 50);
    return () => clearTimeout(id);
  }, [janelaAberta]);
  // a janela "Ficou de ontem" toma a vez do painel do sino, como no "?" da tela
  const fecharPainel = pendente?.fechar;
  useEffect(() => {
    if (ficou) fecharPainel?.();
  }, [ficou, fecharPainel]);
  // o toast do arrasto espera a vez do aviso da marcação e a resposta do "Ficou de ontem";
  // estável entre renders: um objeto novo reiniciaria o prazo dele
  const dadosDoArrasto = useMemo(() => arrasto && { texto: arrasto.texto, desfeito: arrasto.desfeito, aoDesfazer: () => void prender(arrasto) }, [arrasto, prender]);
  const dados = dadosDoDia(
    hoje,
    dia,
    {
      alternar: (t) => void alternarTarefa(t),
      alternarAtividade: (a) => void alternarAtividade(a),
      adicionar: setAdicionando,
      registrarSimulado: () => aoNavegar('Simulados', { registrar: true }),
      anotar:
        abrirLembrete &&
        ((materia, assunto) => {
          marcador.current = assunto;
          abrirLembrete({ materia });
        }),
    },
    agora,
    questoes,
    // vazia e lida ontem (a leitura de hoje falhou) não quer dizer que hoje não há nada
    pendente?.pendencias && (revisoes.size > 0 || estado.diaDasPendencias === dia) ? revisoes : undefined,
  );
  return (
    <>
      <Hoje dados={dados} aoNavegar={aoNavegar} aoEscolherDia={aoEscolherDia} refDoTitulo={refsDoTitulo} aoDesfazer={desfazerSemEspera} aoRefazer={refazerSemEspera} aviso={erro} comJanela={ficou !== undefined} />
      <AvisoDaTela aviso={ficou ? undefined : dadosDoArrasto} aoFechar={fecharArrasto} espera={ficou !== undefined} />
      <DiaCompleto nome={hoje.nome} aberto={completo !== undefined} frase={fraseDoDia(completo ?? dia)} dia={titulo(completo ?? dia)} aoFechar={fecharCompleto} />
      {ficou && (
        <FicouDeOntem
          key={`${ficou.dia}-${ficou.tarefas.length}`}
          dados={ficou}
          aoResolvido={() => {
            fecharFicou();
            fecharAviso(); // outra gravação: o Desfazer dele já não seria da marcação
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
        aoGravado={async () => {
          fecharAviso(); // idem
          await reler();
        }}
      />
    </>
  );
}
