---
title: Pendências e notificações
date: 2026-12-13
tags: [sistema, pendencias, notificacoes]
---

# Pendências e notificações

> [!NOTE]
> **Situação em 2026-12-28:** **pronto** ([Plano 12](../planos/2026-12-27-pendencias.md)): o sino, o painel, o aviso ao abrir, a janela, a página Pendências e as [questões no Hoje](dia-e-tarefas.md#questões-no-hoje). Como cada coisa aparece está no [Mapa das telas](../design/mapa-telas.md#pendências).

A pessoa anota em segundos, e o Bosco traz de volta até ser feito: a questão errada no bloco de Revisão, o resto no sino.

## Os dois tipos

| | **Refazer questão** | **Lembrete** |
|---|---|---|
| Para quê | uma questão que a pessoa errou | uma tarefa com data |
| Quando volta | nos blocos de Revisão, da semana seguinte em diante | no dia do prazo |
| Até quando | até ser refeita | até ser feito, ou até a data em que deixa de valer |
| Matéria | obrigatória | opcional |
| Categoria | sempre "Questão" | criada pela pessoa |
| Repete | não | pode repetir |

- A janela **Novo lembrete** abre da página Pendências, do painel do sino e, para a questão, do botão em cada [tarefa do Hoje](dia-e-tarefas.md#questões-no-hoje).
- O tipo não muda na edição. Quem errou o tipo apaga e cria outro.
- **Tamanhos:** texto até 120 letras, "Link ou referência" até 200, categoria até 24. Quebra de linha colada vira espaço.
- "Link ou referência" é só texto: diz onde está a questão ou a aula, e não abre com um clique.
- O prazo vai de hoje a 31/12/2150. Ao editar algo já vencido, o prazo antigo continua aceito enquanto a pessoa não mexe nele.

## Categorias

- A categoria tem nome e um de oito ícones. O nome não se repete, sem diferenciar maiúsculas, e "Questão" não pode ser usado: é um tipo.
- Todo plano começa com **Aula**. O plano novo criado com o modelo ENEM traz também **Anki** e **Isolada**. Quem já tinha um plano ganha só "Aula", porque o app não guarda de que modelo ele nasceu; o plano importado sem categorias também.
- Categoria não se apaga nesta parte. A que não tem nada aberto não aparece nos filtros.

## Como o prazo funciona

**Vez** é a data a que uma conclusão se refere. No lembrete, é a data em que ele cai; na questão, o dia que a tela mostrava ao marcar. Uma vez só se marca uma vez.

- **Sem repetição:** passou do prazo, insiste até ser feito. Com a chave "Depois do prazo, não vale mais", o último dia é o do prazo; no dia seguinte vai para Encerrados.
- **Repetições:** todo dia, toda semana (no dia da semana do prazo) ou todo mês (no dia do mês da primeira data; num mês mais curto, o último dia dele).
- "Até quando vale" é um dado só. Com repetição, é o "Repetir até": depois dele não há vez nova, e a que ficou aberta deixa de valer. Sem repetição, só pode ser o próprio prazo (a chave acima).

### A vez de agora

Há sempre **uma linha só** por lembrete. A vez dele não é gravada, é calculada por uma conta direta, sem percorrer dia por dia (o prazo vai até 2150). Entre as datas da série:

1. a última que já chegou, se não foi feita (é ela que "venceu");
2. senão, a primeira seguinte que não foi feita.

- Não fez na segunda? Na terça a linha diz "venceu seg 4" e insiste até a próxima segunda, quando a nova toma o lugar.
- Fez na quarta? Conta para a vez da segunda, e a próxima é na outra segunda.
- Fez adiantado, sem nada vencido? Conta para a vez que ia chegar.
- As vezes já feitas ficam guardadas. Uma vez só conta como feita se for da mesma data.

### Editar

- O campo Prazo mostra a vez atual. Mudar o prazo ou a repetição começa uma série nova na data escolhida: "toda sexta" com o prazo no sábado vira "todo sábado".
- A série nova não pode começar numa data já feita noutro dia: a linha sumiria. Feita hoje, pode, e ela fica riscada. Mudar o prazo de uma linha riscada mostra já a vez nova.
- Mudar só o texto não mexe na série, e quem repete todo dia 31 continua no 31. Vale mesmo que a meia-noite tenha passado com a janela aberta, ou que a linha esteja riscada.
- Se o lembrete mudou por fora com a janela aberta, nada é sobrescrito.

## Os cartões

| Cartão | O que entra |
|---|---|
| **Para hoje** | o que venceu, do mais antigo para o mais novo, e depois o que vence hoje |
| **Questões para refazer** | todas as abertas, da mais antiga para a mais nova, também as desta semana, que já podem ser marcadas |
| **Esta semana** | até domingo |
| **Com prazo longo** | o resto |
| **Encerrados** | o que deixou de valer sem ser feito e as repetições que chegaram ao fim, a partir do dia seguinte ao último (toda feita adiantada, do dia seguinte à última marcação), da data mais nova para a mais antiga. Editar traz de volta, se a data nova ainda vale; Apagar tira dali |

- **O que foi feito hoje fica riscado no lugar até o dia virar,** para dar para desmarcar. A próxima vez do que se repete só aparece no dia seguinte. A questão errada de novo também fica riscada, e os detalhes dela dizem "errei de novo".
- A exceção: se já há outra vez vencida ou de hoje, ela aparece na hora. Só acontece quando a pessoa marca, depois da meia-noite, a vez que a tela ainda mostrava.
- Marcar aceita a vez que a tela pode estar mostrando: a que está aberta hoje ou a que estava aberta ontem, qualquer que seja a data dela. Outra é recusada, porque o lembrete mudou.
- Desmarcar aceita só o que foi marcado hoje ou ontem.

## Quando a questão volta

- Conta o dia em que ela foi anotada ou, se já houve **Errei de novo**, o dia do último clique. Ela volta da segunda-feira seguinte a esse dia em diante, em todo bloco de Revisão, até ser refeita.
- A ordem da lista é esse dia, e não a segunda-feira; no empate, a ordem de criação.
- **Bloco de Revisão** é célula de Revisão num dia que o Hoje trata como dia de estudo, já com trocas, folgas e mudanças do Calendário, e todo bloco de um [dia de revisão](dia-e-tarefas.md#dia-de-revisão). Tarefa presa ali não muda isso.
- O que aparece dentro do bloco está em [Revisão](revisao.md#a-questão-errada).

## O sino

- **O número** é a quantidade de coisas para hoje: cada lembrete vencido ou de hoje conta um, e as questões contam um no total.
- As questões que já podem voltar entram no número **se hoje tem bloco de Revisão, ou se não há mais nenhum até domingo**. Com a Revisão na sexta, contam de sexta a domingo; se a sexta vira folga, contam já. Quem não tem bloco de Revisão nenhum é lembrado todo dia: o sino é o único aviso.
- Antes do começo e depois do fim do plano, as questões não contam. Refeitas ou erradas de novo todas as que já podiam voltar, elas saem do número.
- O sino pulsa enquanto o número não é zero. Com a redução de movimento do sistema ligada, só mostra o número. O leitor de tela diz por extenso: "1 lembrete e 3 questões para hoje".
- **O painel** lista esses itens com o círculo de concluir e a linha "3 questões para refazer", que leva à página. Sem nada, diz "Nada para hoje".
- Não há "marcar como lida" nem abas: um lembrete vencido só sai do número quando a pessoa conclui, muda o prazo ou apaga, ou quando deixa de valer.

### O aviso ao abrir

- Se há algo para hoje, um aviso embaixo da tela diz "1 lembrete e 3 questões para hoje", com o botão **Ver**, que abre o painel. Some sozinho em 8 segundos; o sino continua.
- Aparece **uma vez por dia aberto**, ao abrir o app ou quando o dia vira com ele aberto, na tela em que a pessoa estiver, menos no assistente.
- Só aparece depois que o app já leu se há ["Ficou de ontem"](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta) naquele dia; não espera a resposta, a não ser no Hoje, onde a janela está na tela.
- No Hoje, espera a janela e os avisos fecharem; nas outras telas, só os avisos delas.
- Com o painel do sino aberto na virada do dia, não aparece: o painel já mostra o que ele diria. No Hoje, se a janela "Ficou de ontem" fecha o painel, o aviso vem depois dela.
- Com a janela Novo lembrete ou Categorias aberta, nenhum aviso com Desfazer aparece; ao fechar, o que ainda vale aparece.

## Regras que não podem quebrar

1. Criar, concluir, editar ou apagar aqui **nunca muda** fila, grade, previsão, dia dourado nem o "Ficou de ontem". Também não é recusado por haver "Ficou de ontem" sem resposta. O motor não lê lembretes.
2. Toda mudança entra no [Histórico](operacoes-desfazer-ia.md#lembretes-e-categorias) e se desfaz.
3. **O que foi feito fica guardado**, com o dia, mesmo depois de apagar: o [Desempenho](desempenho.md) e o relatório vão precisar. Apagar grava a data, como na [matéria apagada](motor.md#matéria-apagada).
4. O que é para hoje, quem venceu e qual questão aparece são contas do núcleo, feitas a partir da data. Nada é gravado só porque o dia virou.
5. Matéria apagada continua com o nome nas questões e nos lembretes já criados, e sai da lista de escolha. Desfazer a criação de uma matéria ou de uma categoria é recusado enquanto um lembrete, mesmo apagado, a usa.
6. Tudo o que se clica se move como botão, e nenhuma frase de explicação fica solta na tela: ela vai no "?" e nas palavras marcadas ([Dicas](../specs/2026-12-27-dicas-design.md)).
7. Marcar grava a vez que a tela mostrava, mesmo que a meia-noite passe entre a leitura e o clique.
8. [Importar um plano inteiro](modelo-de-dados.md#no-banco) troca também os lembretes e as categorias, no mesmo lote: o número de uma matéria pode ser de outra no plano novo.

O texto de lembrete e o nome de categoria não entram no [registro de erros](diagnostico.md).

## Fica para depois

- Anexar arquivo, e abrir o link com um clique.
- Repetição em texto livre, e adiar só uma vez algo que se repete.
- Tocar numa hora marcada, avisar com o app fechado, ou no celular.
- **Avisos que não são tarefa:** semana reorganizada pelo motor, matéria que passa de um evento, meta que estoura. Só com eles faz falta guardar cada aviso, com lido e não lido.
- Criar pendência a partir de um assunto: o [assunto adiado](revisao.md#assunto-adiado) (fatia Revisão) e o assunto não concluído.
- Apagar categoria.
- Ferramentas da IA para lembretes.

Related: [Sistema](INDEX.md) · [Revisão](revisao.md) · [Dia e tarefas](dia-e-tarefas.md) · [Modelo de dados](modelo-de-dados.md) · [Spec](../specs/2026-12-27-pendencias-design.md)
