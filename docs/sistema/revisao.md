---
title: Revisão
date: 2026-12-13
tags: [sistema, revisao]
---

# Revisão

> [!NOTE]
> **Situação em 2026-12-28:** [a questão errada](#a-questão-errada) está **pronta**; o resto é **planejado** (fatia Revisão). O bloco de Revisão mostra as questões anotadas; as sugestões ainda não.

A grade semanal reserva **blocos de revisão**. O motor não põe assunto novo neles: o app mostra as questões erradas e **sugere** o que revisar, e a pessoa escolhe. Os blocos de revisão contam como tempo gasto, mas não andam com as filas.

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
- Só há questões no Hoje em dia de estudo com bloco de Revisão. Em folga, simulado, dia livre, reta final, antes de o plano começar ou depois do fim, elas ficam em Pendências, com os mesmos dois botões.

## De onde vêm as sugestões

**Planejado** (fatia Revisão), como o resto desta nota. A questão errada vem antes destas fontes; a fatia decide se a pessoa pode mudar isso.

Na ordem configurada (padrão abaixo; a pessoa reordena arrastando, em Configuração → Revisão):

1. assuntos com mais erros nos simulados e listas;
2. revisões pendentes, as que passaram do dia;
3. assuntos vistos na semana anterior.

Cada assunto visto ganha revisões nos **intervalos** configurados, contados a partir da aula: 1, 7, 15 e 30 dias por padrão. Dá para mudar os dias e acrescentar revisões. O mesmo assunto não é sugerido em dias seguidos.

## Aceitar ou recusar

```mermaid
sequenceDiagram
    actor P as Pessoa
    participant H as Hoje
    participant M as Motor
    H->>P: pílula "Estequiometria · 4 erros no último simulado"
    alt clica no X
        P->>H: recusa (sem perguntar)
        H-->>P: a pílula some
    else clica na pílula
        H->>P: "Marcar esta revisão?" e o destino:<br/>próximo bloco de revisão da grade
        P->>H: Sim, marcar
        H->>M: vira tarefa no bloco de destino
        H-->>P: toast "Estequiometria vai para quarta, 13 · Tarde" + Desfazer
    end
```

- O destino é sempre o **próximo bloco de revisão da grade**. O dia pode ser trocado depois, na Semana.

## Assunto adiado

**Planejado.** Depois de **3 adiamentos seguidos** do mesmo assunto, aparece um card com três saídas:

- levar para um bloco de revisão;
- virar pendência com prazo;
- deixar como está.

Related: [Sistema](INDEX.md) · [Dia e tarefas](dia-e-tarefas.md) · [Simulados](simulados-e-provas.md) · [Pendências e notificações](pendencias-notificacoes.md)
