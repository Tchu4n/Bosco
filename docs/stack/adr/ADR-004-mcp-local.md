---
title: "ADR-004: servidor MCP local"
date: 2026-12-14
tags: [adr, stack, ia, mcp]
status: aceita
---

# ADR-004: servidor MCP local

**Status:** Aceita em 2026-12-14 pelo dono (depende dos spikes).

## Contexto
A IA da pessoa (Antigravity ou Claude, em app ou terminal) liga ao Bosco por conector MCP local ([spec da IA](../../specs/2026-12-14-assistente-ia-design.md)). A IA abre o conector como outro processo, que pode rodar com o app aberto ou fechado.

## Opções
- **Processo MCP sempre falando com o app** (socket local); exige o app aberto.
- **Processo MCP abrindo o SQLite direto**, e o app percebendo a mudança.
- **Híbrido:** fala com o app quando ele está aberto e abre o banco direto quando está fechado.

## Decisão (revisada em 2026-12-14, pedido R-1 da [auditoria](../../planos/2026-12-14-auditoria-workflow-e-caminho.md))
**Abertura direta do banco**, sem canal com o app aberto. O `bosco-mcp` abre o mesmo SQLite (WAL, escritas `IMMEDIATE`, `busy_timeout` de 5 s), e a interface percebe a escrita de fora pelo `PRAGMA data_version` a cada 500 ms. Motivo da revisão: o caminho "falar com o app aberto" exigia um canal a mais que nenhuma regra pede, e o Plano 1 já testava só a abertura direta. A primeira versão desta decisão era **híbrida**.

Um binário `bosco-mcp` em Rust usando o rmcp, o SDK Rust oficial (stdio). As ferramentas MCP são uma camada fina sobre as operações da crate do núcleo (ADR-002), e cada pedido da IA vira um lote. Para o Claude no app, o conector é empacotado como extensão `.mcpb` (o suporte a binário nativo no `.mcpb` precisa ser confirmado [Hipótese]). Revisado em 2026-12-14 junto com o ADR-002; a primeira proposta usava o SDK TypeScript.

## Consequências
- A IA nunca escreve fora das operações, então tudo pode ser desfeito.
- A tela mostra a mudança da IA em até 500 ms, pelo `data_version` (aceite do spike 3: < 1 s).
- A documentação de como a IA usa o Bosco fica para depois do código ([decisão do dono](../../decisoes/2026-12-14-eventos-reta-final-tempo-livre.md)).

Related: [ADRs](INDEX.md) · [Brainstorm](../BRAINSTORM.md)
