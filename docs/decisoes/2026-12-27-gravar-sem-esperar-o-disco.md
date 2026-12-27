---
title: O Bosco grava sem esperar o disco confirmar cada mudança
date: 2026-12-27
tags: [decisao, dados, sqlite, ia]
---

# O Bosco grava sem esperar o disco confirmar cada mudança

Decisão do dono em 2026-12-27, depois de o CI do Windows falhar com "database is locked".

**A regra:** toda conexão aberta por `Banco::abrir`, do app e do `bosco-mcp`, usa `PRAGMA synchronous = NORMAL`. Antes era `FULL`, o padrão do SQLite.

## O problema

Com `FULL`, cada mudança espera o disco confirmar que gravou. Quando o disco engasga, o programa que grava segura o banco, e o outro espera até 5 segundos (`busy_timeout`) e recebe o erro. Para quem usa, a mudança que recebeu o erro não é salva. Só acontece com o app e a IA gravando juntos num disco lento.

## O que muda para quem usa

- **Numa queda de energia ou desligamento repentino,** as últimas mudanças podem se perder. O banco não se corrompe: volta a um ponto anterior e inteiro.
- **Fechar o app, ou ele travar, não perde nada.** O que já foi gravado está com o sistema operacional.
- **Desfazer e Histórico** não mudam: o lote continua entrando inteiro ou não entrando.

## A prova

- **CI do Windows:** 3 rodadas com o erro em cerca de 57. Na de 27/12, todos os testes de gravação esperaram de 3 a 5 s ao mesmo tempo, e o mesmo commit passou na outra rodada.
- **Disco lento simulado no Linux,** com os testes de `tests/concorrencia.rs` sem mudança (25 ms por confirmação e travadas de 2,5 a 3 s): com `FULL`, 3 de 7 rodadas deram o erro; com `NORMAL`, 0 de 13.

## O que ela não resolve

Uma travada do disco de mais de 5 segundos seguidos ainda pode dar o erro.

A alternativa era só aliviar os testes. Foi recusada: o erro continuaria possível no app.

Related: [ADR-003](../stack/adr/ADR-003-dados-sqlite-oplog.md) · [ADR-004](../stack/adr/ADR-004-mcp-local.md) · [Spikes](../stack/spikes.md) · [Arquitetura](../arquitetura.md)
