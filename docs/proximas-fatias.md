---
title: Próximas fatias
date: 2026-12-24
tags: [planos, caminho]
---

# Próximas fatias

O que já foi entregue, o que falta e em que ordem. Cada fatia vai de ponta a ponta (tela, ponte, núcleo, banco) e tem um [plano](planos/INDEX.md) próprio. A ordem do que falta é a prevista hoje; o dono confirma ao abrir cada plano.

```mermaid
flowchart LR
    subgraph PRONTO[Pronto]
        F1[Assistente inicial<br/>e o Hoje] --> F2[O dia se<br/>reorganiza] --> F3[Semana] --> F4A[Configuração A<br/>filas e Histórico]
    end
    F4A --> W{{Teste no Windows<br/>e na máquina da cliente}}
    W --> F4B[Configuração B<br/>rotina]
    F4B --> F4C[Configuração C<br/>extras]
    F4C --> F5[Pendências<br/>e sino] --> F6[Revisão e<br/>assunto adiado] --> F7[Metas]
    F7 --> F8[Simulados e<br/>cronômetro] --> F9[Desempenho] --> F10[IA completa]
```

| Fatia | O que a pessoa passa a fazer | Regras |
|---|---|---|
| **Configuração B: rotina** | mudar perfil, datas e fases do plano, blocos, dias, grade e matérias depois do Começar | [Plano e fases](sistema/plano-fases-eventos.md), [Edição em níveis](sistema/edicao-em-niveis.md) |
| **Configuração C: extras** | criar eventos, importar planilha e PDF, duplicar e arquivar planos, ajuda; material, link, anexo e prazo do assunto | [Plano e eventos](sistema/plano-fases-eventos.md), [Diagnóstico](sistema/diagnostico.md) |
| **Pendências e sino** | criar lembretes que insistem até serem feitos; a mensagem de aniversário | [Pendências](sistema/pendencias-notificacoes.md) |
| **Revisão** | receber sugestões do que revisar; tratar o assunto adiado 3 vezes | [Revisão](sistema/revisao.md) |
| **Metas** | ver se o que quer cabe no plano | [Metas](sistema/metas.md) |
| **Simulados** | registrar provas e listas, com cronômetro | [Simulados](sistema/simulados-e-provas.md) |
| **Desempenho** | ver a evolução em gráficos e gerar o relatório | [Mapa das telas](design/mapa-telas.md) |
| **IA completa** | ligar a IA pelo assistente e montar o plano com um [preset](presets/INDEX.md) | [Assistente de IA](specs/2026-12-14-assistente-ia-design.md) |

## Antes de o instalador ir para a cliente

- [ ] Testar no Windows o que entrou desde a fatia 3 (Semana, filas e Histórico), por cima da versão que ela tem.
- [ ] Trocar o app e o `bosco-mcp.exe` juntos: o banco está na versão 6.
- [ ] Soma de memória de todos os processos abaixo de 250 MB.

Exportar o plano num arquivo de cópia ([ADR-003](stack/adr/ADR-003-dados-sqlite-oplog.md)) está decidido, mas ainda não foi construído nem tem fatia.

Related: [Índice](INDEX.md) · [Planos](planos/INDEX.md) · [Sistema](sistema/INDEX.md)
