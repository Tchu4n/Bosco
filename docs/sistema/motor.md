---
title: Motor de reorganização
date: 2026-12-13
tags: [sistema, motor]
---

# Motor de reorganização

> [!NOTE]
> **Situação em 2027-01-01:** **pronto.** Faltam só as ligações com partes que ainda não existem: metas, eventos de matéria, notificações e a contagem de adiamentos. As [sugestões de revisão](revisao.md#sugestões-de-revisão) não pedem nada ao motor: ele não lê revisões.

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

## Rotina: blocos, dias e tempo livre

Cada dia usa a última **rotina** que já valia nele: os blocos, os dias de estudo e o tempo livre daquela data ([Modelo de dados](modelo-de-dados.md)). Uma semana pode ter duas. Célula cuja linha não tem bloco naquele dia é ignorada.

- **O passado não muda.** Um dia que passou mostra os blocos, os horários e os dias de estudo que valiam nele. A única exceção é o nome do bloco, que muda no app inteiro, como o nome da matéria.
- **Só o nome:** troca o nome em todas as rotinas, sem criar uma de hoje ou de amanhã e sem mexer em tarefa presa. Sem nenhuma rotina ainda, grava a do começo com o nome novo.
- **Blocos:** ficam em ordem de horário, sem sobreposição, e o plano precisa de pelo menos um bloco e um dia de estudo (os mesmos erros do assistente).
- **Desde quando:** ao criar, tirar ou mudar o horário de um bloco com o plano já começado, a pessoa escolhe **Hoje** ou **Amanhã** (vem marcado Amanhã). Com "Hoje", vale a [tabela do bloco de hoje](dia-e-tarefas.md#mudar-os-blocos-de-hoje). "Amanhã" grava uma rotina; "Hoje" grava duas, a de hoje (com os dias de estudo de antes) e a de amanhã. Outra mudança no mesmo dia parte da de hoje já gravada. O que está no cartão é o que passa a valer: quem mudou um bloco com "Amanhã" e depois muda outro com "Hoje" traz as duas mudanças para hoje.
- **Plano ainda não começado:** a mudança vale desde o primeiro dia dele, e a lista fica só com a rotina nova (senão adiantar o início traria de volta os blocos de antes).
- **Dias de estudo:** mudam sempre de amanhã em diante, mesmo com "Hoje". Para folgar hoje existe a Folga no Calendário.
- **Tempo livre:** é contado por semana. Numa semana com duas rotinas vale o da rotina da segunda-feira; na semana em que o plano começa, o da primeira. Por isso o tempo livre novo vale da próxima segunda.
- **Bloco ou dia novo entra vazio.** O dia que volta a ser de estudo traz de volta as matérias que tinha.
- **Tirar um bloco:** daquela data em diante ele some do Hoje, do Calendário e da Grade. O feito nele continua no Calendário, nos dias em que foi feito, com o nome e o horário. A linha dele na grade fica guardada, e o Desfazer a traz de volta.
- **Tarefas presas** de um bloco que continua vão com ele, mesmo que mude de lugar na ordem; as de um bloco que saiu voltam para a fila (menos a presa a um bloco cortado hoje, que passa para o [próximo bloco](dia-e-tarefas.md#mudar-os-blocos-de-hoje)). Nenhuma tarefa aponta para um bloco que não existe no dia dela.
- O último dia em que dá para mudar blocos, dias e tempo livre é a véspera da data limite: no dia dela e depois, "O plano terminou em 7 nov.".

## O que recebe assunto e o que não recebe

| Célula da grade | Recebe da fila? |
|---|---|
| Matéria | sim, o próximo assunto daquela matéria |
| Atividade fixa (ex.: Treino) | não; volta toda semana no mesmo bloco |
| Revisão | não; mostra as questões erradas e, no que sobrar de vaga, as sugestões (ver [Revisão](revisao.md)) |
| Simulado | não |
| Livre | não |

Dias de **simulado**, de **folga** e de **revisão**, fases do tipo **Só simulados** e **Folga** também não recebem assuntos. Esses dias nunca viram "próximo tempo livre": a pessoa acabou de dizer o que vai fazer neles. A grade de cada dia é lida nesta ordem (ver [Edição em níveis](edicao-em-niveis.md)): grade da fase, mudanças gravadas (célula e dias trocados), e por cima o dia especial; dentro de fase Só simulados ou Folga a fase manda sobre as mudanças na grade, e o dia especial fica por cima dela.

## Tempo livre planejado

Folga que a pessoa reserva por período (ex.: 4 h por semana), configurada no passo 4 do assistente e em Configuração → Blocos e dias (a [rotina](#rotina-blocos-dias-e-tempo-livre) diz desde quando o novo vale). Pedido do dono em 2026-12-14.

- Guardado em minutos por semana (decisão D2 do Plano 2, 2026-12-18). O motor deixa sem assunto novo os últimos blocos de matéria da semana, do fim para o começo, até somar pelo menos esses minutos, em blocos inteiros. "Por mês" e "por fase" ainda não existem.
- Dias fora dos dias de estudo não recebem assunto, **depois das trocas**: um dia livre que recebeu a troca com outro dia vira dia de estudo, e o outro fica livre. Uma função só diz isso para todo o núcleo: o dia de onde ele veio, depois das trocas que valem na semana dele, está nos dias de estudo. A pessoa pode pôr tarefas num desses dias com [Estudar neste dia](dia-e-tarefas.md#estudar-num-dia-livre).
- **A folga gasta o tempo livre da semana; o simulado não.** Contam os minutos dos blocos de matéria do dia de folga que não têm feita, pela duração de cada bloco. O motor deixa livres nos outros dias só os minutos que faltarem. Se a folga passa do tempo livre da semana, nenhum outro bloco fica livre, e o que sobra não passa para a semana seguinte. Escolher **Livre** num bloco de matéria faz a mesma conta (decisão do dono em 2026-12-22).
- **O dia de revisão também gasta o tempo livre**, e marcá-lo não muda os outros dias: os blocos de matéria dele entram na conta como os de um dia normal, e só depois saem dela. Assim o descanso não passa para outro dia, e a fila e as previsões ficam iguais. Se a grade mudar depois e puser matéria nele, ele continua sem receber assunto (D14 do [Plano 13](../planos/2027-01-01-revisao.md)).

- O motor **não encaixa assunto novo** nesse tempo: a previsão das matérias é calculada com a capacidade menos o tempo livre.
- Quando uma tarefa fica aberta no fim do dia, o Bosco **pergunta** se ela vai para o próximo tempo livre, para um dia escolhido ou se a fila anda (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)). O tempo livre que sobra continua livre.
- Fica nos **últimos blocos de matéria do período** (a pessoa move escolhendo "Livre" num bloco, ou marcando uma folga, na [edição em níveis](edicao-em-niveis.md)).
- **Um bloco de matéria que a pessoa trocou por Livre** na Semana também é próximo tempo livre (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)). Treino ou Revisão trocados por Livre, e o bloco que já nasceu livre na grade, não (decisão do dono em 2026-12-24).
- Planejado: cada fase poder mudar o tempo livre, como muda o resto (ver [Plano, fases e eventos](plano-fases-eventos.md)).
- Diferente da fase **Folga** (trecho inteiro sem estudo) e dos **dias livres** (fora dos dias de estudo: os blocos existem, mas a grade não vale neles).
- Limite que já existe: o tempo livre é contado do fim da semana para o começo, então uma mudança na quinta (também de blocos), ou apagar uma matéria, pode deslocar o tempo livre de um dia que já passou na mesma semana. As semanas anteriores não mudam.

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
    E -->|estudo marcado<br/>num dia livre| A7[Os assuntos escolhidos<br/>ficam presos no dia; os<br/>seguintes ocupam a vaga]
    A1 --> R
    A2 --> R
    A3 --> R
    A4 --> R
    A5 --> R
    A6 --> R
    A7 --> R
    R[Reencaixa só as filas<br/>das matérias afetadas,<br/>de hoje em diante] --> P[Atualiza previsões,<br/>metas e eventos]
    P --> N{Alguma matéria<br/>mudou?}
    N -->|sim| NT[Cartão 'Semana reorganizada';<br/>toast com Desfazer na troca de dias,<br/>no tipo do dia e no dia livre. Notificação<br/>no sino: planejada]
```

## Regras

1. Só a fila da matéria afetada se move.
2. O passado não muda: o feito fica com o dia, o bloco e a parte em que foi feito. Por isso o assunto com parte feita não é apagado, não troca de matéria nem de lugar e não fica com menos blocos que a última parte feita; o concluído só muda nome e tipo ou ganha blocos (e volta a ter o que fazer). A única exceção ao passado é a pessoa desfazer a própria conclusão.
3. A ordem da fila é da pessoa: começa na ordem em que os assuntos entraram (a do curso importado), e ela reordena à mão (arrastando ou pelo teclado) e escolhe onde o assunto novo entra. Só se reordenam os assuntos sem parte feita. Reordenar não muda a data em que a matéria termina, nem num dia em que já houve tarefa feita (decisão de 2026-12-24).
4. Um assunto pode ocupar mais de um bloco.
5. O recálculo não é um passo próprio do histórico: desfazer a ação desfaz o recálculo junto.
6. Antes de salvar ou apagar um assunto, importar um cronograma ou aplicar uma edição, a tela mostra o efeito na previsão, calculado pelo núcleo com as mesmas operações que serão gravadas. Na Semana valem as [duas medidas](edicao-em-niveis.md#regras) ("Química é adiada 1 semana", "Física adianta 1 bloco"); na Configuração (fila, grade, blocos e datas) só conta a data em que a matéria termina ("Química termina 1 semana depois"; frases na [spec](../specs/2026-12-24-configuracao-filas-design.md), decisão de 2026-12-24). Na fila, o efeito só fica em vermelho quando a mudança faz a matéria terminar mais tarde, ou passar a ter data, e ela passa do evento, ou quando a matéria tinha data e deixa de terminar; avisa e deixa salvar. Reordenar grava na hora, sem efeito a mostrar. O efeito das datas também [avisa quem deixa de caber](plano-fases-eventos.md#mudar-o-nome-as-datas-e-a-reta-final).
7. Um assunto adiado 3 vezes seguidas vira **assunto adiado** (ver [Revisão](revisao.md#assunto-adiado)).
8. Na troca de dois dias, a semana dos dois dias arrastados encaixa os dias na ordem "de origem": o dia trocado é encaixado na vez do dia de onde veio, então a fila de cada matéria anda como antes e a terça recebe exatamente os assuntos da quinta. Nas outras semanas a ordem é a do calendário. O bloco para o qual uma feita foi planejada sai do encaixe do começo do dia dela (o plano sem as feitas daquele dia); marcar a tarefa num dia trocado não faz aparecer outra tarefa no mesmo bloco.
9. Uma tarefa presa a um dia e bloco sai do fluxo da fila e aparece ali. No bloco da própria matéria ela ocupa o lugar do próximo assunto; em outro bloco ela é uma tarefa a mais. Uma tarefa presa de um assunto que foi removido é ignorada (Plano 3, 2026-12-21). Apagar um assunto, trocar a matéria dele ou tirar uma parte solta as tarefas presas correspondentes no mesmo lote, e o Desfazer as prende de novo (2026-12-24).

## Mexer na fila com o dia em andamento

Decisão de 2026-12-24. Vale para reordenar, criar, editar, apagar, importar, mudar os blocos com "Hoje", [estudar num dia livre](dia-e-tarefas.md#estudar-num-dia-livre) e para desfazer uma linha do Histórico.

- **Nos blocos de hoje que já começaram e tinham tarefa, nenhuma tarefa sai e nenhuma entra.** A tarefa aberta que sairia é presa ali no mesmo lote, como a Semana faz.
- **Bloco com tarefa já feita continua ocupado.** O motor calcula em que bloco a feita estava pela ordem atual da fila (regra 8). Por isso, a tarefa feita hoje que perderia o bloco para o qual foi planejada é presa nele no mesmo lote, e o bloco não ganha outra no lugar. Nada novo é guardado no banco.
- **Bloco vazio em andamento pode receber.** O bloco que já começou, ainda não acabou e estava sem assunto recebe o assunto novo na hora, como no Hoje.
- **Bloco que já acabou não recebe tarefa nova,** nem vazio: ela já nasceria Atrasada. Ele vira Livre, só hoje, no mesmo lote, e a tarefa vai para o próximo bloco da matéria. Vale também para mudar as datas, os dias de estudo e a Semana (decisão do dono em 2026-12-26). As exceções são quando o tipo de hoje muda (folga ou simulado para dia normal, ou o contrário), em que os blocos de hoje mudam mesmo, e quando o início do plano é adiantado para hoje. Como todo Livre, gasta o tempo livre da semana.
- **O que a pessoa tira, sai.** Se ela apaga o assunto do bloco, o muda de matéria ou tira a parte que estava ali, o próximo da fila entra no lugar, se o bloco ainda não acabou. O que já foi feito nunca sai.
- Os dias passados sem pendência são marcados como respondidos no mesmo lote, para a nova ordem não inventar tarefa aberta em ontem. Com o "Ficou de ontem" por responder, ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta).
- O que não muda nada não é gravado.

Mudar a grade pela Configuração e apagar matéria usam a mesma proteção. Uma tarefa só sai de um bloco já começado em dois casos, porque foi a pessoa que pediu: a da matéria apagada, e a do bloco que ela tirou (ou levou para um horário que já passou) com "Hoje", que [pula para o próximo bloco](dia-e-tarefas.md#mudar-os-blocos-de-hoje).

## Reta final numa semana com dois dias trocados

Quando a reta final entra numa semana assim, por uma [mudança de datas](plano-fases-eventos.md#mudar-o-nome-as-datas-e-a-reta-final), vale a regra da [Edição em níveis](edicao-em-niveis.md#como-as-mudanças-valem), e a troca deixa de valer naquela semana se um dos dois dias cai na reta final. Os blocos de hoje já começados ficam como estão, e o efeito avisa antes. Um dia já passado dessa semana pode mudar no planejado, nunca no feito, como já acontece com o tempo livre.

## Matéria apagada

Apagar não remove nada: a matéria ganha a data em que foi apagada. O Desfazer devolve tudo igual.

- Dessa data em diante, as células dela valem como **Livre**, aplicado depois das mudanças na grade e das trocas, e não contam como tempo livre gasto nem como próximo tempo livre (só vale o bloco que a pessoa trocou por Livre). A fila dela não é encaixada, e as tarefas presas abertas dela são soltas no mesmo lote.
- Antes da data nada muda: o planejado e o feito ficam como eram, com nome e cor, no Calendário, no Histórico e no [Desempenho](desempenho.md).
- Filas, assuntos e feitas continuam no banco. A matéria some das listas, dos menus, da grade, das previsões, dos avisos e da IA, e o nome dela fica livre para uma matéria nova.
- A única matéria do plano não se apaga: "O plano precisa de pelo menos uma matéria." Com tarefa dela no "Ficou de ontem" sem resposta, primeiro se responde (ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)).

## Mudar a grade pela Configuração

O que a tabela mostra está em [Edição em níveis](edicao-em-niveis.md#configuração--grade-semanal). A mudança é uma mudança de célula sem fim na mesma lista da Semana.

- **Posição na lista:** logo depois da última mudança sem fim que mexe naquela célula (a de célula no mesmo dia da semana e bloco, ou a troca que envolve o dia); sem nenhuma, no começo. Assim as mudanças com fim continuam por cima.
- **Início:** um dia da semana da célula, de hoje (ou do início do plano, se vier depois) em diante, em fase de Conteúdo e até a data limite. Vale o primeiro em que o conteúdo de nenhum bloco de hoje já começado muda, e nenhum desses blocos que tinha tarefa ganha outra. Se a semana não serve, tenta a seguinte. Mudar quinta de manhã numa quinta às 10h vale da quinta seguinte. Antes de o plano começar, a mudança é gravada desde já: se o início for adiantado depois, a semana que entra também a segue.
- Sem data que sirva, ou se nada muda, nada é gravado.
- O efeito mostrado antes de gravar sai da mesma função que monta o lote.

## Quando termina

A mesma previsão das outras telas, matéria por matéria.

- **Data de término de uma matéria:** o dia mais tarde entre o do último assunto da fila e o da última tarefa marcada (presa) dela. A marcada só muda a data quando está para depois do último assunto. Vale em todo lugar que mostra a data ou o efeito: fila, Grade semanal, blocos, datas, "Aplicar a troca", "Ficou de ontem" e [Estudar num dia livre](dia-e-tarefas.md#estudar-num-dia-livre). Uma tarefa marcada na reta final faz a matéria passar do último dia.

- **Último dia que recebe assunto:** a véspera da reta final; sem reta final, a data limite.
- **O plano termina** na maior data de término entre as matérias com assunto aberto. Se passa do último dia, a tela diz quem passa.
- Matéria com assunto e sem bloco, que não chega ao fim: "não termina: faltam blocos na grade". Fila vazia: "sem assuntos".

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md) · [Edição em níveis](edicao-em-niveis.md) · [Dia e tarefas](dia-e-tarefas.md)
