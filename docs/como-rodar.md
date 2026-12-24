---
title: Como rodar
date: 2026-12-24
tags: [codigo, guia]
---

# Como rodar

Do repositório clonado até o app aberto e os testes verdes. O que cada pasta tem está na [Arquitetura](arquitetura.md).

## O que instalar

| Ferramenta | Versão | Para |
|---|---|---|
| Rust, pelo `rustup` | a de `rust-toolchain.toml` | núcleo, ponte e conector |
| Node e `pnpm` | as de `.github/workflows/ci.yml` | interface |
| `cargo-deny` | a atual | o portão de dependências |
| WebKitGTK 4.1, com os arquivos de desenvolvimento | só no Linux | a janela do Tauri; no Windows 11 a WebView2 já vem |

Depois, uma vez:

```bash
cd app && pnpm install --frozen-lockfile
```

## Abrir o app

> [!WARNING]
> O app de desenvolvimento usa a **mesma pasta de dados** do Bosco instalado. No Linux, aponte `XDG_DATA_HOME` para outra pasta para não mexer no plano de verdade. O caminho precisa ser absoluto: um relativo é ignorado e abre o plano real. No Windows não há essa saída; use um computador ou usuário sem plano de verdade.

```bash
cd app && XDG_DATA_HOME=/tmp/bosco-dados pnpm tauri dev
```

Um banco novo começa vazio, no convite para criar um plano. Para começar com um plano cheio (8 matérias e 642 assuntos), crie o banco antes de abrir o app:

```bash
mkdir -p /tmp/bosco-dados/dev.bosco.estudos && cargo run -p bosco-mcp -- --importar crates/bosco-nucleo/tests/fixtures/enem_medicina.json /tmp/bosco-dados/dev.bosco.estudos/bosco.db
```

> [!CAUTION]
> `--importar` **troca o plano inteiro** do banco indicado. Nunca aponte para o banco de quem usa.

Para o registro de erros guardar mais detalhe, abra com `BOSCO_LOG=debug`.

## Conferir

Os portões, num comando só, na raiz:

```bash
scripts/portoes.sh
```

O CI roda os portões e confere mais três coisas: os arquivos gerados (`app/src/bindings.ts` e `app/src/telas/semente.json`) estão no commit, o build de produção funciona e os testes no navegador, comparados com as imagens do design, passam. Para rodar os do navegador:

```bash
cd app && pnpm exec playwright install chromium && pnpm visual
```

Um pedaço de cada vez:

| Comando | Onde | O que roda |
|---|---|---|
| `cargo test -p bosco-nucleo --test semana` | raiz | um arquivo de testes do núcleo |
| `cargo test -p bosco-app` | raiz | os comandos; regenera `bindings.ts` e `semente.json` |
| `pnpm vitest run` | `app/` | os testes da interface sem navegador |
| `pnpm visual semana.spec.ts` | `app/` | uma tela no navegador |
| `pnpm tema` | `app/` | regenera o tema a partir de `docs/design/tokens.dtcg.json` |

## Compilar

| O quê | Comando | Sai em |
|---|---|---|
| App, sem instalador | `pnpm tauri build --no-bundle` em `app/` | `target/release/bosco-app` |
| Conector da IA | `cargo build --release -p bosco-mcp` na raiz | `target/release/bosco-mcp` |
| Instalador do Windows | o CI faz, em cada push | artefato `instalador-bosco`, depois dos portões verdes |

O app e o `bosco-mcp` são trocados **juntos**. Quem abre primeiro migra o banco, e o outro, se for mais antigo, passa a recusá-lo. Vale para os dois lados.

## Ligar uma IA

O conector recebe o caminho do banco. Para desenvolver, use o banco de teste:

```bash
claude mcp add bosco-teste -- "$PWD/target/release/bosco-mcp" /tmp/bosco-dados/dev.bosco.estudos/bosco.db
```

Para a pessoa usar com o **plano de verdade** dela, com o conector da mesma versão do app instalado:

```bash
claude mcp add --scope user bosco -- "$PWD/target/release/bosco-mcp" ~/.local/share/dev.bosco.estudos/bosco.db
```

## Onde ficam os dados

| | Linux | Windows |
|---|---|---|
| Plano e histórico | `~/.local/share/dev.bosco.estudos/bosco.db` | `%APPDATA%\dev.bosco.estudos\bosco.db` |
| Assistente pela metade | `rascunho.json`, na mesma pasta | `rascunho.json`, na mesma pasta |

O registro de erros fica em outra pasta: ver [Diagnóstico](sistema/diagnostico.md). Para copiar o banco com o app fechado, leve também o arquivo `bosco.db-wal`, se existir.

Related: [Índice](INDEX.md) · [Arquitetura](arquitetura.md) · [Workflow](workflow.md)
