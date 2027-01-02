import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { recusarArrastos } from './arrasto';
import { commands, type Modelo, type Rascunho_Serialize } from './bindings';
import { tema, variaveisMantine } from './tema/mantine';
import { Assistente } from './telas/assistente/Assistente';
import { Casca, type ItemDoMenu } from './telas/Casca';
import { ConfiguracaoDoBanco } from './telas/Configuracao';
import { criarConfiguracao } from './telas/configuracao-do-banco';
import { escolherTela, mostraHojeVazio } from './telas/escolher-tela';
import { dataLocal, usarHoje } from './telas/hoje-do-banco';
import { HojeDoBanco } from './telas/HojeDoBanco';
import { HojeVazio } from './telas/HojeVazio';
import { criarNavegacao } from './telas/navegacao';
import { Pendencias } from './telas/Pendencias';
import { ProvedorDePendencias } from './telas/PendenciasContexto';
import { criarSemana } from './telas/semana-do-banco';
import { SemanaDoBanco } from './telas/Semana';
import { Simulados } from './telas/Simulados';

const mensagem = (e: unknown) => (e instanceof Error ? e.message : String(e));

function App() {
  const estado = usarHoje();
  const { hoje, carregado, erro, desfazer, refazer, reler, fecharAviso, perguntarDeNovo, gravarLembrete } = estado;
  // O rascunho do assistente: `lido` espera a primeira resposta de `rascunho()` (o cartão do Hoje vazio
  // depende dele); `assistente` é o rascunho com que o assistente está aberto.
  const [rascunho, setRascunho] = useState<{ lido: boolean; valor?: Rascunho_Serialize }>({ lido: false });
  const [assistente, setAssistente] = useState<Rascunho_Serialize>();
  const [erroDoAssistente, setErroDoAssistente] = useState<string>();
  // o que o Perfil não gravou: avisado na Configuração ou na página para onde a pessoa foi
  const [doPerfil, setDoPerfil] = useState<string>();
  // a tela aberta pelo menu; a loja da Semana vive aqui para o cartão "Semana reorganizada" durar
  // enquanto o app está aberto (D8), indo e voltando do Hoje
  const [aberta, setAberta] = useState<ItemDoMenu>('Hoje');
  const [semana] = useState(() => criarSemana(commands));
  // a página Simulados abre já com a janela de registrar
  const [registrar, setRegistrar] = useState(false);
  // uma gravação na Configuração atinge o Hoje (relido, com o "Ficou de ontem") e o cartão da Semana (D8)
  const [configuracao] = useState(() =>
    criarConfiguracao(commands, async () => {
      fecharAviso(); // o do lembrete: o Desfazer dele passaria a desfazer esta gravação
      semana.tirarCartao();
      perguntarDeNovo();
      await reler();
    }),
  );

  const tela = escolherTela({ carregado, erro, situacao: hoje.situacao, rascunhoLido: rascunho.lido, assistenteAberto: assistente !== undefined, aberta });

  // o título do Hoje (ou do Hoje vazio) e o pedido de foco nele, depois de a tela aparecer pelo menu
  const tituloDoHoje = useRef<HTMLHeadingElement>(null);
  const [focoNoHoje, setFocoNoHoje] = useState(0);
  useEffect(() => {
    if (focoNoHoje > 0) tituloDoHoje.current?.focus();
  }, [focoNoHoje]);
  const nav = useMemo(
    () => criarNavegacao({ loja: semana, reler, desfazer, refazer, setAberta, focarHoje: () => setFocoNoHoje((n) => n + 1), abrirConfiguracao: configuracao.abrir, fecharAviso, pedirRegistro: setRegistrar, perguntarDeNovo }),
    [semana, configuracao, reler, desfazer, refazer, fecharAviso, perguntarDeNovo],
  );

  // um lembrete não muda o plano: o cartão "Semana reorganizada" fica, e só o toast dela sai (D17 do plano 12)
  const lembreteGravado = useCallback(async () => {
    semana.fecharToast();
    if (aberta === 'Configuração') await configuracao.atualizar();
  }, [semana, configuracao, aberta]);

  // o mesmo caminho serve os simulados: o aviso com Desfazer é o do lembrete
  const gravarSimulado = useCallback((comando: () => Promise<unknown>, texto: string, aoRecusar?: (codigo: string) => void) => gravarLembrete(comando, texto, lembreteGravado, aoRecusar), [gravarLembrete, lembreteGravado]);

  // pedida pelo sino: a página recomeça (filtro em "Todas"), também se já estava aberta
  const [pedidaPeloSino, setPedidaPeloSino] = useState(0);
  const abrirPendencias = useCallback(() => {
    setPedidaPeloSino((n) => n + 1);
    nav.navegar('Pendências');
  }, [nav]);

  // ao sair de outra página, o aviso do Perfil não vai junto
  useEffect(
    () => () => {
      if (aberta !== 'Configuração') setDoPerfil(undefined);
    },
    [aberta],
  );

  // O rascunho só importa sem plano. Lê uma vez; ao sair do assistente o app já tem o rascunho gravado.
  // Falha na leitura = sem rascunho.
  useEffect(() => {
    if (!carregado || tela === 'hoje' || rascunho.lido) return;
    let vivo = true;
    commands.rascunho().then(
      (r) => vivo && setRascunho({ lido: true, valor: r ?? undefined }),
      () => vivo && setRascunho({ lido: true }),
    );
    return () => {
      vivo = false;
    };
  }, [carregado, tela, rascunho.lido]);

  async function escolher(modelo: Modelo) {
    setErroDoAssistente(undefined);
    try {
      setAssistente(await commands.novoRascunho(modelo, dataLocal()));
    } catch (e) {
      setErroDoAssistente(`Não deu para abrir o assistente: ${mensagem(e)}`);
    }
  }

  function desenhar() {
    switch (tela) {
      case 'espera':
        return null;
      case 'so-aviso':
        return <Casca pilulas={[]} atalhos={false} aviso={erro} />;
      case 'assistente':
        return (
          assistente && (
            <Assistente
              rascunho={assistente}
              aoSair={(r) => {
                setRascunho({ lido: true, valor: r });
                setAssistente(undefined);
              }}
              aoComecar={async () => {
                // antes de reler: o assistente aberto pela Configuração sem plano termina no Hoje, sem passar por ela
                setAberta('Hoje');
                await reler();
                setRascunho({ lido: true });
                setAssistente(undefined);
              }}
            />
          )
        );
      case 'hoje-vazio':
        return (
          <HojeVazio
            temRascunho={rascunho.valor !== undefined}
            etapa={rascunho.valor === undefined ? undefined : { atual: Math.min(rascunho.valor.passo, 5), total: 5 }}
            aoEscolher={(modelo) => void escolher(modelo)}
            aoContinuar={() => setAssistente(rascunho.valor)}
            aoDesfazer={() => void nav.desfazerTudo()}
            aoRefazer={() => void nav.refazerTudo()}
            aviso={erroDoAssistente ?? erro ?? doPerfil}
            aoNavegar={nav.navegar}
            ativo={aberta}
            refDoTitulo={tituloDoHoje}
          />
        );
      case 'hoje':
        return <HojeDoBanco estado={{ ...estado, erro: erro ?? doPerfil, desfazer: nav.desfazerTudo, refazer: nav.refazerTudo }} aoNavegar={nav.navegar} aoEscolherDia={nav.abrirSemana} refDoTitulo={tituloDoHoje} />;
      case 'configuracao':
        return <ConfiguracaoDoBanco loja={configuracao} recusaDoPerfil={doPerfil} aoAvisarPerfil={setDoPerfil} aoNavegar={nav.navegar} refDoTitulo={tituloDoHoje} />;
      case 'pendencias':
        return <Pendencias key={pedidaPeloSino} semPlano={mostraHojeVazio(hoje.situacao)} aoMontarPlano={nav.montarGrade} aoNavegar={nav.navegar} refDoTitulo={tituloDoHoje} aoDesfazer={() => void nav.desfazerTudo()} aoRefazer={() => void nav.refazerTudo()} aviso={erro ?? doPerfil} />;
      case 'simulados':
        return (
          <Simulados
            lidos={estado.simulados}
            gravar={gravarSimulado}
            registrar={registrar}
            semPlano={mostraHojeVazio(hoje.situacao)}
            aoMontarPlano={nav.montarGrade}
            aoNavegar={nav.navegar}
            refDoTitulo={tituloDoHoje}
            aoDesfazer={() => void nav.desfazerTudo()}
            aoRefazer={() => void nav.refazerTudo()}
            aviso={erro ?? doPerfil}
          />
        );
      case 'semana':
        return <SemanaDoBanco loja={semana} aviso={erro ?? doPerfil} voltar={nav.voltarNaSemana} reorganizada={nav.reorganizada} semPlano={mostraHojeVazio(hoje.situacao)} aoMontarGrade={nav.montarGrade} aoNavegar={nav.navegar} aoEscolherDia={nav.abrirSemana} />;
    }
  }

  return (
    <ProvedorDePendencias estado={estado} desfazer={nav.desfazerTudo} aoGravar={lembreteGravado} abrirPagina={abrirPendencias}>
      {desenhar()}
    </ProvedorDePendencias>
  );
}

recusarArrastos(document);

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <App />
      </MantineProvider>
    </StrictMode>,
  );
}
