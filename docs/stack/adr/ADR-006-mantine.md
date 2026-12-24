---
title: "ADR-006: manter o Mantine"
date: 2026-12-14
tags: [adr, stack, design]
status: aceita
---

# ADR-006: manter o Mantine

**Status:** Aceita em 2026-12-14 pelo dono. **Confirmada** pelo spike 4.

## Contexto
O Mantine foi escolhido em 2026-12-08 ([decisão](../../decisoes/2026-12-08-mantine.md)), antes da fase de stack. As candidatas eram só Chakra UI e Mantine, as duas bibliotecas que tinham servidor MCP instalado; não houve análise de alternativas. O dono perguntou o porquê em 2026-12-14. A identidade é muito própria: contorno grosso, sombra sólida, pílulas e foco tracejado.

## Opções
- **Mantine:** componentes prontos com acessibilidade, teclado e foco (Modal, Popover, Select, datas, gráficos, notificações), estilizados pelo tema e por variáveis CSS.
- **Biblioteca "sem estilo"** (Radix, React Aria): só comportamento e acessibilidade; todo o visual é escrito do zero.
- **Tudo próprio:** sem biblioteca.

## Decisão (proposta)
**Manter o Mantine.** O critério do dono (código confiável e sem redundância, gerado pelo Claude Code) favorece usar componentes prontos e testados: menos código novo para escrever e verificar. O visual entra pelo tema gerado dos tokens (ADR-005) e por poucos componentes próprios (Bloco, Tarefa, Pílula de matéria, botão adesivo).

## Consequências
- Mantine 9 exige React 19 [Fato].
- Risco: brigar com o estilo padrão do Mantine para chegar no visual "fofo". O spike 4 mede isso: se a tela Hoje precisar de muitos ajustes forçados, a opção "sem estilo" volta à mesa.

## Resultado dos spikes
- **Spike 4 (2026-12-15):** 1 ajuste forçado (o `Button` desabilitado), longe do limite de 10; nenhum `!important` nem seletor interno do Mantine.

Related: [ADRs](INDEX.md) · [Arquitetura](../../arquitetura.md)
