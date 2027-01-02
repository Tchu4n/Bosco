---
title: "Spec: dicas que ensinam o app"
date: 2026-12-27
tags: [spec, design, ajuda, acessibilidade]
status: aprovada em 2026-12-27, com a condição de textos didáticos e diretos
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
  - telas que ainda não existem (Planejamento, Simulados, Desempenho);
  - explicar botão por botão.
- **Anti-metas:**
  - esconder numa dica um número, um aviso ou um erro: isso continua escrito na tela;
  - usar a dica para consertar uma tela confusa;
  - uma caixa abrir sozinha, atrapalhar um arrasto ou cobrir o que a pessoa está digitando.

## Como fica para a pessoa

### O "?" da tela

Um botão redondo **?**, logo à direita do título da tela, no espaço que já está vazio: nada em volta muda de lugar. Um clique abre um painel:

> **O que dá para fazer aqui**
> - **Trocar dois dias:** arraste um dia sobre o outro, de amanhã em diante.
> - **Trocar a matéria de um bloco:** clique no bloco, escolha outra e diga até quando vale.
> - **Marcar *folga*, *simulado* ou dia de *revisão*:** clique no nome do dia. O de revisão só aparece num dia vazio.
> - **Estudar num *dia livre*:** clique no nome dele e escolha "Estudar neste dia…".
> - **Dia dourado, no Mês:** você concluiu tudo naquele dia.
>
> Errou? Desfazer fica embaixo, no menu.
>
> ☑ Sublinhar as palavras com explicação

- De dois a cinco itens: em negrito, o que a pessoa quer fazer; depois, o gesto. As palavras em itálico são marcadas.
- Fecha com Esc, clicando fora ou no próprio "?". O foco volta para o "?".
- Nunca abre sozinho, nem na primeira vez.
- O "?" atual, ao lado de **+ Bloco** (passo 4 do assistente e Configuração > Blocos e dias), sai. O texto dele vai para o "?" dessas duas telas e para a palavra **bloco**.

### A palavra marcada

Uma palavra da tela com sublinhado pontilhado.

> Tempo livre planejado
> ┄┄┄┄┄┄┄┄┄┄┄┄┄
> *Horas que o Bosco deixa vazias no fim da semana, para o que atrasar. Ex.: com 4 horas, os últimos **blocos** ficam livres.*

- **Mouse:** parar meio segundo sobre a palavra abre a caixa. Ela continua aberta enquanto o mouse vai até ela ou está dentro dela, e some logo depois que ele sai.
- **Clique, Enter ou Espaço:** abre na hora e **prende**: a borda engrossa e a caixa só fecha com Esc ou um clique fora.
- **Tab** passa pelas palavras, mas não abre nada sozinho: quem preenche um formulário não quer caixas pulando.
- **Esc** fecha só a última caixa aberta. Com uma janela do Bosco por baixo, a janela fica.
- **Dentro da caixa** pode haver outra palavra marcada. **No máximo três caixas** ao mesmo tempo, contando o painel do "?". Na terceira, as palavras são texto comum. A palavra que já está aberta na trilha também não aparece marcada.
- **Tamanho:** cabe numa olhada (até 160 letras). Sem números do plano da pessoa.

### Desligar

A caixinha no pé do painel do "?" tira o sublinhado das telas. O "?" continua, e dentro dele as palavras seguem marcadas. A escolha fica guardada neste computador, fora do Desfazer, como o menu recolhido.

## Onde entram

### Como os textos são escritos

Condição do dono em 2026-12-27: didáticos e diretos ao ponto.

1. A primeira frase diz **o que é**, com palavras do dia a dia. Nunca começa pelo funcionamento do app.
2. Depois vem **um exemplo ou para que serve**, e **o que fazer**, se houver o que fazer.
3. Frases curtas, falando com "você". Uma ideia por frase.
4. Exceção rara fica fora da dica: a tela avisa quando ela acontece.
5. O botão é citado pelo nome que está escrito nele.

### O "?" de cada tela

*Itálico* é palavra marcada. O título do painel é sempre "O que dá para fazer aqui". Nas telas com o menu, o pé diz "Errou? Desfazer fica embaixo, no menu.".

**Hoje**

- **Concluir uma tarefa:** clique no círculo dela.
- **Não deu tempo?** Quando o *bloco* acaba, a tarefa vai para o próximo bloco de hoje, mesmo que ele seja de outra matéria.
- **O dia acabou?** Na próxima vez que você abrir, o Bosco pergunta para onde vai o que sobrou.
- **Para revisar:** o círculo é revisei, Rever de novo traz na semana seguinte e ✕ dispensa desta vez. Entrou em 2027-01-01, no lugar de "Ver outra semana": cabem cinco itens.
- **Errou uma questão?** Clique no marcador da tarefa. Ela volta na *Revisão* da semana seguinte.

**Calendário:** o do exemplo acima.

**Pendências** ([desenho](2026-12-27-pendencias-design.md))

- **Errou uma questão?** Clique em + Lembrete e escolha Refazer questão. Ela volta na *Revisão*.
- **Tem data para fazer?** Crie um lembrete. O sino avisa no dia.
- **Repete toda semana?** Escolha em Repetir. Se você pular uma vez, ela não acumula.
- **Terminou?** Clique no círculo. Errou a questão outra vez? Clique em Errei de novo.
- **Passou da validade?** Fica em Encerrados, no fim da página.

**Configuração > Perfil e Plano**

- **Mudar um nome:** escreva e clique fora do campo. Já fica salvo.
- **Mudar a *data limite* ou a *reta final*:** escolha a data, veja o que muda e clique em Mudar datas.

**Configuração > Blocos e dias, Grade semanal, Matérias e cores**

- **Mudar seus horários:** ajuste os *blocos* e clique em Salvar. Vale para todos os dias de estudo.
- **Estudar duas matérias na mesma tarde:** encurte o bloco da tarde e crie outro em + Bloco.
- **Trocar uma matéria em todas as semanas:** clique no lugar dela na *grade semanal*.
- **Trocar só numa semana:** faça isso no Calendário. Essa troca não aparece na grade.
- **Reservar um horário fixo,** como treino: clique em *Atividade fixa*.

**Configuração > Cursos e filas, Histórico**

- **Mudar a ordem de estudo:** arraste o *assunto* na *fila*. O de cima vem primeiro.
- **Acrescentar vários assuntos:** clique em Importar cronograma e cole a lista. A numeração sai sozinha.
- **Acrescentar um só:** clique em Assunto.
- **Cancelar uma mudança antiga:** no Histórico, clique em Desfazer na linha dela.

**Configuração > Revisão** ([desenho](2027-01-01-revisao-design.md))

- **Cada número:** quantos dias depois de terminar o assunto o Bosco sugere revê-lo. Vale para toda matéria.
- **7 dias?** É a semana seguinte: o que você terminou numa segunda aparece na outra segunda.
- **Mudar:** ajuste os campos e clique em Salvar. Vale na hora, também para o que você já viu.
- **Sem nenhum campo,** o Bosco só traz de volta o que você marcar com Rever de novo.

**Assistente, passo 2 (datas)**

- ***Data limite*:** o dia da prova, ou o último dia do plano.
- ***Reta final*:** as últimas semanas, só para simulados. Não quer? Desligue.
- **Errou uma data?** A data limite e a reta final mudam depois, em Configuração > Plano. O início, só até o plano começar.

**Assistente, passo 3 (matérias)**

- **Escolher:** deixe marcado só o que você vai estudar. Falta alguma? Clique em + Matéria.
- **Mudar nome, ícone ou cor:** clique no lápis.
- **Criou uma matéria nova?** No modelo ENEM ela começa sem horário. Escolha um depois, em Configuração > *Grade semanal*.

**Assistente, passo 4 (dia de estudo)**

- **Seus *blocos*:** os horários em que você estuda. Cada um tem uma matéria.
- **Duas matérias na mesma tarde?** Clique nas setas ao lado da lixeira para dividir o bloco.
- **Dias de estudo:** marque os dias em que você estuda. Os outros ficam livres. No modelo ENEM, o domingo começa sem matéria.

**Assistente, passo 5 (assuntos)**

- **Tem uma lista pronta?** Clique em Importar cronograma e cole tudo de uma vez.
- **São poucos?** Clique em Digitar e escreva um por um.
- **Ainda não sabe?** Deixe em Depois e acrescente em Configuração > Cursos e filas.

Na Configuração, o painel segue a seção aberta. Ficam sem "?" o passo 1 e o Resumo do assistente, o Hoje sem plano, o Calendário sem plano e as Pendências sem plano: já dizem o que fazer. As janelas (Aplicar a troca, Ficou de ontem…) também não têm "?", só palavras marcadas.

### As palavras da primeira versão

**Negrito** dentro do texto é outra palavra marcada.

| Palavra | Onde aparece marcada | Texto |
|---|---|---|
| Bloco | painel do "?" | Um horário de estudo do seu dia. Ex.: Manhã, das 6:00 às 10:50. Cada bloco tem uma matéria. Quer duas na mesma tarde? Faça dois blocos menores. |
| Fila | painel do "?" | A lista de **assuntos** de uma matéria, na ordem de estudo. Em cada **bloco** da matéria, o Bosco coloca o próximo da lista. |
| Assunto | painel do "?" | O que você vai estudar: uma aula, um capítulo, uma lista de questões. Se for grande, pode ocupar vários **blocos**. |
| Tempo livre planejado | título do grupo, em Configuração > Blocos e dias e no passo 4 do assistente | Horas que o Bosco deixa vazias no fim da semana, para o que atrasar. Ex.: com 4 horas, os últimos **blocos** ficam livres. |
| Folga | painel do "?" | Um dia de descanso que você marca. O que faltava nele volta para a **fila**. Para atrasar menos, ela gasta o **tempo livre planejado** da semana. |
| Simulado | painel do "?" | Um dia reservado para uma prova de treino. O que faltava fazer nele volta para a **fila**. |
| Dia livre | painel do "?" | Um dia da semana em que você não estuda. Quer adiantar algo nele? No Calendário, clique no nome do dia e escolha "Estudar neste dia…". |
| Atividade fixa | painel do "?" | Um compromisso que se repete toda semana no mesmo **bloco**, como treino ou aula. O Bosco não planeja estudo nele. |
| Grade semanal | título do cartão; painel do "?" | Sua semana padrão: a matéria de cada **bloco**, em cada dia. O que você muda nela se repete toda semana. Para mudar uma só, use o Calendário. |
| No ritmo atual | Configuração > Grade semanal, nas linhas abaixo da tabela | O dia em que você termina os **assuntos** se seguir o plano como está. Mudou algo no plano? O Bosco refaz a conta. |
| Até quando vale | janela Aplicar a troca, à esquerda do Cancelar | Só esta semana: as próximas não mudam. Até o fim da fase: repete até a **fase** acabar. Daqui pra frente: até o fim do plano. Dias passados não mudam. |
| Fase | dentro de outras caixas | Uma parte do plano, com começo e fim. O Bosco já cria para você. Ex.: 1º semestre, 2º semestre e **reta final**. |
| Data limite | painel do "?" | O último dia do plano. Ex.: o dia da prova. Se uma matéria não terminar a tempo, o Bosco avisa. |
| Reta final | painel do "?" | As últimas semanas antes da **data limite**, só para simulados. Não entra **assunto** novo: tudo precisa terminar antes. Você escolhe se quer ter uma. |
| Histórico | título do cartão | A lista de tudo o que mudou no plano. Desfazer numa linha cancela só aquela mudança. Botão apagado? Pare o mouse nele para ver o motivo. |
| Ficou de ontem | título da janela | Tarefas que você não concluiu nos dias anteriores. Escolha para onde cada uma vai: um horário livre, um dia à sua escolha ou de volta para a **fila**. |
| Revisão | painel do "?" | Voltar ao que já foi visto. O Bosco sugere assuntos no **bloco** da matéria. No de Revisão, vêm antes as questões que você errou. |

**Teste de clareza (27/12):** um leitor que nunca viu o Bosco, um modelo de IA, leu só os textos e disse o que entendeu. Acertou as 16 palavras e todos os itens; quatro textos em que ele hesitou foram reescritos. Não substitui uma pessoa.

O que os textos deixam de fora de propósito, pela regra 4: a tarefa marcada para um dia não passa para o bloco seguinte; "Daqui pra frente" não vale nas semanas de Folga nem na reta final; a troca feita na grade não mexe nas que têm fim. O [glossário](../sistema/glossario.md) continua sendo a definição para quem programa. A palavra pode aparecer flexionada ("blocos").

### As frases soltas saem

Pedido do dono em 2026-12-27, depois de usar: as frases que explicavam a tela ("Clique num dia para marcar…", "O Bosco reorganiza as matérias sozinho.", "Tudo pode ser desfeito.") são desnecessárias, porque o "?" e as palavras já explicam.

- **Sai** a frase fixa que explica, onde há um "?" ou uma palavra que diga o mesmo. O que só ela dizia passou para as dicas.
- **Fica** o que é da situação da pessoa: aviso, erro, motivo de algo apagado, número e data calculados ("Começa em 1º set, 9 semanas antes da data limite.").
- **Fica** também o texto de onde não há "?": o passo 1 e o Resumo do assistente, o Hoje e o Calendário sem plano, e a linha pequena de cada opção no menu do bloco.
- Tela nova já nasce sem frase solta. O teste em `dicas.spec.ts` acusa se uma das que saíram voltar.

### Outros dois textos que mudam

- a janela Aplicar a troca ganha a pergunta "Até quando vale cada opção?", na linha dos botões, à esquerda do Cancelar. No fim da frase do pé, como era a ideia, ela criava uma linha e a tela passava de 2% de diferença (medido em 27/12: 3,9%);
- no passo 2 do assistente, com a reta final em Sem, a tela dizia "Dá para criar depois, em Planejamento → Fases", e essa página não existe. A frase saiu; o "?" diz que dá para mudar em Configuração > Plano.

## Regras que não podem quebrar

- **Nada de dica em coisa que se arrasta ou que é um botão**: dias e células do Calendário, linhas da fila, itens de menu, rótulo que leva a um campo quando clicado. A palavra marcada fica em título ou frase.
- **Desligado o sublinhado, a pergunta de Aplicar a troca some:** sem a explicação, ela ficaria sem resposta.
- **Tamanho do clique:** o "?" tem pelo menos 24 × 24, a régua do [DESIGN](../design/DESIGN.md). A palavra no meio de uma frase é a exceção: tem a altura da linha.
- **Até cinco palavras marcadas por tela, fora do painel**, cada uma só na primeira vez que aparece.
- **Um lugar só para os textos.** Um teste falha se uma caixa cita uma palavra sem texto, se um texto passa de 160 letras (120 no item do painel) ou se uma palavra não é alcançável.
- **O que o texto afirma tem de valer.** Quem muda uma regra em `docs/sistema/` confere o texto da dica; isso entra na lista de fim de plano do `docs/workflow.md`.
- Nenhum texto depende do plano da pessoa. Não há regra de negócio nova, nem mudança no banco ou no núcleo.
- Movimento, cores e foco seguem o [DESIGN](../design/DESIGN.md); com movimento reduzido, a caixa aparece sem deslizar.

## Gargalos e como destravar

| Gargalo | Saída |
|---|---|
| A caixa fecha no caminho do mouse | a caixa espera 0,3 s antes de sumir e fica colada à palavra. **Provado em 27/12.** O `HoverCard` do Mantine segue a direção do mouse, mas não deixa prender com clique; por isso, `Popover` |
| Esc fecharia todas as caixas, ou a janela por baixo | um ouvinte só, registrado antes de qualquer janela, fecha a última caixa e não deixa o Esc passar. **Provado em 27/12,** com três caixas dentro de uma janela |
| A janela do Bosco prende o teclado dentro dela, e a caixa fica fora | presa, a caixa recebe o foco e o devolve à palavra quando fecha, como o calendário do "Ficou de ontem". **Provado em 27/12** |
| A caixa interna perde o lugar se for desenhada à parte | as caixas de dentro ficam dentro da primeira; a prova de 27/12 abriu as três assim, e com caixas soltas a terceira não abriu |
| As imagens de referência não têm "?" nem sublinhado, e o Calendário já fica perto do limite de 2% | o "?" ocupa espaço vazio (no Hoje, os 41 px antes da citação) e não empurra nada. Medir cada tela; se uma passar de 2%, a imagem nova sai do FigCraft, nunca do app. Não se usa máscara nem se afrouxa o limite. A diferença entra em `docs/design/mapa-telas.md` |
| WebView2 (Windows) e WebKitGTK (Linux) | a prova foi só no navegador. No Linux, testar no app compilado; no Windows, junto do teste que já está pendente |

## Caminhos considerados

1. **Só palavras marcadas,** como na Paradox. Discreto, mas não ensina gestos sem palavra na tela, como arrastar um dia.
2. **Só um "?" por tela.** Fácil de achar, mas raso ou comprido demais.
3. **Os dois (escolhido pelo dono em 2026-12-27).** O "?" responde "o que eu faço aqui?"; a palavra, "o que é isto?".

Para manter a caixa aberta, a pesquisa do dono trazia três jeitos: esperar um tempo, clicar, ou seguir a direção do mouse. Ficam o tempo, para o mouse chegar à caixa, e o clique para prender. A direção do mouse caiu na prova: a peça que a segue não deixa prender. O botão do meio sai: poucos têm o hábito, e ele não existe no touchpad.

## Como saber que funcionou

- Na tela de teste, com mouse e só com teclado: abrir o "?", chegar à terceira caixa, voltar uma por vez com Esc e continuar no mesmo lugar.
- Arrastar um dia e um assunto da fila continua igual, com as palavras ligadas.
- Uma pessoa que nunca viu o Bosco acha, sem ajuda, como estudar num sábado livre. É o teste a fazer com a cliente quando ela receber a versão.

## O que fica para quem constrói

O nome dos arquivos, como escrever a palavra marcada dentro de um texto, a largura da caixa e a ordem das tarefas. Nenhuma dependência nova. O passo a passo está no [Plano 11](../planos/2026-12-27-dicas.md).

Related: [Glossário](../sistema/glossario.md) · [Mapa das telas](../design/mapa-telas.md) · [DESIGN](../design/DESIGN.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md) · [Próximas fatias](../proximas-fatias.md)
