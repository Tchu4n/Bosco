---
title: "Kit do Claude Code para o Bosco"
date: 2026-12-14
tags: [plano, workflow, claude-code]
status: aprovado; entra na tarefa 1 do Plano 1
---

# Kit do Claude Code para o Bosco

Parte B do pedido de 2026-12-14, depois da aprovação da [Parte A](2026-12-14-auditoria-workflow-e-caminho.md). São **propostas**: nada aqui foi criado no repositório. O CLAUDE.md, o script de portões e a configuração do Claude Code entram na **tarefa 1 do [Plano 1](2026-12-14-fundacao-e-spikes.md)**, depois do "pode codar".

Premissas, porque as perguntas 2 e 3 da Parte A ficaram em aberto:
- o Instalador 0.1 é assistente inicial + Hoje + filas por lista colada;
- a cliente usa Windows 11 (resposta do dono).

Ideia central: o dono não audita, então **um só comando** decide se o trabalho está pronto. O CLAUDE.md, o hook do Claude Code, o CI e o revisor usam esse mesmo comando.

```mermaid
flowchart LR
    S[scripts/portoes.sh] --> H[hook Stop<br/>no Claude Code]
    S --> C[CI no Windows<br/>e no Linux]
    S --> R[revisor:<br/>roda antes de ler]
    S --> M[CLAUDE.md:<br/>pronto = verde]
```

## (a) CLAUDE.md proposto (raiz do repositório)

```markdown
# Bosco — regras para o Claude Code

App de computador para planejar estudos. Stack: Tauri 2, núcleo em Rust (`crates/bosco-nucleo`), SQLite, conector `crates/bosco-mcp`, interface React 19 + Mantine 9 em `app/`.

## Antes de mexer
- Regra de comportamento: leia `docs/sistema/` (fonte da verdade) e o plano da tarefa em `docs/planos/`.
- Tela: leia `docs/design/HANDOFF.md` e a imagem em `docs/design/telas/`.
- Nomes vêm de `docs/sistema/glossario.md` (Plano, Fase, Matéria, Fila, Assunto, Tarefa, Bloco...).

## Regras (todas checadas por `scripts/portoes.sh`)
1. Toda regra de negócio fica em `bosco-nucleo`. A interface e o `bosco-mcp` só chamam o núcleo.
2. Tipos TS que vêm do Rust são **gerados** (`app/src/bindings.ts`); nunca escritos à mão.
3. Sem `unwrap`/`expect` fora de testes; sem `unsafe`; sem `#[allow]` sem comentário com o motivo.
4. Datas são `jiff::civil::Date` dentro do Rust; texto só na fronteira do JSON.
5. Toda escrita no banco passa por uma operação com inversa, numa transação `IMMEDIATE`.
6. Cor só por variável do tema; nunca hex em `app/src`.
7. Dependência nova só com o motivo escrito no pull request.
8. Teste primeiro: escreva o teste, veja falhar, implemente, veja passar.

## Pronto
Uma tarefa só está pronta quando `scripts/portoes.sh` termina com código 0 **e** o critério da tarefa no plano foi cumprido. Nunca diga "terminei" com portão vermelho; se não conseguir, diga qual portão falhou e por quê.

## Pare e pergunte ao dono quando
- a regra em `docs/sistema/` for ambígua ou contradisser o plano;
- a tarefa pedir mudar um ADR, o modelo de dados ou uma migração já entregue;
- precisar de dependência nova, de `unsafe` ou de desligar um lint;
- o mesmo portão falhar 3 vezes seguidas pelo mesmo motivo.

## Nunca
- `git commit`, `git push`, criar ou trocar branch, `merge`, `rebase`: são do dono.
- Editar `docs/design/tokens.*` à mão (são gerados fora do repositório).
- Tocar em dados reais da cliente.
```

## (b) Prompts-modelo

O dono cola o prompt numa conversa nova (ou o controlador do `subagent-driven-development` o usa para cada agente). Sempre: **uma tarefa por agente** e **revisor em sessão nova**.

### Tarefa do núcleo (Rust)
```text
Tarefa <N> do plano docs/planos/<plano>.md, e só ela.
1. Leia a tarefa, as "Restrições globais" do plano, CLAUDE.md e a regra citada em docs/sistema/.
2. Escreva primeiro os testes da tarefa, com os valores exatos do plano; rode `cargo test -p bosco-nucleo` e mostre a falha.
3. Implemente o mínimo para passar. Funções puras no motor: o estado entra por parâmetro, nada de relógio ou banco.
4. Se a tarefa tem invariante (não perder assunto, aplicar+desfazer = idêntico), acrescente o teste de propriedade com proptest.
5. Rode `scripts/portoes.sh` até ficar verde.
Pare e pergunte se a regra for ambígua. Não faça commit. No fim, liste: arquivos tocados, testes novos, saída final dos portões.
```

### Tarefa de interface (React + Mantine)
```text
Tarefa <N> do plano docs/planos/<plano>.md, e só ela.
1. Leia docs/design/HANDOFF.md (tabela "Componentes → Mantine") e a imagem da tela em docs/design/telas/.
2. Use o componente do Mantine sempre que existir; o visual vem do tema gerado. Componente próprio só se o HANDOFF disser.
3. Dados só pelos comandos tipados de app/src/bindings.ts. Nenhuma regra de negócio na tela: se precisar calcular algo, a tarefa está errada e você para e pergunta.
4. Estado derivado é calculado, não sincronizado por efeito. Sem `any`. Sem hex.
5. Teste com vitest (comportamento) e, se a tarefa pedir, o teste visual.
6. Rode `scripts/portoes.sh` até ficar verde. Não faça commit.
```

### Comando Tauri (ponte)
```text
Tarefa <N>: comando Tauri `<nome>`.
O comando só converte: recebe tipos do núcleo (datas como jiff::civil::Date via serde), chama UMA função de bosco-nucleo e devolve o resultado ou o erro convertido em mensagem para a pessoa (texto do docs/design/mapa-telas.md).
Anote com #[specta::specta], registre no builder e regenere app/src/bindings.ts.
Nada de lógica além da conversão. Teste: um teste de integração que chama o comando com um banco temporário.
Rode `scripts/portoes.sh`. Não faça commit.
```

### Revisor independente (sessão nova)
```text
Você revisa a tarefa <N> do plano docs/planos/<plano>.md. Você não escreveu esse código.
1. Rode `scripts/portoes.sh`. Vermelho = reprovado, sem ler mais.
2. Leia a tarefa no plano e a regra em docs/sistema/. Leia o diff E os arquivos que ele toca (não só o diff).
3. Responda com uma tabela: critério do plano | cumprido? | evidência (arquivo:linha ou teste).
4. Procure, com arquivo:linha:
   Rust: clone() para calar o borrow checker; unwrap/expect fora de teste; unsafe; trait, genérico ou Box<dyn> sem segundo uso; `_ =>` em enum do próprio projeto; #[allow] sem motivo; data como String; escrita no banco fora de uma operação.
   TS/React: regra de negócio na tela; hex; any; useEffect sincronizando o que poderia ser derivado; sobrescrita forçada no Mantine.
   Testes: teste que repete a implementação em vez de checar o resultado; valor do plano trocado por outro.
   Geral: dependência nova sem motivo; nome fora do glossário; código morto ou duplicado.
5. Veredito: APROVADO, ou REPROVADO com a lista do que corrigir. Não corrija você mesmo.
```

### Depurar erro do compilador
```text
Erro do compilador na tarefa <N>. Use a skill superpowers:systematic-debugging.
1. Leia a mensagem inteira e `cargo clippy --explain <lint>` / `rustc --explain <código>` se houver código.
2. Ache a causa, não o sintoma. Proibido como solução: clone() para calar o borrow checker, unwrap, unsafe, #[allow], tipo mais frouxo.
3. Se a causa for desenho (dono de dado errado, vida útil), diga isso e proponha a mudança mínima antes de escrever.
4. Depois do conserto, `scripts/portoes.sh` verde. Se o mesmo erro voltar 3 vezes, pare e explique ao dono.
```

## (c) "Pronto" por tipo de tarefa

| Tipo | Pronto quando (comando) |
|---|---|
| Núcleo (Rust) | `scripts/portoes.sh` = 0; os testes com os valores do plano existem e passam (`cargo test -p bosco-nucleo <nome>`); se há invariante, o teste `proptest` existe |
| Banco / migração | o acima + o teste "banco da versão N abre na N+1" passa |
| Comando Tauri | o acima + `app/src/bindings.ts` regenerado sem diferença (`git diff --exit-code app/src/bindings.ts`) |
| Interface | `scripts/portoes.sh` = 0 (tsc, eslint, vitest, regex de hex); teste visual, se a tarefa pedir |
| Spike | o critério de passa/falha da tabela em [spikes](../stack/spikes.md) medido e registrado nela |
| Plano inteiro | todas as tarefas aprovadas pelo revisor; CI verde no Windows e no Linux; o dono testou |

`scripts/portoes.sh` (criado na tarefa 1 do Plano 1) roda, parando no primeiro erro:

```bash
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
```

Lint de função longa: `clippy::too_many_lines`, limite padrão 100 linhas (`cargo clippy --explain too_many_lines`, conferido na tarefa 1). Auditoria do pnpm, para entrar no `portoes.sh` quando existir `app/`: `pnpm audit --audit-level high` (sai com 1 se houver aviso no nível ou acima; fonte: pnpm.io/cli/audit).

Antes da tarefa 1 existir no repositório, nenhum desses comandos roda. O `cargo deny` e o `pnpm` entram quando as partes deles forem criadas.

## (d) Portões dentro do Claude Code (L13 confirmada)

Proposta para `.claude/settings.json` (versionado; fica no repositório):

```json
{
  "permissions": {
    "deny": [
      "Bash(git commit:*)", "Bash(git push:*)", "Bash(git merge:*)", "Bash(git rebase:*)",
      "Bash(git checkout -b:*)", "Bash(git switch -c:*)", "Bash(git branch:*)"
    ]
  },
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "scripts/hook-portoes.sh" } ] }
    ]
  }
}
```

`scripts/hook-portoes.sh`:

```bash
#!/usr/bin/env bash
# Hook Stop: só deixa o Claude Code encerrar com os portões verdes.
cat > /dev/null  # a entrada do hook não é usada
# Mudança só em docs/ não roda os portões de código.
if [ -z "$(git status --porcelain -- crates app scripts Cargo.toml 2>/dev/null)" ]; then exit 0; fi
if saida=$(scripts/portoes.sh 2>&1); then exit 0; fi
motivo=$(printf '%s' "$saida" | tail -n 40)
jq -n --arg r "Portões vermelhos. Corrija antes de encerrar (ou explique ao dono qual falhou):
$motivo" '{decision: "block", reason: $r}'
```

Por que assim, com fonte em [Claude Code: hooks](https://code.claude.com/docs/en/hooks) e [permissões](https://code.claude.com/docs/en/permissions):
- No hook `Stop`, `"decision": "block"` "prevents Claude from stopping", e `reason` é obrigatório nesse caso [Fato].
- Há um limite: "after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block". Por isso o CLAUDE.md manda, nesse caso, dizer qual portão falhou, em vez de dizer "terminei" [Fato].
- `stop_hook_active` indica que o Claude já está continuando por causa do hook. O script não o usa de propósito: o limite de 8 já impede o laço, e liberar na segunda vez abriria a porta para "terminei" com vermelho [Inferência].
- `Bash(git commit:*)` é sintaxe válida, equivalente a `Bash(git commit *)` [Fato]. A própria doc avisa que uma regra de Bash "isn't a security boundary" (`git -C . commit` escapa). Por isso a regra também está no CLAUDE.md, e o histórico do git mostra quem fez cada commit [Fato].
- O formato exato de `hooks` no `settings.json` acima segue a doc, mas não foi testado: a tarefa 1 confirma com `/hooks` no Claude Code [Inferência].
- `jq` já está instalado nesta máquina (1.8.2).

## Higiene de sessão

- **Uma conversa por plano**, aberta com: "Leia `CLAUDE.md`, `docs/INDEX.md` e `docs/planos/<plano>.md`." Os planos e o vault são a memória entre conversas.
- **Um agente por tarefa** e **revisor em sessão nova** (`superpowers:subagent-driven-development`). O revisor não vê a conversa de quem programou, só o plano e o código.
- **Tamanho da tarefa:** um ciclo de teste, que caiba numa revisão. Diff acima de ~400 linhas é sinal de tarefa grande demais [Hipótese, calibrar no Plano 1].
- **Skills de referência** (as regras do projeto prevalecem): `rust-cli-skills:rust-errors`, `rust-testing` e `rust-idiomatic` para o núcleo; `superpowers:test-driven-development`; `superpowers:systematic-debugging`; MCP `mantine` para a interface.

## O que entra em cada lugar quando o dono disser "pode codar"

| Item | Onde |
|---|---|
| `CLAUDE.md`, `scripts/portoes.sh`, `scripts/hook-portoes.sh`, `.claude/settings.json` | Plano 1, tarefa 1 |
| `jq` | já instalado (1.8.2) |
| Prompts-modelo e definição de pronto | este arquivo (o controlador usa a cada tarefa) |

Related: [Parte A](2026-12-14-auditoria-workflow-e-caminho.md) · [Plano 1](2026-12-14-fundacao-e-spikes.md) · [Workflow](../workflow.md)
