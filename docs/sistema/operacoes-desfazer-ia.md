---
title: Operações, desfazer e IA
date: 2026-12-13
tags: [sistema, desfazer, ia, mcp]
---

# Operações, desfazer e IA

> [!NOTE]
> **Situação em 2027-01-02:** **em parte.** Operações, Desfazer e Histórico estão prontos, também para [lembretes](#lembretes-e-categorias) e [simulados](#simulados). A IA já lista matérias e assuntos, cria assuntos e desfaz o último passo. Ainda não existem as outras ferramentas dela, o assistente que a liga, a seção IA da Configuração e o relatório.

Toda mudança no plano, venha da tela ou da IA, passa por uma **camada única de operações**. Cada operação vai para o **Histórico** e pode ser desfeita.

```mermaid
sequenceDiagram
    actor P as Pessoa
    participant UI as Telas
    participant IA as IA da pessoa (MCP)
    participant OP as Operações
    participant H as Histórico
    participant M as Motor
    P->>UI: marca simulado no sábado
    UI->>OP: operação
    IA->>OP: "importe o cronograma de Física"<br/>(lote de operações)
    OP->>M: aplica e reencaixa
    OP->>H: registra (um lote = um passo)
    P->>UI: Desfazer
    UI->>H: volta o último passo
    H->>M: desfaz a operação e o recálculo junto
```

## Regras

- **Desfazer universal:** de um check numa tarefa a uma importação inteira. O Desfazer do rodapé, o do toast e o Ctrl+Z voltam sempre o último passo; a linha do Histórico tira uma mudança do meio (abaixo).
- A IA também pode desfazer: o último passo, seja dela ou da pessoa (decisão do dono em 2026-12-15).
- Um **lote** (importação, pedido à IA) é desfeito de uma vez, como um passo só.
- O recálculo do motor não é passo próprio: desfazer a causa desfaz o recálculo.
- Desfazer e refazer ficam no rodapé do menu lateral; o Histórico (Configuração) lista cada mudança com Desfazer na linha e quem fez (você ou a IA via MCP).
- Os toasts que confirmam uma mudança trazem **Desfazer** na hora.
- **O Desfazer de um aviso é sempre o da última gravação**: quem grava fecha os avisos das outras partes. Marcar um lembrete pelo sino fecha o aviso da troca de dias, e trocar dias fecha o do lembrete. No painel do sino não há aviso: o próprio círculo desmarca.
- A **IA via MCP** é a IA da própria pessoa (Claude, Gemini): manipula os dados do app, nunca o código. Chat dentro do app fica para o futuro.
- Gerar relatório (Desempenho) produz um texto para levar a uma IA.
- **Ligar a IA:** a IA roda no computador da pessoa (Gemini pelo Antigravity, grátis, ou Claude a partir do Pro, em app ou terminal) e se liga ao Bosco por um conector local, sem conta nem servidor. O assistente que ensina a instalar e ligar está na [spec](../specs/2026-12-14-assistente-ia-design.md); depois, a ligação fica em Configuração → IA. Uma IA ligada por vez.

## Desfazer uma linha do Histórico

Decisão do dono em 2026-12-24. **Tira só aquela mudança:** o que foi feito depois fica, inclusive as tarefas concluídas. Só vale se o que ela mudou continua como ela deixou.

- Se a linha é a mais nova, é o Desfazer de sempre (o Refazer a traz de volta).
- Senão, grava um **lote novo** com as inversas dela, mais a marca `DesfezLote(n)`, que não muda o plano e faz o Histórico dizer "Desfez: …". Esse lote também pode ser desfeito.
- Se a linha é a mais nova e se dá para desfazê-la são decididos dentro da transação da gravação: a IA pode ter gravado enquanto a tela estava aberta. A tela relê. O número de um lote desfeito não volta a ser usado pelo lote que o substitui: o clique numa linha antiga nunca alcança outra mudança.

Dentro do lote novo:

- "Dias respondidos" do "Ficou de ontem" não volta;
- a tarefa que voltaria presa a um dia passado volta para a fila (presa ali, nunca mais seria oferecida);
- o assunto apagado volta antes do vizinho que tinha, ou no fim se esse vizinho não existe mais; se o número dele já foi reusado, volta com um número novo;
- o assunto reordenado, ou que mudou de matéria, volta antes do vizinho que tinha, ou no fim se estava no fim. Se esse vizinho foi apagado, trocou de matéria, foi movido depois ou o número dele já é de outro assunto, não se sabe mais para onde voltar, e a linha não se desfaz. Concluir, renomear ou mudar os blocos do vizinho não impede;
- desfazer uma conclusão desmarca aquela tarefa, seja de que dia for, e tira o dia dourado que dependia dela;
- desfazer uma desmarcação marca a tarefa de novo. Se o dia era dourado e nenhuma outra tarefa dele foi desmarcada depois, o dourado volta: em um dia que passou, mesmo que a fila tenha mudado; em hoje, só se nada ficou aberto;
- uma linha antiga que prende, marca ou desmarca tarefa num dia cuja [rotina](motor.md#rotina-blocos-dias-e-tempo-livre) mudou traduz a posição gravada pela linha do bloco, ou é recusada: nunca prende no bloco errado;
- valem as proteções da fila: os blocos de hoje que já começaram não mudam (ver [Motor](motor.md#mexer-na-fila-com-o-dia-em-andamento)) e o que trocaria o "Ficou de ontem" por responder é recusado (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)).

"Mudou depois" olha o **estado de agora**, não só se houve outra mudança: se a coisa voltou a ficar como a linha a deixou, o botão volta. A exceção é a posição na fila e o número reusado: a linha que criou, moveu, editou ou trocou de matéria um assunto não se desfaz se um lote posterior moveu, apagou ou inseriu um assunto com o mesmo número. Só a linha de Apagar assunto escapa dessa regra: continua podendo ser desfeita, e o assunto volta com número novo.

O que não dá para desfazer sozinho deixa o botão apagado, com a frase:

| Caso | Frase |
|---|---|
| o assunto foi editado, movido, apagado ou trocado de matéria depois | "Este assunto mudou depois" |
| assunto criado que já tem parte feita | "Este assunto já tem parte feita" ou "3 destes assuntos já têm parte feita" |
| o vizinho de antes do assunto reordenado, ou que mudou de matéria, saiu do lugar | "A fila mudou depois" |
| a tarefa foi marcada, desmarcada ou presa em outro lugar depois | "Esta tarefa mudou depois" |
| o tipo do dia mudou depois | "Este dia mudou depois" |
| a mudança na grade já não está lá, ou a mesma mudança foi feita de novo na Configuração depois | "A grade mudou depois" |
| o dia, ou o período inteiro da mudança, já passou | "Este dia já passou" |
| a mudança era só em um bloco de hoje, que já começou com tarefa (o vazio ainda a recebe de volta) | "Este bloco já começou" |
| já desfeita por outra linha | "Já foi desfeita" |
| criou o plano e não é a mais nova | "Esta mudança criou o plano" |

### Perfil, matérias e grade

A mudança de grade feita na Configuração aparece no Histórico separada da feita no Calendário (ela grava `InserirMudancaNaGrade`; a da Semana, `MudarGrade`). Perfil e criação de matéria se desfazem sozinhos. O texto de cada linha está na [spec](../specs/2026-12-24-configuracao-rotina-design.md#no-histórico).

| Caso | Frase |
|---|---|
| a matéria foi editada ou apagada depois | "Esta matéria mudou depois" |
| criou uma matéria que já tem assunto, bloco ou lembrete (mesmo apagado) | "Esta matéria já está em uso" |
| a linha é de assunto ou tarefa de matéria apagada, ou poria a matéria apagada de volta na grade | "A matéria foi apagada" |
| trazer de volta uma matéria cujo nome já é de outra | "Já existe outra matéria com este nome" |
| o perfil mudou depois | "O perfil mudou depois" |

### Plano, blocos e dias

| Mudança | Linha no Histórico |
|---|---|
| nome do plano | "Mudou o nome do plano" |
| início, data limite ou reta final | "Mudou as datas do plano" |
| blocos, dias de estudo ou tempo livre | "Mudou os blocos e dias" |

| Caso | Frase |
|---|---|
| o nome ou as datas mudaram depois | "O plano mudou depois" |
| os blocos, os dias ou o tempo livre mudaram depois | "Os blocos mudaram depois" |
| os blocos novos já estão valendo | "Já começou a valer" |
| a data de antes já passou, ou o plano ou a reta final já começou | "Este dia já passou" |

- A mudança só de nomes de blocos se desfaz sempre que ninguém mudou os blocos depois.
- A mudança de blocos com "Hoje" só se desfaz enquanto é a última: depois de outra mudança, o Histórico diz "Já começou a valer" ou, se a outra também foi de blocos, "Os blocos mudaram depois". A mudança só do tempo livre se desfaz até a véspera da segunda em que ele passa a valer.
- Desfazer as datas recusa com "A grade mudou depois" quando uma troca feita depois, "Até o fim da fase", segue uma fase que não existia antes delas.

### Lembretes e categorias

| Mudança | Linha no Histórico |
|---|---|
| criar | "Criou o lembrete Lista", "Anotou a questão Questão 12" |
| editar, apagar | "Editou Lista", "Apagou Lista" |
| concluir | "Concluiu Lista", "Refez Questão 12", "Errou de novo Questão 12" |
| desmarcar | "Desmarcou Lista" |
| desfazer ou refazer a linha da questão refeita | "Desfez: Concluiu Questão 12", "Refez: Concluiu Questão 12" |
| categoria | "Criou a categoria Anki", "Editou a categoria Anki" |

A linha usa o nome da época.

- A linha de **concluir** se desfaz sozinha, olhando só a vez dela, mesmo com o lembrete editado ou apagado depois. Não se desfaz se a vez já foi desmarcada.
- A de **criar, editar ou apagar** só se desfaz se o lembrete continua como ela o deixou. A de criar também é recusada se já há vez feita.
- Desfazer pelo Histórico a criação que já não é a linha mais nova deixa o lembrete **apagado**, sem liberar o número: senão uma linha antiga mexeria em outro lembrete. O Desfazer comum, também o da linha mais nova, tira de vez.
- A edição não se desfaz se a matéria, ou a categoria, que o lembrete teria de volta já saiu do plano, mesmo que outra tenha hoje o número dela.
- Se a edição desfeita volta a "Não repete" numa data já feita, o lembrete sai dos cartões, como todo lembrete de uma vez só já feito.
- A linha antiga não alcança o lembrete de outro plano importado, mesmo com o mesmo número.
- Desfazer uma linha que só mexe em lembrete ou categoria não passa pelas proteções da fila nem espera o "Ficou de ontem".

| Caso | Frase |
|---|---|
| o lembrete mudou depois, ou a questão ficaria refeita com outra resposta depois | "Este lembrete mudou depois" |
| a vez concluída já foi desmarcada | "Esta marcação já foi desfeita" |
| a matéria, ou a categoria, que o lembrete teria de volta saiu do plano | "A matéria de antes saiu do plano", "A categoria de antes saiu do plano" |
| criou uma categoria que um lembrete usa, mesmo apagado | "Esta categoria está em uso" |
| a categoria mudou depois | "Esta categoria mudou depois" |
| o nome que a categoria teria de volta já é de outra | "Já existe outra categoria com este nome" |

Aqui, "mudou depois" vale também para o lembrete, ou a categoria, que mudou e voltou a ficar igual: a escolha que vale é a de depois, como na matéria. A exceção é quando voltou por um Desfazer: aí a linha antiga se desfaz.

### Revisões

Regras em [Revisão](revisao.md#sugestões-de-revisão).

| Mudança | Linha no Histórico |
|---|---|
| responder | "Revisou Dilatação linear", "Vai rever Dilatação linear", "Dispensou a revisão de Dilatação linear" |
| desmarcar | "Desmarcou a revisão de Dilatação linear" |
| intervalos | "Mudou os intervalos das revisões para 7 e 30 dias", "Tirou os intervalos das revisões" |

| Caso | Frase |
|---|---|
| a resposta já foi desmarcada, há outra no mesmo dia, ou o número do assunto já é de outro | "Esta revisão mudou depois" |
| os intervalos mudaram depois, ou o plano foi trocado | "Os intervalos mudaram depois" |

- Como no lembrete, desfazer não passa pelas proteções da fila nem espera o "Ficou de ontem".
- A linha da revisão de uma matéria apagada pode ser desfeita. A sugestão só reaparece se a matéria voltar.

### Simulados

Regras em [Simulados](simulados-e-provas.md).

| Mudança | Linha no Histórico | Aviso, com Desfazer |
|---|---|---|
| registrar | "Registrou ENEM 2011 Regular" | "Simulado registrado" |
| editar | "Editou ENEM 2011 Regular" | "Simulado salvo" |
| apagar | "Apagou ENEM 2011 Regular" | "Apagado: ENEM 2011 Regular" |
| criar categoria | "Criou a categoria de simulado UERJ" | "Categoria salva" |
| editar categoria | "Editou a categoria de simulado UERJ" | "Categoria salva" |
| apagar categoria | "Apagou a categoria de simulado UERJ" | "Categoria apagada: UERJ" |
| usar as do ENEM | "Criou as categorias de simulado do ENEM" | "Categorias do ENEM criadas" |

- A linha usa o nome da época.
- Segue as [regras dos lembretes](#lembretes-e-categorias): "mudou depois" vale também para o que voltou a ficar igual, menos quando voltou por um Desfazer; a linha antiga não alcança o registro nem a categoria de outro plano importado; e desfazer pelo Histórico um "Registrou" que já não é a linha mais nova deixa o registro apagado, sem liberar o número.
- A área que saiu e a que entrou depois com o mesmo número são **áreas diferentes**: a linha antiga não devolve acertos, não muda o nome nem tira a que entrou. A que volta por um Desfazer é a mesma de antes.
- Desfazer uma linha que só mexe em simulado não passa pelas proteções da fila, não espera o "Ficou de ontem" nem marca dia respondido.

| Caso | Frase |
|---|---|
| o registro mudou depois | "Este simulado mudou depois" |
| a categoria mudou depois | "Esta categoria mudou depois" |
| criou uma categoria que já tem registro, mesmo apagado; ou a edição criou uma área já usada | "Esta categoria está em uso" |
| o registro voltaria numa categoria apagada | "A categoria deste simulado foi apagada" |
| a área que o registro teria de volta saiu da categoria, mesmo que outra tenha hoje o número dela | "A área de antes saiu da categoria" |
| o nome que a categoria teria de volta já é de outra | "Já existe outra categoria com este nome" |

## Estudar num dia livre

Aplicar em [Estudar num dia livre](dia-e-tarefas.md#estudar-num-dia-livre) grava um lote só: um passo do Desfazer. O aviso diz quantas tarefas o dia ficou tendo ("3 tarefas no sábado 26") e traz Desfazer. A linha no Histórico é "Planejou sábado 26", com o ano quando for outro. Ela se desfaz pelas regras acima.

O Histórico reconhece esse lote pela **ordem das operações**, sem nada novo no banco:

- todo lote de Estudar neste dia leva `DefinirDiaResolvido` **logo antes** das operações do dia. Sem dia a responder, leva o valor que já estava gravado;
- nas outras mudanças da pessoa, as antigas inclusive, `DefinirDiaResolvido` vem no fim. É assim que o "Ficou de ontem" continua "Respondeu o que ficou de ontem";
- a linha desfeita pelo Histórico pode ter `DefinirDiaResolvido` no meio (depois das inversas dela, antes do que a proteção prende, e só se havia dia a responder), mas é reconhecida primeiro, por `DesfezLote`.

A linha de tirar a folga ou o simulado de um dia livre diz "Domingo 10 voltou a ser dia livre" (num dia de estudo, "dia normal"). Se o dia é livre, quem diz é o plano de agora, não o da época da mudança.

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Decisão: IA via MCP](../decisoes/2026-12-08-ia-via-mcp.md)
