---
title: "ADR-002: núcleo em Rust (crate única)"
date: 2026-12-14
tags: [adr, stack, motor]
status: aceita
---

# ADR-002: núcleo em Rust (crate única)

**Status:** Aceita em 2026-12-14 pelo dono. **Confirmada** pelos spikes 1 e 1b.

## Contexto
O motor de reorganização e a camada única de operações precisam rodar para a interface (previsão antes de salvar) e para a IA (MCP, outro processo). Ver [motor](../../sistema/motor.md) e [operações](../../sistema/operacoes-desfazer-ia.md).

## Opções
- Núcleo em **TypeScript puro**, sem depender do shell nem do banco, usado pelo app e pelo MCP.
- Núcleo em **Rust**, usado pelo backend do Tauri e por um binário MCP.
- Núcleo dentro da interface (webview): descartado, porque o MCP não teria como rodá-lo sem duplicar.

## Decisão (proposta, revisada em 2026-12-14)
**Crate Rust `bosco-nucleo`**: modelo, motor (encaixe e previsão) e operações (com inversa e lote), atrás de uma interface de repositório. As funções do motor são puras: recebem o estado e devolvem o novo estado e a previsão. A primeira proposta era um pacote TypeScript; mudou porque o dono não tem como auditar o código, e em Rust o compilador e o `clippy` (modo estrito, avisos viram erro) recusam boa parte dos erros antes de rodar [Inferência].

## Consequências
- Um só motor, usado pelos comandos do Tauri e pelo binário MCP (ADR-004). A interface em TS só desenha e chama comandos, então não há lógica duplicada.
- Testes com `cargo test`, com casos tirados das regras; o CI recusa código com aviso do `clippy`.
- Contingência: se o spike 1b mostrar o Claude Code pior em Rust que em TS, o núcleo vira pacote TS num processo auxiliar (S4 do brainstorm).
- Depende dos spikes 1 e 1b.

## Resultado dos spikes
- **Spike 1 (2026-12-14):** 0,14 ms por encaixe completo do plano ENEM Medicina (meta < 50 ms); as regras do motor passam em testes de regra e de propriedade.
- **Spike 1b (2026-12-14):** empate entre Rust e TypeScript em erros e em repetição (mediana de 3 sessões cada), o que confirma pelo critério. O Rust saiu com o dobro de linhas, e os testes foram fáceis demais para separar as linguagens.

Related: [ADRs](INDEX.md) · [Brainstorm](../BRAINSTORM.md)
