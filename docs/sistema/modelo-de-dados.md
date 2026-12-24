---
title: Modelo de dados
date: 2026-12-13
tags: [sistema, dados]
---

# Modelo de dados

```mermaid
erDiagram
    PERFIL ||--o{ PLANO : tem
    PLANO ||--|{ FASE : "dividido em"
    PLANO ||--|{ EVENTO : "fechado pela data limite"
    PLANO ||--|{ BLOCO : "dia tem"
    PLANO ||--o{ DIA_ESPECIAL : "simulado ou folga"
    PLANO ||--o{ MUDANCA : "mudanças na grade, em ordem"
    MUDANCA }o--o| FASE : "até o fim da fase acompanha"
    FASE ||--|| GRADE_SEMANAL : "muda ou herda"
    GRADE_SEMANAL ||--o{ CELULA : "dia x bloco"
    CELULA }o--o| MATERIA : "materia ou tipo"
    MATERIA ||--|| FILA : tem
    FILA ||--o{ ASSUNTO : "em ordem"
    EVENTO }o--o| MATERIA : "do plano ou de uma materia"
    BLOCO ||--o{ TAREFA : "por dia"
    TAREFA }o--|| ASSUNTO : "encaixa"
    PLANO ||--o{ TAREFA_PRESA : "prende num dia e bloco"
    TAREFA_PRESA }o--|| ASSUNTO : "parte de"
    PLANO ||--o{ DIA_COMPLETO : "dias dourados"
    PLANO ||--o{ META : tem
    META }o--o| MATERIA : "pode apontar"
    META }o--o| EVENTO : "prazo pode ser"
    PLANO ||--o{ PENDENCIA : tem
    PENDENCIA }o--|| CATEGORIA_PENDENCIA : "agrupada em"
    PENDENCIA }o--o| MATERIA : "pode ligar"
    CATEGORIA_SIMULADO ||--o{ PARTE : "prova tem"
    CATEGORIA_SIMULADO ||--o{ SIMULADO : registra
    SIMULADO ||--o{ RESULTADO_PARTE : "por parte"
    OPERACAO }o--|| PLANO : altera
```

## Peças

| Peça | O que guarda |
|---|---|
| **Perfil** | nome (saudações) e aniversário (dia e mês) |
| **Plano** | nome, início; até que dia o "Ficou de ontem" já foi respondido; um plano ativo por vez, os outros arquivados |
| **Fase** | nome, início, fim, tipo (Conteúdo, Só simulados, Folga) e o que muda nela |
| **Evento** | nome, data, ícone, escopo (plano todo ou uma matéria). A **data limite** é o evento obrigatório que fecha o plano |
| **Bloco** | nome, início e fim (ex.: Manhã 06:00–10:50). Os dias ativos e os dias livres por semana ficam junto |
| **Grade semanal** | o que cada célula (dia × bloco) recebe: uma matéria, atividade fixa, revisão, simulado ou livre |
| **Matéria** | nome (até 24 caracteres), ícone, cor. A cor sugerida fica guardada como nome do token do tema (`materia/mat`), e a tela a lê como variável do tema (D3, 2026-12-18) |
| **Fila** | os assuntos de uma matéria, na ordem que a pessoa escolhe (coluna `assunto.ordem`); vem de um curso importado ou é montada à mão. O número do assunto não diz a posição |
| **Assunto** | nome, tipo (Aula, Questões, Leitura, Projeto), quantos blocos ocupa, material ou link, prazo opcional |
| **Dia especial** | data e tipo (simulado ou folga), só daquela data, por cima de tudo. O dia normal não é gravado |
| **Mudança na grade** | uma lista, em ordem de gravação, com dois tipos: **mudança de célula** (início, fim, bloco, conteúdo: "neste bloco, nos dias da semana iguais ao do início, vale este conteúdo") e **dias trocados** (início, fim, dois dias da semana: guardada como regra, não como cópia das células). Os três alcances da [edição em níveis](edicao-em-niveis.md) são o mesmo registro com fins diferentes: "só esta semana" termina num dia; "até o fim da fase" termina no fim da fase e guarda qual fase segue (pela data de início dela, já que as fases não se sobrepõem) e a data de fim que ela tinha; se nenhuma fase começar mais naquela data, vale a data guardada; "daqui pra frente" não tem fim |
| **Tarefa** | um assunto encaixado num bloco de um dia, com estado (ver [Dia e tarefas](dia-e-tarefas.md)) |
| **Tarefa presa** | uma parte de assunto presa a um dia e bloco, fora do fluxo da fila: vem do Desfazer do arrasto, do "Ficou de ontem", de um dia escolhido (D2 do Plano 3) ou da proteção dos blocos de hoje já começados, na Semana e na fila (ali a tarefa presa pode já estar feita); guarda a duração do bloco para o qual foi planejada (`minutos`; 0 nas gravadas antes, vale o bloco em que está) |
| **Dia completo** | um dia em que tudo o que foi proposto foi feito; fica dourado no calendário |
| **Meta** | tipo, nome (até 40 caracteres), alvo, período, matéria ou evento |
| **Pendência** | lembrete com categoria, data limite, recorrência, link ou anexo, matéria opcional |
| **Categoria de simulado** | nome, nível, partes da prova, forma de nota, dias de prova, meta de tempo |
| **Operação** | cada mudança registrada no histórico, para desfazer. A posição na fila é dita pelo vizinho, não por número (antes de qual assunto; sem vizinho, no fim): desfeita na ordem, volta ao lugar exato; desfeita sozinha pelo Histórico, continua fazendo sentido mesmo que a fila tenha crescido. A mudança na grade guarda a posição na lista, e por isso a ordem que decide quem vale volta igual, mesmo quando se tira uma do meio (2026-12-24) |

Quem renumera blocos ou remove matéria reescreve as mudanças e os dias especiais no mesmo lote. Um banco de versão anterior abre e migra sem perder nada. O estado fica em tabelas SQLite (`plano`, `fase`, `celula`, `fila`, `materia`, `assunto`, `feita`, `perfil`, `bloco`, `dia_ativo`, `agendada`, `dia_completo`; a coluna `plano.dia_resolvido` entrou na migração 4; as tabelas `mudanca_na_grade` e `dia_especial` entram na migração 5; a versão 6, de 2026-12-24, não cria tabela nem coluna: sobe para um `bosco-mcp` antigo recusar o banco em vez de desfazer errado as operações com posição, e o app e o conector são trocados juntos; o histórico gravado antes continua sendo lido, desfeito e refeito igual), regravadas na mesma transação de cada lote; o histórico fica em `operacao`. O rascunho do assistente não entra no banco: fica em `rascunho.json`, ao lado dele, e some no Começar (D4, 2026-12-18).

Related: [Sistema](INDEX.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Motor](motor.md)
