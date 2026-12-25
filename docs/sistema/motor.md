---
title: Motor de reorganização
date: 2026-12-13
tags: [sistema, motor]
---

# Motor de reorganização

> [!NOTE]
> **Situação em 2026-12-24:** **pronto.** Faltam só as ligações com partes que ainda não existem: metas, eventos de matéria, notificações, sugestões de revisão, a contagem de adiamentos e o ajuste do tempo livre depois do Começar. Regras decididas e ainda não programadas (planejado, Plano 6): [matéria apagada](#matéria-apagada), [mudar a grade pela Configuração](#mudar-a-grade-pela-configuração) e [Quando termina](#quando-termina).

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
- **Um bloco de matéria que a pessoa trocou por Livre** na Semana também é próximo tempo livre (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)). Treino ou Revisão trocados por Livre, e o bloco que já nasceu livre na grade, não (decisão do dono em 2026-12-24).
- Planejado: cada fase poder mudar o tempo livre, como muda o resto (ver [Plano, fases e eventos](plano-fases-eventos.md)).
- Diferente da fase **Folga** (trecho inteiro sem estudo) e dos **dias livres** (dias sem bloco).
- Limite que já existe: o tempo livre é contado do fim da semana para o começo, então uma mudança na quinta, ou apagar uma matéria, pode deslocar o tempo livre de um dia que já passou na mesma semana. As semanas anteriores não mudam.

## Como reage

```mermaid
flowchart TD
    E{O que aconteceu}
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
    N -->|sim| NT[Cartão 'Semana reorganizada';<br/>toast com Desfazer na troca de dias<br/>e no tipo do dia. Notificação:<br/>com os lembretes]
```

## Regras

1. Só a fila da matéria afetada se move.
2. O passado não muda: o feito fica com o dia, o bloco e a parte em que foi feito. Por isso o assunto com parte feita não é apagado, não troca de matéria nem de lugar e não fica com menos blocos que a última parte feita; o concluído só muda nome e tipo ou ganha blocos (e volta a ter o que fazer). A única exceção ao passado é a pessoa desfazer a própria conclusão.
3. A ordem da fila é da pessoa: começa na ordem em que os assuntos entraram (a do curso importado), e ela reordena à mão (arrastando ou pelo teclado) e escolhe onde o assunto novo entra. Só se reordenam os assuntos sem parte feita. Reordenar não muda a data em que a matéria termina, nem num dia em que já houve tarefa feita (decisão de 2026-12-24).
4. Um assunto pode ocupar mais de um bloco.
5. O recálculo não é um passo próprio do histórico: desfazer a ação desfaz o recálculo junto.
6. Antes de salvar ou apagar um assunto, importar um cronograma ou aplicar uma edição, a tela mostra o efeito na previsão, calculado pelo núcleo com as mesmas operações que serão gravadas. Na Semana valem as [duas medidas](edicao-em-niveis.md#regras) ("Química é adiada 1 semana", "Física adianta 1 bloco"); na fila só conta a data em que a matéria termina ("Química termina 1 semana depois"; frases na [spec](../specs/2026-12-24-configuracao-filas-design.md), decisão de 2026-12-24). Na fila, o efeito só fica em vermelho quando a mudança faz a matéria terminar mais tarde, ou passar a ter data, e ela passa do evento, ou quando a matéria tinha data e deixa de terminar; avisa e deixa salvar. Reordenar grava na hora, sem efeito a mostrar.
7. Um assunto adiado 3 vezes seguidas vira **assunto adiado** (ver [Revisão](revisao.md#assunto-adiado)).
8. Na troca de dois dias, a semana dos dois dias arrastados encaixa os dias na ordem "de origem": o dia trocado é encaixado na vez do dia de onde veio, então a fila de cada matéria anda como antes e a terça recebe exatamente os assuntos da quinta. Nas outras semanas a ordem é a do calendário. O bloco para o qual uma feita foi planejada sai do encaixe do começo do dia dela (o plano sem as feitas daquele dia); marcar a tarefa num dia trocado não faz aparecer outra tarefa no mesmo bloco.
9. Uma tarefa presa a um dia e bloco sai do fluxo da fila e aparece ali. No bloco da própria matéria ela ocupa o lugar do próximo assunto; em outro bloco ela é uma tarefa a mais. Uma tarefa presa de um assunto que foi removido é ignorada (Plano 3, 2026-12-21). Apagar um assunto, trocar a matéria dele ou tirar uma parte solta as tarefas presas correspondentes no mesmo lote, e o Desfazer as prende de novo (2026-12-24).

## Mexer na fila com o dia em andamento

Decisão de 2026-12-24. Vale para reordenar, criar, editar, apagar, importar e para desfazer uma linha do Histórico.

- **Nos blocos de hoje que já começaram e tinham tarefa, nenhuma tarefa sai e nenhuma entra.** A tarefa aberta que sairia é presa ali no mesmo lote, como a Semana faz.
- **Bloco com tarefa já feita continua ocupado.** O motor calcula em que bloco a feita estava pela ordem atual da fila (regra 8). Por isso, a tarefa feita hoje que perderia o bloco para o qual foi planejada é presa nele no mesmo lote, e o bloco não ganha outra no lugar. Nada novo é guardado no banco.
- **Bloco vazio pode receber.** O bloco que já começou e estava sem assunto recebe o assunto novo na hora, como no Hoje.
- **O que a pessoa tira, sai.** Se ela apaga o assunto do bloco, o muda de matéria ou tira a parte que estava ali, o próximo da fila entra no lugar. O que já foi feito nunca sai.
- Os dias passados sem pendência são marcados como respondidos no mesmo lote, para a nova ordem não inventar tarefa aberta em ontem. Com o "Ficou de ontem" por responder, ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta).
- O que não muda nada não é gravado.

Planejado, Plano 6: mudar a grade pela Configuração e apagar matéria usam a mesma proteção. A única tarefa que sai de um bloco já começado é a da matéria apagada, porque foi a pessoa que pediu.

## Matéria apagada

Planejado, Plano 6. Apagar não remove nada: a matéria ganha a data em que foi apagada. O Desfazer devolve tudo igual.

- Dessa data em diante, as células dela valem como **Livre**, aplicado depois das mudanças na grade e das trocas, e não contam como tempo livre gasto nem como próximo tempo livre (só vale o bloco que a pessoa trocou por Livre). A fila dela não é encaixada, e as tarefas presas abertas dela são soltas no mesmo lote.
- Antes da data nada muda: o planejado e o feito ficam como eram, com nome e cor, no Calendário, no Histórico e no [Desempenho](desempenho.md).
- Filas, assuntos e feitas continuam no banco. A matéria some das listas, dos menus, da grade, das previsões, dos avisos e da IA, e o nome dela fica livre para uma matéria nova.
- A única matéria do plano não se apaga: "O plano precisa de pelo menos uma matéria." Com tarefa dela no "Ficou de ontem" sem resposta, primeiro se responde (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)).

## Mudar a grade pela Configuração

Planejado, Plano 6. O que a tabela mostra está em [Edição em níveis](edicao-em-niveis.md#configuração--grade-semanal). A mudança é uma mudança de célula sem fim na mesma lista da Semana.

- **Posição na lista:** logo depois da última mudança sem fim que mexe naquela célula (a de célula no mesmo dia da semana e bloco, ou a troca que envolve o dia); sem nenhuma, no começo. Assim as mudanças com fim continuam por cima.
- **Início:** um dia da semana da célula, de hoje (ou do início do plano, se vier depois) em diante, em fase de Conteúdo e até a data limite. Vale o primeiro em que o conteúdo de nenhum bloco de hoje já começado muda, e nenhum desses blocos que tinha tarefa ganha outra. Se a semana não serve, tenta a seguinte. Mudar quinta de manhã numa quinta às 10h vale da quinta seguinte.
- Sem data que sirva, ou se nada muda, nada é gravado.
- O efeito mostrado antes de gravar sai da mesma função que monta o lote.

## Quando termina

Planejado, Plano 6. A mesma previsão das outras telas, matéria por matéria.

- **Último dia que recebe assunto:** a véspera da reta final; sem reta final, a data limite.
- **O plano termina** na maior data de término entre as matérias com assunto aberto. Se passa do último dia, a tela diz quem passa.
- Matéria com assunto e sem bloco, que não chega ao fim: "não termina: faltam blocos na grade". Fila vazia: "sem assuntos".

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md) · [Edição em níveis](edicao-em-niveis.md) · [Dia e tarefas](dia-e-tarefas.md)
