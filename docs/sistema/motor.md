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

Dias de **simulado** e de **folga**, fases do tipo **Só simulados** e **Folga** também não recebem assuntos. Esses dias nunca viram "próximo tempo livre": a pessoa acabou de dizer o que vai fazer neles. A grade de cada dia é lida nesta ordem (ver [Edição em níveis](edicao-em-niveis.md)): grade da fase, mudanças gravadas (célula e dias trocados), e por cima o dia especial; dentro de fase Só simulados ou Folga a fase manda sobre as mudanças na grade, e o dia especial fica por cima dela.

## Tempo livre planejado

Folga que a pessoa reserva por período (ex.: 4 h por semana), configurada no passo 4 do assistente e em Configuração → Blocos e dias. Pedido do dono em 2026-12-14.

- Guardado em minutos por semana (decisão D2 do Plano 2, 2026-12-18). O motor deixa sem assunto novo os últimos blocos de matéria da semana, do fim para o começo, até somar pelo menos esses minutos, em blocos inteiros. "Por mês" e "por fase" ainda não existem.
- Dias fora dos dias de estudo não recebem assunto, **depois das trocas**: um dia livre que recebeu a troca com outro dia vira dia de estudo, e o outro fica livre. Uma função só diz isso para todo o núcleo: o dia de onde ele veio, depois das trocas que valem na semana dele, está nos dias de estudo.
- **A folga gasta o tempo livre da semana; o simulado não.** Contam os minutos dos blocos de matéria do dia de folga que não têm feita, pela duração de cada bloco. O motor deixa livres nos outros dias só os minutos que faltarem. Se a folga passa do tempo livre da semana, nenhum outro bloco fica livre, e o que sobra não passa para a semana seguinte. Escolher **Livre** num bloco de matéria faz a mesma conta (decisão do dono em 2026-12-22).

- O motor **não encaixa assunto novo** nesse tempo: a previsão das matérias é calculada com a capacidade menos o tempo livre.
- Quando uma tarefa fica aberta no fim do dia, o Bosco **pergunta** se ela vai para o próximo tempo livre, para um dia escolhido ou se a fila anda (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)). O tempo livre que sobra continua livre.
- Fica nos **últimos blocos de matéria do período** (a pessoa move escolhendo "Livre" num bloco, ou marcando uma folga, na [edição em níveis](edicao-em-niveis.md)).
- Cada fase pode mudar o tempo livre, como muda o resto (ver [Plano, fases e eventos](plano-fases-eventos.md)).
- Diferente da fase **Folga** (trecho inteiro sem estudo) e dos **dias livres** (dias sem bloco).

## Como reage

```mermaid
flowchart TD
    E{Evento}
    E -->|bloco acabou com<br/>tarefa aberta| A1[Tarefa vai para o próximo<br/>bloco do mesmo dia]
    E -->|dia terminou com<br/>assunto não feito| A2[Pergunta: próximo tempo livre,<br/>dia escolhido ou a fila anda]
    E -->|dia virou simulado<br/>ou folga| A3[Os assuntos daquele dia<br/>voltam às filas; folga gasta<br/>o tempo livre da semana]
    E -->|dois dias trocados| A4[Os dois dias trocam de lugar,<br/>com os assuntos na semana arrastada]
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
    N -->|sim| NT[Cartão 'Semana reorganizada';<br/>toast com Desfazer na troca de dias<br/>e no tipo do dia. Notificação:<br/>com os lembretes, Plano 6]
```

## Regras

1. Só a fila da matéria afetada se move.
1. Uma tarefa presa a um dia e bloco sai do fluxo da fila e aparece ali. No bloco da própria matéria ela ocupa o lugar do próximo assunto; em outro bloco ela é uma tarefa a mais. Uma tarefa presa de um assunto que foi removido é ignorada (Plano 3, 2026-12-21).
2. O passado não muda: o feito fica com a data em que foi feito.
3. A ordem da fila é a do curso, e a pessoa pode reordenar à mão (arrastando).
4. Um assunto pode ocupar mais de um bloco.
5. O recálculo não é um passo próprio do histórico: desfazer a ação desfaz o recálculo junto.
6. Antes de salvar um assunto, importar um cronograma ou aplicar uma edição, a tela mostra o efeito na previsão ("Química é adiada 1 semana", "Física adianta 1 bloco"; ver [Edição em níveis](edicao-em-niveis.md#o-efeito-tem-duas-medidas)).
7. Na troca de dois dias, a semana dos dois dias arrastados encaixa os dias na ordem "de origem": o dia trocado é encaixado na vez do dia de onde veio, então a fila de cada matéria anda como antes e a terça recebe exatamente os assuntos da quinta. Nas outras semanas a ordem é a do calendário. O bloco para o qual uma feita foi planejada sai do encaixe do começo do dia dela (o plano sem as feitas daquele dia); marcar a tarefa num dia trocado não faz aparecer outra tarefa no mesmo bloco.
8. Um assunto adiado 3 vezes seguidas vira **assunto adiado** (ver [Revisão](revisao.md#assunto-adiado)).

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md) · [Edição em níveis](edicao-em-niveis.md) · [Dia e tarefas](dia-e-tarefas.md)
