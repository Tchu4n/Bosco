---
title: "Spec: Configuração, parte A (filas e histórico)"
date: 2026-12-24
tags: [spec, configuracao, filas, historico]
status: aguardando o dono
---

# Configuração, parte A: filas e histórico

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

- Cada linha: posição, nome, tipo e, à direita, "concluído 5 jan", "agora · 1 bloco", "1 de 3 blocos feitos" ou "2 blocos".
- **"Agora"** (em amarelo) é o primeiro assunto da fila que ainda não terminou. A tela abre com ele à vista.
- **Concluídos** ficam no topo, sem alça: mudar a ordem deles não teria efeito.
- **Arrastar** pela alça muda a ordem. **Pelo teclado**, a alça abre um menu: uma acima, uma abaixo, para o começo, para o fim. Para um salto longo, a janela de editar tem o campo "Onde entra na fila".
- Um assunto não pode ir para antes dos concluídos.
- Reordenar grava na hora, sem janela, com o aviso "Fila de Química reordenada" e Desfazer. Não há efeito a mostrar: a quantidade de blocos é a mesma.
- Clicar na linha abre **Editar assunto**.

### Novo assunto e Editar assunto

- É a mesma janela: nome, matéria, tipo, quantos blocos e onde entra na fila ("no fim", "no começo" ou "depois de…", com busca). O novo entra no fim, se a pessoa não mudar.
- O aviso azul diz o efeito antes de salvar: "Química termina 1 semana depois", com a data. A frase, o ano e o vermelho de "depois da reta final" seguem as regras que a Semana já usa. Sem mudança na previsão: "Nenhuma matéria muda de data."
- **Apagar assunto** fica na janela de editar, com o efeito, e pede confirmação ali mesmo.

| O assunto | Nome e tipo | Blocos | Matéria e posição | Apagar |
|---|---|---|---|---|
| ainda não começou | sim | de 1 em diante | sim | sim |
| tem parte feita | sim | não menos que a última parte feita | não | não: "Já tem parte feita. Para encerrar, diminua os blocos." |
| concluído | sim | só para mais (volta a ter o que fazer) | não | não |

### Importar cronograma

- O botão abre a lista colada que já existe, agora com "Onde entra", o efeito na previsão e a limpeza do começo das linhas.
- Sai do nome o que é contagem: "Semana 1 —", "1.", "01)", "1 -". Um número que faz parte do nome fica ("3 leis de Newton"). A prévia mostra o nome já limpo.
- A limpeza vale também para a lista colada do assistente e do Hoje, para o mesmo texto não dar nomes diferentes.
- A aba **Arquivo** não aparece até a parte C.

### Histórico

- Uma linha por mudança, da mais nova para a mais velha: o que foi ("Reordenou a fila de Química", "Sábado 26 virou folga", "Concluiu Razão e proporção", "Importou 44 assuntos em Física"), quem fez (você ou IA via MCP) e quando. Mostra as 50 últimas, com "Mostrar mais".
- A linha não diz o efeito que a mudança teve ("Química foi adiada 1 semana"): ele não é guardado, e recalcular hoje daria outro número.
- **Desfazer na linha volta o plano até antes daquela mudança.** Na mais nova, desfaz só ela. Nas outras, uma confirmação diz o que vai junto: "Isto desfaz também as 3 mudanças feitas depois." O Refazer do menu traz de volta, uma por vez, até a pessoa fazer outra mudança.
- Na linha que criou o plano, a confirmação diz que o plano inteiro sai.

### Também entram

- **Bloco posto em "Livre" na Semana** passa a ser oferecido como próximo tempo livre no "Ficou de ontem", com as mesmas regras dos outros: de agora em diante, sem os de dia de folga ou simulado, e contando o que já está preso ali.
- **O menu lateral abre e recolhe com animação:** menu, conteúdo e aviso andam juntos, e os nomes somem e voltam aos poucos. Quem desliga animações no sistema continua com a troca instantânea.

## Regras que não podem quebrar

1. **O passado não muda.** Feitas ficam com dia, bloco e parte. Por isso um assunto com parte feita não troca de matéria nem é apagado.
2. **A tarefa em andamento fica no bloco.** Se reordenar, acrescentar ou editar outro assunto tiraria do Hoje uma tarefa aberta de um bloco que já começou, ela é presa ali na mesma gravação, como a Semana já faz. Se a pessoa apaga ou muda de matéria o próprio assunto, ele sai.
3. **Um assunto apagado, ou uma parte que deixou de existir, solta as tarefas presas dele** na mesma gravação; o Desfazer as prende de novo.
4. **Dias passados sem pendência são marcados como respondidos** na mesma gravação, como ao criar um assunto, para a nova ordem não inventar tarefas abertas em ontem.
5. **O que não muda nada não é gravado.**
6. Cada ação é um passo só do Desfazer, e desfazer devolve o estado idêntico, com a posição na fila.
7. O efeito mostrado é o mesmo que será gravado: sai do núcleo, com as mesmas operações numa cópia.

## Caminhos considerados

**Onde mexer na fila**
- **Na tela de Configuração (escolhido):** é a que já foi desenhada e aprovada, e as partes B e C entram nela.
- Numa janela aberta pelo Hoje: menor, mas teria de ser refeita na Configuração.

**O Desfazer do Histórico**
- **Voltar até ali (proposto):** usa o Desfazer que já existe, nunca falha, e a confirmação diz o que vai junto.
- Desfazer só aquela mudança: é o que o desenho sugere, mas duas mudanças podem depender uma da outra (apagar um assunto que depois foi movido). Seria preciso recusar parte dos casos e guardar a ordem das mudanças da Semana de outro jeito.
- Botão só na linha mais nova: simples, mas o Histórico viraria só leitura.

**Arrastar**
- **O arrastar do navegador, com menu para o teclado (escolhido):** é o que a Semana usa, sem dependência nova.
- Uma biblioteca de arrastar: mais bonita durante o gesto, mas é dependência nova.

## Limites para quem constrói

- **A ordem da fila já tem coluna no banco** (`assunto.ordem`), então nenhuma tabela muda. O que muda é o código, que hoje mantém a fila em ordem de número do assunto: criar, apagar e desfazer precisam guardar a posição.
- **O histórico antigo continua valendo:** operações gravadas sem posição ainda desfazem e refazem com o mesmo resultado de hoje.
- **A versão do banco sobe para 6 mesmo sem tabela nova,** porque um `bosco-mcp` antigo desfaria errado as operações novas. Como na versão 5, o app e o conector são trocados juntos.
- Toda regra no núcleo; a tela só mostra o que ele devolve, inclusive o que cada linha permite.
- A maior fila do plano de exemplo tem 155 assuntos: arrastar perto da borda precisa rolar a lista, e abrir a tela não pode engasgar.
- Desenho e textos seguem `docs/design/`; o que muda dele (título com seta, seções apagadas, sem material, sem efeito no Histórico) é anotado no mapa das telas.

## Como saber que está pronto

- Mudanças sorteadas na fila (mover, criar, editar, apagar, importar), misturadas com as da Semana e com feitas: desfazer tudo volta ao estado idêntico, nenhuma feita muda e nenhuma tarefa em andamento some.
- Um banco da versão 5 abre, e o histórico dele desfaz e refaz igual.
- Tudo o que o mouse faz na fila, o teclado também faz.
- As telas ficam abaixo de 2% de diferença do desenho, fora o que esta spec muda.
- No app compilado, com o plano de exemplo: mover, editar, apagar e importar, e voltar pelo Histórico.

## Decisões minhas, para o dono conferir

- Seções que ainda não existem aparecem apagadas, em vez de escondidas.
- Material, link, anexo e prazo ficam fora até a parte C.
- Assunto com parte feita não é apagado nem troca de matéria.
- O Histórico não mostra o efeito de cada mudança.
- A limpeza dos números vale para toda lista colada.

Related: [Mapa das telas](../design/mapa-telas.md) · [Motor](../sistema/motor.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Fatia 3, a Semana](../decisoes/2026-12-23-fatia-3-a-semana.md)
