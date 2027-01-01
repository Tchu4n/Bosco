---
title: "Spec: Pendências, sino e questão errada"
date: 2026-12-27
tags: [spec, pendencias, notificacoes, revisao]
status: aprovada em 2026-12-27
---

# Pendências, sino e questão errada

O dono escolheu começar por aqui em 2026-12-27, antes da Configuração C.

## Intenção

A pessoa erra uma questão, promete refazer na semana seguinte e esquece qual era. Com as listas semanais e as tarefas do tipo "depois eu faço" acontece o mesmo. Com esta parte ela anota em segundos, e o Bosco traz de volta: a questão no bloco de Revisão, o resto no sino, até ser feito.

## Metas, não-metas, anti-metas

- **Metas:**
  - anotar uma questão errada sem sair do Hoje;
  - trazer a questão de volta na semana seguinte, no bloco de Revisão, até ser refeita;
  - lembrar do que tem prazo, inclusive do que se repete, ao abrir o app e no sino;
  - deixar a pessoa dizer até quando uma tarefa vale a pena.
- **Não-metas:**
  - anexar arquivo, e abrir link com um clique (pediria uma dependência nova);
  - tocar numa hora marcada, avisar com o app fechado, ou no celular;
  - o cartão "Assunto adiado", os outros tipos de revisão sugerida e a janela "Marcar esta revisão?";
  - avisos sobre a semana reorganizada, metas e eventos;
  - a mensagem de aniversário;
  - repetição em texto livre, e adiar só uma vez de algo que se repete;
  - ferramentas da IA para lembretes.
- **Anti-metas:**
  - tomar tempo de uma matéria ou mudar uma previsão;
  - empilhar repetições perdidas ("você deve 9 dias de Anki");
  - lotar o bloco de Revisão com uma lista sem fim.

## Os dois tipos

| | **Refazer questão** | **Lembrete** |
|---|---|---|
| Para quê | uma questão que a pessoa errou | uma tarefa com data |
| Quando volta | nos blocos de Revisão, da semana seguinte em diante | no dia do prazo |
| Até quando | até ser refeita | até ser feito, ou até a data em que deixa de valer |
| Matéria | obrigatória | opcional |
| Categoria | sempre "Questão" | criada pela pessoa |
| Repete | não | pode repetir |

## Como fica para a pessoa

### Criar

A janela **Novo lembrete** abre de três lugares:

- **página Pendências**, botão **+ Lembrete** no topo;
- **painel do sino**, no mesmo botão, em qualquer tela depois que há um plano;
- **página Hoje**, no botão **Anotar questão errada**: um círculo pequeno com um marcador de página, à direita da matéria, em cada tarefa. A janela já vem em "Refazer questão", com a matéria preenchida. O botão continua na tarefa concluída, porque muitas vezes o erro só aparece na correção.

O marcador de página é o ícone da questão no app inteiro. O sino já é o das notificações, e o lápis das telas desenhadas já quer dizer "editar".

No alto da janela, a pessoa escolhe entre **Lembrete** e **Refazer questão**. O resto segue a tela desenhada: campos em duas colunas, com Prazo e Repetir lado a lado. Em 1280×720, se não couber, a janela rola por dentro e os botões continuam à vista.

> **Refazer questão**
> Qual questão? — [ Questão 12, razão e proporção ]
> Matéria — [ Matemática ▾ ]
> Link ou referência (opcional) — [ PDF, página 4 ]
>
> Volta na Revisão: sex 15 jan, Noite.
>
> [ Cancelar ]  [ Salvar questão ]

> **Lembrete**
> O que precisa fazer? — [ Isolada de humanas ]
> Categoria — [ Isolada ▾ ]   Matéria (opcional) — [ Nenhuma ▾ ]
> Prazo — [ sex, 08 / 01 / 2027 ]   Repetir — [ Toda sexta ▾ ]
> Repetir até (opcional) — [ ter, 31 / 08 / 2027 ]   Link ou referência (opcional) — [ ]
>
> [ Cancelar ]  [ Salvar lembrete ]

- **"Volta na Revisão"** mostra o primeiro bloco de Revisão da semana seguinte em diante. No modelo ENEM ele costuma ser um só por semana, no último dia útil. Se não há nenhum: "Fica em Pendências: não há bloco de Revisão daqui até o fim do plano."
- **Repetir** oferece: Não repete, Todo dia, Toda <dia da semana do prazo>, Todo dia <número> do mês. Num mês mais curto, vale o último dia.
- Sem repetição, no lugar de "Repetir até" aparece a chave **Depois do prazo, não vale mais**, desligada.
- "Link ou referência" é só texto: diz onde está a questão ou a aula, e não abre com um clique.
- O prazo vai de hoje a 31/12/2150, com o campo de data e o calendário que o app já tem. Ao editar algo já vencido, o prazo antigo continua aceito enquanto a pessoa não mexe nele.

### A página Pendências

Abre pelo menu lateral, que hoje não faz nada nesse item.

- **No topo:** as pílulas "Semana 2 de 34", "9 pendências" (tudo o que está aberto) e "2 para hoje" (o que está no primeiro cartão), o botão + Lembrete e o sino.
- **Filtros:** Todas, Questão e as categorias que têm algo aberto, com a contagem. A categoria escolhida, ou com algo feito hoje, continua ali com "0" até o dia virar. Se não couberem numa linha, passam para a de baixo. À direita, o botão **Categorias**.
- **Quatro cartões.** O vazio não aparece:
  1. **Para hoje:** o que venceu, em vermelho e do mais antigo para o mais novo, e depois o que vence hoje;
  2. **Questões para refazer:** da mais antiga para a mais nova, também as desta semana, que já podem ser marcadas;
  3. **Esta semana:** até domingo;
  4. **Com prazo longo.**
- **Cada linha** tem o círculo de concluir à esquerda, o texto, os detalhes embaixo, a pílula da matéria à direita e um menu com Editar e Apagar. A questão tem também o Errei de novo. O ícone da categoria abre a linha de detalhes; no que venceu, entra o triângulo de aviso no lugar dele, para não depender só da cor. Exemplos dos detalhes:
  - "Questão · PDF, página 4 · aberta há 3 dias";
  - "Isolada · até sex 8 · toda sexta";
  - "Aula · venceu sáb 9 · aberta há 9 dias";
  - "Questão · errei de novo · aberta há 3 dias": a questão errada de novo hoje fica riscada como a refeita, e os detalhes (depois da referência, se houver) dizem qual foi.
- **O que foi feito hoje fica riscado no lugar até o dia virar,** para dar para desmarcar. A próxima vez do que se repete só aparece no dia seguinte.
- **Encerrados**, no fim da página, é uma linha fechada com a contagem. Guarda o que deixou de valer sem ser feito e as repetições que chegaram ao fim, a partir do dia seguinte ao último. Editar traz de volta, se a data nova ainda vale; Apagar tira dali.
- **Sem nada aberto:** "Nada pendente" com o botão + Lembrete. **Sem plano:** o mesmo quadro, com o botão que leva a montar o plano.

O botão **Categorias** abre uma janela com a lista, um lápis para mudar nome e ícone, e **Nova categoria**, que é a janela já desenhada: nome de até 24 letras, com contador, e um dos oito ícones. Categoria não se apaga nesta parte; a que não tem nada aberto não aparece nos filtros. Todo plano começa com "Aula"; o plano novo criado com o modelo ENEM traz também "Anki" e "Isolada". Quem já tem um plano ganha só "Aula", porque o app não guarda de que modelo ele nasceu. "Questão" não está na lista, porque é um tipo, e o nome não pode ser usado de novo.

### A questão no Hoje

A etiqueta do bloco passa a dizer "Noite · Revisão" (ou "Noite · Revisão · agora"). Dentro dele aparecem **até 5 questões por vez**, da mais antiga para a mais nova.

Cada questão é uma linha como a da tarefa: círculo, texto, a referência embaixo, a pílula da matéria e o botão **Errei de novo**. Texto e referência que não cabem são cortados com "…", e o inteiro aparece ao parar o mouse. Só o círculo marca, para um clique fora do lugar não dar a questão por refeita.

- **Refeita:** a questão sai, e a próxima entra no lugar. Quem tem tempo faz todas; quem não tem vê só cinco.
- **Errei de novo:** ela sai por hoje e volta na semana seguinte, como se tivesse sido anotada agora. Sem isso, cinco questões difíceis ocupariam as cinco vagas toda semana.
- **Não deu tempo:** nada a fazer. Ela volta no próximo bloco de Revisão, na frente das mais novas.
- O que não couber aparece como "mais 7 em Pendências", e o clique leva à página. Só contam as que já podem voltar, não as anotadas nesta semana.
- As já respondidas hoje se juntam numa linha fechada, "3 respondidas hoje". Aberta, mostra cada uma riscada, com "refeita" ou "errei de novo", e desmarcar devolve.
- **Dois blocos de Revisão no mesmo dia:** a lista é uma só e aparece no bloco em andamento; antes ou entre eles, no próximo; depois do último, nele.
- A questão não é tarefa: não vira Atrasada, não entra no "Ficou de ontem", não impede o dia dourado e não doura um dia sem tarefa.

Só há questões no Hoje em dia de estudo com bloco de Revisão. Em folga, simulado, dia livre, reta final, ou antes de o plano começar, elas ficam em Pendências, onde têm os mesmos dois botões.

### O sino

- **O número** é a quantidade de coisas para hoje: cada lembrete vencido ou de hoje conta um, e as questões contam um no total, para 12 questões não virarem um 12 no sino. O leitor de tela diz por extenso: "1 lembrete e 3 questões para hoje".
- As questões que já podem voltar entram no número **se hoje tem bloco de Revisão, ou se não há mais nenhum até domingo**. Com a Revisão na sexta, elas contam de sexta a domingo. Se a sexta vira folga, passam a contar já. Quem não tem bloco de Revisão nenhum é lembrado todo dia até resolver as da semana: sem horário reservado, o sino é o único aviso. Antes do começo e depois do fim do plano, não contam.
- Refazer ou marcar "Errei de novo" em todas as que já podem voltar as tira do número.
- O sino pulsa enquanto o número não é zero. Com a redução de movimento do sistema ligada, só mostra o número.
- **O painel** lista esses itens com o círculo de concluir, a linha "3 questões para refazer", que leva à página, e os botões + Lembrete e Pendências. O que se conclui ali fica riscado até o painel fechar. Se a lista for longa, rola por dentro. Sem nada, diz "Nada para hoje"; antes de haver plano, só isso.
- **Ao abrir o app, e quando o dia vira com ele aberto,** se há algo para hoje, um aviso embaixo da tela diz "1 lembrete e 3 questões para hoje", com o botão **Ver**, que abre o painel. Some sozinho em 8 segundos, como os outros avisos; o sino continua. Ele espera a janela "Ficou de ontem" fechar e o aviso de tarefa que mudou de bloco sair.

O painel não tem "marcar como lida" nem abas: um lembrete vencido só sai do número quando a pessoa conclui, muda o prazo ou apaga, ou quando deixa de valer. Calar o aviso sem fazer a tarefa é o que ela quer evitar.

## Como o prazo funciona

- **Sem repetição:** passou do prazo, insiste até ser feito. Com a chave "não vale mais" ligada, o último dia é o do prazo; no dia seguinte vai para Encerrados.
- **Com repetição:** há sempre **uma linha só**, a da vez.
  - Não fez na segunda? Na terça a linha diz "venceu seg 4" e insiste até a próxima segunda, quando a nova toma o lugar.
  - Fez na quarta? Conta para a vez da segunda, e a próxima é na outra segunda.
  - Fez adiantado, sem nada vencido? Conta para a vez que ia chegar.
  - "Repetir até" é o último dia: depois dele não há vez nova, e a que ficou aberta deixa de valer.
- **Editar:** o campo Prazo mostra a vez atual. Mudar o prazo ou a repetição começa uma série nova na data escolhida: "toda sexta" com o prazo no sábado vira "todo sábado". Mudar só o texto não mexe na série, e quem repete todo dia 31 continua no 31.
- As vezes já feitas ficam guardadas. Uma vez só conta como feita se for da mesma data.

## Regras que não podem quebrar

1. Criar, concluir, editar ou apagar aqui **nunca muda** fila, grade, previsão, dia dourado nem o "Ficou de ontem". Também não é recusado por haver "Ficou de ontem" sem resposta.
2. Toda mudança entra no Histórico e se desfaz: "Criou o lembrete …", "Refez Questão 12", "Apagou …". Uma linha de concluir se desfaz sozinha, olhando só a vez dela. Uma linha de criar, editar ou apagar só se desfaz se o lembrete continua como ela o deixou; senão, "Este lembrete mudou depois".
3. **O que foi feito fica guardado**, com o dia, mesmo depois de apagar: o Desempenho e o relatório vão precisar. Apagar grava a data, como na [matéria apagada](../sistema/motor.md#matéria-apagada).
4. O que é para hoje, quem venceu e qual questão aparece são contas do núcleo, feitas a partir da data. Nada é gravado só porque o dia virou.
5. Matéria apagada continua com o nome nas questões e nos lembretes já criados, e sai da lista de escolha. Desfazer a criação de uma matéria ou de uma categoria é recusado enquanto um lembrete a usa.
6. Tudo o que se clica se move como botão, e nenhuma frase de explicação fica solta na tela: ela vai no "?" e nas palavras marcadas ([Dicas](2026-12-27-dicas-design.md)).
7. Marcar grava a vez que a tela mostrava, mesmo que a meia-noite passe entre a leitura e o clique.
8. Importar um plano inteiro (hoje só pelo `bosco-mcp`) troca também os lembretes e as categorias, no mesmo lote: o número de uma matéria pode ser de outra no plano novo.

## Os textos das dicas

O "?" da página **Pendências**:

- **Errou uma questão?** Clique em + Lembrete e escolha Refazer questão. Ela volta na {Revisão}.
- **Tem data para fazer?** Crie um lembrete. O sino avisa no dia.
- **Repete toda semana?** Escolha em Repetir. Se você pular uma vez, ela não acumula.
- **Terminou?** Clique no círculo. Errou a questão outra vez? Clique em Errei de novo.
- **Passou da validade?** Fica em Encerrados, no fim da página.

O "?" do **Hoje** já tem os cinco itens que cabem. O "Dia dourado" sai dele e passa para o do Calendário, que tem quatro. No lugar entra:

- **Errou uma questão?** Clique no marcador da tarefa. Ela volta na {Revisão} da semana seguinte.

Palavra marcada nova, **Revisão:** "Um {bloco} da semana sem assunto novo, para refazer o que você errou. O Bosco mostra as questões que você anotou."

## O que muda no banco

**Esta parte muda o modelo de dados: o banco passa da versão 8 para a 9.** Aprovar o desenho aprova também isto.

| Tabela nova | O que guarda |
|---|---|
| `categoria_de_lembrete` | nome e ícone |
| `lembrete` | tipo, texto, matéria, categoria, link ou referência, dia em que foi criado, prazo, repetição, até quando vale, dia em que foi apagado |
| `lembrete_feito` | o lembrete, a vez a que se refere, o dia e o resultado (feito ou errou de novo) |

- Nenhuma tabela existente muda. Um banco da versão 8 abre, migra sem perder nada e ganha a categoria "Aula".
- O `bosco-mcp` antigo recusa o banco novo, então o app e o conector são trocados juntos, como nas versões anteriores.

## Caminhos considerados

- **A questão vira tarefa presa no bloco de Revisão.** Não: tarefa presa é parte de um assunto da fila; entraria no "Ficou de ontem" e impediria o dia dourado.
- **A questão é só um lembrete com prazo.** Não: é o que a tela desenhada mostra, mas repete o problema de hoje, um aviso sem hora reservada para fazer.
- **A questão é um tipo próprio, sugerida no bloco de Revisão (escolhido).** Usa um tempo que a grade já reserva, e nenhuma matéria perde nada.
- **Guardar cada aviso, com lido e não lido.** Não agora: só faz falta quando houver aviso que não é tarefa, como "semana reorganizada".

## O que muda em relação às telas desenhadas

| Tela | Desenhado | Aqui |
|---|---|---|
| Pendências | questões misturadas por prazo; vencida em "Com prazo longo" | cartão próprio para as questões; vencidas no alto do primeiro cartão, que muda de "Vencem hoje" para "Para hoje" |
| Pendências | o ícone da categoria à esquerda, sem jeito de concluir, editar ou apagar | círculo à esquerda, ícone nos detalhes e um menu |
| Pendências | matéria abreviada no texto ("Mat") | a pílula da matéria, como no Hoje |
| Pendências | botão "Nova categoria" | botão "Categorias", que também deixa corrigir as que existem |
| Pendências | cartão "Assunto adiado" | fica para a fatia Revisão |
| Pendências | frase solta no rodapé | vai para o "?" |
| Pendências sem plano | "+ Lembrete" | o botão que leva a montar o plano |
| Novo lembrete | um tipo só, com Anexar arquivo | dois tipos, sem anexo |
| Notificações | abas Não lidas e Todas, marcar como lida | lista única do que é para hoje, com o círculo de concluir |
| Hoje | sugestões dentro de um bloco de matéria; questão em pílula, com X e janela de confirmação | só no bloco de Revisão; questão em linha, com o círculo e Errei de novo |
| Hoje | tarefa sem botão | botão Anotar questão errada; o aviso ao abrir o app |
| Mais detalhes, lembretes (ainda não existe no app) | "Questão" é uma categoria que se desliga | "Questão" é um tipo e sai dessa lista, e também do [preset](../presets/enem-medicina.md) |
| Configuração, Revisão (ainda não existe no app) | três fontes na "Ordem das sugestões" | a questão errada vem antes delas; a fatia Revisão decide se dá para mudar |

O que as referências já diziam e o desenho segue: o preset do ENEM manda "refazer as erradas do treinamento da semana anterior" e "até acertar", e a tela "Hoje — dia cheio" traz "Caderno de erros: refazer 5 questões da semana".

## Como saber que está pronto

- Com a Revisão na sexta à noite, uma questão anotada na quarta, 6 de janeiro, não aparece na sexta, 8; aparece na 15 e em toda sexta seguinte até ser marcada.
- Marcada como "Errei de novo" na sexta, 15, ela volta na 22, atrás das que ainda esperavam.
- Se a sexta, 15, vira folga na quinta, 14, o sino passa a contar as questões na quinta.
- Com 12 questões abertas, o Hoje mostra 5 e "mais 7 em Pendências"; marcar uma traz a sexta, e a marcada vai para "1 respondida hoje".
- Na tarefa atual, com uma matéria de 24 letras, o botão de anotar cabe em 1280×720 e o nome do assunto continua legível.
- Uma lista de toda segunda, ignorada por três semanas, ocupa uma linha só.
- A isolada de toda sexta até 31 de agosto some de "Para hoje" em 1º de setembro e aparece em Encerrados.
- Um teste com sorteio cria, conclui, edita e apaga lembretes, e a previsão, os dias dourados e o "Ficou de ontem" não mudam.
- Tudo se desfaz, pelo Desfazer e pela linha do Histórico, também depois de fechar e abrir o app.
- Um banco da versão 8 com plano em andamento abre na 9 com o mesmo Hoje.
- A página, a janela, o sino e o bloco funcionam só com o teclado e em 1280×720.

## Fica para quem constrói

Nomes no código, tamanho máximo dos textos do lembrete, a forma de guardar a repetição e a ordem das tarefas. Nenhuma dependência nova.

## Decisões para o dono conferir

1. **Cinco questões por vez no bloco,** e a próxima entra quando uma sai. É o número da tela "Hoje — dia cheio", e trocar depois é fácil.
2. **"Errei de novo"** é um botão que não está em nenhuma tela, embora o preset diga "refazendo as erradas até acertar". Sem ele, as questões difíceis travam a lista. Ele também guarda quantas vezes cada questão foi errada, útil no Desempenho.
3. **Prazo vencido:** insiste, a não ser que a pessoa diga que depois da data não vale mais. O que deixou de valer fica guardado em Encerrados. A cliente disse as duas coisas: quer ser cobrada até a data, e depois do prazo final não quer mais fazer. Falta ela dizer se prefere ver ou não ver o que passou.
4. **O sino não tem "marcar como lida".**
5. **Um botão com um marcador de página em cada tarefa do Hoje** para anotar a questão na hora. Não está na tela desenhada; o pedido de criar o lembrete ao lado do concluir está nos requisitos desde o começo.
6. **Sem hora no lembrete.** Quem quiser escreve a hora no texto, como combinado na entrevista. A tela desenhada mostra "hoje, 21:00".
7. **Acertou uma vez, a questão sai.** Quantas vezes ela deve voltar depois disso ainda é pergunta para a cliente.

Related: [Pendências e notificações](../sistema/pendencias-notificacoes.md) · [Revisão](../sistema/revisao.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Modelo de dados](../sistema/modelo-de-dados.md) · [Auditoria do projeto](../auditorias/2026-12-26-estado-do-projeto.md) · [Próximas fatias](../proximas-fatias.md)
