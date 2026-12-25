---
title: "Decisão: personalização de temas (futuro) e design system por tokens"
date: 2026-12-08
tags: [decisao, design, futuro]
---

# Decisão: personalização de temas no futuro

**Status:** registrada em 2026-12-08, pelo dono do projeto. A ferramenta é para o futuro (G2), mas muda como o design system é feito **agora**.

## Decisão

As Configurações vão ter uma ferramenta para o usuário **criar e editar temas e cores**.

## Consequências no design system (já)

- Nenhum componente usa cor fixa: tudo aponta para **tokens semânticos** (`fundo/app`, `superficie`, `texto/primario`, `acao`, `agora`, `alerta`...), que por sua vez apontam para as escalas de 10 tons do Mantine.
- O "Caderno colorido" é o **tema padrão**. Um tema novo troca os valores dos tokens, nunca os componentes.
- No FigCraft os tokens são **variáveis com modos** (um modo por tema). No código, viram `createTheme` + CSS variables do Mantine.
- As cores de matéria já são dados do usuário; o editor de temas reaproveita o mesmo seletor e a regra de texto automático (AA).

Related: [Mantine](2026-12-08-mantine.md) · [ADR-005](../stack/adr/ADR-005-tokens-mantine.md)
