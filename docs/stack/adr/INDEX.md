---
title: ADRs da stack
date: 2026-12-14
tags: [adr, indice]
---

# ADRs da stack

Todas **aceitas** pelo dono em 2026-12-14. Cada uma depende dos spikes indicados nela: se um spike falhar, o ADR volta para revisão. Em 2026-12-18: 002, 003, 005 e 006 confirmadas; 004 confirmada nos testes automáticos (falta o teste manual com a IA); 001 confirmada (instalação e memória: 138 MB no Windows da cliente).

- [ADR-001: shell do app de computador](ADR-001-shell-desktop.md): Tauri 2 (revisado; era Electron)
- [ADR-002: núcleo em Rust](ADR-002-nucleo-rust.md): motor e operações numa crate só, para a tela e para a IA (revisado; era TS)
- [ADR-003: SQLite local com registro de operações](ADR-003-dados-sqlite-oplog.md): op log com inversa e lote, via rusqlite; esquema versionado; backup com `VACUUM INTO`
- [ADR-004: servidor MCP local](ADR-004-mcp-local.md): binário Rust com rmcp que abre o banco direto (revisado em 2026-12-14; era híbrido), camada fina sobre as operações
- [ADR-006: manter o Mantine](ADR-006-mantine.md): componentes prontos e testados, visual pelo tema
- [ADR-005: tokens do FigCraft para o tema Mantine](ADR-005-tokens-mantine.md): tema gerado do DTCG

Related: [Brainstorm](../BRAINSTORM.md) · [Stack](../INDEX.md)
