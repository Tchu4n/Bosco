---
title: Revisão
date: 2026-12-13
tags: [sistema, revisao]
---

# Revisão

> [!NOTE]
> **Situação em 2026-12-24:** **planejado.** O bloco de Revisão já existe na grade, mas aparece sem sugestões.

A grade semanal reserva **blocos de revisão**. O motor não põe assunto novo neles: o app **sugere** o que revisar e a pessoa escolhe. Os blocos de revisão contam como tempo gasto, mas não andam com as filas.

## De onde vêm as sugestões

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

Depois de **3 adiamentos seguidos** do mesmo assunto, aparece um card com três saídas:

- levar para um bloco de revisão;
- virar pendência com prazo;
- deixar como está.

Related: [Sistema](INDEX.md) · [Dia e tarefas](dia-e-tarefas.md) · [Simulados](simulados-e-provas.md) · [Pendências e notificações](pendencias-notificacoes.md)
