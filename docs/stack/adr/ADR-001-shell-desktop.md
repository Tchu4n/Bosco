---
title: "ADR-001: shell do app de computador"
date: 2026-12-14
tags: [adr, stack]
status: aceita
---

# ADR-001: shell do app de computador

**Status:** Aceita em 2026-12-14 pelo dono (depende dos spikes).

## Contexto
O Bosco é só para computador, local e sem conta, de 720p a 4K, com interface Mantine (React) já decidida. A identidade depende de render previsível (contornos grossos, sombras sólidas, foco tracejado). Detalhes no [brainstorm](../BRAINSTORM.md).

## Opções
- **Electron:** Chromium embutido e Node no processo principal.
- **Tauri 2:** webview do sistema e backend em Rust.
- **Servidor local + navegador:** executável único que abre o navegador.

## Decisão (proposta, revisada em 2026-12-14)
**Tauri 2.** A primeira proposta era Electron. Mudou quando o dono informou o computador da cliente (Ryzen 3, 4 GB, Windows): no Windows, o Tauri usa a WebView2 que já vem no sistema, em vez de carregar um Chromium próprio. Os comandos Tauri são só ponte para o núcleo (ADR-002). Nenhuma regra fica na interface.

## Consequências
- Mais leve na máquina da cliente; o consumo real é medido no spike 5.
- Quem programa no Linux vê a WebKitGTK; a cliente vê a WebView2. A identidade é conferida numa máquina virtual Windows (spike 4).
- Instalador sem assinatura: o Windows mostra um aviso na primeira instalação (aceito pelo dono).
- Contingência: S4 (Tauri com o núcleo em TS num processo auxiliar) troca só o núcleo, não o shell.

Related: [ADRs](INDEX.md) · [Brainstorm](../BRAINSTORM.md)
