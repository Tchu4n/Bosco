---
title: Edição em níveis
date: 2026-12-13
tags: [sistema, edicao, grade]
---

# Edição em níveis

Mudar o plano tem três portas, cada uma com um alcance.

| Onde | O que muda | Alcance |
|---|---|---|
| Configuração → Grade semanal | o que uma célula recebe (matéria, atividade fixa, revisão, simulado, livre) | toda semana |
| Calendário → Semana, trocar uma célula | a matéria de um bloco | a pessoa escolhe (abaixo) |
| Calendário → Semana, clique num dia | dia normal, simulado ou folga | só aquele dia |
| Calendário → Semana, arrastar um dia sobre outro | as matérias dos dois dias trocam de lugar | só aqueles dois dias |

## Trocar uma célula na Semana

```mermaid
flowchart TD
    C[Clique na célula] --> M[Menu: matérias, + matéria,<br/>atividade fixa, revisão,<br/>simulado, livre]
    M --> X[Célula alterada<br/>contorno grosso + lápis]
    X --> A[Aplicar a troca]
    A --> O{Alcance}
    O -->|padrão| S[Só esta semana]
    O --> D[Daqui pra frente]
    O --> F[Até o fim da fase atual]
    S --> EF[Cada opção mostra o efeito<br/>calculado antes de aplicar]
    D --> EF
    F --> EF
    EF --> V{Alguma matéria passa<br/>do próximo evento?}
    V -->|sim| VM[Efeito em vermelho;<br/>a opção continua disponível]
    V -->|não| OK[Efeito neutro]
    VM --> AP[Aplicar → motor reencaixa]
    OK --> AP
```

## Regras

- O padrão é **Só esta semana**, o menor alcance.
- Os dias que já passaram não mudam.
- Toda edição pode ser desfeita.
- "Até o fim da fase" respeita a fase: a fase seguinte continua com a grade dela.
- Uma mudança que vale para o resto do ano e muda a estrutura (grade nova a partir de uma data) é feita criando uma fase, não editando semana por semana.

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Plano, fases e eventos](plano-fases-eventos.md)
