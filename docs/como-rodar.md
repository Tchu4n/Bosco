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
> O app de desenvolvimento usa a **mesma pasta de dados** do Bosco instalado. No Linux, aponte `XDG_DATA_HOME` para outra pasta para não mexer no plano de verdade.

```bash
cd app && XDG_DATA_HOME=/tmp/bosco-dados pnpm tauri dev
```

Um banco novo começa vazio, no convite para criar um plano.

## Conferir

Tudo que decide se o trabalho está pronto, num comando só, na raiz:

```bash
scripts/portoes.sh
```

Os testes no navegador, comparados com as imagens do design, rodam à parte (e no CI):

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
| Instalador do Windows | o CI faz, em cada push | artefato `instalador-bosco` |

O app e o `bosco-mcp` são trocados **juntos**: um conector antigo recusa um banco de versão mais nova.

## Ligar uma IA

O conector recebe o caminho do banco. No Claude Code, por exemplo:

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
