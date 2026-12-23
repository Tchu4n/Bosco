// Página de exemplo (exemplo.html): a tela Hoje com os dados do FigCraft, para o teste visual.
// Fica fora do app: o app (index.html) só lê o banco.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode, useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { Hoje } from './telas/Hoje';
import { Aviso } from './componentes/Aviso';
import { BotoesView } from './componentes/BotoesDaJanela';
import type { DiaDoMes } from './bindings';
import { frases } from './telas/frases';
import { DiaCompleto } from './telas/modais/DiaCompleto';
import { JanelaFicouDeOntem } from './telas/modais/FicouDeOntem';
import { hojeAtrasadaExemplo, hojeExemplo } from './telas/hoje-exemplo';

// `?cena=1405`: "Hoje — 14_05, manhã não terminou", com o toast do arrasto.
const cena1405 = new URLSearchParams(window.location.search).get('cena') === '1405';

// `?cena=ficou`: "Hoje — ficou de ontem", a janela de uma tarefa sobre o Hoje de terça, 12 de janeiro.
const cenaFicou = new URLSearchParams(window.location.search).get('cena') === 'ficou';
const ficouExemplo = {
  dia: '2027-01-11',
  tarefas: [{ tarefa: { dia: '2027-01-11', bloco: 0, assunto: 1, parte: 1 }, nome: 'Razão e proporção — 15 questões', materia: 'Matemática', materia_cor: 'materia/mat', minutos: 70, padrao: 'TempoLivre' as const, tempo_livre: ['2027-01-16', 1] satisfies [string, number] }],
  tempo_livre: ['2027-01-16', 1] satisfies [string, number],
  blocos: ['Manhã', 'Tarde', 'Noite'],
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
  blocos: ['Manhã', 'Tarde', 'Noite'],
  blocos_acabados: [],
  limite: '2027-08-08',
};

// Os botões da janela entram no cabeçalho por um portal: o `BotoesDaJanela` de verdade some em `teste`.
function BotoesNoCabecalho() {
  const [alvo, setAlvo] = useState<Element | null>(null);
  useEffect(() => setAlvo(document.querySelector('[class*="acoes"]')), []); // só existe depois do primeiro desenho do Hoje
  return alvo ? createPortal(<BotoesView janela={{ minimize: () => undefined, toggleMaximize: () => undefined, close: () => undefined }} maximizada={false} />, alvo) : null;
}

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <Hoje dados={cena1405 ? hojeAtrasadaExemplo : cenaFicou || cena === 'ficouvarias' ? { ...hojeExemplo, data: 'Terça, 12 de janeiro' } : hojeExemplo} />
        {cena === 'janela' && <BotoesNoCabecalho />}
        {cena === 'completo' && <DiaCompleto aberto nome="Fulana" frase={frases[1]} dia="Segunda, 11 de janeiro" aoFechar={() => undefined} />}
        {cena === 'ficouvarias' && (
          <JanelaFicouDeOntem
            dados={ficouVarias}
            escolhas={[{ tipo: 'TempoLivre', bloco: 0 }, { tipo: 'FilaAnda', bloco: 0 }, { tipo: 'TempoLivre', bloco: 0 }]}
            efeitos={[{ materia: 2, nome: 'Física', dias: 1, termina: '2027-08-09', passa_do_limite: false }]}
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
            efeitos={[{ materia: 1, nome: 'Matemática', dias: 0, termina: null, passa_do_limite: false }]}
            tempoLivre={{ escolhidos: 70, ja_ocupados: 0, total: 240, passa: false }}
            efeitoFila={{ materia: 1, nome: 'Matemática', dias: 1, termina: '2027-08-12', passa_do_limite: false }}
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
