---
title: "Spec: Configuração, parte A (filas e histórico)"
date: 2026-12-24
tags: [spec, configuracao, filas, historico]
status: aprovada
---

# Configuração, parte A: filas e histórico

**Aprovada pelo dono em 2026-12-24**, com o Desfazer do Histórico que tira só aquela mudança.

A fatia "Configuração e filas" foi dividida em três, e o dono escolheu começar pelas filas em 2026-12-24. As partes B (perfil, plano, blocos, grade, matérias) e C (eventos, planilha e PDF, duplicar e arquivar, ajuda) têm spec própria depois.

## Intenção

Depois do Começar, a pessoa ainda não consegue consertar a fila: a ordem, o nome e os blocos de um assunto só mudam refazendo o plano, e só dá para acrescentar quando a fila da matéria está vazia. Com esta parte, ela abre a Configuração, vê a fila inteira de uma matéria e arruma o que quiser, sabendo antes quanto isso muda a previsão, e volta atrás se errar.

## Metas, não-metas, anti-metas

- **Metas:**
  - pôr um assunto em qualquer lugar da fila, com o mouse ou só com o teclado;
  - acrescentar, editar e apagar assuntos a qualquer momento;
  - ver o efeito na previsão antes de gravar o que muda a quantidade de blocos;
  - ver o que mudou no plano, quando e por quem, e voltar atrás.
- **Não-metas (ficam para as partes B e C ou depois):**
  - perfil, plano, blocos, grade, matérias, eventos, revisão e temas;
  - importar arquivo (planilha, texto, PDF): só a lista colada;
  - material, link, anexo e prazo do assunto: não aparecem na janela até existirem de verdade;
  - ferramentas novas para a IA no `bosco-mcp`.
- **Anti-metas:**
  - mudar o que já foi feito, ou a data em que foi feito;
  - tirar do Hoje, sem a pessoa pedir, a tarefa que ela está fazendo;
  - um botão que não faz nada, ou um Desfazer que desfaz outra coisa sem avisar.

## Como fica para a pessoa

### A tela

Telas: "Configuração — filas e histórico", "… novo assunto" e "… importar cronograma".

- O item **Configuração** do menu passa a abrir a tela. As pílulas do topo mostram plano, início, reta final e data limite.
- Na coluna **Seções**, só **Cursos e filas** e **Histórico** abrem. As outras aparecem apagadas, com a nota "Em breve", e acendem nas partes B e C.
- As duas seções ficam lado a lado, como no desenho. Clicar em Histórico leva o foco ao cartão dele. Na janela mínima (1280 × 720) os dois cartões continuam lado a lado, cada um rolando por dentro.
- **Escolher a matéria:** o desenho não mostra como. O título do cartão, "Cursos e filas · Química", vira um botão com seta que abre a lista de matérias. Abre na matéria da tarefa atual do Hoje; sem ela, na primeira matéria.
- Sem plano, a tela mostra o mesmo convite do Hoje vazio.

### A fila

- Cada linha: posição, nome, tipo e, à direita, "concluído 5 jan", "atual · 1 bloco", "próximo · 1 bloco", "1 de 3 blocos feitos" ou "2 blocos".
- **Concluídos** aparecem primeiro, pela data em que terminaram e sem alça. Depois vêm os abertos, na ordem da fila. O número é o da linha. Um assunto pode terminar antes de outro que estava na frente (ele esperava preso num sábado, por exemplo), e nem assim a lista mistura os dois grupos.
- **A linha amarela** é uma só: "atual" se a tarefa ATUAL do Hoje é desta matéria; senão "próximo", o primeiro aberto que ainda tem parte sem dia marcado (decisão do dono em 2026-12-24; antes dizia "agora"). O que está todo preso a um dia mostra "marcado para sáb 26". A tela abre com a linha amarela à vista.
- **Arrastar** pela alça muda a ordem. **Pelo teclado**, a alça abre um menu: uma acima, uma abaixo, para o começo, para o fim. Para um salto longo, a janela de editar tem o campo "Onde entra na fila".
- A ordem que a pessoa muda é só entre os abertos: "no começo" é antes de todos eles.
- Reordenar grava na hora, sem janela, com o aviso "Fila de Química reordenada" e Desfazer. Não há efeito a mostrar: a quantidade de blocos é a mesma, e a data em que a matéria termina também (regra 3).
- Clicar na linha abre **Editar assunto**.

### Novo assunto e Editar assunto

- É a mesma janela: nome, matéria, tipo, quantos blocos e onde entra na fila ("no fim", "no começo" ou "depois de…", com busca). O novo entra no fim, se a pessoa não mudar.
- O aviso azul diz o efeito antes de salvar, com frases próprias da fila (abaixo).
- **Apagar assunto** fica na janela de editar, com o efeito, e pede confirmação ali mesmo.

| O assunto | Nome e tipo | Blocos | Matéria e posição | Apagar |
|---|---|---|---|---|
| ainda não começou | sim | de 1 em diante | sim | sim |
| tem parte feita | sim | não menos que a última parte feita | não | não: "Já tem parte feita. Para encerrar, diminua os blocos." |
| concluído | sim | só para mais (volta a ter o que fazer) | não | não |

**As frases do efeito.** As da Semana medem blocos ganhos e perdidos, e aqui enganariam: apagar um assunto apareceria como perda, em vermelho. Na fila só conta a data em que a matéria termina, com o ano quando não é o de hoje:

| O que acontece com a matéria | Frase |
|---|---|
| termina mais tarde | "Química termina 1 semana depois (1º set)" |
| termina mais cedo | "Química termina 2 dias antes (30 ago)" |
| não tinha previsão e passa a ter | "Física termina em 12 ago" |
| a fila fica sem nada aberto | "A fila de Química fica vazia" |
| não cabe em bloco nenhum | "Química não tem bloco na grade para terminar" |
| nada muda de data | "Nenhuma matéria muda de data" |

- Fica em vermelho, com "depois da reta final" ou "depois da data limite", só quando a mudança faz a matéria terminar mais tarde, ou passar a ter data, e ela passa do evento; e também, sem o evento, quando a matéria tinha data e deixa de terminar. Avisa e deixa salvar.
- Trocar a matéria de um assunto mostra uma frase para cada uma das duas.

### Importar cronograma

- O botão abre a lista colada que já existe, agora com "Onde entra", o efeito na previsão e a limpeza do começo das linhas.
- Sai do nome o que é contagem: "Semana 1 —", "1.", "01)", "1 -". Um número que faz parte do nome fica ("3 leis de Newton"). A prévia mostra o nome já limpo.
- A limpeza vale também para a lista colada do assistente e do Hoje, para o mesmo texto não dar nomes diferentes.
- A aba **Arquivo** não aparece até a parte C.

### Histórico

- Uma linha por mudança, da mais nova para a mais velha: o que foi ("Reordenou a fila de Química", "Sábado 26 virou folga", "Concluiu Razão e proporção", "Importou 44 assuntos em Física"), quem fez (você ou IA via MCP) e quando. Mostra as 50 últimas, com "Mostrar mais".
- A linha não diz o efeito que a mudança teve ("Química foi adiada 1 semana"): ele não é guardado, e recalcular hoje daria outro número.
- **Desfazer na linha tira só aquela mudança.** O que foi feito depois fica, inclusive as tarefas concluídas.
- Isso só vale se o que ela mudou continua como ela deixou. Se outra mudança mexeu depois na mesma coisa, o botão fica apagado e diz por quê: "Este assunto mudou depois", "3 destes assuntos já têm parte feita".
- Desfazer uma mudança antiga entra no Histórico como outra linha ("Desfez: Sábado 26 virou folga"), e também pode ser desfeito. Desfazer a mais nova é o mesmo que o Ctrl+Z.
- Desfazer uma conclusão desmarca aquela tarefa, seja de que dia for: foi a pessoa que pediu. O dia dourado que dependia dela sai junto.
- A linha que criou o plano fica com o botão apagado ("Esta mudança criou o plano"), a não ser que seja a mais nova.

### Também entram

- **Bloco posto em "Livre" na Semana** passa a ser oferecido como próximo tempo livre no "Ficou de ontem", com as mesmas regras dos outros: de agora em diante, sem os de dia de folga ou simulado, e contando o que já está preso ali. Vale só o bloco que era de matéria e a pessoa trocou por Livre; Treino ou Revisão trocados por Livre, e o bloco que já nasceu livre na grade, continuam como hoje.
- **O menu lateral abre e recolhe com animação:** menu, conteúdo e aviso andam juntos, e os nomes somem e voltam aos poucos. Quem desliga animações no sistema continua com a troca instantânea.

## Regras que não podem quebrar

1. **O passado não muda.** Feitas ficam com dia, bloco e parte. Por isso um assunto com parte feita não troca de matéria nem é apagado. A única exceção é a pessoa desfazer a própria conclusão.
2. **Mexer na fila não muda os blocos de hoje que já começaram.** Neles, nenhuma tarefa sai e nenhuma entra. A tarefa aberta que sairia é presa ali na mesma gravação, como a Semana já faz; e um bloco cuja tarefa já foi feita não ganha outra no lugar. Se a pessoa apaga ou muda de matéria o próprio assunto em andamento, ele sai, e o próximo da fila entra. O bloco que já começou e estava vazio, por falta de assunto, recebe o assunto novo na hora, como o Hoje já faz (esclarecido ao escrever o plano).
3. **Reordenar não muda a data em que a matéria termina**, nem num dia em que já houve tarefa feita.
4. **Apagar um assunto, trocar a matéria dele ou tirar uma parte solta as tarefas presas** correspondentes na mesma gravação; o Desfazer as prende de novo.
5. **Dias passados sem pendência são marcados como respondidos** na mesma gravação, como ao criar um assunto, para a nova ordem não inventar tarefas abertas em ontem. Se o dia virou com o app aberto e o "Ficou de ontem" ainda não foi respondido, a mudança que trocaria essas tarefas espera a resposta: "Primeiro responda o que ficou de ontem." (esclarecido ao escrever o plano).
6. **O que não muda nada não é gravado.**
7. Cada ação é um passo só do Desfazer, e desfazer devolve o estado idêntico, com a posição na fila.
8. O efeito mostrado é o mesmo que será gravado: sai do núcleo, com as mesmas operações numa cópia.

## Caminhos considerados

**Onde mexer na fila**
- **Na tela de Configuração (escolhido):** é a que já foi desenhada e aprovada, e as partes B e C entram nela.
- Numa janela aberta pelo Hoje: menor, mas teria de ser refeita na Configuração.

**O Desfazer do Histórico**
- **Tirar só aquela mudança (escolhido):** é o que o desenho da tela sugere e o que a pessoa espera. Custa mais para construir, e às vezes o botão fica apagado.
- Voltar o plano até ali: usa o Desfazer que já existe, mas desfazer na sexta uma mudança de segunda desmarcaria tudo o que foi estudado na semana.
- Botão só na linha mais nova: simples, mas o Histórico viraria só leitura.

**Arrastar**
- **O arrastar do navegador, com menu para o teclado (escolhido):** é o que a Semana usa, sem dependência nova.
- Uma biblioteca de arrastar: mais bonita durante o gesto, mas é dependência nova.

## Limites para quem constrói

- **A ordem da fila já tem coluna no banco** (`assunto.ordem`), então nenhuma tabela muda. O que muda é o código, que hoje mantém a fila em ordem de número do assunto: criar, apagar e desfazer precisam guardar a posição.
- **O histórico antigo continua valendo:** operações gravadas sem posição ainda desfazem e refazem com o mesmo resultado de hoje.
- **O ponto mais arriscado é a regra 2.** O motor calcula em que bloco a tarefa feita hoje estava usando a ordem atual da fila (`planejados`, em `motor.rs`), então mudar a ordem muda essa conta. Um teste descartável em 2026-12-24 mostrou que prender a tarefa feita no bloco dela resolve, sem guardar nada novo no banco.
- **Tirar uma mudança do meio** precisa que as mudanças da Semana guardem a posição na lista; hoje a que volta vai para o fim (`DesfazerMudancaNaGrade`, em `operacoes.rs`). O "dias respondidos" não volta atrás ao tirar uma mudança antiga.
- **A versão do banco sobe para 6 mesmo sem tabela nova,** porque um `bosco-mcp` antigo desfaria errado as operações novas. Como na versão 5, o app e o conector são trocados juntos.
- Toda regra no núcleo; a tela só mostra o que ele devolve, inclusive o que cada linha permite.
- A maior fila do plano ENEM Medicina, usado nos testes, tem 155 assuntos: arrastar perto da borda precisa rolar a lista, e abrir a tela não pode engasgar.
- Desenho e textos seguem `docs/design/`; o que muda dele (título com seta, seções apagadas, sem material, sem efeito no Histórico) é anotado no mapa das telas.

## Como saber que está pronto

- Mudanças sorteadas na fila (mover, criar, editar, apagar, importar), misturadas com as da Semana e com feitas: desfazer tudo volta ao estado idêntico, nenhuma feita muda, e nos blocos de hoje que já começaram nenhuma tarefa some nem aparece.
- Tirar uma mudança do meio do Histórico deixa intactas as feitas e as mudanças posteriores, ou é recusado sem mudar nada.
- Um banco da versão 5 abre, e o histórico dele desfaz e refaz igual.
- Tudo o que o mouse faz na fila, o teclado também faz.
- As telas ficam abaixo de 2% de diferença do desenho, fora o que esta spec muda.
- No app compilado, com o plano ENEM Medicina: mover, editar, apagar e importar, e desfazer pelo Histórico.

## Decisões minhas, aceitas pelo dono

- Seções que ainda não existem aparecem apagadas, em vez de escondidas.
- Material, link, anexo e prazo ficam fora até a parte C.
- Assunto com parte feita não é apagado nem troca de matéria.
- O Histórico não mostra o efeito de cada mudança.
- Os concluídos aparecem antes dos abertos, mesmo que na fila estejam no meio.
- Só o bloco de matéria trocado por Livre conta como próximo tempo livre.
- A limpeza dos números vale para toda lista colada.

Related: [Mapa das telas](../design/mapa-telas.md) · [Motor](../sistema/motor.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Fatia 3, a Semana](../decisoes/2026-12-23-fatia-3-a-semana.md)
