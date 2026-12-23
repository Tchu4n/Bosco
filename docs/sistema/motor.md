---
title: Motor de reorganização
date: 2026-12-13
tags: [sistema, motor]
---

# Motor de reorganização

## Ideia

A **grade semanal** diz qual matéria ocupa cada bloco. A **fila** de cada matéria diz qual assunto vem a seguir. O motor encaixa o próximo assunto de cada fila nos blocos daquela matéria, dia após dia, até o próximo evento relevante.

```mermaid
flowchart LR
    subgraph CAP[Capacidade: quanto tempo existe]
        B[Blocos] --> D[Dias ativos] --> G[Grade semanal<br/>da fase]
    end
    subgraph DEM[Demanda: o que precisa caber]
        FI[Filas por matéria<br/>assuntos x blocos]
    end
    G --> E[Encaixe]
    FI --> E
    E --> T[Cada bloco de matéria<br/>recebe um assunto]
    E --> PV[Previsão de término<br/>por matéria]
    PV --> AV{Termina antes<br/>do evento?}
    AV -->|sim| SB[Semanas de sobra]
    AV -->|não| AL[Aviso na matéria]
```

## O que recebe assunto e o que não recebe

| Célula da grade | Recebe da fila? |
|---|---|
| Matéria | sim, o próximo assunto daquela matéria |
| Atividade fixa (ex.: Treino) | não; volta toda semana no mesmo bloco |
| Revisão | não; mostra sugestões (ver [Revisão](revisao.md)) |
| Simulado | não |
| Livre | não |

Dias de **simulado** e de **folga**, fases do tipo **Só simulados** e **Folga** também não recebem assuntos.

## Tempo livre planejado

Folga que a pessoa reserva por período (ex.: 4 h por semana), configurada no passo 4 do assistente e em Configuração → Blocos e dias. Pedido do dono em 2026-12-14.

- Guardado em minutos por semana (decisão D2 do Plano 2, 2026-12-18). O motor deixa sem assunto novo os últimos blocos de matéria da semana, do fim para o começo, até somar pelo menos esses minutos, em blocos inteiros. "Por mês" e "por fase" ainda não existem.
- Dias fora dos dias de estudo não recebem assunto.

- O motor **não encaixa assunto novo** nesse tempo: a previsão das matérias é calculada com a capacidade menos o tempo livre.
- Quando uma tarefa fica aberta no fim do dia, o Bosco **pergunta** se ela vai para o próximo tempo livre, para um dia escolhido ou se a fila anda (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)). O tempo livre que sobra continua livre.
- Fica nos **últimos blocos de matéria do período** (a pessoa pode mover pela edição em níveis).
- Cada fase pode mudar o tempo livre, como muda o resto (ver [Plano, fases e eventos](plano-fases-eventos.md)).
- Diferente da fase **Folga** (trecho inteiro sem estudo) e dos **dias livres** (dias sem bloco).

## Como reage

```mermaid
flowchart TD
    E{Evento}
    E -->|bloco acabou com<br/>tarefa aberta| A1[Tarefa vai para o próximo<br/>bloco do mesmo dia]
    E -->|dia terminou com<br/>assunto não feito| A2[Pergunta: próximo tempo livre,<br/>dia escolhido ou a fila anda]
    E -->|dia virou simulado<br/>ou folga| A3[Os assuntos daquele dia<br/>voltam às filas]
    E -->|dois dias trocados| A4[As matérias dos dois<br/>dias trocam de lugar]
    E -->|edição em níveis| A5[A grade muda no<br/>alcance escolhido]
    E -->|assunto novo,<br/>importação, data| A6[A fila ou o plano muda]
    A1 --> R
    A2 --> R
    A3 --> R
    A4 --> R
    A5 --> R
    A6 --> R
    R[Reencaixa só as filas<br/>das matérias afetadas,<br/>de hoje em diante] --> P[Atualiza previsões,<br/>metas e eventos]
    P --> N{Alguma matéria<br/>mudou?}
    N -->|sim| NT[Notificação e aviso<br/>'Semana reorganizada'<br/>com Desfazer]
```

## Regras

1. Só a fila da matéria afetada se move.
1. Uma tarefa presa a um dia e bloco sai do fluxo da fila e aparece ali. No bloco da própria matéria ela ocupa o lugar do próximo assunto; em outro bloco ela é uma tarefa a mais. Uma tarefa presa de um assunto que foi removido é ignorada (Plano 3, 2026-12-21).
2. O passado não muda: o feito fica com a data em que foi feito.
3. A ordem da fila é a do curso, e a pessoa pode reordenar à mão (arrastando).
4. Um assunto pode ocupar mais de um bloco.
5. O recálculo não é um passo próprio do histórico: desfazer a ação desfaz o recálculo junto.
6. Antes de salvar um assunto, importar um cronograma ou aplicar uma edição, a tela mostra o efeito na previsão ("Química termina 1 semana depois").
7. Um assunto adiado 3 vezes seguidas vira **assunto adiado** (ver [Revisão](revisao.md#assunto-adiado)).

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md) · [Edição em níveis](edicao-em-niveis.md) · [Dia e tarefas](dia-e-tarefas.md)
