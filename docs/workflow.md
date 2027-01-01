---
title: Workflow do projeto
date: 2026-12-14
tags: [workflow, processo]
---

# Workflow do projeto

Como o Bosco é desenvolvido: o design está fechado, a [stack](decisoes/2026-12-14-stack.md) está decidida e o app cresce em fatias. O que já foi entregue e o que vem depois está em [Próximas fatias](proximas-fatias.md). Quem programa é o Claude Code; o dono decide, testa e aprova. O dono não audita código, então **a máquina audita**: portões automáticos e um revisor independente.

## Onde fica cada coisa

| Pasta | O que tem | Quem mexe |
|---|---|---|
| `~/Documents/Projetos/Bosco` (repositório [Tchu4n/Bosco](https://github.com/Tchu4n/Bosco)) | código (`crates/`, `app/`), CI e este vault em `docs/` | Claude Code; o dono faz commit e merge |
| `docs/` (vault Obsidian) | a memória do projeto e o guia de quem programa: arquitetura, regras, decisões, stack, planos e o design que o código usa | atualizado no mesmo pull request da mudança |
| `~/Documents/Figma/Bosco` | arquivo do FigCraft, gerador, conferência, fontes da cliente, histórico | trabalho de design |
| `~/Documents/ArtCraft/Agents/FigCraft/` | cópia de trabalho do `.figcraft` | FigCraft |

## O ciclo de cada mudança

```mermaid
flowchart TD
    A[1. Regra ou decisão<br/>em docs/sistema ou docs/decisoes] --> B[2. Plano curto em docs/planos<br/>tarefas, testes e critérios]
    B --> C[3. Branch do plano]
    C --> E[4. Claude Code faz uma tarefa:<br/>teste primeiro, depois o código]
    E --> G{5. Portões verdes?<br/>fmt, clippy, testes, tsc, eslint}
    G -->|não| E
    G -->|sim| H[6. Revisor independente<br/>lê a tarefa contra o plano]
    H -->|achou problema| E
    H -->|ok| I{Mais tarefas?}
    I -->|sim| E
    I -->|não| J[7. Pull request: CI no Windows e no Linux]
    J --> K[8. Dono testa o app e aprova]
    K --> L[9. Dono faz o merge]
    L --> M[10. Instalador do CI vai para a cliente<br/>ao fim de cada fatia]
```

1. **Regra primeiro.** Nenhum comportamento novo nasce no código: ele nasce em [sistema/](sistema/INDEX.md) ou numa decisão datada. Se o código revelar uma regra ambígua, a tarefa para e a pergunta vai ao dono.
2. **Plano curto** com tarefas pequenas, testes definidos e critério de pronto (skill `superpowers:writing-plans`).
3. **Uma branch por plano**, criada pelo dono ou com o ok dele.
4. **Teste antes do código** (skill `superpowers:test-driven-development`). Toda regra do núcleo vem com teste.
5. **Portões automáticos**, num só comando: `scripts/portoes.sh` (fmt, clippy estrito, testes com propriedades, `cargo deny`, tsc, eslint, vitest, cor fora do tema). Pronto = código 0. Um hook do Claude Code impede que ele encerre com portão vermelho, e o CI roda o mesmo comando no Windows e no Linux ([kit do Claude Code](planos/2026-12-14-kit-claude-code.md)).
6. **Revisor independente** (skill `superpowers:subagent-driven-development`). Um agente novo revisa cada tarefa contra o plano antes da próxima, com os prompts do [kit](planos/2026-12-14-kit-claude-code.md). É a auditoria que o dono não faz. O revisor é do Antigravity enquanto houver cota, para ser de outra família de modelo ([decisão](decisoes/2026-12-24-orquestracao-multiagente-antigravity.md)).
7. **Pull request** com o CI rodando no **Windows** (a máquina da cliente) e no Linux.
8. **O dono testa** o app de verdade e decide.
9. **O dono faz commit, merge e branch.** O Claude Code não faz.
10. **A cliente recebe o instalador** do CI ao fim de cada fatia. O que ela disser vira regra ou ajuste de tela, e o ciclo recomeça.

## Mudança de design

```mermaid
flowchart LR
    F[FigCraft<br/>gerador em Figma/Bosco/gerador] --> T[gen_tokens.py grava<br/>docs/design/tokens.*]
    F --> X[exportar telas para<br/>docs/design/telas/]
    T --> A[app regenera o tema<br/>scripts/gerar-tema]
    X --> V[teste visual compara<br/>a tela com a imagem]
```

- Cor e medida só mudam no gerador. Nada de hex no código do app.
- Depois de mudar uma tela, ela é exportada de novo, e o [mapa das telas](design/mapa-telas.md) e o [handoff](design/HANDOFF.md) são atualizados.

## O vault

Serve a dois leitores: quem continua o projeto e precisa da memória dele, e o programador que nunca o viu e precisa entendê-lo só lendo.

- Só fica o que vale hoje. O que for superado é apagado (o git guarda o histórico) ou, se for do design, vai para `~/Documents/Figma/Bosco/historico/`. Os links são corrigidos (skill `obsidian-notes`).
- **Um plano só termina com o vault em dia:** a [Arquitetura](arquitetura.md), a situação de cada regra em [Sistema](sistema/INDEX.md#o-que-já-existe) e as [Próximas fatias](proximas-fatias.md).
- **Quem muda uma regra em `sistema/` confere a dica que fala dela** em `app/src/dicas/textos.ts`: o texto é afirmação, e nenhum teste sabe se ele ainda é verdade.
- Os planos concluídos ficam como registro do que foi feito; a regra que vale está em `sistema/`.
- Uma nota por decisão nova em [decisoes/](decisoes/INDEX.md). Regra que muda é editada em `sistema/`, e a decisão diz o porquê.
- Lint do vault antes de cada pull request.

## Skills por etapa

| Etapa | Skills |
|---|---|
| Regra ou funcionalidade nova | `superpowers:brainstorming` |
| Plano | `superpowers:writing-plans` |
| Execução | `superpowers:subagent-driven-development`, `superpowers:test-driven-development`, `rust-cli-skills:*` (Rust), `tanstack-*` (se usar tabelas) |
| Delegar a agentes, em qualquer etapa | `orquestracao-antigravity` (do projeto, em `.claude/skills/`) |
| Bug | `superpowers:systematic-debugging` |
| Revisão final de cada plano | `ponytail:ponytail-review`, `security-review`, `superpowers:verification-before-completion` |
| Interface | `emil:animate`, `emil:animation-performance`, MCP `mantine` |
| IA (MCP) | `claude-api` |
| Vault | `obsidian-notes` |

Related: [Índice](INDEX.md) · [Arquitetura](arquitetura.md) · [Como rodar](como-rodar.md) · [Próximas fatias](proximas-fatias.md)
