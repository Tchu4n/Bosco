---
title: Revisão
date: 2026-12-13
tags: [sistema, revisao]
---

# Revisão

> [!NOTE]
> **Situação em 2027-01-01:** [a questão errada](#a-questão-errada) e as [sugestões](#sugestões-de-revisão) estão **prontas** ([decisões da construção](../decisoes/2027-01-01-revisao-e-dia-de-revisao.md)). Os [erros dos simulados](#erros-dos-simulados) e o [assunto adiado](#assunto-adiado) são **planejados**, em fatias próprias.

A grade semanal reserva **blocos de revisão**. O motor não põe assunto novo neles: o app mostra as questões erradas e **sugere** o que revisar, e a pessoa responde com um clique. Os blocos de revisão contam como tempo gasto, mas não andam com as filas.

## A questão errada

Quando cada questão volta, e o que é um bloco de Revisão, está em [Pendências e notificações](pendencias-notificacoes.md#quando-a-questão-volta). Aqui está o que o bloco mostra no Hoje.

- **Até 5 questões por vez**, da mais antiga para a mais nova.
- Cada linha tem o círculo, o texto, a referência embaixo, a pílula da matéria e o botão **Errei de novo**. Só o círculo marca, para um clique fora do lugar não dar a questão por refeita.
- Texto e referência que não cabem são cortados com "…", e o inteiro aparece ao parar o mouse.
- **Refeita:** a questão sai, e a próxima entra no lugar.
- **Errei de novo:** ela sai por hoje e volta na semana seguinte, como se tivesse sido anotada agora. Sem isso, cinco questões difíceis ocupariam as cinco vagas toda semana.
- Refeita e Errei de novo mostram os [mesmos avisos com Desfazer](../design/mapa-telas.md#a-página) da página Pendências.
- Depois de marcar, o foco vai para a próxima questão; se era a última, para "N respondidas hoje". Desmarcada, o foco volta com ela à lista, se couber nas cinco; senão, segue para a respondida seguinte.
- **Não deu tempo:** nada a fazer. Ela volta no próximo bloco de Revisão, na frente das mais novas.
- O que não couber aparece como "mais 7 em Pendências", e o clique leva à página. Só contam as que já podem voltar.
- As respondidas hoje, também as marcadas na página Pendências, se juntam numa linha fechada, "3 respondidas hoje". Aberta, mostra cada uma riscada, com "refeita" ou "errei de novo", e desmarcar devolve.
- **Dois blocos de Revisão no mesmo dia:** a lista é uma só e aparece no bloco em andamento; antes ou entre eles, no próximo; depois do último, nele.
- Só há questões no Hoje em dia de estudo com bloco de Revisão, ou em [dia de revisão](dia-e-tarefas.md#dia-de-revisão). Em folga, simulado, dia livre, reta final, antes de o plano começar ou depois do fim, elas ficam em Pendências, com os mesmos dois botões.

## Sugestões de revisão

O Hoje lembra o que foi visto na semana passada, quando a pessoa já está naquela matéria. O Bosco sugere pouco e **não cobra dívida**: sugestão que passa sem resposta some.

A sugestão **não é gravada**: o núcleo a calcula do que foi feito e das [respostas](modelo-de-dados.md#revisões). O motor não lê revisões.

### Onde aparece

| Bloco | O que entra | Quantos |
|---|---|---|
| De matéria | assuntos da matéria que a grade de hoje dá ao bloco (não a da tarefa arrastada para ele), embaixo das tarefas | até 2 por bloco |
| De Revisão | primeiro as [questões erradas](#a-questão-errada); depois, assuntos das matérias sem bloco hoje | até completar 5 linhas |

- O que não couber no bloco da matéria **não vai** para o de Revisão: espera vaga.
- No bloco de Revisão, as vagas de assunto são 5 menos as questões abertas à vista.

### Respostas

| Ação | Quer dizer | Linha no Histórico |
|---|---|---|
| Círculo | revisei | "Revisou Dilatação linear" |
| **Rever de novo** | não ficou bom: volta na semana seguinte | "Vai rever Dilatação linear" |
| **✕** (Não precisa) | dispensa esta revisão; a próxima do mesmo assunto continua valendo | "Dispensou a revisão de Dilatação linear" |

Depois de responder, a linha sai, a próxima sugestão entra e a resposta vai para a linha fechada "3 respondidas hoje", onde dá para desmarcar. As respondidas ficam no bloco em que a sugestão estaria agora e não gastam vaga. Não deu tempo: nada a fazer.

### Regras

1. **Assunto visto** é o que tem todas as partes feitas, de qualquer tipo. Conta a data mais recente entre elas. Desmarcar uma parte tira a sugestão; marcar de novo recomeça a conta pela data nova.
2. **Quando volta:** 7 e 30 dias depois, por padrão. Dá para [mudar](#intervalos).
3. **Cada sugestão vale 7 dias corridos,** contado o primeiro, ou até abrir a próxima do mesmo assunto. Passou, sai sem cobrar.
4. **Uma resposta vale para as sugestões do assunto que já tinham aberto** naquele dia. As que ainda vão abrir continuam.
5. **Rever de novo** volta na segunda-feira seguinte, como a questão errada, e não vence: fica até ser revisto ou dispensado. Enquanto espera, o assunto não ganha outra sugestão.
6. **Ordem:** primeiro o "Rever de novo", pelo clique mais antigo; depois a que vence antes; no empate, a ordem das matérias na Configuração e a da fila.
7. **Mais de um bloco no dia,** da mesma matéria ou de Revisão: a lista é uma só e aparece no bloco em andamento; antes ou entre eles, no próximo; depois do último, nele. É a regra das questões. Um assunto aparece num lugar só por dia.
8. **Só em dia de estudo.** O dia livre trocado com um de estudo conta. O de [Estudar neste dia](dia-e-tarefas.md#estudar-num-dia-livre), folga, simulado, reta final e fora do plano não mostram sugestão. O [dia de revisão](dia-e-tarefas.md#dia-de-revisão) mostra. O bloco que o tempo livre deixou sem assunto não recebe sugestão (a pessoa reservou aquela hora), e a matéria dele conta como sem aquele bloco. O "Rever de novo" espera.
9. **Não muda** fila, grade, previsão, dia dourado, "Ficou de ontem" nem o sino, e não é recusada por haver "Ficou de ontem" sem resposta. O tempo dela não entra na conta do bloco. No Histórico, o lote que só mexe em revisão é tratado como o de lembrete: não protege a fila nem marca dia respondido.
10. **Matéria apagada** esconde as sugestões; trazê-la de volta pelo Histórico as devolve. O assunto só pode ser apagado depois de desmarcado, e leva as respostas junto: um assunto novo nunca herda as de outro. Trocar o plano inteiro troca também as respostas e os intervalos.

```mermaid
stateDiagram-v2
    [*] --> Aberta: 7 ou 30 dias depois de visto
    Aberta --> Respondida: revisei ou ✕
    Aberta --> Espera: Rever de novo
    Aberta --> Passou: 7 dias sem resposta, ou abriu a próxima
    Espera --> DeNovo: segunda-feira seguinte
    DeNovo --> Respondida: revisei ou ✕
    DeNovo --> Espera: Rever de novo
    Respondida --> Aberta: próximo intervalo
    Passou --> Aberta: próximo intervalo
```

### Meia-noite

A tela manda o dia que mostrava, que só pode ser hoje ou ontem. O assunto precisa estar aberto nele e sem resposta desse dia em diante.

- O círculo e o ✕ gravam o dia que a tela mostrava: o clique às 00:01 não gasta a revisão que abriu à meia-noite.
- "Rever de novo" grava o dia do clique, para não voltar na mesma hora.
- Dá para desmarcar a resposta de hoje e a de ontem.

### Intervalos

Em Configuração → Revisão: um campo por revisão, em dias, de 1 a 365, em ordem crescente, até 6. Sem nenhum, o Bosco só traz o "Rever de novo". Mudar vale na hora para tudo o que já foi visto; por isso um assunto já revisado pode voltar uma vez a mais. Entra no Histórico e se desfaz; desfazer é recusado se os intervalos mudaram depois.

## Erros dos simulados

**Planejado** (parte 2 dos [Simulados](simulados-e-provas.md#parte-2-planejada)). Os assuntos com mais erros nos simulados e listas entram como outra fonte de sugestão, na frente das outras. A ordem entre as fontes chega com ela. O desenho de Desempenho, no cartão "Acerto por assunto", diz que "os 2 piores entram nas sugestões dos blocos de revisão": a fatia decide se são mesmo 2, e como medir o pior.

## Assunto adiado

**Planejado.** Depois de **3 adiamentos seguidos** do mesmo assunto, aparece um card com três saídas:

- levar para um bloco de revisão;
- virar pendência com prazo;
- deixar como está.

Related: [Sistema](INDEX.md) · [Dia e tarefas](dia-e-tarefas.md) · [Simulados](simulados-e-provas.md) · [Pendências e notificações](pendencias-notificacoes.md)
