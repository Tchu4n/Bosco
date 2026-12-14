#!/usr/bin/env bash
# Hook Stop: só deixa o Claude Code encerrar com os portões verdes.
cat > /dev/null  # a entrada do hook não é usada
# Mudança só em docs/ não roda os portões de código.
if [ -z "$(git status --porcelain -- crates app scripts Cargo.toml 2>/dev/null)" ]; then exit 0; fi
if saida=$(scripts/portoes.sh 2>&1); then exit 0; fi
motivo=$(printf '%s' "$saida" | tail -n 40)
jq -n --arg r "Portões vermelhos. Corrija antes de encerrar (ou explique ao dono qual falhou):
$motivo" '{decision: "block", reason: $r}'
