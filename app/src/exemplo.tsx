// Página de exemplo (exemplo.html): a tela Hoje com os dados do FigCraft, para o teste visual.
// Fica fora do app: o app (index.html) só lê o banco.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode, useEffect, useState, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { Configuracao } from './telas/Configuracao';
import { configuracaoExemplo } from './telas/configuracao-exemplo';
import { Hoje } from './telas/Hoje';
import { Aviso } from './componentes/Aviso';
import { HistoricoDeAlteracoes } from './componentes/HistoricoDeAlteracoes';
import { BotoesView } from './componentes/BotoesDaJanela';
import type { Acao, DiaDoMes, Efeito_Serialize, LinhaDoHistorico, OpcaoDeAlcance_Serialize } from './bindings';
import { frases } from './telas/frases';
import { DiaCompleto } from './telas/modais/DiaCompleto';
import { JanelaFicouDeOntem } from './telas/modais/FicouDeOntem';
import { hojeAtrasadaExemplo, hojeExemplo } from './telas/hoje-exemplo';
import { Casca, type ItemDoMenu } from './telas/Casca';
import { PendenciasContexto } from './telas/PendenciasContexto';
import { linhasDoExemplo, pendenciasExemplo } from './telas/pendencias-exemplo';
import { Semana } from './telas/Semana';
import { semanaCheiaExemplo, semanaEditarExemplo, semanaExemplo, semanaTrocadaExemplo } from './telas/semana-exemplo';
import { JanelaAplicarATroca } from './telas/modais/AplicarATroca';
import { Selo } from './componentes/Selo';
import blocoCss from './componentes/Bloco.module.css';
import { ChartBarIcon } from '@phosphor-icons/react';

// `?cena=1405`: "Hoje — 14_05, manhã não terminou", com o toast do arrasto.
const cena1405 = new URLSearchParams(window.location.search).get('cena') === '1405';

// `?cena=ficou`: "Hoje — ficou de ontem", a janela de uma tarefa sobre o Hoje de terça, 12 de janeiro.
const cenaFicou = new URLSearchParams(window.location.search).get('cena') === 'ficou';
const ficouExemplo = {
  dia: '2027-01-11',
  tarefas: [{ tarefa: { dia: '2027-01-11', bloco: 0, assunto: 1, parte: 1 }, nome: 'Razão e proporção — 15 questões', materia: 'Matemática', materia_cor: 'materia/mat', minutos: 70, padrao: 'TempoLivre' as const, tempo_livre: ['2027-01-16', 1] satisfies [string, number] }],
  tempo_livre: ['2027-01-16', 1] satisfies [string, number],
  blocos: [{ desde: '2027-01-12', nomes: ['Manhã', 'Tarde', 'Noite'] }],
  blocos_acabados: [],
  limite: '2027-08-08',
};

// `?cena=calendario`: "Hoje — calendário aberto" (janeiro de 2027). O calendário abre no mês de hoje, que
// vem do relógio: a cena fixa o relógio em 11/01/2027 e responde ao comando `mes`. O popover abre com
// um clique no botão Mês (o script de captura clica).
// `?cena=completo`: "Hoje — dia completo", a janela aberta. `?cena=ficouvarias`: "Hoje — ficou de ontem,
// várias tarefas". `?cena=janela`: a barra de título com os botões da janela, que o modo `teste` esconde (D8).
const cena = new URLSearchParams(window.location.search).get('cena');
if (cena === 'calendario') {
  const RealDate = Date;
  const fixa = new RealDate(2027, 0, 11, 6, 12).getTime();
  class DataFixa extends RealDate {
    constructor(...a: unknown[]) {
      // @ts-expect-error repassa os argumentos do Date; sem argumentos, é o relógio fixo
      super(...(a.length === 0 ? [fixa] : a));
    }
    static now() {
      return fixa;
    }
  }
  window.Date = DataFixa as DateConstructor;
  const cores = ['materia/mat', 'materia/fis', 'materia/bio'];
  const dias: DiaDoMes[] = Array.from({ length: 31 }, (_, i) => {
    const n = i + 1;
    const semana = new RealDate(2027, 0, n).getDay(); // 0 = domingo
    return {
      dia: `2027-01-${String(n).padStart(2, '0')}`,
      dourado: [4, 5, 7].includes(n),
      hoje: n === 11,
      cores: semana === 0 ? [] : semana === 6 ? ['materia/mat'] : cores.slice(0, 1 + ((n + semana) % 3)),
    };
  });
  mockIPC((cmd) => (cmd === 'mes' ? { dias, anterior: false, seguinte: true } : null));
}

const ficouVarias = {
  dia: '2027-01-11',
  tarefas: [
    { tarefa: { dia: '2027-01-11', bloco: 0, assunto: 1, parte: 1 }, nome: 'Razão e proporção — 15 questões', materia: 'Matemática', materia_cor: 'materia/mat', minutos: 70, padrao: 'TempoLivre' as const, tempo_livre: ['2027-01-16', 1] satisfies [string, number] },
    { tarefa: { dia: '2027-01-11', bloco: 0, assunto: 2, parte: 1 }, nome: 'Escalas termométricas', materia: 'Física', materia_cor: 'materia/fis', minutos: 60, padrao: 'FilaAnda' as const, tempo_livre: null },
    { tarefa: { dia: '2027-01-11', bloco: 1, assunto: 3, parte: 1 }, nome: 'Citoplasma 1 e 2', materia: 'Biologia', materia_cor: 'materia/bio', minutos: 90, padrao: 'TempoLivre' as const, tempo_livre: ['2027-01-16', 1] satisfies [string, number] },
  ],
  tempo_livre: ['2027-01-16', 1] satisfies [string, number],
  blocos: [{ desde: '2027-01-12', nomes: ['Manhã', 'Tarde', 'Noite'] }],
  blocos_acabados: [],
  limite: '2027-08-08',
};

// Os botões da janela entram no cabeçalho por um portal: o `BotoesDaJanela` de verdade some em `teste`.
function BotoesNoCabecalho() {
  const [alvo, setAlvo] = useState<Element | null>(null);
  useEffect(() => setAlvo(document.querySelector('[class*="acoes"]')), []); // só existe depois do primeiro desenho do Hoje
  return alvo ? createPortal(<BotoesView janela={{ minimize: () => undefined, toggleMaximize: () => undefined, close: () => undefined }} maximizada={false} />, alvo) : null;
}

// `?cena=semana` ("Semana", com o menu do dia aberto no sábado), `?cena=semana-trocados` ("Semana — dois dias
// trocados", com o toast), `?cena=semana-cheio` ("Semana — dia cheio") e `?cena=semana-vazio`. As Metas da semana, o selo do sino, a linha "ENEM 2009 · 08:00" e o texto do
// cartão "Semana reorganizada" vêm de outras fatias: a cena os desenha como o PNG, sem `mask` (D10).
// As Metas da semana do PNG (a fatia das Metas ainda não existe): três barras de 220.
function MetasDoExemplo() {
  const barras: [string, number, number, string, number?][] = [
    ['Questões da semana', 20, 60, 'var(--grafico-serie-2)', 10],
    ['Questões de Mat', 12, 30, 'var(--materia-mat)', 5],
    ['Isolada de humanas', 0, 1, 'var(--materia-hum)'],
  ];
  return (
    <section className={blocoCss.bloco} style={{ width: 742, boxSizing: 'border-box', display: 'flex', gap: 24, paddingBottom: 14 }}>
      <div className={blocoCss.etiqueta}>
        <Selo Icone={ChartBarIcon} cor="var(--selo-metas)" />
        Metas da semana
      </div>
      {barras.map(([nome, feito, total, cor, esperado]) => (
        <div key={nome} style={{ width: 220 }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 15, fontWeight: 800, lineHeight: '20px' }}>
            <span>{nome}</span>
            <span>
              {feito} / {total}
            </span>
          </div>
          <div style={{ position: 'relative', height: 16, marginTop: 6, borderRadius: 99, overflow: 'visible', background: 'var(--fundo-superficie)' }}>
            <div style={{ width: Math.max(Math.round((220 * feito) / total), 8), height: 16, borderRadius: '99px 0 0 99px', background: cor }} />
            <div style={{ position: 'absolute', inset: 0, borderRadius: 99, boxShadow: 'inset 0 0 0 2px var(--contorno)' }} />
            {esperado !== undefined && <div style={{ position: 'absolute', left: Math.round((220 * esperado) / total) - 1, top: -5, width: 3, height: 26, borderRadius: 2, background: 'var(--contorno)' }} />}
          </div>
          {esperado !== undefined && <div style={{ marginTop: 6, fontSize: 12, fontWeight: 600, lineHeight: '18px', color: 'var(--texto-secundario)' }}>esperado até hoje: {esperado}</div>}
        </div>
      ))}
    </section>
  );
}

const SEMANAS = { semana: semanaExemplo, 'semana-cheio': semanaCheiaExemplo, 'semana-vazio': semanaExemplo, 'semana-editar': semanaEditarExemplo, 'semana-trocados': semanaTrocadaExemplo };
const cenaSemana = cena !== null && Object.hasOwn(SEMANAS, cena) ? SEMANAS[cena as keyof typeof SEMANAS] : undefined;
const nada = () => undefined;
// `?cena=semana-editar`: "Semana — editar, aplicar mudança", a janela aberta para a terça à tarde (Química › Física).
const efeitoDaTroca = (nome: string, materia: number, e: Partial<Efeito_Serialize>): Efeito_Serialize => ({ materia, nome, dias: 0, blocos: 0, termina: null, passa_do_limite: false, passa_do_evento: false, apertada: false, perde: false, ...e });
const fisicaAdianta = efeitoDaTroca('Física', 2, { dias: -2, blocos: 1, termina: '2027-08-20' });
const quimicaPassa = (termina: string) => efeitoDaTroca('Química', 3, { dias: 60, termina, passa_do_evento: true, perde: true });
const opcoesDaTroca: OpcaoDeAlcance_Serialize[] = [
  { alcance: 'SoEstaSemana', ate: '2027-01-12', fase: null, evento: 'RetaFinal', efeitos: [efeitoDaTroca('Química', 3, { dias: 7, termina: '2027-09-01', apertada: true, perde: true }), fisicaAdianta] },
  { alcance: 'DaquiPraFrente', ate: '2027-11-07', fase: null, evento: 'RetaFinal', efeitos: [quimicaPassa('2027-11-03'), fisicaAdianta] },
  { alcance: 'AteOFimDaFase', ate: '2027-06-27', fase: 'Base', evento: 'RetaFinal', efeitos: [quimicaPassa('2027-10-06'), fisicaAdianta] },
];
const telaDaSemana = cenaSemana && (
  <>
    <style>{'[data-simulado]::after { content: "ENEM 2009 · 08:00"; font-size: 12px; font-weight: 600; line-height: 16px; color: var(--texto-secundario); }'}</style>
    <Semana
      semPlano={cena === 'semana-vazio'}
      semana={cenaSemana}
      cartao="Sábado virou folga na semana 1: Química foi adiada 1 semana."
      metas={<MetasDoExemplo />}
      hoje="2027-01-11"
      carregarMes={() => new Promise(() => undefined)}
      aoIr={() => undefined}
      aoEstaSemana={() => undefined}
      aoMontarGrade={() => undefined}
      aoNavegar={() => undefined}
      aoEscolherDia={() => undefined}
      edicao={{
        menu: cena === 'semana' ? { dia: '2027-01-16', doDia: 'tipo' } : undefined,
        editando: cena === 'semana-editar' ? '2027-01-12:1' : undefined,
        aoAbrir: nada,
        aoFechar: nada,
        aoEscolher: nada,
        aoNovaMateria: nada,
        aoNovaAtividade: nada,
        aoAbrirDoDia: nada,
        aoEscolherTipo: nada,
        aoTrocar: nada,
        aoEstudar: nada,
      }}
    />
    {cena === 'semana-trocados' && <Aviso aviso={{ texto: 'Terça e quinta trocaram de lugar', aoDesfazer: nada }} aoFechar={nada} />}
    {cena === 'semana-editar' && (
      <JanelaAplicarATroca
        troca={{ Celula: { dia: '2027-01-12', bloco: 1, conteudo: { Materia: 2 } } }}
        de={{ nome: 'Química', icone: 'flask', cor: 'materia/qui' }}
        para={{ nome: 'Física', icone: 'atom', cor: 'materia/fis' }}
        bloco="Tarde"
        opcoes={opcoesDaTroca}
        marcado="SoEstaSemana"
        aoMarcar={() => undefined}
        aoAplicar={() => undefined}
        aoFechar={() => undefined}
      />
    )}
  </>
);

// `?cena=historico`: o cartão da "Configuração — filas e histórico", com os textos do PNG (o efeito e o curso não
// existem nos dados, D8). `&vivo` responde aos botões, para o teste de teclado: a 3ª linha não desfaz e há mais uma.
const linha = (lote: number, autor: LinhaDoHistorico['autor'], dia: number, hora: number, minuto: number, acao: Acao): LinhaDoHistorico => ({ lote, autor, quando: new Date(2027, 0, dia, hora, minuto).toISOString(), acao, impedimento: null });
const linhasDoHistorico: [LinhaDoHistorico, string][] = [
  [linha(5, 'Pessoa', 9, 8, 12, { MudouDia: { dia: '2027-01-09', tipo: 'Folga', livre: false } }), 'Sábado 9 virou folga · Química foi adiada 1 semana'],
  [linha(4, 'IaMcp', 8, 21, 40, { ImportouAssuntos: { quantos: 44, materia: 'Física' } }), 'Importou 44 semanas do cronograma Ferretto (Física)'],
  [linha(3, 'Pessoa', 8, 21, 55, { ReordenouFila: { materia: 'Química' } }), 'Reordenou fila de Química'],
  [linha(2, 'Pessoa', 11, 8, 1, { Concluiu: { nome: 'Razão e proporção — aulas 1 a 4' } }), 'Concluiu "Razão e proporção — aulas 1 a 4"'],
];
const textoDoPng = new Map(linhasDoHistorico.map(([l, texto]) => [l.acao, texto]));
textoDoPng.set('CriouPlano', 'Criou o plano');
const vivo = new URLSearchParams(window.location.search).has('vivo');

function CenaDoHistorico() {
  const [linhas, setLinhas] = useState(() => linhasDoHistorico.map(([l], i) => (vivo && i === 2 ? { ...l, impedimento: 'AssuntoMudou' as const } : l)));
  const [temMais, setTemMais] = useState(vivo);
  return (
    <Casca larga pilulas={[]} atalhos={false}>
      <div style={{ margin: '87px 0 0 718px', width: 420 }}>
        <HistoricoDeAlteracoes
          historico={{ linhas, tem_mais: temMais }}
          hoje="2027-01-11"
          frase={(acao) => textoDoPng.get(acao) ?? ''}
          aoDesfazer={async (lote) => setLinhas((ls) => ls.filter((l) => l.lote !== lote))}
          aoMostrarMais={async () => {
            setLinhas((ls) => [...ls, linha(1, 'Pessoa', 4, 9, 0, 'CriouPlano')]);
            setTemMais(false);
          }}
        />
      </div>
    </Casca>
  );
}

// `?cena=paginas`: só a casca, que se refaz a cada página como no app, para o teste da marca do menu.
function CenaDasPaginas() {
  const [ativo, setAtivo] = useState<ItemDoMenu>('Hoje');
  return <Casca key={ativo} ativo={ativo} aoNavegar={setAtivo} pilulas={[]} atalhos={false} />;
}

// `?cena=configuracao`: "Configuração — filas e histórico", em 11/01/2027, com as linhas de `?cena=historico`.
const telaDaConfiguracao = cena === 'configuracao' && (
  <Configuracao config={configuracaoExemplo} hoje="2027-01-11" tipoComo="Ferretto" aoNavegar={nada} aoEscolherMateria={nada} aoImportar={nada} aoNovoAssunto={nada} historico={{ linhas: linhasDoHistorico.map(([l]) => l), tem_mais: false }} fraseComo={(acao) => textoDoPng.get(acao) ?? ''} aoDesfazerLote={async () => undefined} aoMostrarMais={async () => undefined} />
);

// O sino com 3, como nas telas do FigCraft. `?cena=sino`: "Hoje — notificações abertas", com o que a janela e a
// página (de outras fatias) ainda não ligam no app; `&muitas`: com 22 linhas, para a rolagem. O que se clica
// fica anotado em `window.__sino`.
const muitas = new URLSearchParams(window.location.search).has('muitas');
const doSino = muitas ? { ...pendenciasExemplo, hoje: linhasDoExemplo('2027-01-11', 20) } : pendenciasExemplo;
function ComPendencias({ children }: { children: ReactNode }) {
  const [aberto, setAberto] = useState(cena === 'sino');
  const anotar = (oQue: string) => () => void ((window as unknown as { __sino?: string }).__sino = oQue);
  const gravou = async () => true;
  return (
    <PendenciasContexto value={{ pendencias: doSino, hoje: '2027-01-11', aberto, abrir: () => setAberto(true), fechar: () => setAberto(false), marcar: gravou, desmarcar: gravou, apagar: gravou, responder: gravou, desmarcarRevisao: gravou, abrirLembrete: anotar('lembrete'), abrirPagina: anotar('pagina'), fecharAviso: nada, fecharDoDia: nada }}>
      {children}
    </PendenciasContexto>
  );
}

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        {cena === 'semana-vazio' ? telaDaSemana : <ComPendencias>{telaDaSemana}</ComPendencias>}
        {cena === 'paginas' && <CenaDasPaginas />}
        <ComPendencias>
          {cena === 'historico' && <CenaDoHistorico />}
          {telaDaConfiguracao}
          {!cenaSemana && !telaDaConfiguracao && cena !== 'historico' && cena !== 'paginas' && <Hoje dados={cena1405 ? hojeAtrasadaExemplo : cenaFicou || cena === 'ficouvarias' ? { ...hojeExemplo, data: 'Terça, 12 de janeiro' } : hojeExemplo} />}
        </ComPendencias>
        {cena === 'janela' && <BotoesNoCabecalho />}
        {cena === 'completo' && <DiaCompleto aberto nome="Fulana" frase={frases[1]} dia="Segunda, 11 de janeiro" aoFechar={() => undefined} />}
        {cena === 'ficouvarias' && (
          <JanelaFicouDeOntem
            dados={ficouVarias}
            escolhas={[{ tipo: 'TempoLivre', bloco: 0 }, { tipo: 'FilaAnda', bloco: 0 }, { tipo: 'TempoLivre', bloco: 0 }]}
            efeitos={[{ materia: 2, nome: 'Física', dias: 1, blocos: 0, termina: '2027-08-09', passa_do_limite: false, passa_do_evento: false, apertada: false, perde: true }]}
            cheios={[false, false, false]}
            podeAplicar
            marcar={() => undefined}
            aoEscolher={() => undefined}
            aoParaTodas={() => undefined}
            aoAplicar={() => undefined}
            aoFechar={() => undefined}
          />
        )}
        {/* D4 esconde a caixa "Não perguntar de novo", mas a imagem do design ainda a tem: a cena guarda o lugar dela */}
        {cenaFicou && <style>{'.mantine-Modal-body > div > div:last-child { margin-top: 42px; }'}</style>}
        {cenaFicou && (
          <JanelaFicouDeOntem
            dados={ficouExemplo}
            escolhas={[{ tipo: 'TempoLivre', bloco: 0 }]}
            efeitos={[{ materia: 1, nome: 'Matemática', dias: 0, blocos: 0, termina: null, passa_do_limite: false, passa_do_evento: true, apertada: false, perde: false }]}
            tempoLivre={{ escolhidos: 70, ja_ocupados: 0, total: 240, passa: false }}
            efeitoFila={{ materia: 1, nome: 'Matemática', dias: 1, blocos: 0, termina: '2027-08-12', passa_do_limite: false, passa_do_evento: false, apertada: false, perde: true }}
            cheios={[false]}
            podeAplicar
            marcar={() => undefined}
            aoEscolher={() => undefined}
            aoParaTodas={() => undefined}
            aoAplicar={() => undefined}
            aoFechar={() => undefined}
          />
        )}
        {cena1405 && <Aviso aviso={{ texto: 'Manhã não terminou · Cálculo mental foi para a tarde', aoDesfazer: () => undefined }} aoFechar={() => undefined} />}
      </MantineProvider>
    </StrictMode>,
  );
}
