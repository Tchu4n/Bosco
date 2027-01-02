---
title: Modelo de dados
date: 2026-12-13
tags: [sistema, dados]
---

# Modelo de dados

> [!NOTE]
> **Situação em 2027-01-02:** **pronto**, com o banco na versão 10. A versão 11, dos [simulados](#simulados), está **em construção** ([Plano 14](../planos/2027-01-01-simulados.md)). O que está em "Planejado" ainda não existe.

## O que existe hoje

```mermaid
erDiagram
    PLANO ||--|| PERFIL : "de quem é"
    PLANO ||--|{ FASE : "dividido em"
    PLANO ||--|{ BLOCO : "o dia do começo tem"
    PLANO ||--|{ DIA_ATIVO : "no começo, estuda em"
    PLANO ||--o{ ROTINA : "de um dia em diante"
    ROTINA ||--|{ BLOCO : "o dia passa a ter"
    ROTINA ||--|{ DIA_ATIVO : "passa a estudar em"
    PLANO ||--o{ DIA_ESPECIAL : "simulado, folga ou revisão"
    PLANO ||--o{ MUDANCA_NA_GRADE : "em ordem"
    MUDANCA_NA_GRADE }o--o| FASE : "até o fim da fase acompanha"
    FASE ||--o{ CELULA : "grade própria, ou herda"
    CELULA }o--o| MATERIA : "matéria ou outro conteúdo"
    PLANO ||--o{ MATERIA : tem
    MATERIA ||--o| FILA : "tem, se há assunto"
    FILA ||--o{ ASSUNTO : "em ordem"
    ASSUNTO ||--o{ FEITA : "partes concluídas"
    ASSUNTO ||--o{ TAREFA_PRESA : "partes presas num dia e bloco"
    PLANO ||--o{ DIA_COMPLETO : "dias dourados"
    PLANO ||--o{ ATIVIDADE_FEITA : "atividade fixa marcada"
    OPERACAO }o--|| PLANO : altera
```

A **tarefa** do dia não está no diagrama porque não é guardada: o [motor](motor.md) a calcula a cada leitura. A **data limite** é um campo do plano.

## Lembretes

Desde a versão 9 do banco ([Pendências e notificações](pendencias-notificacoes.md)).

```mermaid
erDiagram
    PLANO ||--o{ CATEGORIA_DE_LEMBRETE : tem
    PLANO ||--o{ LEMBRETE : tem
    LEMBRETE }o--o| CATEGORIA_DE_LEMBRETE : "agrupado em"
    LEMBRETE }o--o| MATERIA : "pode ligar"
    LEMBRETE ||--o{ LEMBRETE_FEITO : "vezes feitas"
```

| Tabela | O que guarda |
|---|---|
| `categoria_de_lembrete` | nome e ícone |
| `lembrete` | tipo (questão ou tarefa), texto, link ou referência, matéria (obrigatória na questão), dia em que foi criado e dia em que foi apagado. Só a tarefa tem categoria, prazo de começo da série, repetição e até quando vale |
| `lembrete_feito` | o lembrete, a vez, o dia em que foi marcado e o resultado (feito ou errou de novo). Uma linha por lembrete e vez |

A **vez de agora** e os cartões não são guardados: o núcleo calcula a cada leitura.

## Revisões

Desde a versão 10 do banco ([Revisão](revisao.md#sugestões-de-revisão)).

| O que | Como |
|---|---|
| **Resposta** (tabela `revisao`) | assunto, dia e qual foi: revisou, vai rever ou dispensou. No máximo uma por assunto e dia |
| **Intervalos** (coluna `plano.intervalos`) | os dias depois de visto em que o assunto volta. Nulo é o padrão, 7 e 30; lista vazia é "nenhum". Assim o banco antigo, o plano novo e o JSON importado ganham o padrão sem código próprio |

- A **sugestão não é gravada**: o núcleo a calcula a cada leitura.
- Só contam as respostas de **depois** do dia em que o assunto foi visto: desmarcar e marcar de novo recomeça a conta sem apagar nada.
- Apagar um assunto **não apaga** as respostas dele. Elas ficam sem dono, e o número do próximo assunto passa a contá-las: o número nunca vai para outro assunto, e desfazer a exclusão traz tudo de volta.
- Importar um plano troca as respostas e os intervalos; resposta sem dono que vier no arquivo não entra.
- O `bosco-mcp` antigo recusa o banco; o app e o conector são trocados juntos.

## Simulados

Versão 11 do banco ([Simulados](simulados-e-provas.md)). **Em construção (Plano 14).**

```mermaid
erDiagram
    PLANO ||--o{ CATEGORIA_DE_SIMULADO : tem
    CATEGORIA_DE_SIMULADO ||--o{ AREA_DE_SIMULADO : "áreas, ou nenhuma"
    CATEGORIA_DE_SIMULADO ||--o{ SIMULADO : registra
    SIMULADO ||--o{ ACERTO_DE_SIMULADO : "um por área feita"
```

| Tabela | O que guarda |
|---|---|
| `categoria_de_simulado` | número, nome e a data em que foi apagada. Só a categoria sem áreas tem questões e, se quiser, meta de tempo em minutos |
| `area_de_simulado` | categoria, número da área, ordem, nome, cor e questões. Uma linha por categoria e número |
| `simulado` | número, categoria, prova, data, minutos (opcional) e a data em que foi apagado |
| `acerto_de_simulado` | registro, área, certas e as questões daquela vez. A área 0 é a prova inteira, na categoria sem áreas |

- No código, `Plano.categorias_de_simulado` e `Plano.simulados`: `CategoriaDeSimulado` (com o `Formato`, áreas ou prova inteira), `Area`, `Simulado` (um registro) e `Acerto`.
- A área nova recebe o maior número da categoria mais um.
- Apagar é marcar, como no lembrete.
- As linhas da tabela, a "2ª vez", o resultado das listas e a evolução **não são gravados**: o núcleo os calcula a cada leitura. O motor não lê nada disto.
- Importar um plano troca as categorias e os registros.
- O plano que já existe migra sem categoria: o app não guarda de que modelo ele nasceu.

## Planejado

Ainda não existe no código nem no banco.

```mermaid
erDiagram
    PLANO ||--o{ EVENTO : "provas e entregas"
    EVENTO }o--o| MATERIA : "do plano ou de uma matéria"
    PLANO ||--o{ META : tem
    META }o--o| MATERIA : "pode apontar"
    META }o--o| EVENTO : "prazo pode ser"
```

## Peças

| Peça | O que guarda |
|---|---|
| **Perfil** | nome (saudações) e aniversário (dia e mês) |
| **Plano** | nome, início; até que dia o "Ficou de ontem" já foi respondido; a data limite; os blocos, os dias de estudo e o tempo livre por semana **do começo do plano**; e as rotinas. Hoje há um plano só; guardar outros arquivados é planejado |
| **Fase** | nome, início, fim, tipo (Conteúdo, Só simulados, Folga) e a grade própria, se tiver |
| **Bloco** | nome, início e fim (ex.: Manhã 06:00–10:50). O de uma rotina guarda também a linha e, se foi cortado com "Hoje", os minutos que tinha antes do corte (`cortado`) |
| **Rotina** | "deste dia em diante, estes blocos, estes dias de estudo e este tempo livre" ([Motor](motor.md#rotina-blocos-dias-e-tempo-livre)). A lista fica em ordem de data e vazia até a primeira mudança; nela, os blocos, os dias e o tempo livre do começo são copiados para a primeira rotina, que vale também antes da própria data. Há no máximo uma que ainda não começou, e uma segunda mudança com a mesma data substitui a primeira |
| **Linha** | o número de cada bloco na grade semanal. A posição do bloco no dia segue o horário; a linha nunca muda. Célula e mudança de célula apontam a linha; tarefa, tarefa presa, feita e atividade feita guardam a posição no dia. No que foi gravado antes das rotinas, a linha é a posição. A próxima linha é calculada: 1 + a maior em uso nas rotinas, nas mudanças da grade e nas grades das fases (sem contador guardado; o limite é 255). Um número só volta a ser usado se nada mais aponta para ele, então o bloco novo nasce vazio |
| **Grade semanal** | o que cada célula (dia × bloco) recebe: uma matéria, atividade fixa, revisão, simulado ou livre |
| **Matéria** | nome (até 24 caracteres), ícone, cor e, se foi [apagada](motor.md#matéria-apagada), a data: nada é removido. O nome é gravado sem espaços nas pontas e não se repete entre as não apagadas, ignorando maiúsculas. A cor sugerida fica guardada como nome do token do tema (`materia/mat`), e a tela a lê como variável do tema (D3, 2026-12-18) |
| **Fila** | os assuntos de uma matéria, na ordem que a pessoa escolhe (coluna `assunto.ordem`); vem de um curso importado ou é montada à mão. O número do assunto não diz a posição |
| **Assunto** | nome, tipo (Aula, Questões, Leitura, Projeto), quantos blocos ocupa e quantas vezes foi adiado (ainda sem uso). Material, link e prazo são planejados |
| **Feita** | uma parte concluída, com o dia, o bloco e os minutos: a duração que o Hoje mostrava nela, ou seja, a do bloco para o qual foi planejada, também quando foi feita atrasada em outro. 0 (as já gravadas) quer dizer a duração do bloco dela naquele dia |
| **Atividade feita** | uma atividade fixa marcada no Hoje: dia, bloco, nome e duração em minutos; uma por dia e bloco ([Dia e tarefas](dia-e-tarefas.md#atividade-fixa-no-hoje)) |
| **Dia ativo** | os dias da semana em que a pessoa estuda; pelo menos um. Cada rotina tem os seus |
| **Dia especial** | data e tipo (simulado, folga ou revisão), só daquela data, por cima de tudo. O dia normal não é gravado |
| **Mudança na grade** | uma lista, em ordem de gravação, com dois tipos: **mudança de célula** (início, fim, bloco, conteúdo: "neste bloco, nos dias da semana iguais ao do início, vale este conteúdo") e **dias trocados** (início, fim, dois dias da semana: guardada como regra, não como cópia das células). Os três alcances da [edição em níveis](edicao-em-niveis.md) são o mesmo registro com fins diferentes: "só esta semana" termina num dia; "até o fim da fase" termina no fim da fase e guarda qual fase segue (pela data de início dela, já que as fases não se sobrepõem) e a data de fim que ela tinha; se nenhuma fase começar mais naquela data, vale a data guardada (mudar o início do plano move junto a data que identifica a fase, e a fase que sai deixa a data de fim que tinha); "daqui pra frente" não tem fim |
| **Tarefa** | um assunto encaixado num bloco de um dia, com estado (ver [Dia e tarefas](dia-e-tarefas.md)) |
| **Tarefa presa** | uma parte de assunto presa a um dia e bloco, fora do fluxo da fila: vem do Desfazer do arrasto, do "Ficou de ontem", de um dia escolhido (D2 do Plano 3), de [Estudar num dia livre](dia-e-tarefas.md#estudar-num-dia-livre), do bloco cortado com "Hoje" ou da proteção dos blocos de hoje já começados, na Semana e na fila (ali a tarefa presa pode já estar feita); guarda a duração do bloco para o qual foi planejada (`minutos`; 0 nas gravadas antes, vale o bloco em que está) |
| **Dia completo** | um dia em que tudo o que foi proposto foi feito; fica dourado no calendário |
| **Operação** | cada mudança registrada no histórico, para desfazer. A posição na fila é dita pelo vizinho, não por número (antes de qual assunto; sem vizinho, no fim): desfeita na ordem, volta ao lugar exato; desfeita sozinha pelo Histórico, continua fazendo sentido mesmo que a fila tenha crescido. A mudança na grade guarda a posição na lista, e por isso a ordem que decide quem vale volta igual, mesmo quando se tira uma do meio (2026-12-24) |

Planejadas:

| Peça | O que vai guardar |
|---|---|
| **Evento** | nome, data, ícone, escopo (plano todo ou uma matéria). A **data limite** é o evento obrigatório que fecha o plano |
| **Meta** | tipo, nome (até 40 caracteres), alvo, período, matéria ou evento |

## No banco

A linha do bloco na grade nunca muda; a posição é traduzida dia a dia ([Motor](motor.md#rotina-blocos-dias-e-tempo-livre)). Um banco de versão anterior abre e migra sem perder nada. O código de hoje está na **versão 10**; a 11 está em construção.

- **Tabelas do plano:** `plano`, `perfil`, `bloco_inicial`, `dia_ativo`, `rotina`, `bloco_da_rotina`, `dia_da_rotina`, `fase`, `celula`, `materia`, `fila`, `assunto`, `feita`, `agendada` (a tarefa presa), `dia_completo`, `atividade_feita`, `mudanca_na_grade`, `dia_especial`, `categoria_de_lembrete`, `lembrete`, `lembrete_feito` e `revisao`. São regravadas por inteiro na transação de cada lote.
- **Histórico:** `operacao`, com a operação e a inversa de cada uma.
- **Por que a versão 6** (2026-12-24), se ela não cria tabela nem coluna: para um `bosco-mcp` antigo recusar o banco em vez de desfazer errado as operações com posição. Por isso o app e o conector são trocados juntos. O histórico gravado antes continua sendo lido, desfeito e refeito igual.
- **Versão 7** (2026-12-24): a coluna `materia.apagada` e a tabela `atividade_feita` (chave: dia e bloco). O `bosco-mcp` antigo recusa o banco; o app e o conector são trocados juntos.
- **Versão 8** (2026-12-26): as tabelas `rotina`, `bloco_da_rotina` e `dia_da_rotina`, a coluna `feita.minutos`, e `bloco` passou a se chamar `bloco_inicial`. A troca de nome é de propósito: um `bosco-mcp` da versão 7 ainda aberto falha antes de gravar, em vez de regravar o plano sem os minutos. A versão do banco é conferida dentro de cada gravação. Um banco sem dias de estudo gravados continua sem: vazio quer dizer todos os dias. O arquivo de `bosco-mcp --importar` não muda de formato, e importar um plano põe as rotinas do arquivo no lugar das que havia, no mesmo lote, para o Desfazer devolver as duas coisas.

- **Versão 9** (2026-12-28): as três tabelas de [lembretes](#lembretes). Nenhuma tabela existente muda. Um banco anterior migra sem perder nada. O de qualquer versão com plano, mesmo desfeito, ganha a categoria "Aula" (nos das versões 1 e 2, depois de o estado antigo ir para as tabelas); por isso o Começar só cria as categorias cujo nome ainda não existe. O `bosco-mcp` antigo recusa o banco; o app e o conector são trocados juntos. Importar um plano troca os lembretes, as vezes feitas e as categorias no mesmo lote; o arquivo sem categorias ganha "Aula".
- **Versão 11** (em construção, Plano 14): as quatro tabelas de [simulados](#simulados). Nenhuma tabela existente muda, e um banco anterior migra sem perder nada. O app e o `bosco-mcp` são trocados juntos.

O rascunho do assistente não entra no banco: fica em `rascunho.json`, ao lado dele, e some no Começar (D4, 2026-12-18).

Related: [Sistema](INDEX.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Motor](motor.md)
