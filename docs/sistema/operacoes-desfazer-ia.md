---
title: Operações, desfazer e IA
date: 2026-12-13
tags: [sistema, desfazer, ia, mcp]
---

# Operações, desfazer e IA

Toda mudança no plano, venha da tela ou da IA, passa por uma **camada única de operações**. Cada operação vai para o **Histórico** e pode ser desfeita.

```mermaid
sequenceDiagram
    actor P as Pessoa
    participant UI as Telas
    participant IA as IA da pessoa (MCP)
    participant OP as Operações
    participant H as Histórico
    participant M as Motor
    P->>UI: marca simulado no sábado
    UI->>OP: operação
    IA->>OP: "importe o cronograma de Física"<br/>(lote de operações)
    OP->>M: aplica e reencaixa
    OP->>H: registra (um lote = um passo)
    P->>UI: Desfazer
    UI->>H: volta o último passo
    H->>M: desfaz a operação e o recálculo junto
```

## Regras

- **Desfazer universal:** de um check numa tarefa a uma importação inteira.
- A IA também pode desfazer: o último passo, seja dela ou da pessoa (decisão do dono em 2026-12-15).
- Um **lote** (importação, pedido à IA) é desfeito de uma vez, como um passo só.
- O recálculo do motor não é passo próprio: desfazer a causa desfaz o recálculo.
- Desfazer e refazer ficam no rodapé do menu lateral; o Histórico (Configuração) lista cada mudança com Desfazer na linha e quem fez (você ou a IA via MCP).
- Os toasts que confirmam uma mudança trazem **Desfazer** na hora.
- A **IA via MCP** é a IA da própria pessoa (Claude, Gemini): manipula os dados do app, nunca o código. Chat dentro do app fica para o futuro.
- Gerar relatório (Desempenho) produz um texto para levar a uma IA.
- **Ligar a IA:** a IA roda no computador da pessoa (Gemini pelo Antigravity, grátis, ou Claude a partir do Pro, em app ou terminal) e se liga ao Bosco por um conector local, sem conta nem servidor. O assistente que ensina a instalar e ligar está na [spec](../specs/2026-12-14-assistente-ia-design.md); depois, a ligação fica em Configuração → IA. Uma IA ligada por vez.

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Decisão: IA via MCP](../decisoes/2026-12-08-ia-via-mcp.md)
