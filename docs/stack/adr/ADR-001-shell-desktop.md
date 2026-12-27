---
title: "ADR-001: shell do app de computador"
date: 2026-12-14
tags: [adr, stack]
status: aceita
---

# ADR-001: shell do app de computador

**Status:** Aceita em 2026-12-14 pelo dono. Confirmada em 2026-12-18 pelo spike 5 (instalação e memória: 138 MB, meta < 250 MB).

## Contexto
O Bosco é só para computador, local e sem conta, de 720p a 4K, com interface Mantine (React) já decidida. A identidade depende de render previsível (contornos grossos, sombras sólidas, foco tracejado).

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
- Contingência: Tauri com o núcleo em TS num processo auxiliar troca só o núcleo, não o shell.

## Resultado dos spikes
- **Spike 4 (2026-12-15):** a tela Hoje fica fiel no Chromium (1,55% de diferença no Linux; abaixo de 2% no Windows, no CI).
- **Spike 5 (2026-12-18):** o instalador sem assinatura instalou, abriu, gravou e reabriu no Windows do dono e no da cliente. Não pediu WebView2 (o Windows 11 já traz). O aviso do Windows não apareceu (o arquivo não veio pelo navegador); o dono decidiu não testar por esse caminho.
- **Memória (2026-12-18, Windows 11 da cliente, 4 GB):** com o plano ENEM Medicina carregado, o conector ligado e ~10 min de uso, os 8 processos (app, WebView2 e `bosco-mcp`) somam **138 MB** de memória privada, a medida da coluna Memória do Gerenciador de Tarefas. Meta < 250 MB: passou. O conjunto de trabalho inteiro deu 442 MB, porque conta uma vez por processo as bibliotecas que a WebView2 compartilha.
- **Memória (2026-12-27, Windows 11, 15,4 GB):** pela mesma medida, 201 MB com 2 minutos e **256 MB** com 37, depois de passar por todas as telas. Passou 6 MB da meta, e o dono aceitou. Quase tudo é da WebView2: o app usa 5 MB. No Chromium do Linux, 30 voltas pelas telas não deixaram elementos para trás, então as telas não acumulam. Falta repetir num computador de 4 GB ([teste](../../auditorias/2026-12-27-teste-no-windows.md)).

Related: [ADRs](INDEX.md) · [Arquitetura](../../arquitetura.md)
