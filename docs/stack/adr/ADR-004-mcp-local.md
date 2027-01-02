---
title: "ADR-004: servidor MCP local"
date: 2026-12-14
tags: [adr, stack, ia, mcp]
status: aceita
---

# ADR-004: servidor MCP local

**Status:** Aceita em 2026-12-14 pelo dono. **Confirmada** pelo spike 3: testes automáticos e teste manual com duas IAs (2026-12-18).

## Contexto
A IA da pessoa (Antigravity ou Claude, em app ou terminal) liga ao Bosco por conector MCP local ([spec da IA](../../specs/2026-12-14-assistente-ia-design.md)). A IA abre o conector como outro processo, que pode rodar com o app aberto ou fechado.

## Opções
- **Processo MCP sempre falando com o app** (socket local); exige o app aberto.
- **Processo MCP abrindo o SQLite direto**, e o app percebendo a mudança.
- **Híbrido:** fala com o app quando ele está aberto e abre o banco direto quando está fechado.

## Decisão (revisada em 2026-12-14)
**Abertura direta do banco**, sem canal com o app aberto. O `bosco-mcp` abre o mesmo SQLite (WAL, escritas `IMMEDIATE`, espera de até 5 s, olhando a cada 5 ms [desde 2027-01-01](../../decisoes/2027-01-01-espera-do-banco.md); desde 2026-12-27, `synchronous = NORMAL`), e a interface percebe a escrita de fora pelo `PRAGMA data_version` a cada 500 ms. Motivo da revisão: o caminho "falar com o app aberto" exigia um canal a mais que nenhuma regra pede, e o Plano 1 já testava só a abertura direta. A primeira versão desta decisão era **híbrida**.

Um binário `bosco-mcp` em Rust usando o rmcp, o SDK Rust oficial (stdio). As ferramentas MCP são uma camada fina sobre as operações da crate do núcleo (ADR-002), e cada pedido da IA vira um lote. Para o Claude no app, o conector é empacotado como extensão `.mcpb` (o suporte a binário nativo no `.mcpb` precisa ser confirmado [Hipótese]). Revisado em 2026-12-14 junto com o ADR-002; a primeira proposta usava o SDK TypeScript.

## Consequências
- A IA nunca escreve fora das operações, então tudo pode ser desfeito.
- A tela mostra a mudança da IA em até 500 ms, pelo `data_version` (aceite do spike 3: < 1 s).
- A documentação de como a IA usa o Bosco ainda não foi escrita ([decisão do dono](../../decisoes/2026-12-14-eventos-reta-final-tempo-livre.md)).

## Resultado dos spikes
- **Spike 3 (2026-12-15):** dois processos de verdade gravando no mesmo banco, sem `database is locked` e sem escrita perdida, no Linux e no Windows (CI). O `bosco-mcp` cria 10 assuntos e a tela os vê pelo `data_version`.
- **Limite conhecido:** um processo que segure o banco por mais de 5 s seguidos faz o outro desistir. No Windows cada gravação leva cerca de 20 ms (10 vezes o Linux); com rajadas realistas, a maior espera foi 0,32 s. O `bosco-mcp` grava um pedido de cada vez e recebe listas numa chamada só (decisão do dono, 2026-12-15).
- **Teste manual (2026-12-18, Linux):** pelo Claude Code, a tela mostrou os 10 assuntos 0,36 s depois da gravação, e o Desfazer do app os tirou.
- **Teste manual (2026-12-18, Windows da cliente):** o agente do Antigravity (o mesmo motor do agy, que não está instalado lá) ligou o `bosco-mcp` pela configuração de MCP dele, criou Teste 1 a Teste 10 em Física numa chamada só, listou e desfez. O dono viu a tela do Bosco mudar rápido, sem cronômetro, a cada passo. Cada chamada ao conector levou 8 a 21 ms, e abrir o conector levou 1,1 s.

Related: [ADRs](INDEX.md) · [Arquitetura](../../arquitetura.md)
