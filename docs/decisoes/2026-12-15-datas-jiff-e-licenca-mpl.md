---
title: Datas com jiff e licença MPL só em 5 pacotes do Tauri
date: 2026-12-15
tags: [decisao, stack, dependencias]
---

# Datas com jiff e licença MPL só em 5 pacotes do Tauri

Decisões do dono durante o Plano 1, quando o portão `cargo deny` reprovou duas coisas.

- **2026-12-14: `jiff` no lugar de `chrono`.** O `chrono` foi declarado sem manutenção (aviso RUSTSEC-2026-0543, sem versão corrigida). Dentro do Rust as datas passam a ser `jiff::civil::Date` (regra 4 do `CLAUDE.md`). A troca foi feita no começo, quando custava pouco.
- **2026-12-15: MPL-2.0 aceita só em `cssparser`, `cssparser-macros`, `dtoa-short`, `selectors` e `option-ext`.** O Tauri traz esses 5 pacotes. A MPL vale por arquivo: obriga a publicar só mudanças feitas nos arquivos deles, não o código do Bosco. A exceção está no `deny.toml`, com o motivo; qualquer outro pacote com MPL continua barrado.

Related: [Stack](2026-12-14-stack.md) · [Spikes](../stack/spikes.md) · [Plano 1](../planos/2026-12-14-fundacao-e-spikes.md)
