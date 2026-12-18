---
title: "Auditoria do workflow e caminho até o primeiro instalador"
date: 2026-12-14
tags: [plano, workflow, auditoria, rust]
status: aprovada e aplicada
---

# Auditoria do workflow e caminho até o primeiro instalador

> [!NOTE]
> **Aprovada e aplicada em 2026-12-14:** os ajustes da seção 3 entraram no [Plano 1](2026-12-14-fundacao-e-spikes.md); R-1 e R-2 entraram no [ADR-004](../stack/adr/ADR-004-mcp-local.md) e no [ADR-003](../stack/adr/ADR-003-dados-sqlite-oplog.md). Respostas: Instalador 0.1 = assistente + Hoje + filas (premissa aceita); a cliente usa **Windows 11**. A-02, A-12, A-16 e A-18 entram nas fatias (Plano 2 em diante).

Parte A do pedido de 2026-12-14. Somente leitura: nenhum código, crate, ADR, plano ou spec foi alterado. Lido: [INDEX](../INDEX.md), [visão geral](../visao-geral.md), [workflow](../workflow.md), as 6 [decisões](../decisoes/INDEX.md), os 6 [ADRs](../stack/adr/INDEX.md), [spikes](../stack/spikes.md), [brainstorm §9](../stack/BRAINSTORM.md), [Plano 1](2026-12-14-fundacao-e-spikes.md), [sistema/](../sistema/INDEX.md), [spec da IA](../specs/2026-12-14-assistente-ia-design.md), [preset](../presets/enem-medicina.md), [DESIGN](../design/DESIGN.md), [HANDOFF](../design/HANDOFF.md) e [tokens](../design/tokens.dtcg.json). Nada ficou sem acesso. Fontes externas no fim.

## 1. Resumo executivo

O processo existente é bom e fica: regra primeiro, plano curto, portões automáticos, revisor independente, CI no Windows, dono testa e faz o merge. Os spikes atacam os riscos certos. Achei **3 críticos**, nenhum deles de arquitetura:
- **A-01:** o banco não tem migração de esquema, e a cliente vai receber versões novas com dados reais.
- **A-02:** o backup "copiar o arquivo" pode perder dados no modo WAL.
- **A-03:** os tipos do núcleo seriam reescritos à mão em TypeScript, ferindo a regra "sem duplicação".

São **9 moderados**: auditoria de dependências, testes de propriedade, lista central de exceções do Clippy, `unsafe` proibido, transações IMMEDIATE, a outra metade do ADR-004, a soma de todos os processos na medição de memória, o teste visual e o diagnóstico. Cada um tem uma correção pequena dentro do Plano 1.

Peço ao dono **duas revisões** de decisão: simplificar o ADR-004 e o backup do ADR-003. O caminho até a primeira versão que a cliente usa são **3 fatias depois do Plano 1**: assistente inicial, o Hoje com o motor, e as filas com importação colada. Elas formam o Instalador 0.1.

**Bloqueiam o "pode codar":** os ajustes do Plano 1 da seção 3 (A-03, A-05, A-06, A-07, A-08, A-09) e as 3 perguntas da seção 9. O A-01 bloqueia só o primeiro instalador.

## 2. O que já existe (não duplicar)

| Tema | Onde já está resolvido |
|---|---|
| Regra antes do código; regra ambígua para no dono | [workflow](../workflow.md), passo 1 |
| Portões automáticos (fmt, clippy `-D warnings`, test, tsc, eslint, vitest) | [Plano 1](2026-12-14-fundacao-e-spikes.md), "Restrições globais"; [workflow](../workflow.md), passo 5 |
| Sem `unwrap`/`expect` fora de testes | Plano 1, restrições globais |
| Revisor independente por tarefa | workflow, passo 6 (`subagent-driven-development`) |
| CI no Windows e no Linux | Plano 1, tarefa 1; workflow, passo 7 |
| Commit, branch e merge só com o dono | workflow, passo 9 |
| Desfazer por lote, teste de hash, recálculo fora do histórico | Plano 1, tarefa 4 |
| Concorrência: 2 processos e `data_version` | Plano 1, tarefa 5 |
| Orçamentos: reencaixe < 50 ms, memória < 250 MB, diferença visual < 2% | [spikes](../stack/spikes.md) |
| Tema gerado do DTCG; sem hex no app | Plano 1, tarefa 6; [ADR-005](../stack/adr/ADR-005-tokens-mantine.md) |
| Nomes do glossário no código | Plano 1 usa `Plano`, `Fase`, `Assunto`, `Tarefa`, `Celula` |

## 3. Achados

| ID | Evidência (citação) | Tipo | Sev. | Risco para a cliente | Correção mínima | Esf. | Onde entra |
|---|---|---|---|---|---|---|---|
| A-01 | ADR-003 e Plano 1 criam tabelas, mas nenhum documento fala em versão do esquema (L10) | [Fato] | **Crítico** | Uma versão nova com tabela mudada não abre o banco dela, ou perde dados | `PRAGMA user_version` + migrações em SQL embutidas, aplicadas numa transação ao abrir; teste "banco da versão N abre na N+1". `rusqlite_migration` faz isso com `user_version` [Fato], mas são ~30 linhas próprias: escolher na tarefa | P | Plano 1, tarefa 4 |
| A-02 | ADR-003: "Backup é copiar um arquivo"; Plano 1: "modo WAL" | [Inferência] | **Crítico** | No WAL, o que está no `-wal` não está no arquivo principal; a cópia simples pode sair sem as últimas mudanças | Exportar com `VACUUM INTO 'arquivo'`, que gera uma cópia consistente do banco vivo [Fato: sqlite.org/lang_vacuum] e mantém o `user_version` [Inferência] | P | Pedido de revisão R-2; Plano 2 |
| A-03 | Plano 1, tarefa 6: comando `hoje(data: String) -> Encaixe`; a interface precisa do tipo `Encaixe` em TS (L4) | [Fato] | **Crítico** | Tipos escritos à mão nos dois lados divergem em silêncio: tela errada sem erro | Gerar os tipos TS a partir do Rust com **tauri-specta v2 + specta v2** (específicos para Tauri 2 [Fato]); arquivo gerado no CI, com falha se mudar sem commit. Reserva: `ts-rs` (estado em 2026 não verificado) | P | Plano 1, tarefa 6 |
| A-04 | "`clippy::pedantic` ligado no workspace" (Plano 1) sem lista de exceções (L5) | [Fato] | Moderado | `#[allow]` espalhado pelo código, que ninguém audita | `[workspace.lints.clippy]` com `pedantic = { level = "warn", priority = -1 }` e as exceções no mesmo arquivo, cada uma com o motivo; `#[allow]` local proibido salvo com comentário (regra do revisor) [Fato: Cargo reference, RFC 3389] | P | Plano 1, tarefa 1 |
| A-05 | Nenhuma menção a `unsafe` (L6) | [Fato] | Moderado | Uma escapada do compilador desfaz a garantia que motivou o Rust | `[workspace.lints.rust] unsafe_code = "forbid"` [Fato: Cargo lints]; `unsafe` em dependências → checado pelo `cargo deny` (A-06) | P | Plano 1, tarefa 1 |
| A-06 | Plano 1 não tem auditoria de dependências (L1) | [Fato] | Moderado | Dependência com falha conhecida chega ao instalador | `cargo deny check` (avisos, licenças, crates banidas, origens) [Fato: RustSec lista o `cargo-deny-action`]; no pnpm, `pnpm audit --prod` (comando não verificado nesta sessão: confirmar na tarefa 1) | P | Plano 1, tarefa 1 |
| A-07 | Testes do motor e do op log são só exemplos (L3) | [Fato] | Moderado | Caso raro (fila vazia, feriado de fase, 0 blocos) perde tarefa sem aviso | 2 testes de propriedade com `proptest` [Fato: docs.rs]: (a) "encaixar nunca perde nem duplica assunto da fila"; (b) "aplicar lote + desfazer = estado idêntico"; o número de casos fica no padrão do proptest | P | Plano 1, tarefas 2 e 4 |
| A-08 | ADR-004 promete "fala com o app quando ele está aberto e abre o banco direto quando está fechado"; a tarefa 5 testa só a abertura direta (L9) | [Fato] | Moderado | Metade do ADR sem prova; ou código a mais que não precisa existir | Ver pedido de revisão R-1 (ficar só com a abertura direta + `data_version`) | — | R-1 |
| A-09 | Tarefa 5: "`busy_timeout` de 5 s"; não diz o tipo de transação | [Fato] | Moderado | Transação DEFERRED que passa de leitura a escrita recebe `SQLITE_BUSY` **sem** esperar o `busy_timeout` → erro para a pessoa | Toda escrita com `BEGIN IMMEDIATE` (rusqlite: `TransactionBehavior::Immediate`) [Fato: sqlite.org/lang_transaction e fórum oficial]; teste com uma leitura antes da escrita | P | Plano 1, tarefas 4 e 5 |
| A-10 | Tarefa 7: "Medir no Gerenciador de Tarefas o app com o `bosco-mcp` ligado" (L8) | [Fato] | Moderado | O app parece leve porque a WebView2 roda em processos `msedgewebview2.exe` separados [Inferência] | Somar **todos** os processos da árvore (app, WebView2, `bosco-mcp`) com o plano ENEM Medicina (~640 itens) carregado, após 10 min de uso; o limite de 250 MB continua [Hipótese] | P | Plano 1, tarefa 7 |
| A-11 | Tarefa 6: "Teste visual (Playwright, janela de 1440 × 900) … no Windows (CI)" | [Inferência] | Moderado | O Playwright não dirige a janela do Tauri; a doc do Tauri indica WebDriver (`@wdio/tauri-service`) [Fato: v2.tauri.app/develop/tests/webdriver] | Comparar a **interface buildada pelo Vite no Chromium do Playwright** (a WebView2 é o motor do Edge, baseado no Chromium [Inferência: a doc do Tauri a liga ao Edge WebDriver]) e deixar o WebDriver para um teste de fumaça do app inteiro, depois | P | Plano 1, tarefa 6 |
| A-12 | Nada sobre registro de erros nem diagnóstico (L11) | [Fato] | Moderado | Erro na máquina da cliente sem como saber o que houve | `tauri-plugin-log` (oficial; destino `LogDir`, rotação por tamanho [Fato]) + "Exportar diagnóstico" (log + versão + `user_version`, **sem** os dados de estudo) | P | Plano 2 |
| A-13 | Spike 1b: "a mesma função `encaixar` … com os mesmos 9 testes" (L7) | [Fato] | Menor | Uma execução só não mede nada: varia de sessão para sessão | 3 sessões novas por linguagem, mesmo prompt; comparar a mediana. O custo sobe de ~1 para ~2 dias | P | Plano 1, tarefa 3 |
| A-14 | Tarefa 6: `hoje(data: String)`; restrições: "Datas: `chrono::NaiveDate`" | [Fato] | Menor | Data em texto sem validação na fronteira | O comando recebe `NaiveDate` (serde do chrono); o texto existe só no JSON do IPC | P | Plano 1, tarefa 6 |
| A-15 | Tarefa 4: `fn inversa(&self, antes: &Estado)`; `Estado` não é definido em nenhuma tarefa | [Fato] | Menor | O implementador inventa o tipo | Definir `Estado` em `modelo.rs` (o plano em memória que o motor usa) na interface da tarefa 2 | P | Plano 1, tarefa 2 |
| A-16 | Erros: nenhum documento separa erro técnico de mensagem para a pessoa (L12) | [Fato] | Menor | Mensagem técnica na tela da cliente | `enum Erro` no núcleo (técnico) e, no comando Tauri, conversão para um texto do [mapa das telas](../design/mapa-telas.md) ("Tentar de novo") | P | Plano 2 |
| A-17 | Portões rodam só no CI; o Claude Code pode dizer "terminei" com portão vermelho (L13) | [Fato] | Moderado | Tarefa "pronta" que não está | Hook `Stop` que roda os portões e devolve o erro: um bloqueio com motivo faz o Claude continuar, há `stop_hook_active` e um limite de 8 bloqueios seguidos [Fato: code.claude.com/docs/en/hooks]. Mais `permissions.deny` para `Bash(git commit:*)` e `Bash(git push:*)`; a própria doc avisa que regra de Bash "isn't a security boundary" [Fato]. Detalhe na Parte B | P | Parte B |
| A-18 | Sem meta de cobertura nem mutação (L2) | [Fato] | Menor | Teste que passa sem provar nada | `cargo mutants --in-diff` só em `bosco-nucleo`, a cada pull request, **não bloqueante** no início [Fato: exemplo oficial `in-diff.yml`]; vira bloqueante quando estiver estável. Meta de cobertura: dispensável (a mutação mede melhor) | M | Plano 2 |

## 4. Hipóteses refutadas ou já cobertas
- L12 (nomes do glossário): já seguido; o Plano 1 usa `Plano`, `Fase`, `Assunto`, `Tarefa`, `Celula`. Fica só a parte de erros (A-16).
- "O revisor só lê o diff": refutada; o workflow manda ler "a tarefa contra o plano".
- "Falta CI no Windows": refutada; está na tarefa 1.

## 5. Portões e orçamentos (mínimo proporcional a um dev)

Custo de CI é estimativa [Hipótese], a medir na tarefa 1.

| Portão | Comando | Quando | CI (Ubuntu / Windows) | Status |
|---|---|---|---|---|
| Formato | `cargo fmt --all --check` | todo push | segundos | obrigatório |
| Lint Rust | `cargo clippy --workspace --all-targets -- -D warnings` (lints no `Cargo.toml`, A-04/A-05) | todo push | ~2 / ~4 min com cache | obrigatório |
| Testes Rust + propriedades | `cargo test --workspace` | todo push | ~1 / ~2 min | obrigatório |
| Dependências Rust | `cargo deny check` | todo push | < 1 min | obrigatório |
| Tipos gerados atualizados | gerar bindings e `git diff --exit-code` | todo push | segundos | obrigatório (A-03) |
| TS | `pnpm tsc --noEmit`, `pnpm eslint . --max-warnings 0`, `pnpm vitest run` | todo push | ~1 min | obrigatório |
| Hex fora do tema | regex no CI (Plano 1, tarefa 6) | todo push | segundos | obrigatório |
| Mutação | `cargo mutants --in-diff` em `bosco-nucleo` | pull request | minutos | adiável (Plano 2), não bloqueante |
| Desempenho | bench `encaixe_enem_medicina` < 50 ms | pull request que toca o motor | ~1 min | obrigatório a partir do Plano 2 |
| Instalador | `tauri build` no Windows; tamanho registrado | pull request para a `main` | ~8–15 min | obrigatório antes de cada instalador |
| Memória | soma dos processos < 250 MB (A-10) | antes de cada instalador, manual | — | obrigatório antes de entregar |

**Tamanho e duplicação.** O `clippy::pedantic` traz um lint de função longa (`too_many_lines`; o nome e o limite padrão serão conferidos na tarefa 1 com `cargo clippy --explain`). O revisor (Parte B) recusa módulo acima de ~400 linhas e dependência nova sem motivo escrito [Hipótese]. Contagem de dependências diretas: `cargo metadata` e `package.json` no relatório do CI, só registrada. Ferramenta de duplicação (`jscpd`, citada na tarefa 3) não foi verificada: usar só no spike.

## 6. Caminho do papel ao primeiro instalador

```mermaid
flowchart LR
    P1[Plano 1<br/>fundação + spikes<br/>+ ajustes A-03..A-11] --> F1[Fatia 1<br/>assistente inicial<br/>cria o plano]
    F1 --> F2[Fatia 2<br/>Hoje + motor<br/>feita, arrasto, Ficou de ontem, desfazer]
    F2 --> F3[Fatia 3<br/>filas: novo assunto,<br/>importar lista colada]
    F3 --> I1((Instalador 0.1<br/>a cliente usa))
    I1 --> F4[Fatia 4<br/>Semana e edição em níveis]
    F4 --> F5[Fatia 5<br/>pendências e sino]
    F5 --> F6[Fatia 6<br/>revisão e assunto adiado]
    F6 --> F7[Fatia 7<br/>metas e fases]
    F7 --> F8[Fatia 8<br/>simulados e cronômetro]
    F8 --> F9[Fatia 9<br/>desempenho]
    F9 --> F10[Fatia 10<br/>IA: MCP, assistente, preset]
```

Cada fatia vai de ponta a ponta: tela → comando Tauri → núcleo → SQLite. As tarefas são de 0,5 a 2 dias, e cada fatia é um plano curto (`writing-plans`) numa conversa própria.

| Fatia | Objetivo | Tarefas (0,5–2 dias) | Aceite (objetivo) | Risco | Depende de |
|---|---|---|---|---|---|
| **1. Primeiro plano** | sair do Hoje vazio com um plano | migrações (A-01); modelo completo de Plano, Fase, Bloco, Grade, Matéria; comandos de criar; telas dos 5 passos e do Resumo; rascunho salvo | o assistente cria o plano ENEM em < 2 min; fechar no meio e reabrir volta ao passo; teste "banco N abre em N+1" | grade automática do modo do zero (regra da spec) | Plano 1 (spikes 1, 2, 4) |
| **2. Hoje com o motor** | ver e cumprir o dia | comando `hoje`; Bloco, Tarefa, marcar feita; arrasto entre blocos; Ficou de ontem; desfazer e refazer; toast; Ctrl+Z | o Hoje da cliente bate com o motor nos 9 testes + propriedades; desfazer volta o estado idêntico | regra de borda do tempo livre × atraso | Fatia 1 |
| **3. Filas** | pôr os assuntos dela | Novo assunto (seletor de matéria); importar lista colada (sem PDF ainda); prévia do efeito; reordenar fila | colar 44 linhas cria 44 assuntos e mostra o efeito antes; desfazer apaga os 44 | leitura de lista colada com formatos variados | Fatia 2 |
| **Instalador 0.1** | a cliente usa no Windows dela | log + exportar diagnóstico (A-12); exportar backup com `VACUUM INTO` (A-02); instalador do CI | instala no Windows de 4 GB; memória < 250 MB (A-10); 1 semana de uso real sem perda | memória da WebView2 | Fatias 1–3 |
| 4. Semana | reorganizar a semana | Semana, menu do dia (simulado/folga), trocar dias, edição em níveis | as 3 opções de alcance mostram o efeito antes de aplicar | arrastar com teclado (biblioteca a escolher) | 0.1 |
| 5. Pendências | lembrar do importante | lembretes, categorias, insistência, sino | o lembrete vencido aparece ao abrir até ser feito | — | 0.1 |
| 6. Revisão | revisar o certo | intervalos, sugestões, assunto adiado | as sugestões seguem a ordem configurada | — | 5 |
| 7. Metas e fases | ver se cabe | metas (estados), fases (herança), eventos | estados cabe/apertada/estoura batem com o motor | herança entre fases | 2 |
| 8. Simulados | registrar provas | categorias, registro, cronômetro, tela cheia | o cronômetro grava sozinho; Esc sai da tela cheia | — | 0.1 |
| 9. Desempenho | ver a evolução | gráficos com eixos, relatório | todo gráfico tem eixos X e Y e grade | — | 8 |
| 10. IA | planejar com a IA | `bosco-mcp` real, assistente de IA, preset ENEM Medicina, documentação para a IA | o preset monta o plano ENEM e o desfazer reverte o lote | versões do rmcp | 3, spike 3 |

## 7. Pedidos de revisão ao dono (nada foi alterado)

- **R-1 · ADR-004:** ficar só com a abertura direta do banco pelo `bosco-mcp`. A interface vê a escrita externa pelo `data_version` (a cada 500 ms), e as transações são IMMEDIATE (A-09). Evidência: o Plano 1 já testa esse caminho; o "falar com o app aberto" exige um canal de comunicação a mais, que nenhuma regra pede [Inferência]. Ganho: menos código e uma só forma de escrever. Custo: até 500 ms para a tela mostrar a mudança da IA (aceite do spike 3: < 1 s).
- **R-2 · ADR-003, Consequências:** trocar "Backup é copiar um arquivo" por "Exportar com `VACUUM INTO`" (A-02).

## 8. Linhas sugeridas para os índices (não aplicadas)

- Em [INDEX.md](../INDEX.md), "Para construir": `- [Auditoria do workflow e caminho](planos/2026-12-14-auditoria-workflow-e-caminho.md): achados do Plano 1 e as fatias até o Instalador 0.1`

## 9. Perguntas (as que bloqueiam)

1. Aprova os ajustes do Plano 1 da seção 3 (A-01, A-03 a A-11, A-13 a A-15) e os pedidos R-1 e R-2?
2. A primeira versão para a cliente pode ser só "assistente + Hoje + filas por lista colada" (Instalador 0.1), sem Semana, lembretes nem PDF?
3. O Windows da cliente é 10 ou 11? No 10, a WebView2 pode não estar instalada, e o instalador precisa trazer o instalador dela. Não verifiquei o modo de instalação da WebView2 no Tauri 2: confiro na tarefa 7.

## Fontes
- [Cargo: lints](https://doc.rust-lang.org/cargo/reference/lints.html) · [RFC 3389 (prioridade de lints)](https://rust-lang.github.io/rfcs/3389-manifest-lint.html)
- [RustSec (cargo-audit, cargo-deny-action)](https://rustsec.org/) · [cargo-audit](https://docs.rs/crate/cargo-audit)
- [cargo-mutants](https://docs.rs/cargo-mutants/) · [exemplo `in-diff.yml`](https://sources.debian.org/src/rust-cargo-mutants/25.0.0-3/examples/workflows/in-diff.yml)
- [proptest](https://docs.rs/crate/proptest/latest/source) · [rusqlite_migration](https://docs.rs/crate/rusqlite_migration/latest)
- [tauri-specta](https://docs.rs/crate/tauri-specta/latest) · [specta](https://github.com/specta-rs/specta)
- [SQLite: transações](https://www3.sqlite.org/lang_transaction.html) · [fórum SQLite: upgrade e busy](https://sqlite.org/forum/forumpost/07cc5acfcc01b7f6) · [SQLite: VACUUM INTO](https://Sqlite.org/lang_vacuum.html) · [SQLite: PRAGMA](https://www.sqlite.org/pragma.html)
- [Tauri: testes com WebDriver](https://v2.tauri.app/develop/tests/webdriver/) · [Tauri: logging](https://v2.tauri.app/plugin/logging/)
- [Claude Code: hooks](https://code.claude.com/docs/en/hooks) · [Claude Code: permissões](https://code.claude.com/docs/en/permissions)

Related: [Plano 1](2026-12-14-fundacao-e-spikes.md) · [Workflow](../workflow.md) · [ADRs](../stack/adr/INDEX.md) · [Spikes](../stack/spikes.md)
