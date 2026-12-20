---
title: "ADR-003: SQLite local com registro de operações"
date: 2026-12-14
tags: [adr, stack, dados]
status: aceita
---

# ADR-003: SQLite local com registro de operações

**Status:** Aceita em 2026-12-14 pelo dono. **Confirmada** pelo spike 2.

## Contexto
Desfazer universal, lote como um passo, recálculo fora do histórico, histórico que sobrevive a fechar o app ([operações](../../sistema/operacoes-desfazer-ia.md), decisão). O volume é pequeno (cerca de 640 itens de fila no preset ENEM Medicina).

## Opções
- **SQLite + op log:** cada operação é gravada com a sua inversa; o estado é atualizado na mesma transação.
- **Event sourcing puro:** o estado é recalculado a partir do log. É mais simples de desfazer e mais lento de ler.
- **Snapshots:** copiar o estado a cada passo. É simples, mas pesado e frágil com lotes.

## Decisão (proposta)
**SQLite** em modo WAL, com tabelas do modelo mais uma tabela `operacao`: id, lote, autor (você ou a IA via MCP), quando, dados da operação e da inversa. O desfazer aplica a inversa do lote inteiro numa transação. O acesso fica na crate do núcleo (rusqlite), então o mesmo código serve ao app e ao conector da IA.

## Consequências
- O histórico aparece em Configuração → Histórico sem trabalho extra.
- Backup é **exportar com `VACUUM INTO`**, que gera uma cópia consistente do banco aberto. Copiar o arquivo direto pode sair sem as mudanças que ainda estão no `-wal` (revisado em 2026-12-14, pedido R-2 da [auditoria](../../planos/2026-12-14-auditoria-workflow-e-caminho.md)).
- O esquema tem versão (`PRAGMA user_version`) e migrações aplicadas ao abrir, porque a cliente vai receber versões novas com dados reais (achado A-01).
- Depende do spike 2.

## Resultado dos spikes
- **Spike 2 (2026-12-15):** importar 44 assuntos, fechar, reabrir e desfazer volta ao estado idêntico; 1.000 lotes desfeitos voltam ao vazio; o teste de propriedade confere cada desfazer e refazer.
- **Atalho do spike:** o estado ia inteiro em JSON numa linha, gravado na mesma transação do lote.
- **Plano 2 (2026-12-18): tabelas entregues.** A migração 3 copia o JSON antigo para as tabelas do modelo e apaga a tabela `estado`, numa transação só. Cada lote regrava as tabelas do plano (atalho medido: 0,75 ms por lote com o ENEM Medicina em release; troca por escrita por operação só se passar de 50 ms).

Related: [ADRs](INDEX.md) · [Brainstorm](../BRAINSTORM.md)
