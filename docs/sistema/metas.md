---
title: Metas
date: 2026-12-13
tags: [sistema, metas]
---

# Metas

> [!NOTE]
> **Situação em 2026-12-24:** **planejado.** Nada disto existe no código; o botão "Metas da semana", no topo do Hoje, ainda não abre nada.

Metas ficam em Planejamento → Metas. O popup Metas do Hoje mostra só as da semana.

## Tipos

| Tipo | Exemplo |
|---|---|
| **Prazo de matéria** | terminar Matemática até 13 jul (ou até um evento) |
| **Quantidade por período** | 30 questões por dia |
| **Nota-alvo de simulado** | 130 acertos no próximo ENEM |
| **Hábito** | cálculo mental todo dia |

Cada meta tem tipo, nome (até 40 caracteres), alvo, período e, se for o caso, matéria.

## Estados

```mermaid
flowchart LR
    MOT[Previsão do motor<br/>para a matéria ou período] --> C{Comparada<br/>com o alvo}
    C -->|termina antes, com<br/>1 semana ou mais de sobra| V[Cabe · verde]
    C -->|termina antes, com<br/>menos de 1 semana| A[Apertada · amarela]
    C -->|passa do alvo| R[Estoura · vermelha]
    R --> S[Ver saídas]
    S --> S1[Estender a projeção]
    S --> S2[Mais blocos para a matéria<br/>mostrando quem perde]
    S --> S3[Aceitar com aviso]
```

## Regras

- **Estourar avisa, não bloqueia.** O aviso aparece antes de criar a meta, e a meta pode ser criada mesmo assim.
- O atraso fica escrito no card ("previsão 11 ago · 4 semanas depois"); a barra de viabilidade nunca passa do trilho.
- As barras de progresso têm um traço de **esperado até hoje**.
- A lateral resume a viabilidade ("3 de 6 metas cabem").
- Metas mudam por fase, como o resto (ver [Plano, fases e eventos](plano-fases-eventos.md)).

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Plano, fases e eventos](plano-fases-eventos.md)
