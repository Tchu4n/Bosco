---
title: "ADR-005: tokens do FigCraft para o tema Mantine"
date: 2026-12-14
tags: [adr, stack, design]
status: aceita
---

# ADR-005: tokens do FigCraft para o tema Mantine

**Status:** Aceita em 2026-12-14 pelo dono (depende dos spikes).

## Contexto
A fonte única de cor é `~/Documents/Figma/Bosco/gerador/gen_tokens.py` (fora do repositório), que já gera `tokens.dtcg.json` e `tokens.css` ([DESIGN.md](../../design/DESIGN.md)). A [decisão Mantine](../../decisoes/2026-12-08-mantine.md) pede escalas de 10 tons, mas os tokens v2 são valores únicos.

## Opções
- **Gerar o tema Mantine a partir do DTCG:** variáveis CSS para tudo; as escalas de 10 tons só para as cores que o Mantine exige (`primaryColor`, cores de matéria), geradas da cor base.
- Escrever o tema à mão: diverge do FigCraft com o tempo.

## Decisão (proposta)
**Gerar.** Um script lê `tokens.dtcg.json` e escreve o tema (`createTheme`), as variáveis CSS e as escalas. Componentes próprios (Bloco, Tarefa, Pílula de matéria, botão adesivo) usam as variáveis, nunca hex. A cor da matéria é dado da pessoa: escala gerada em tempo de execução, com o texto escolhido automaticamente (AA).

## Consequências
- Mudar uma cor no gerador muda o app.
- O botão adesivo (sombra sólida, foco tracejado, animação de tecla) é componente próprio sobre o `Button` do Mantine.
- Depende do spike 4.

Related: [ADRs](INDEX.md) · [Brainstorm](../BRAINSTORM.md)
