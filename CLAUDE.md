# Bosco — regras para o Claude Code

App de computador para planejar estudos. Stack: Tauri 2, núcleo em Rust (`crates/bosco-nucleo`), SQLite, conector `crates/bosco-mcp`, interface React 19 + Mantine 9 em `app/`.

## Antes de mexer
- Primeira vez no projeto: leia `docs/arquitetura.md` (as partes, o caminho de um clique, onde mexer).
- Regra de comportamento: leia `docs/sistema/` (fonte da verdade) e o plano da tarefa em `docs/planos/`.
- Tela: leia `docs/design/HANDOFF.md` e a imagem em `docs/design/telas/`.
- Nomes vêm de `docs/sistema/glossario.md` (Plano, Fase, Matéria, Fila, Assunto, Tarefa, Bloco...).

## Delegar
Antes de passar qualquer parte a um agente, use a skill `orquestracao-antigravity`. O Antigravity vem primeiro para ler e revisar, sempre por `.claude/scripts/agy-ponte.sh`; nunca rode `agy` direto no projeto.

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

Um plano só termina com o Obsidian (`docs/`) em dia: a arquitetura, a situação de cada regra em `docs/sistema/INDEX.md`, as próximas fatias, e sem nada superado. Um programador novo tem que entender o projeto só lendo `docs/`.

## Pare e pergunte ao dono quando
- a regra em `docs/sistema/` for ambígua ou contradisser o plano;
- a tarefa pedir mudar um ADR, o modelo de dados ou uma migração já entregue;
- precisar de dependência nova, de `unsafe` ou de desligar um lint;
- o mesmo portão falhar 3 vezes seguidas pelo mesmo motivo.

## Nunca
- `git commit`, `git push`, criar ou trocar branch, `merge`, `rebase`: são do dono.
- Editar `docs/design/tokens.*` à mão (são gerados fora do repositório).
- Tocar em dados reais da cliente.
