// Página de exemplo (exemplo.html): a tela Hoje com os dados do FigCraft, para o teste visual.
// Fica fora do app: o app (index.html) só lê o banco.
import '@mantine/core/styles.css';
import './tema/variaveis.css';
import './global.css';

import { MantineProvider } from '@mantine/core';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { tema, variaveisMantine } from './tema/mantine';
import { Hoje } from './telas/Hoje';
import { Aviso } from './componentes/Aviso';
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

const raiz = document.getElementById('root');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <MantineProvider theme={tema} cssVariablesResolver={variaveisMantine} forceColorScheme="light">
        <Hoje dados={cena1405 ? hojeAtrasadaExemplo : cenaFicou ? { ...hojeExemplo, data: 'Terça, 12 de janeiro' } : hojeExemplo} />
        {/* D4 esconde a caixa "Não perguntar de novo", mas a imagem do design ainda a tem: a cena guarda o lugar dela */}
        {cenaFicou && <style>{'.mantine-Modal-body > div > div:last-child { margin-top: 42px; }'}</style>}
        {cenaFicou && (
          <JanelaFicouDeOntem
            dados={ficouExemplo}
            escolhas={[{ tipo: 'TempoLivre', bloco: 0 }]}
            efeitos={[{ materia: 1, nome: 'Matemática', dias: 0, termina: null, passa_do_limite: false }]}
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
