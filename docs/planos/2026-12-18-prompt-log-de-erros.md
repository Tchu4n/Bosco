---
title: Prompt — registro de erros (log)
date: 2026-12-18
tags: [plano, prompt, log, erros]
status: pronto para usar
---

# Prompt: registro de erros

Adaptado ao Bosco a partir do prompt do dono. A regra está em [Diagnóstico](../sistema/diagnostico.md); este prompt implementa a parte do Rust. A tela (Configuração › Ajuda, Copiar relatório e modo diagnóstico) fica para quando a Configuração existir.

```text
Tarefa: registro de erros estruturado, rotativo e seguro no Bosco (app e conector da IA). Só ela.

# Antes de escrever código
1. Leia CLAUDE.md (regras e "pronto"), docs/sistema/diagnostico.md (a regra que vale) e docs/workflow.md.
2. Inspecione Cargo.toml (workspace e [workspace.lints]), deny.toml, app/src-tauri/Cargo.toml, app/src-tauri/src/lib.rs (rodar, preparar, comandos hoje / versao_dados / desfazer / refazer), app/src-tauri/tauri.conf.json (identificador dev.bosco.estudos) e crates/bosco-mcp/src/main.rs (ferramentas e --importar).
3. Diga em 3 linhas onde cada logger vai ser iniciado e pare para eu confirmar as dependências novas (abaixo).

# Dependências
- `tracing` já está no Cargo.lock (vem do rmcp). Novas: `tracing-subscriber` (features `json`, `env-filter`, `fmt`) e `tracing-appender`.
- Regra 7 do CLAUDE.md: dependência nova só com motivo escrito. Confira licença e avisos com `cargo deny check` antes de seguir; se barrar, pare e pergunte.
- Nada além dessas. O caminho do conector sai do crate `dirs`, que já está no Cargo.lock (via Tauri); se exigir declarar, peça.

# Onde fica o registro
- App: `app.path().app_log_dir()` do Tauri, criando a pasta se faltar. No Windows: `%LOCALAPPDATA%\dev.bosco.estudos\logs\`; no Linux: `~/.local/share/dev.bosco.estudos/logs/`.
- Conector (`bosco-mcp`, processo separado, sem Tauri): a mesma pasta, montada com `dirs::data_local_dir()` + `dev.bosco.estudos/logs`. Nunca caminho fixo nem relativo.
- Um arquivo por programa (`bosco.log` e `bosco-mcp.log`), para os dois processos não disputarem a escrita.
- Rotação diária com `tracing_appender::rolling` e no máximo 7 arquivos por programa (`max_log_files(7)`).
- Gravação direta (síncrona) no `RollingFileAppender`, sem `non_blocking` e sem `WorkerGuard` (decisão do coordenador na revisão, 2026-12-18): a fila perdia a linha do panic quando o Tauri sai por `process::exit` e calava todo erro seguinte quando o rmcp contém o panic de um pedido e o conector segue vivo. Só WARN e ERROR são gravados e são raros, então o custo é pequeno.
- Se a pasta não puder ser criada, o app abre do mesmo jeito (o registro é ajuda, não requisito) e avisa no console em debug.

# Formato
- Release: uma linha JSON por evento no arquivo. Debug (`cfg!(debug_assertions)`): também texto legível no console.
- Campos: `timestamp` em UTC ISO 8601, `level`, `target`, `message` (o que se tentava fazer), `error` (Display) e `error_debug` (Debug, cadeia completa), `app_version` (`env!("CARGO_PKG_VERSION")`), `os` (`std::env::consts::OS`), `programa` (`app` ou `bosco-mcp`) e, quando houver, `comando` ou `ferramenta`, `lote` e ids técnicos.
- Nível padrão: WARN e ERROR (a regra: "sempre os erros"). O modo diagnóstico (INFO, por 24 h) é da tela de Configuração e fica para depois; deixe só o filtro pronto para receber o nível.
- Panics: `std::panic::set_hook` que registra o panic no mesmo formato (mensagem e local) antes de encerrar, encadeando o hook anterior.

# Onde registrar (registrar uma vez só)
- Só na borda: cada comando Tauri em lib.rs e cada ferramenta do bosco-mcp (e o --importar) registra o ERROR ao devolver Err. O núcleo (bosco-nucleo) continua propagando Result e NÃO ganha dependência de log.
- Para a tela continua indo uma mensagem curta e amigável; o detalhe técnico vai só para o registro. Não mude a lógica de negócio.

# Privacidade (inegociável, docs/sistema/diagnostico.md)
- Nunca o conteúdo da pessoa: nomes de matéria, assunto, meta, pendência, anotação; nem o JSON do plano; nem argumentos das ferramentas da IA (`nomes`, `materia`). Vários `Erro` do núcleo levam o nome no texto (ex.: matéria não encontrada): no registro vai o tipo do erro e o id, não o Display com o nome. Resolva com um campo `tipo` derivado da variante, sem mudar o núcleo além do necessário (se precisar mudar o núcleo, pare e pergunte).
- Nunca o caminho completo do banco ou da pasta do usuário (tem o nome dele no Windows): só o nome do arquivo.
- Se usar `#[instrument]`, sempre com `skip_all` e campos escolhidos.

# Testes primeiro (regra 8)
1. Um erro simulado num comando (banco temporário, como em app/src-tauri/tests/comandos.rs) gera uma linha JSON válida com timestamp, level, target, message, error, app_version e programa — e sem nenhum nome de matéria/assunto usado no teste.
2. O mesmo para uma ferramenta do bosco-mcp com matéria inexistente (o nome pedido NÃO pode aparecer no arquivo).
3. Um panic provocado num teste é registrado no arquivo.
4. Rotação: com `max_log_files(7)`, não passa de 7 arquivos (teste com diretório temporário).
Veja cada teste falhar antes de implementar.

# Pronto
- `scripts/portoes.sh` com código 0 (clippy sem aviso novo, cargo deny verde); compila no CI do Windows.
- Os 4 testes acima passam; o arquivo aparece na pasta certa ao abrir o app em debug e em release.
- Não faça commit, push nem branch. No fim: arquivos tocados, testes novos, saída final dos portões, onde achar o registro no Windows e no Linux.
```

Related: [Diagnóstico](../sistema/diagnostico.md) · [Kit do Claude Code](2026-12-14-kit-claude-code.md) · [Planos](../INDEX.md)
