---
title: Modelo de dados
date: 2026-12-13
tags: [sistema, dados]
---

# Modelo de dados

## O que existe hoje

```mermaid
erDiagram
    PLANO ||--|| PERFIL : "de quem é"
    PLANO ||--|{ FASE : "dividido em"
    PLANO ||--|{ BLOCO : "o dia tem"
    PLANO ||--|{ DIA_ATIVO : "estuda em"
    PLANO ||--o{ DIA_ESPECIAL : "simulado ou folga"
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
    OPERACAO }o--|| PLANO : altera
```

A **tarefa** do dia não está no diagrama porque não é guardada: o [motor](motor.md) a calcula a cada leitura. A **data limite** é um campo do plano.

## Planejado

Ainda não existe no código nem no banco.

```mermaid
erDiagram
    PLANO ||--o{ EVENTO : "provas e entregas"
    EVENTO }o--o| MATERIA : "do plano ou de uma matéria"
    PLANO ||--o{ META : tem
    META }o--o| MATERIA : "pode apontar"
    META }o--o| EVENTO : "prazo pode ser"
    PLANO ||--o{ PENDENCIA : tem
    PENDENCIA }o--|| CATEGORIA_PENDENCIA : "agrupada em"
    PENDENCIA }o--o| MATERIA : "pode ligar"
    PLANO ||--o{ ATIVIDADE_FEITA : "atividade fixa marcada"
    CATEGORIA_SIMULADO ||--o{ PARTE : "a prova tem"
    CATEGORIA_SIMULADO ||--o{ SIMULADO : registra
    SIMULADO ||--o{ RESULTADO_PARTE : "por parte"
```

## Peças

| Peça | O que guarda |
|---|---|
| **Perfil** | nome (saudações) e aniversário (dia e mês) |
| **Plano** | nome, início; até que dia o "Ficou de ontem" já foi respondido; a data limite e o tempo livre por semana. Hoje há um plano só; guardar outros arquivados é planejado |
| **Fase** | nome, início, fim, tipo (Conteúdo, Só simulados, Folga) e a grade própria, se tiver |
| **Bloco** | nome, início e fim (ex.: Manhã 06:00–10:50) |
| **Grade semanal** | o que cada célula (dia × bloco) recebe: uma matéria, atividade fixa, revisão, simulado ou livre |
| **Matéria** | nome (até 24 caracteres), ícone, cor. A cor sugerida fica guardada como nome do token do tema (`materia/mat`), e a tela a lê como variável do tema (D3, 2026-12-18) |
| **Fila** | os assuntos de uma matéria, na ordem que a pessoa escolhe (coluna `assunto.ordem`); vem de um curso importado ou é montada à mão. O número do assunto não diz a posição |
| **Assunto** | nome, tipo (Aula, Questões, Leitura, Projeto), quantos blocos ocupa e quantas vezes foi adiado (ainda sem uso). Material, link e prazo são planejados |
| **Feita** | uma parte concluída, com o dia e o bloco |
| **Dia ativo** | os dias da semana em que a pessoa estuda; pelo menos um |
| **Dia especial** | data e tipo (simulado ou folga), só daquela data, por cima de tudo. O dia normal não é gravado |
| **Mudança na grade** | uma lista, em ordem de gravação, com dois tipos: **mudança de célula** (início, fim, bloco, conteúdo: "neste bloco, nos dias da semana iguais ao do início, vale este conteúdo") e **dias trocados** (início, fim, dois dias da semana: guardada como regra, não como cópia das células). Os três alcances da [edição em níveis](edicao-em-niveis.md) são o mesmo registro com fins diferentes: "só esta semana" termina num dia; "até o fim da fase" termina no fim da fase e guarda qual fase segue (pela data de início dela, já que as fases não se sobrepõem) e a data de fim que ela tinha; se nenhuma fase começar mais naquela data, vale a data guardada; "daqui pra frente" não tem fim |
| **Tarefa** | um assunto encaixado num bloco de um dia, com estado (ver [Dia e tarefas](dia-e-tarefas.md)) |
| **Tarefa presa** | uma parte de assunto presa a um dia e bloco, fora do fluxo da fila: vem do Desfazer do arrasto, do "Ficou de ontem", de um dia escolhido (D2 do Plano 3) ou da proteção dos blocos de hoje já começados, na Semana e na fila (ali a tarefa presa pode já estar feita); guarda a duração do bloco para o qual foi planejada (`minutos`; 0 nas gravadas antes, vale o bloco em que está) |
| **Dia completo** | um dia em que tudo o que foi proposto foi feito; fica dourado no calendário |
| **Operação** | cada mudança registrada no histórico, para desfazer. A posição na fila é dita pelo vizinho, não por número (antes de qual assunto; sem vizinho, no fim): desfeita na ordem, volta ao lugar exato; desfeita sozinha pelo Histórico, continua fazendo sentido mesmo que a fila tenha crescido. A mudança na grade guarda a posição na lista, e por isso a ordem que decide quem vale volta igual, mesmo quando se tira uma do meio (2026-12-24) |

Planejadas:

| Peça | O que vai guardar |
|---|---|
| **Matéria apagada** (Plano 6) | um campo da Matéria, `apagada`: a data em que foi apagada, ou vazio. Nada é removido ([Motor](motor.md#matéria-apagada)) |
| **Nome de matéria** (Plano 6) | gravado sem espaços nas pontas e sem repetir entre as não apagadas, ignorando maiúsculas, ao criar e ao editar |
| **Atividade feita** (Plano 6) | dia, bloco, nome e duração em minutos; uma por dia e bloco ([Dia e tarefas](dia-e-tarefas.md#atividade-fixa-no-hoje)) |
| **Evento** | nome, data, ícone, escopo (plano todo ou uma matéria). A **data limite** é o evento obrigatório que fecha o plano |
| **Meta** | tipo, nome (até 40 caracteres), alvo, período, matéria ou evento |
| **Pendência** | lembrete com categoria, data limite, recorrência, link ou anexo, matéria opcional |
| **Categoria de simulado** | nome, nível, partes da prova, forma de nota, dias de prova, meta de tempo |

## No banco

Quem renumera blocos reescreve as mudanças e os dias especiais no mesmo lote. Um banco de versão anterior abre e migra sem perder nada. O banco está na **versão 6**.

- **Tabelas do plano:** `plano`, `perfil`, `bloco`, `dia_ativo`, `fase`, `celula`, `materia`, `fila`, `assunto`, `feita`, `agendada` (a tarefa presa), `dia_completo`, `mudanca_na_grade` e `dia_especial`. São regravadas por inteiro na transação de cada lote.
- **Histórico:** `operacao`, com a operação e a inversa de cada uma.
- **Por que a versão 6** (2026-12-24), se ela não cria tabela nem coluna: para um `bosco-mcp` antigo recusar o banco em vez de desfazer errado as operações com posição. Por isso o app e o conector são trocados juntos. O histórico gravado antes continua sendo lido, desfeito e refeito igual.
- **Versão 7** (planejado, Plano 6): a coluna `materia.apagada` e a tabela `atividade_feita` (chave: dia e bloco). O `bosco-mcp` antigo recusa o banco; o app e o conector são trocados juntos.

O rascunho do assistente não entra no banco: fica em `rascunho.json`, ao lado dele, e some no Começar (D4, 2026-12-18).

Related: [Sistema](INDEX.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Motor](motor.md)
