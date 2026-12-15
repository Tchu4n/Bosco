#!/usr/bin/env bash
set -euo pipefail
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
if [ -d app ]; then
  (cd app && pnpm tsc --noEmit && pnpm eslint . --max-warnings 0 && pnpm vitest run && pnpm audit --audit-level high)
  # hex só no tema gerado; `! grep` não serve aqui: com set -e, uma linha que começa com ! nunca interrompe o script
  if grep -rnE '#[0-9A-Fa-f]{6}\b' app/src --include='*.ts' --include='*.tsx' --exclude-dir=tema; then echo 'cor em hex fora do tema'; exit 1; fi
fi
