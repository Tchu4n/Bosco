---
title: "Spec: dicas que ensinam o app"
date: 2026-12-27
tags: [spec, design, ajuda, acessibilidade]
status: proposta, espera a aprovação do dono
---

# Dicas que ensinam o app

Pedido do dono em 2026-12-26, com os jogos da Paradox como referência, e detalhado em 2026-12-27: um **"?" por tela** diz o que dá para fazer ali, e as **palavras marcadas** explicam a fundo.

## Intenção

O Bosco tem ferramentas que ninguém descobre sozinho: arrastar um dia sobre outro, escolher até quando uma troca vale, estudar num dia livre. Um tutorial despejaria tudo de uma vez. Aqui a pessoa aprende na hora em que precisa, na tela em que está, e para quando quiser.

## Metas, não-metas, anti-metas

- **Metas:**
  - em qualquer tela, descobrir em poucos segundos o que dá para fazer nela;
  - entender um termo sem sair da tela, e os termos dentro dele;
  - funcionar com mouse, teclado e leitor de tela.
- **Não-metas:**
  - tutorial guiado, vídeo, busca na ajuda ou a seção Ajuda da Configuração;
  - telas que ainda não existem (Planejamento, Pendências, Simulados, Desempenho);
  - explicar botão por botão.
- **Anti-metas:**
  - esconder numa dica um número, um aviso ou um erro: isso continua escrito na tela;
  - usar a dica para consertar uma tela confusa;
  - uma caixa abrir sozinha, atrapalhar um arrasto ou cobrir o que a pessoa está digitando.

## Como fica para a pessoa

### O "?" da tela

Um botão redondo **?**, logo à direita do título da tela, no espaço que já está vazio: nada em volta muda de lugar. Um clique abre um painel:

> **O que dá para fazer no Calendário**
> - **Trocar dois dias:** arraste um dia sobre o outro. Vale de amanhã em diante.
> - **Trocar a matéria de um bloco:** clique no bloco e escolha.
> - **Marcar *simulado* ou *folga*:** clique no nome do dia.
> - **Usar um *dia livre*:** clique no nome dele e escolha "Estudar neste dia…".
>
> Toda mudança pode ser desfeita no pé do menu.
>
> ☑ Marcar as palavras explicadas nas telas

- De dois a cinco itens, cada um com o que se consegue e o gesto. As palavras em itálico são marcadas.
- Fecha com Esc, clicando fora ou no próprio "?". O foco volta para o "?".
- Nunca abre sozinho, nem na primeira vez.
- O "?" atual, ao lado de **+ Bloco** (passo 4 do assistente e Configuração > Blocos e dias), sai. O texto dele vai para o "?" dessas duas telas e para a palavra **bloco**.

### A palavra marcada

Uma palavra da tela com sublinhado pontilhado.

> Tempo livre planejado
> ┄┄┄┄┄┄┄┄┄┄┄┄┄
> *Horas por semana sem **assunto** novo, nos últimos **blocos** de matéria da semana. Uma tarefa que ficou aberta pode ir para lá.*

- **Mouse:** parar meio segundo sobre a palavra abre a caixa. Ela continua aberta enquanto o mouse vai até ela ou está dentro dela, e some logo depois que ele sai.
- **Clique, Enter ou Espaço:** abre na hora e **prende**: a borda engrossa e a caixa só fecha com Esc ou um clique fora.
- **Tab** passa pelas palavras, mas não abre nada sozinho: quem preenche um formulário não quer caixas pulando.
- **Esc** fecha só a última caixa aberta. Com uma janela do Bosco por baixo, a janela fica.
- **Dentro da caixa** pode haver outra palavra marcada. **No máximo três caixas** ao mesmo tempo, contando o painel do "?". Na terceira, as palavras são texto comum. A palavra que já está aberta na trilha também não aparece marcada.
- **Tamanho:** até três frases curtas. Sem números do plano da pessoa.

### Desligar

A caixinha no pé do painel do "?" tira o sublinhado das telas. O "?" continua, e dentro dele as palavras seguem marcadas. A escolha fica guardada neste computador, fora do Desfazer, como o menu recolhido.

## Onde entram

### O "?" de cada tela

O texto é proposta; o dono pode mudar qualquer um. *Itálico* é palavra marcada.

| Tela | O painel |
|---|---|
| **Hoje** | **Marcar como feita:** clique na caixa da tarefa. · **Tarefa atrasada:** a que ficou aberta passa sozinha para o próximo *bloco* do dia. · **Ver outro dia:** clique em Mês e escolha o dia. · **Dia dourado:** no Mês, é o dia em que você fez tudo. |
| **Calendário** | o do exemplo acima |
| **Configuração > Perfil e Plano** | **Mudar o nome:** escreva e saia do campo; grava sozinho. · **Mudar a *data limite* ou a *reta final*:** o cartão mostra o que muda em cada matéria antes de gravar. |
| **Configuração > Blocos e dias, Grade semanal, Matérias e cores** | **Mudar *blocos* e dias de estudo:** você escolhe se já vale hoje. · **Duas matérias no mesmo período:** use dois blocos menores. · **Mudar toda semana:** clique numa célula da grade. Para uma semana só, use o Calendário. · **Treino, aula, trabalho:** crie uma *atividade fixa*. · **Dia sem matéria:** é um *dia livre*, e dá para usá-lo pelo Calendário. |
| **Configuração > Cursos e filas, Histórico** | **Mudar a ordem:** arraste o *assunto* na *fila*. · **Trazer uma lista pronta:** Importar cronograma. · **Desfazer só uma mudança antiga:** Desfazer, na linha do Histórico. |
| **Assistente, passo 2** | **O que é a *data limite*** e a *reta final*, e que as duas podem mudar depois na Configuração. |
| **Assistente, passo 3** | **O que cada matéria ganha:** uma *fila* de *assuntos* e um lugar na semana. |
| **Assistente, passo 4** | **Duas matérias no mesmo período:** cada *bloco* recebe uma por vez; divida o bloco no botão ao lado da lixeira. |
| **Assistente, passo 5** | **De onde vêm os *assuntos*:** cole uma lista, digite um a um ou deixe para depois. |

Na Configuração, o painel segue a seção aberta. Ficam sem "?" o passo 1 e o Resumo do assistente, o Hoje sem plano e o Calendário sem plano: já dizem o que fazer. As janelas (Aplicar a troca, Ficou de ontem…) também não têm "?", só palavras marcadas.

### As palavras da primeira versão

**Negrito** dentro do texto é outra palavra marcada.

| Palavra | Onde aparece marcada | Texto |
|---|---|---|
| Bloco | painel do "?" | Uma faixa do seu dia, como Manhã, das 6:00 às 10:50. Cada bloco recebe uma matéria por vez. Para estudar duas no mesmo período, use dois blocos menores. |
| Fila | painel do "?" | Os **assuntos** de uma matéria, em ordem. O Bosco põe o próximo da fila no próximo **bloco** daquela matéria. |
| Assunto | painel do "?" | Um item da **fila**, como uma aula ou uma lista de questões. Se ocupa mais de um **bloco**, é feito em partes. |
| Tempo livre planejado | título do grupo, em Configuração > Blocos e dias e no passo 4 do assistente | Horas por semana sem **assunto** novo, nos últimos **blocos** de matéria da semana. Uma tarefa que ficou aberta pode ir para lá. |
| Folga | Calendário, na frase abaixo do título | Um dia sem estudo que você escolhe. O que não foi feito volta para a **fila**. A folga gasta o **tempo livre planejado** da semana. |
| Simulado | Calendário, na frase abaixo do título | Um dia só para a prova de treino. O que não foi feito volta para a **fila**. Diferente da **folga**, não gasta tempo livre. |
| Dia livre | painel do "?" | Um dia fora dos seus dias de estudo. Dá para usá-lo sem mudar a rotina: no Calendário, clique no nome do dia e escolha "Estudar neste dia…". |
| Atividade fixa | painel do "?" | Algo que volta toda semana no mesmo **bloco**, como Treino. Ocupa o bloco inteiro e não entra em nenhuma **fila**. |
| Grade semanal | título do cartão | O que cada **bloco** recebe em cada dia, toda semana. Para mudar uma semana só, troque pelo Calendário. |
| No ritmo atual | Configuração > Grade semanal, na linha abaixo da tabela | O dia da última tarefa do plano, se ele seguir como está. Muda quando você mexe nos **blocos**, nos **assuntos** ou nas datas. |
| Até quando vale | janela Aplicar a troca, na frase do pé | "Só esta semana" muda só os dias que você escolheu. "Até o fim da fase" repete até a **fase** acabar. "Daqui pra frente" repete até o fim do plano, menos nos trechos sem assunto, como a **reta final**. |
| Fase | dentro de outras caixas | Um trecho do plano com começo e fim, como o 1º semestre. |
| Data limite | painel do "?" | O dia que fecha o plano, como a prova. Sem **reta final**, as matérias precisam terminar até ela. |
| Reta final | painel do "?" | O último trecho do plano, só com simulados. Não recebe **assunto** novo, então as matérias precisam terminar antes. É opcional. |
| Histórico | título do cartão | Tudo o que mudou no plano. Desfazer numa linha tira só aquela mudança. Se aquilo mudou de novo depois, o botão fica apagado e diz por quê. |
| Ficou de ontem | título da janela | As tarefas que ficaram abertas nos dias anteriores. Você decide se vão para o próximo tempo livre, para um dia escolhido ou se a **fila** anda. |

Os textos seguem o [glossário](../sistema/glossario.md), que fala com quem programa; estes falam com quem estuda. A palavra pode aparecer flexionada ("blocos"). A frase do pé da janela Aplicar a troca ganha "Até quando vale cada opção?" no fim.

## Regras que não podem quebrar

- **Nada de dica em coisa que se arrasta ou que é um botão**: dias e células do Calendário, linhas da fila, itens de menu, rótulo que leva a um campo quando clicado. A palavra marcada fica em título ou frase.
- **Tamanho do clique:** o "?" tem pelo menos 24 × 24, a régua do [DESIGN](../design/DESIGN.md). A palavra no meio de uma frase é a exceção: tem a altura da linha.
- **Até cinco palavras marcadas por tela, fora do painel**, cada uma só na primeira vez que aparece.
- **Um lugar só para os textos.** Um teste falha se uma caixa cita uma palavra sem texto, se um texto passa do tamanho ou se uma palavra não é alcançável.
- **O que o texto afirma tem de valer.** Quem muda uma regra em `docs/sistema/` confere o texto da dica; isso entra na lista de fim de plano do `docs/workflow.md`.
- Nenhum texto depende do plano da pessoa. Não há regra de negócio nova, nem mudança no banco ou no núcleo.
- Movimento, cores e foco seguem o [DESIGN](../design/DESIGN.md); com movimento reduzido, a caixa aparece sem deslizar.

## Gargalos e como destravar

| Gargalo | Saída |
|---|---|
| A caixa fecha no caminho do mouse | o Mantine, já instalado, mantém a caixa aberta enquanto o mouse vai na direção dela. O clique que prende precisa de controle próprio |
| Esc fecharia todas as caixas, ou a janela por baixo | tratar o Esc na última caixa e não deixá-lo passar adiante. Provar primeiro |
| A janela do Bosco prende o teclado dentro dela, e a caixa fica fora | [Hipótese] desenhar a caixa dentro da janela resolve. Provar primeiro, com "Até quando vale" |
| A caixa interna perde o lugar se for desenhada à parte | as caixas de dentro ficam dentro da primeira; a prova de 27/12 abriu as três assim, e com caixas soltas a terceira não abriu |
| As imagens de referência não têm "?" nem sublinhado, e o Calendário já fica perto do limite de 2% | o "?" ocupa espaço vazio (no Hoje, os 41 px antes da citação) e não empurra nada. Medir cada tela; se uma passar de 2%, o dono exporta a imagem nova. Não se usa máscara nem se afrouxa o limite. A diferença entra em `docs/design/mapa-telas.md` |
| WebView2 (Windows) e WebKitGTK (Linux) | a prova foi só no navegador. No Linux, testar no app compilado; no Windows, junto do teste que já está pendente |

## Caminhos considerados

1. **Só palavras marcadas,** como na Paradox. Discreto, mas não ensina gestos sem palavra na tela, como arrastar um dia.
2. **Só um "?" por tela.** Fácil de achar, mas raso ou comprido demais.
3. **Os dois (escolhido pelo dono em 2026-12-27).** O "?" responde "o que eu faço aqui?"; a palavra, "o que é isto?".

Para manter a caixa aberta, a pesquisa do dono trazia três jeitos: esperar um tempo, clicar, ou seguir a direção do mouse. Ficam a direção do mouse para todos e o clique para prender. O botão do meio sai: poucos têm o hábito, e ele não existe no touchpad.

## Como saber que funcionou

- Na tela de teste, com mouse e só com teclado: abrir o "?", chegar à terceira caixa, voltar uma por vez com Esc e continuar no mesmo lugar.
- Arrastar um dia e um assunto da fila continua igual, com as palavras ligadas.
- Uma pessoa que nunca viu o Bosco acha, sem ajuda, como estudar num sábado livre. É o teste a fazer com a cliente quando ela receber a versão.

## O que fica para quem constrói

O nome dos arquivos, como escrever a palavra marcada dentro de um texto, a largura da caixa e a ordem das tarefas, começando pelas duas provas marcadas acima. Nenhuma dependência nova.

Related: [Glossário](../sistema/glossario.md) · [Mapa das telas](../design/mapa-telas.md) · [DESIGN](../design/DESIGN.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md) · [Próximas fatias](../proximas-fatias.md)
