---
title: Orquestração com o Antigravity
date: 2026-12-24
tags: [decisao, workflow, ia, claude-code]
---

# Orquestração com o Antigravity

O Bosco só anda enquanto o Claude Code tem cota. O Antigravity (`agy`) tem cotas próprias, então a leitura pesada e a revisão passam a ir para ele primeiro.

```mermaid
flowchart TD
    D[Dono] --> C[Claude Code<br/>decide, escreve e confere]
    C -->|nota e tabela| Q{De quem é a tarefa?}
    Q -->|pequena, ou escrever código| C2[Claude Code<br/>ou agentes dele]
    Q -->|leitura, desenho, revisão| P[agy-ponte.sh<br/>lê a cota]
    P -->|sem cota| C2
    P -->|com cota| X[Caixa só de leitura<br/>com uma cópia do projeto]
    X --> A[Antigravity]
    A -->|tarefa grande| E[agentes do Antigravity<br/>mesmas regras e tabela]
    A --> C
```

**Decisões do dono**
- **O Antigravity vem primeiro, mas só quando o Claude Code chama.** Nada automático o aciona.
- **Ele pode usar os próprios agentes, por ordem do Claude Code,** e divide o trabalho com as mesmas regras.
- **Script próprio, sem MCP nem plugin de terceiros.** Os que existem chamam o mesmo `agy` e gastam a mesma cota; os que foram lidos aprovam as permissões dele ou não o isolam no Linux. Vale também para o CLI Agent Orchestrator, da AWS Labs.
- **Três ideias vieram do [polyagent](https://github.com/ohmgh/polyagent):** a tabela de modelos em arquivo, a nota de 1 a 10 e o aviso antes de delegar.
- **Começa por leitura e revisão.** Escrever código só depois de uma tarefa piloto.

**Decisões técnicas**
- **Caixa com `bwrap`,** porque o modo "plan" e o `--sandbox` do `agy` 1.6.4 deixaram gravar em teste. Dentro há uma cópia do que o git conhece; bancos, `.env` e o resto do disco ficam de fora. Do D-Bus, só o chaveiro, onde está o login.
- **Quem revisa é Gemini,** porque quem escreve é Claude. Sem cota do Gemini, a revisão volta para um agente novo do Claude Code.
- **O chefe de uma equipe é Gemini:** só ele escolhe o modelo de cada agente. A equipe só sai com 30% de cota ou mais, porque na primeira prova cinco pedidos gastaram quase metade da cota de 5 horas.
- **O pedido vai para o Google,** que pode usá-lo para melhorar os produtos conforme a configuração da conta. O código já é público; dados da cliente nunca entram.
- **Os [termos do Antigravity](https://antigravity.google/terms)** permitem chamar o `agy` como ferramenta de outro programa. Usar o login dele fora do `agy` é proibido, e a ponte não faz isso.

Como usar: a skill `orquestracao-antigravity`, em `.claude/skills/`. Os testes: `.claude/scripts/testar-agy-ponte.sh`.

Related: [Workflow](../workflow.md) · [Kit do Claude Code](../planos/2026-12-14-kit-claude-code.md) · [Decisões](INDEX.md)
