---
title: "Plano 9: auditoria do projeto, do início até aqui"
date: 2026-12-26
tags: [plano, auditoria, cliente, vault]
status: concluído em 2026-12-26
---

# Plano 9: auditoria do projeto, do início até aqui

**Meta:** responder com prova se o Bosco está no caminho certo, comparando o que a cliente disse, o que foi decidido, o que foi construído e o que está escrito. Pedido do dono em 2026-12-26, enquanto o teste no Windows espera.

**Só leitura.** Nada no código nem nas regras muda durante a auditoria. O que ela achar vira uma lista para o dono, e cada correção segue o [caminho normal](../workflow.md).

## As cinco perguntas

| | Pergunta | Compara | Resposta |
|---|---|---|---|
| **P1** | Estamos de acordo com a entrevista? | cada necessidade da cliente com a regra, a tela e o código | uma tabela, linha por linha |
| **P2** | As decisões do meio do caminho servem à cliente? | cada decisão com a necessidade que ela atende ou contraria | a lista das que ajudam, das neutras e das que desviam |
| **P3** | O que foi definido foi construído? | cada regra marcada "pronto" em [Sistema](../sistema/INDEX.md) com o código e o teste | feita, em parte, diferente ou sem teste |
| **P4** | O Obsidian está certo e em dia? | as notas com o código, os planos e o [Workflow](../workflow.md) | o que está errado, velho, faltando ou repetido |
| **P5** | Estamos no caminho do objetivo final? | a [ordem das fatias](../proximas-fatias.md) com o que a cliente pediu primeiro e quando ela começa a estudar | manter ou mudar a ordem, com o motivo |

```mermaid
flowchart LR
    E[Entrevista, áudio<br/>e planilha] --> N[Lista de necessidades<br/>sem dado pessoal]
    N --> P1 & P2 & P5
    D[Decisões e planos] --> P2
    R[Regras em sistema/] --> P1 & P3 & P4
    C[Código, testes e app] --> P1 & P3 & P4
    P1 & P2 & P3 & P4 & P5 --> V[Conferência<br/>de cada achado]
    V --> DB[Debate dos pontos<br/>em que há dúvida]
    DB --> REL[Relatório<br/>e decisões do dono]
```

## Regras da auditoria

- **Dados da cliente.** A entrevista, o áudio e a planilha ficam fora do repositório e nunca vão para o Antigravity (Google) nem para o GitHub. Só o Claude Code os lê. Dali sai a lista de necessidades, sem nome, saúde, família, escola, lugar ou contato. Só essa lista vai aos outros agentes, depois de conferida.
- **Achado sem prova não entra.** Cada um traz `arquivo:linha`, a decisão ou o número da necessidade. "Não achei" é resposta válida; "provavelmente" não é.
- **Quem confere não achou.** Um achado grave só entra no relatório depois que outro agente tenta derrubá-lo e que o orquestrador abre o arquivo.
- **Separar o que falta do que está errado.** O que está em [Próximas fatias](../proximas-fatias.md) é "planejado", e não defeito. Antes de chamar algo de defeito, procurar a regra e a decisão.
- **O que o dono decidiu não é reaberto pelos agentes.** Se uma decisão dele contraria uma necessidade, ela entra como pergunta, com os dois lados.
- **Prova de que os agentes leram direito:** o orquestrador guarda, fora do repositório, falhas que já conhece. A frente que não achar a sua é refeita com outro modelo.
- **Gravidade:** *grave* (a cliente perde dado, ou uma necessidade central fica sem resposta), *importante* (atrapalha o uso ou engana quem lê as notas), *menor*.

## Quem faz

O Antigravity vem primeiro para ler e debater, pela [ponte](../decisoes/2026-12-24-orquestracao-multiagente-antigravity.md): quem escreveu o código e as notas foi quase sempre Claude, e outra família de modelo erra em lugares diferentes. Quando a cota dele acaba, a frente passa para um agente do Claude Code. No máximo 4 agentes ao mesmo tempo.

| Frente | Nota | Antigravity | Reserva no Claude Code |
|---|---|---|---|
| Lista de necessidades (T1) | 9 | nunca | orquestrador e um Opus 5.6, em separado |
| P1 e P2, produto | 9 | `consultar desenho 9` | Opus 5.6 |
| P3, motor e dia | 9 | `consultar explorar 9` | Opus 5.6 |
| P3, edição, histórico e configuração | 9 | `consultar explorar 9` | Opus 5.6 |
| P4, notas contra o código | 9 | `auditar-vault 9` | Sonnet 5.6 |
| P4, leitor novo | 6 | não | Sonnet 5.6, só com `docs/` |
| Tentar derrubar os achados | 8 | o modelo que não os achou | Sonnet 5.6 |
| Debate | 10 | `conselho` (Gemini e Claude 5.5) | Opus 5.6 e Sonnet 5.6 |

O debate leva a maior parte da cota que sobrar, porque é onde outra opinião mais vale. Se a cota não der para as leituras e para o debate, as leituras passam primeiro para o Claude Code.

## Tarefas

### Tarefa 0: preparar

- [x] Diário em `.superpowers/sdd/2026-12-26-auditoria-do-projeto/`, com as falhas já conhecidas e o commit auditado.
- [x] Um modelo único de resposta para todas as frentes: `pergunta | item | situação | prova | gravidade | dúvida`.

### Tarefa 1: o que a cliente precisa

- [x] Ler a entrevista, o áudio e a planilha inteiros. Escrever a lista `N1, N2…`: a necessidade em uma frase, onde está na fonte, o peso que **ela** deu (pediu, reclamou, citou de passagem) e se é fato ou `[Inferência]`.
- [x] Um segundo agente faz a mesma lista sem ver a primeira. O que só uma tem é conferido na fonte.
- [x] Juntar os pedidos que ela fez depois, já anotados nas decisões e nos testes na máquina dela.
- [x] Comparar com os requisitos antigos (`historico/notas-aposentadas/01-requisitos.md`, fora do repositório): o que se perdeu no caminho entre eles e as regras de hoje.
- [x] Tirar os dados pessoais e conferir a lista por busca (nomes, lugares, números) antes de qualquer outro agente a receber.
- [x] Pronto: toda necessidade tem a fonte, e nenhuma linha identifica a cliente.

### Tarefa 2: as leituras, ao mesmo tempo

- [x] **P1:** cada `N` recebe uma situação: *atendida*, *em parte*, *planejada* (em qual fatia), *fora por decisão* (qual), *esquecida* ou *contrariada*.
- [x] **P2:** as notas de `decisoes/`, as decisões `D` dos Planos 2 a 8 e as que os diários registram como tomadas pelo Claude Code sem pergunta ao dono. Para cada uma: a quem serve, o que custou e se foi contada ao dono.
- [x] **P3:** cada regra das cinco notas com parte pronta (`motor`, `dia-e-tarefas`, `edicao-em-niveis`, `operacoes-desfazer-ia`, `plano-fases-eventos`), mais `assistente-inicial` e `diagnostico`: onde está no código e qual teste a prova. As regras da `CLAUDE.md` que os portões não checam entram aqui.
- [x] **P4, notas:** situação de cada regra, índices, diagramas, links, repetição, texto superado e caixas abertas em plano dado como concluído; se cada fatia passou pelos passos do [Workflow](../workflow.md).
- [x] **P4, leitor novo:** um agente que só pode abrir `docs/` responde a dez perguntas de um programador no primeiro dia (por exemplo: "onde mudo a regra do dia que não terminou?"). O orquestrador confere as respostas no código.
- [x] **P5:** a ordem das fatias contra o peso das necessidades e contra a data em que ela começa a estudar.
- [x] Pronto: todas as linhas preenchidas, e as falhas conhecidas de cada frente encontradas.

### Tarefa 3: o app na semana dela

- [x] Tirar da lista de 8 a 10 cenas reais, sem dado pessoal (perdeu a manhã, trocou o simulado de dia, atrasou uma matéria por duas semanas, quis ver se dá tempo).
- [x] Fazer cada uma no app compilado, no Linux, com dados separados. Anotar quantos cliques custou, se o resultado foi o esperado e onde a pessoa travaria.
- [x] Olhar as [anti-metas](../visao-geral.md#anti-metas-falharia-mesmo-funcionando): organizar no app dá mais trabalho que na planilha?
- [x] Pronto: cada cena com foto e resultado; as que dependem de fatia futura dizem qual.

### Tarefa 4: conferir

- [x] Juntar os achados e tirar os repetidos.
- [x] Os graves e importantes vão a um agente que tenta derrubá-los. O orquestrador abre o arquivo de cada um que sobrar.
- [x] Pronto: cada achado tem o veredito *confirmado*, *derrubado* ou *não deu para confirmar*, com o motivo.

### Tarefa 5: debate

- [x] Levar no máximo três perguntas em que a prova não decide sozinha. A da ordem das fatias (P5) entra sempre.
- [x] O orquestrador escreve a posição dele **antes** de chamar. Gemini e Claude 5.5 respondem sem ver a dele nem a um do outro.
- [x] Onde discordarem, uma segunda rodada, e só uma: cada um recebe o argumento contrário e diz se muda de ideia e por quê.
- [x] Pronto: as posições, onde discordam e o que faria cada uma mudar. Quem decide é o dono.

### Tarefa 6: relatório

- [x] `docs/auditorias/2026-12-26-estado-do-projeto.md`, com índice. A primeira página responde às cinco perguntas em uma linha cada: *sim*, *em parte* ou *não*, com o motivo.
- [x] Depois: a tabela das necessidades, os achados confirmados por gravidade, o que está bom e deve continuar assim, e o que a auditoria **não** conseguiu verificar.
- [x] As decisões para o dono, uma por vez, cada uma com a recomendação e o custo de errar.
- [x] Se for o caso, a nova ordem das fatias como proposta. [Próximas fatias](../proximas-fatias.md) só muda depois do sim do dono.
- [x] Um agente novo lê o relatório contra as provas; vault_lint sem erro; nenhum dado pessoal; `scripts/portoes.sh` em 0.

## Limites

- **Windows e máquina da cliente:** não entram. O que só aparece lá continua sem prova.
- **A cliente não é ouvida.** A auditoria mostra se seguimos o que ela **disse** em dezembro, e não se ela gosta do resultado. As dúvidas que só ela responde saem numa lista de perguntas para a próxima conversa.
- **Segurança e desempenho** só entram se uma necessidade ou uma regra falar deles.

Related: [Visão geral](../visao-geral.md) · [Workflow](../workflow.md) · [Próximas fatias](../proximas-fatias.md) · [Orquestração com o Antigravity](../decisoes/2026-12-24-orquestracao-multiagente-antigravity.md)
