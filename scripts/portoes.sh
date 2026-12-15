#!/usr/bin/env bash
set -euo pipefail
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
if [ -d app ]; then
  (cd app && pnpm tsc --noEmit && pnpm eslint . --max-warnings 0 && pnpm vitest run && pnpm audit --audit-level high)
  # cor literal (hex de 3, 4, 6 ou 8 dígitos, rgb/hsl com número) só no tema gerado; `! grep` não serve aqui: com set -e, uma linha que começa com ! nunca interrompe o script
  if grep -rnE '#([0-9A-Fa-f]{3,4}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})\b|(rgb|hsl)a?\( *[0-9.]' app/src --include='*.ts' --include='*.tsx' --include='*.css' --exclude-dir=tema; then echo 'cor literal fora do tema'; exit 1; fi
fi
