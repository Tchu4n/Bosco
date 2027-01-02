---
title: O Bosco olha se o banco está livre a cada 5 ms
date: 2027-01-01
tags: [decisao, dados, sqlite, ia]
---

# O Bosco olha se o banco está livre a cada 5 ms

Decisão do dono em 2027-01-01. Substitui a parte da decisão de 2026-12-15 que dizia "`busy_timeout` (5 s) não muda" ([Spikes](../stack/spikes.md)). O limite de 5 segundos e as transações `IMMEDIATE` continuam iguais.

**A regra:** quando o outro programa está gravando, toda conexão aberta por `Banco::abrir`, do app e do `bosco-mcp`, olha de novo a cada 5 ms, por até 5 segundos. Depois disso a mudança é recusada, e nada é salvo.

## O problema

A espera do próprio SQLite (`busy_timeout`) olha cada vez mais devagar, até parar em uma vez a cada 100 ms. Quem grava sem pausa solta o banco por 1 ou 2 ms entre uma gravação e outra. Com o computador cheio, quem esperava podia nunca olhar na hora certa e desistia aos 5 segundos.

Para quem usa: um clique, como o Desfazer, podia falhar enquanto a IA gravava muita coisa seguida.

## A prova

- **Lado a lado, com a mesma carga:** a suíte inteira do Histórico, com o teste `desfazer_com_a_ia_gravando`, falhou 2 de 2 vezes com a espera antiga e passou 2 de 2 com a nova. Em 2026-12-27, o mesmo resultado: 2 de 2 e 0 de 2 falhas.
- **Testes em `tests/concorrencia.rs`:** `percebe_logo_que_o_banco_soltou` (com a espera antiga, 81 a 94 ms até perceber; o teste exige menos de 40) e `desiste_depois_de_cinco_segundos`.

## O que ela não resolve

Um programa que segure o banco por mais de 5 segundos seguidos, sem soltar, ainda faz o outro desistir. Continua não havendo fila: com folgas muito curtas, entrar depende de olhar na hora certa, agora com perto de 20 vezes mais chances.

Related: [ADR-004](../stack/adr/ADR-004-mcp-local.md) · [Gravar sem esperar o disco](2026-12-27-gravar-sem-esperar-o-disco.md) · [Spikes](../stack/spikes.md) · [Arquitetura](../arquitetura.md)
