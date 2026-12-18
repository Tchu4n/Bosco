---
title: "Plano 1: fundação e spikes"
date: 2026-12-14
tags: [plano, stack, spikes]
status: concluído
---

# Plano 1: fundação e spikes

> **Para agentes:** use superpowers:executing-plans (ou subagent-driven-development, se o dono pedir). Passos com `- [ ]`. **Nada deste plano roda antes do "pode codar" do dono.**

**Meta:** montar o repositório com portões automáticos de qualidade e provar, com os spikes, que a stack aceita aguenta as partes difíceis do Bosco.

**Arquitetura:** workspace Cargo com a crate `bosco-nucleo` (motor + operações + SQLite), o binário `bosco-mcp` (rmcp) e o app Tauri 2, cuja interface é React 19 + Mantine 9. A interface só desenha e chama comandos; toda regra fica no núcleo.

**Ferramentas:** Rust estável (rustup), Tauri 2, rusqlite (`bundled`), rmcp 3.x, React 19, Mantine 9, Vite, Vitest, Playwright, pnpm, GitHub Actions.

**Ajustes de 2026-12-14:** este plano já incorpora a [auditoria do workflow](2026-12-14-auditoria-workflow-e-caminho.md) (achados A-01, A-03 a A-11, A-13 a A-15, revisão R-1) e o [kit do Claude Code](2026-12-14-kit-claude-code.md).

**Spec:** [spikes](../stack/spikes.md), [brainstorm, seção 9](../stack/BRAINSTORM.md), [ADRs](../stack/adr/INDEX.md), [handoff](../design/HANDOFF.md), [sistema](../sistema/INDEX.md).

## Restrições globais

- **Portões que recusam código** (o dono não audita; a máquina audita): `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` com `clippy::pedantic` ligado no workspace, `cargo test --workspace`, `tsc --noEmit` com `strict: true`, `eslint` sem aviso, `vitest run`. O CI roda tudo em **Ubuntu e Windows**, e nada entra com portão vermelho.
- **Sem duplicação:** nenhuma regra de negócio fora de `bosco-nucleo`. A interface e o `bosco-mcp` só chamam funções do núcleo.
- **Sem `unwrap()` / `expect()` fora de testes** (lint `clippy::unwrap_used` e `clippy::expect_used` como erro).
- **Lints num só lugar** (`Cargo.toml` da raiz): `[workspace.lints.rust] unsafe_code = "forbid"`; `[workspace.lints.clippy] pedantic = { level = "warn", priority = -1 }`, `unwrap_used` e `expect_used` como `deny`, e cada exceção ao pedantic listada ali com o motivo. `#[allow]` no código só com comentário do motivo (A-04, A-05).
- **Tipos gerados:** tipos que a interface recebe do Rust são gerados com tauri-specta v2 + specta v2 em `app/src/bindings.ts`; nunca escritos à mão (A-03).
- **Escrita no banco:** sempre `BEGIN IMMEDIATE` (`TransactionBehavior::Immediate`), com `busy_timeout` de 5 s; transação DEFERRED não espera o timeout ao passar de leitura a escrita (A-09).
- **Esquema versionado:** `PRAGMA user_version` e migrações em SQL embutidas, aplicadas numa transação ao abrir (A-01).
- **Um comando de pronto:** `scripts/portoes.sh` (fmt, clippy, test, `cargo deny`, tsc, eslint, vitest, hex). Pronto = código 0.
- Banco: SQLite com `rusqlite` e a feature `bundled` (não depende de SQLite no Windows); modo WAL. A cliente usa **Windows 11**, que já traz a WebView2 [Inferência; conferir na tarefa 7].
- Datas: `jiff::civil::Date` (trocado de `chrono` pelo dono em 2026-12-14: RUSTSEC-2026-0543, chrono sem manutenção), semana começando na segunda, horário local; sem fuso.
- Código de spike é descartável: pode virar a base do Plano 2 só se passar no critério e nos portões.
- Commits: só o dono faz commit e cria branch (regra escrita no `CLAUDE.md` da raiz, tarefa 1).

## Foco da revisão

1. **App e IA gravando ao mesmo tempo:** nenhuma escrita se perde, e nenhum "database is locked" chega à pessoa → teste na tarefa 5.
2. **Plano que não cabe:** a fila termina depois da data limite; a previsão mostra a data real, e nada trava (avisa, não bloqueia) → teste na tarefa 2.
3. **Assunto maior que o espaço do dia:** um assunto de 2 blocos com só 1 bloco livre no dia continua no próximo bloco da matéria → teste na tarefa 2.
4. **Caminho do Windows com acento** (`C:\Users\Conceição\...`): o banco abre e grava → teste na tarefa 4 (CI Windows).
5. **Instalador sem assinatura:** a instalação passa pelo aviso do Windows sem pedir ferramenta de desenvolvimento → verificação na tarefa 7.

---

### Tarefa 0: pré-requisitos (o dono faz ou autoriza)

- [x] Rust instalado em 2026-12-14 pelo rustup: `rustc` e `cargo` 1.100.1, com `clippy` e `rustfmt`.
- [x] Bibliotecas do Tauri 2 instaladas em 2026-12-14, com a lista da página oficial de pré-requisitos (Debian/Ubuntu): webkit2gtk 4.1 (2.52.5), libsoup 3 (3.8.1), build-essential, libxdo, libssl, libayatana-appindicator3, librsvg2, file.
- [x] Repositório privado criado pelo dono em 2026-12-14: [Tchu4n/Bosco](https://github.com/Tchu4n/Bosco), clonado em `~/Documents/Projetos/Bosco`. O vault e o `.gitignore` aguardam o primeiro commit do dono.
- [x] Windows para o spike 5 (tarefa 7): o computador da cliente (Windows 11, 4 GB), por **acesso remoto** com a permissão dela, cerca de 30 minutos. O teste visual (tarefa 6) roda no CI e não precisa dele.
- [x] `jq` (usado pelo hook do Claude Code): já instalado, versão 1.8.2.

### Tarefa 1: fundação do repositório

**Arquivos:**
- Criar: `CLAUDE.md`, `Cargo.toml` (workspace, com os lints), `rust-toolchain.toml`, `deny.toml`, `crates/bosco-nucleo/{Cargo.toml,src/lib.rs}`, `scripts/portoes.sh`, `scripts/hook-portoes.sh`, `.claude/settings.json`, `.github/workflows/ci.yml`.
- Já existe: `.gitignore` (criado em 2026-12-14).

**Interfaces:**
- Produz: o workspace com os membros `crates/bosco-nucleo`, `crates/bosco-mcp` (tarefa 5) e `app/src-tauri` (tarefa 6); lints em `[workspace.lints]`.

- [x] Criar o `CLAUDE.md`, os dois scripts e o `.claude/settings.json` **como estão no [kit](2026-12-14-kit-claude-code.md)**, seções (a), (c) e (d). Confirmar no Claude Code, com `/hooks`, que o hook `Stop` aparece e bloqueia: um teste vermelho de propósito faz o Claude continuar em vez de encerrar. Provado pelo comportamento (sem `/hooks` aqui): com teste vermelho, `echo {} | scripts/hook-portoes.sh` imprime `"decision":"block"`; sem ele, sai 0 sem saída.
- [x] Teste de fumaça: `crates/bosco-nucleo/src/lib.rs` com `pub fn versao() -> &'static str` e um teste `versao_nao_vazia`.
- [x] Rodar `scripts/portoes.sh`. Esperado: código 0. Conferir com `cargo clippy --explain too_many_lines` o nome e o limite do lint de função longa, e registrar no kit.
- [x] Auditoria de dependências: `deny.toml` mínimo (avisos, licenças, origens) e `cargo deny check` verde. Para o pnpm, confirmar o comando de auditoria na documentação oficial antes de pô-lo no script (A-06).
- [x] CI: um job que roda `scripts/portoes.sh` em `ubuntu-latest` e `windows-latest` (no Windows, via Git Bash). Esperado: verde nos dois; registrar o tempo de cada um. Verde nos dois (run 49578715536, 2026-12-15): Ubuntu 3 min 56 s, Windows 8 min 57 s; instalador 6 min 49 s.
- [x] Prova de que o portão recusa: um `unwrap()` num ramo de teste temporário deixa o CI vermelho; depois o ramo é removido. Localmente provado: `unwrap()` em código não-teste faz `scripts/portoes.sh` sair 101 (clippy). Prova no CI aguarda push do dono. Provado no CI em 2026-12-15 (run 49592287550, branch temporária `ci-prova-unwrap`): portões vermelhos no clippy (`unwrap_used`); branch apagada em seguida.

### Tarefa 2: spike 1, o motor em Rust

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/{modelo.rs,motor.rs}`, `crates/bosco-nucleo/tests/motor_regras.rs`, `crates/bosco-nucleo/tests/fixtures/enem_medicina.json`, `crates/bosco-nucleo/benches/encaixe.rs`.

**Interfaces:**
- Produz:
  - `modelo.rs`: `MateriaId(u32)`, `AssuntoId(u32)`, `Assunto { id, materia: MateriaId, nome: String, blocos: u8, adiamentos: u8 }`, `Celula { dia_semana: jiff::civil::Weekday, bloco: u8, conteudo: Conteudo }` com `enum Conteudo { Materia(MateriaId), Revisao, Simulado, AtividadeFixa(String), Livre }`, `Fase { inicio: Date, fim: Date, tipo: TipoFase, grade: Option<Vec<Celula>> }` com `enum TipoFase { Conteudo, SoSimulados, Folga }`, `Plano { inicio, limite: Date, fases: Vec<Fase>, filas: BTreeMap<MateriaId, Vec<Assunto>>, feitas: Vec<Tarefa>, tempo_livre_blocos_semana: u8 }`.
  - `motor.rs`: `pub fn encaixar(plano: &Plano, hoje: Date) -> Encaixe`, com `Encaixe { tarefas: Vec<Tarefa>, previsao: BTreeMap<MateriaId, Date>, avisos: Vec<Aviso> }`, `Tarefa { dia: Date, bloco: u8, assunto: AssuntoId, parte: u8 }`, `enum Aviso { PassaDoLimite { materia: MateriaId, termina: Option<Date> }, AssuntoAdiado { assunto: AssuntoId } }`.
  - `modelo.rs` também define `Estado` (o plano em memória que o motor recebe e as operações alteram: `Plano` + `feitas`), usado pela tarefa 4 (A-15).
  - O motor é **puro**: sem banco, sem relógio do sistema (o `hoje` entra por parâmetro).

Fixture mínima dos testes (salvo o de desempenho): plano de 2 semanas a partir de seg 2027-01-04, grade seg–sex com Manhã = Mat e Tarde = Quí, fila Mat `[A1(1), A2(2), A3(1)]` e fila Quí `[Q1(1), Q2(1)]` (número = blocos).

- [x] Testes, em `tests/motor_regras.rs`, um por regra de [motor.md](../sistema/motor.md):
  - `r1_so_a_fila_afetada_se_move`: acrescentar Q3 à fila de Quí não muda nenhuma tarefa de Mat.
  - `r2_passado_nao_muda`: com `hoje = 2027-01-06` e A1 feita em 2027-01-04, A1 continua em 2027-01-04.
  - `r3_ordem_da_fila`: A1 vem antes de A2, e A2 antes de A3.
  - `r4_assunto_de_dois_blocos`: A2 ocupa as manhãs de 2027-01-05 (parte 1) e 2027-01-06 (parte 2).
  - `previsao_mat`: a previsão de Mat é 2027-01-07.
  - `r7_adiado_tres_vezes`: um assunto com `adiamentos = 3` gera `Aviso::AssuntoAdiado`.
  - `passa_do_limite_avisa_e_nao_trava`: com o limite em 2027-01-06, a previsão de Mat é 2027-01-07 e sai `Aviso::PassaDoLimite`; as tarefas são geradas mesmo assim.
  - `so_simulados_nao_recebe_assunto`: uma fase `SoSimulados` de 2027-01-11 a 2027-01-15 não recebe nenhuma tarefa.
  - `tempo_livre_fica_nos_ultimos_blocos`: fila de Mat com `[B1..B6]` (1 bloco cada) e `tempo_livre_blocos_semana = 1` → B1 a B5 de seg a sex de manhã; a tarde de sex 2027-01-08 (último bloco de matéria da semana, seja qual for a matéria) fica sem tarefa; B6 vai para seg 2027-01-11 ([motor.md](../sistema/motor.md#tempo-livre-planejado)). Corrigido pelo dono em 2026-12-14: o tempo livre é um total do período, nos últimos blocos, e não depende da matéria.
  - `previsao_depois_do_fim`: depois da última fase, o motor repete a grade da última fase de Conteúdo; matéria sem bloco nessa grade sai com `Aviso::PassaDoLimite` e previsão sem data (decisão do dono em 2026-12-14).
- [x] Rodar `cargo test -p bosco-nucleo`. Esperado: falham, porque o motor ainda não existe.
- [x] Implementar `encaixar` até todos passarem. A regra 5 (recálculo fora do histórico) é da tarefa 4.
- [x] Teste de propriedade (`proptest`) `encaixar_nao_perde_nem_duplica`: para planos gerados (filas de 0 a 30 assuntos de 1 a 3 blocos, grades com 0 a 3 blocos por dia), cada assunto da fila aparece nas tarefas com exatamente `blocos` partes ou fica depois da data limite com `Aviso::PassaDoLimite`; nenhum aparece duas vezes (A-07).
- [x] Gerar a fixture `enem_medicina.json` a partir do anexo de [presets/enem-medicina.md](../presets/enem-medicina.md): 8 matérias, cerca de 640 assuntos de 1 bloco, a grade do modelo ENEM e 44 semanas.
- [x] Desempenho: o bench `encaixe_enem_medicina` em `--release` mede menos de **50 ms** por encaixe completo.
- [x] Portões verdes. Registrar no [spikes.md](../stack/spikes.md): tempo medido, linhas de código e se alguma regra ficou ambígua (uma regra ambígua volta para o dono antes de seguir).

### Tarefa 3: spike 1b, Rust × TypeScript com o Claude Code

**Arquivos:**
- Criar: `spikes/1b-ts/{package.json,tsconfig.json,src/encaixe.ts,test/encaixe.test.ts}` (descartável).

- [x] Em **3 sessões novas para cada linguagem**, com o mesmo prompt e sem mostrar a outra versão, pedir ao Claude Code a função `encaixar` em Rust e em TypeScript estrito, com os **mesmos 9 testes** (Vitest no TS). Comparar a **mediana** das 3 (A-13).
- [x] Comparar e registrar em `spikes.md`: quantos testes falharam na primeira versão de cada uma, quantas rodadas até ficar verde, avisos dos linters (`clippy` × `eslint`), linhas e blocos repetidos (`jscpd` nos dois). Registrado em 2026-12-14, com o `jscpd` rodado a pedido do dono.
- [x] Critério: Rust igual ou melhor em erros pegos antes de rodar e em repetição → ADR-002 confirmado. Pior nos dois → o ADR-002 volta para o dono (opção S4). Resultado em 2026-12-14: empate nos dois → ADR-002 confirmado.

### Tarefa 4: spike 2, operações e desfazer

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/{operacoes.rs,banco.rs}`, `crates/bosco-nucleo/tests/oplog.rs`.

**Interfaces:**
- Consome: `modelo.rs`.
- Produz:
  - `enum Operacao { CriarAssunto(Assunto), RemoverAssunto(AssuntoId), MarcarFeita(Tarefa), ... }` com `fn inversa(&self, antes: &Estado) -> Operacao`;
  - `struct Lote { id: u64, autor: Autor, operacoes: Vec<Operacao> }` com `enum Autor { Pessoa, IaMcp }`;
  - `Banco::abrir(caminho: &Path) -> Result<Banco, Erro>`, `Banco::aplicar(&mut self, lote: Lote) -> Result<u64, Erro>` (uma transação), `Banco::desfazer(&mut self) -> Result<Option<u64>, Erro>` e `Banco::refazer`;
  - tabela `operacao (id, lote, autor, quando, dados, inversa)`.

- [x] Testes em `tests/oplog.rs`:
  - `desfazer_lote_de_importacao`: aplicar um lote de 44 `CriarAssunto`, fechar, reabrir, desfazer → o hash do estado é igual ao de antes do lote.
  - `mil_operacoes`: 1.000 lotes de 1 operação, todos desfeitos → o estado vazio.
  - `recalculo_nao_e_passo`: depois de `MarcarFeita`, o histórico tem 1 lote, não 2.
  - `caminho_com_acento`: abrir o banco em `<tmp>/Conceição/bosco.db` e gravar.
  - `migracao_v1_para_v2`: um banco criado com o esquema 1 abre com o código do esquema 2, os dados continuam e o `user_version` vira 2 (A-01).
  - Propriedade (`proptest`) `aplicar_e_desfazer_volta_igual`: para sequências geradas de lotes, aplicar tudo e desfazer tudo devolve o hash do estado inicial (A-07).
- [x] Rodar: falham. Implementar. Rodar: passam, no Ubuntu e no Windows (CI). Ubuntu: passam; Windows (CI): passam (run 49578715536, 2026-12-15).
- [x] Registrar o resultado no `spikes.md`.

### Tarefa 5: spike 3, a IA com o app aberto

**Arquivos:**
- Criar: `crates/bosco-mcp/{Cargo.toml,src/main.rs}`, `crates/bosco-nucleo/tests/concorrencia.rs`.

**Interfaces:**
- Consome: `Banco::aplicar` e `Banco::desfazer` (tarefa 4).
- Produz:
  - o binário `bosco-mcp` (stdio, rmcp 3.x), que **abre o banco direto** (ADR-004 revisado, R-1), com as ferramentas `listar_materias`, `criar_assuntos(materia: String, nomes: Vec<String>, blocos: u8)` (um lote) e `desfazer_ultimo`;
  - `Banco::versao_dados(&self) -> i64` (`PRAGMA data_version`), que a interface consulta a cada 500 ms para saber que outro processo gravou.

- [x] Teste `duas_conexoes_gravando`: dois processos gravam 200 lotes cada, ao mesmo tempo, com transações IMMEDIATE e `busy_timeout` de 5 s → 400 lotes no banco e nenhum erro. Calibrado em 2026-12-15 (decisão do dono): em vez de "200 seguidos", cada processo grava 20 rajadas de 10 lotes com 200 ms entre elas, largando juntos pela barreira; o total e o critério não mudam.
- [x] Teste `leitura_antes_da_escrita`: cada lote lê o estado antes de gravar (como o desfazer faz) e mesmo assim nenhum `SQLITE_BUSY` chega a quem chamou (A-09).
- [x] Teste `versao_muda_com_escrita_externa`: o processo B grava e `versao_dados` do processo A muda.
- [x] Manual, com o dono: ligar o `bosco-mcp` ao agy e ao Claude Code; pedir "crie 10 assuntos de Física"; ver a mudança na tela em menos de **1 s**; desfazer pelo app e ver os 10 sumirem. A versão automática passa (`crates/bosco-mcp/tests/ponta_a_ponta.rs`). Feito em 2026-12-18: pelo Claude Code no Linux (0,36 s) e pelo agente do Antigravity (o mesmo motor do agy) no Windows da cliente, que criou, listou e desfez; o dono viu a tela mudar rápido e o Refazer/Desfazer do app agir sobre o lote da IA. Passos:
  1. Compilar, na raiz do repositório: `cargo build --release -p bosco-mcp` e `cd app && pnpm tauri build --no-bundle`.
  2. Abrir o app (`target/release/bosco-app`; no Windows, no PowerShell: `& .\target\release\bosco-app.exe`).
     - Com o banco vazio, ele grava o plano de exemplo: Manhã com Matemática, Tarde com Física (fila vazia) e Noite com Biologia. (Mudou em 2026-12-18, decisão do dono: o app começa vazio; para testar rápido, `bosco-mcp --importar`.)
     - Banco no Linux: `~/.local/share/dev.bosco.estudos/bosco.db`; no Windows (PowerShell): `"$env:APPDATA\dev.bosco.estudos\bosco.db"`.
  3. Ligar o conector, uma vez em cada IA:
     - Claude Code: `claude mcp add --scope user bosco -- ~/Documents/Projetos/Bosco/target/release/bosco-mcp ~/.local/share/dev.bosco.estudos/bosco.db`
     - agy: `agy mcp add bosco ~/Documents/Projetos/Bosco/target/release/bosco-mcp ~/.local/share/dev.bosco.estudos/bosco.db`
     - No Windows, no PowerShell, na raiz do repositório (o PowerShell troca `$env:` e `$PWD` pelo caminho antes de gravar; com o `bosco-mcp.exe` do artefato do CI, use `"$env:USERPROFILE\Desktop\bosco-mcp.exe"` no lugar):
       - Claude Code: `claude mcp add --scope user bosco -- "$PWD\target\release\bosco-mcp.exe" "$env:APPDATA\dev.bosco.estudos\bosco.db"`
       - agy: `agy mcp add bosco "$PWD\target\release\bosco-mcp.exe" "$env:APPDATA\dev.bosco.estudos\bosco.db"`
  4. Com o app aberto, pedir à IA: "No Bosco, crie 10 assuntos de Física, de 1 bloco cada". O primeiro aparece no bloco da Tarde de hoje em menos de 1 s.
  5. Clicar em Desfazer (a seta no rodapé do menu): a Tarde fica vazia de novo. Repetir os passos 4 e 5 com a outra IA.
- [x] Registrar no `spikes.md`. Se falhar, o ADR-004 volta para revisão.

### Tarefa 6: spike 4, a identidade no Tauri com Mantine

**Arquivos:**
- Criar: `app/` (Tauri 2 + Vite + React 19 + Mantine 9), `app/scripts/gerar-tema.ts`, `app/src/tema/` (gerado), `app/src/componentes/{BotaoAdesivo.tsx,Bloco.tsx,Tarefa.tsx}`, `app/src/telas/Hoje.tsx`, `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `docs/design/tokens.dtcg.json`.
- Produz: `gerar-tema.ts` lê o DTCG e escreve `tema/variaveis.css` (uma variável por token) e `tema/mantine.ts` (`createTheme`, escalas de 10 tons para as cores que o Mantine exige). O comando Tauri `hoje(data: Date) -> Encaixe` (A-14), anotado para o tauri-specta, chama `bosco_nucleo::motor::encaixar`.

- [x] Gerar `app/src/bindings.ts` com o tauri-specta; o CI falha se o arquivo gerado mudar sem estar no pull request (`git diff --exit-code app/src/bindings.ts`) (A-03).
- [x] Teste `tema_cobre_todos_os_tokens`: cada token do DTCG tem uma variável CSS, e nenhum arquivo em `app/src` tem cor em hex (lint por regex no CI).
- [x] Tela Hoje com os dados de exemplo da tela "Hoje" do FigCraft, e o Botão adesivo com os 5 estados e a animação do [DESIGN.md](../design/DESIGN.md).
- [x] Teste visual: a interface buildada pelo Vite, aberta no **Chromium do Playwright** em 1440 × 900 (a WebView2 do Windows 11 é do Edge, baseada no Chromium), comparada com `docs/design/telas/Hoje.png` → diferença **< 2% dos pixels**. O Playwright não dirige a janela do Tauri; o teste de fumaça do app inteiro com WebDriver (`@wdio/tauri-service`, recomendado pela doc do Tauri) fica para o Plano 2 (A-11).
- [x] Contar os ajustes forçados no Mantine (`!important`, sobrescrita de classe interna). Mais de 10 → o ADR-006 volta para o dono.
- [x] Registrar no `spikes.md`.

### Tarefa 7: spike 5, instalar na máquina da cliente

**Arquivos:**
- Modificar: `.github/workflows/ci.yml` (job `instalador` no `windows-latest`, com o instalador NSIS sem assinatura como artefato).

- [x] O CI gera o instalador `.exe` (run 49578715536, 2026-12-15: artefato `instalador-bosco`, 5,4 MB, com o .exe do NSIS e o bosco-mcp.exe).
- [x] Manual, com o dono, num Windows de 4 GB (o da cliente): instalar passando pelo aviso "O Windows protegeu o computador" → "Mais informações" → "Executar assim mesmo"; abrir; gravar; fechar; reabrir. (aguarda o dono e o acesso remoto ao Windows da cliente) Feito pelo dono em 2026-12-18 no Windows dele e no da cliente: instalou, abriu, gravou (Desfazer), fechou e reabriu. O aviso do SmartScreen não apareceu (arquivo copiado, sem marca de download); o dono decidiu não testar pelo navegador — o aviso, se aparecer, a pessoa contorna em "Mais informações" → "Executar assim mesmo".
- [x] Conferir que a WebView2 já está no Windows 11 da cliente (o app abre sem instalar nada a mais). Confirmado pelo dono em 2026-12-18: não pediu WebView2.
- [x] Carregar o plano ENEM Medicina (~640 itens), usar por 10 minutos e medir a **soma de todos os processos** no Gerenciador de Tarefas: o app, os `msedgewebview2.exe` dele e o `bosco-mcp`. Esperado: **< 250 MB**; acima de 400 MB, o ADR-001 volta para revisão (A-10). Medido em 2026-12-18 no Windows 11 da cliente (4 GB), instalador do run 50339765283, ENEM importado, conector ligado, ~10 min de uso: **138 MB** de memória privada (a coluna Memória do Gerenciador de Tarefas) em 8 processos. O conjunto de trabalho inteiro, que conta várias vezes as bibliotecas compartilhadas da WebView2, deu 442 MB.
  - Para carregar: copiar `bosco-mcp.exe` e `enem_medicina.json` do artefato `instalador-bosco` para a Área de Trabalho, abrir o Bosco uma vez (cria a pasta do banco) e rodar no PowerShell:
    `& "$env:USERPROFILE\Desktop\bosco-mcp.exe" --importar "$env:USERPROFILE\Desktop\enem_medicina.json" "$env:APPDATA\dev.bosco.estudos\bosco.db"`
    Imprime `8 matérias, 642 assuntos (lote N)`. Funciona com o app fechado ou aberto (o banco é WAL, com `busy_timeout` de 5 s); aberto, a tela relê pelo polling de 500 ms. O plano começa em 2026-12-14 (segunda), então a tela Hoje já mostra tarefas em dezembro de 2026. Troca o plano inteiro (matérias, assuntos e feitas); o Desfazer do app volta ao plano de antes.
- [x] Registrar no `spikes.md` (2026-12-18, seção "Spike 5").

### Tarefa 8: fechar o Plano 1

- [x] Atualizar cada ADR com o resultado do spike dele (confirmado ou de volta para o dono).
- [x] Se tudo passar: escrever o Plano 2 (o núcleo de verdade: o modelo de dados completo, as fatias do [workflow](../workflow.md) e as telas na ordem de valor). Escrito em 2026-12-18: [Plano 2, fatia 1](2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md), aguardando o dono.

Related: [Planos](../INDEX.md) · [Spikes](../stack/spikes.md) · [Stack](../decisoes/2026-12-14-stack.md)
