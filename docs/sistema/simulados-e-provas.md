---
title: Simulados
date: 2026-12-13
tags: [sistema, simulados]
---

# Simulados

> [!NOTE]
> **Situação em 2026-12-24:** **planejado.** Hoje só existem o dia de simulado, o bloco Simulado na Semana e a fase Só simulados, que ficam sem assunto novo.

## Categoria

A pessoa cria as categorias (ENEM, "ENCCEJA · Fatec · UERJ", Treinamento…) e define em cada uma:

| Campo | Opções |
|---|---|
| **Nível** | Básico, Intermediário, Avançado. Cada simulado herda e pode ter o seu |
| **Partes da prova** | nome, cor e número de questões de cada parte; ou nenhuma parte |
| **Nota** | acertos (de N), nota com **escala livre** (0–10, 0–1000, 60–180…) ou feito/não feito |
| **Dias de prova** | um ou mais |
| **Meta de tempo** | ex.: 5h30, ou 40 min por lista |

A tabela e o gráfico montam as colunas a partir das partes da categoria aberta. Numa categoria com provas diferentes, cada linha mostra as partes e a nota na escala daquela prova.

## Comparação

- Os gráficos só comparam provas do **mesmo nível** e da mesma categoria.
- O nível **não ajusta a nota**: não existe conversão honesta entre provas diferentes.
- Evolução por parte é uma linha por parte (nada de pizza ou radar).

## Registro e cronômetro

- Registrar pede só prova, acertos e tempo.
- **Tela cheia** (pedido da cliente, 2026-12-14): um botão no cronômetro abre o tempo em tela cheia, só com a prova, o tempo, a barra da meta e os controles (pausar, parar, registrar acertos). Esc ou "Sair da tela cheia" voltam; o tempo continua contando.
- O **cronômetro** serve a qualquer simulado ou lista e grava o tempo sozinho, comparando com a meta de tempo da categoria.
- Os acertos e erros **por assunto** alimentam o painel de acerto e as [sugestões de revisão](revisao.md).

## Diagnóstico das listas cronometradas

```mermaid
flowchart TD
    L[Lista registrada] --> A{Acerto}
    A -->|≥ 75%| T{Tempo}
    T -->|até a meta| V[Dentro do tempo · verde]
    T -->|acima da meta| Y[Acertou, passou do tempo · amarelo]
    A -->|< 60% em menos<br/>de 25 min| R[Rápida, abaixo de 60% · vermelho]
```

Os limites são configuráveis.

## Dia de simulado

Marcar um dia como **simulado** tira os assuntos daquele dia (eles voltam às filas) e reserva o dia para a prova.

Related: [Sistema](INDEX.md) · [Revisão](revisao.md) · [Motor](motor.md)
