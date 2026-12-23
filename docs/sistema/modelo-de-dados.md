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
    PLANO ||--o{ DIA : calendario
    FASE ||--|| GRADE_SEMANAL : "muda ou herda"
    GRADE_SEMANAL ||--o{ CELULA : "dia x bloco"
    CELULA }o--o| MATERIA : "materia ou tipo"
    MATERIA ||--|| FILA : tem
    FILA ||--o{ ASSUNTO : "em ordem"
    EVENTO }o--o| MATERIA : "do plano ou de uma materia"
    DIA ||--o{ TAREFA : "por bloco"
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
| **Fila** | os assuntos de uma matéria, em ordem; vem de um curso importado ou é montada à mão |
| **Assunto** | nome, tipo (Aula, Questões, Leitura, Projeto), quantos blocos ocupa, material ou link, prazo opcional |
| **Dia** | data e tipo (normal, simulado, folga) |
| **Tarefa** | um assunto encaixado num bloco de um dia, com estado (ver [Dia e tarefas](dia-e-tarefas.md)) |
| **Tarefa presa** | uma parte de assunto presa a um dia e bloco, fora do fluxo da fila: vem do Desfazer do arrasto, do "Ficou de ontem" ou de um dia escolhido (D2 do Plano 3); guarda a duração do bloco para o qual foi planejada (`minutos`; 0 nas gravadas antes, vale o bloco em que está) |
| **Dia completo** | um dia em que tudo o que foi proposto foi feito; fica dourado no calendário |
| **Meta** | tipo, nome (até 40 caracteres), alvo, período, matéria ou evento |
| **Pendência** | lembrete com categoria, data limite, recorrência, link ou anexo, matéria opcional |
| **Categoria de simulado** | nome, nível, partes da prova, forma de nota, dias de prova, meta de tempo |
| **Operação** | cada mudança registrada no histórico, para desfazer |

O estado fica em tabelas SQLite (`plano`, `fase`, `celula`, `fila`, `materia`, `assunto`, `feita`, `perfil`, `bloco`, `dia_ativo`, `agendada`, `dia_completo`; a coluna `plano.dia_resolvido` entrou na migração 4), regravadas na mesma transação de cada lote; o histórico fica em `operacao`. O rascunho do assistente não entra no banco: fica em `rascunho.json`, ao lado dele, e some no Começar (D4, 2026-12-18).

Related: [Sistema](INDEX.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Motor](motor.md)
