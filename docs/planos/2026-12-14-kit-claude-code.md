---
title: "Kit do Claude Code para o Bosco"
date: 2026-12-14
tags: [plano, workflow, claude-code]
status: em uso
---

# Kit do Claude Code para o Bosco

Ideia central: o dono não audita, então **um só comando** decide se o trabalho está pronto. O CLAUDE.md, o hook do Claude Code, o CI e o revisor usam esse mesmo comando.

```mermaid
flowchart LR
    S[scripts/portoes.sh] --> H[hook Stop<br/>no Claude Code]
    S --> C[CI no Windows<br/>e no Linux]
    S --> R[revisor:<br/>roda antes de ler]
    S --> M[CLAUDE.md:<br/>pronto = verde]
```

As regras estão no `CLAUDE.md`, na raiz do repositório; os portões, em `scripts/portoes.sh`; e o hook que os roda antes de o Claude Code encerrar, em `.claude/settings.json` e `scripts/hook-portoes.sh`. Esta nota guarda o que não está neles: os prompts e o critério de pronto.

## Prompts-modelo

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

## "Pronto" por tipo de tarefa

| Tipo | Pronto quando (comando) |
|---|---|
| Núcleo (Rust) | `scripts/portoes.sh` = 0; os testes com os valores do plano existem e passam (`cargo test -p bosco-nucleo <nome>`); se há invariante, o teste `proptest` existe |
| Banco / migração | o acima + o teste "banco da versão N abre na N+1" passa |
| Comando Tauri | o acima + `app/src/bindings.ts` regenerado sem diferença (`git diff --exit-code app/src/bindings.ts`) |
| Interface | `scripts/portoes.sh` = 0 (tsc, eslint, vitest, regex de hex); teste visual, se a tarefa pedir |
| Spike | o critério de passa/falha da tabela em [spikes](../stack/spikes.md) medido e registrado nela |
| Plano inteiro | todas as tarefas aprovadas pelo revisor; CI verde no Windows e no Linux; o vault em dia ([workflow](../workflow.md#o-vault)); o dono testou |

## Limites do hook

- Mudança só em `docs/` não roda os portões.
- Depois de 8 bloqueios seguidos o Claude Code encerra mesmo assim ([hooks](https://code.claude.com/docs/en/hooks)). Por isso o `CLAUDE.md` manda dizer qual portão falhou, em vez de dizer "terminei".
- Negar `git commit` nas permissões não é uma barreira de segurança: há formas de escapar da regra. Ela também está no `CLAUDE.md`, e o histórico do git mostra quem fez cada commit.

## Higiene de sessão

- **Uma conversa por plano**, aberta com: "Leia `CLAUDE.md`, `docs/INDEX.md` e `docs/planos/<plano>.md`." Os planos e o vault são a memória entre conversas.
- **Quem faz cada parte** sai da tabela da skill `orquestracao-antigravity`: leitura e revisão vão primeiro ao Antigravity; escrever código fica no Claude Code ([decisão](../decisoes/2026-12-24-orquestracao-multiagente-antigravity.md)).
- **Um agente por tarefa** e **revisor em sessão nova** (`superpowers:subagent-driven-development`). O revisor não vê a conversa de quem programou, só o plano e o código.
- **Tamanho da tarefa:** um ciclo de teste, que caiba numa revisão. Diff acima de ~400 linhas é sinal de tarefa grande demais.
- **Skills de referência** (as regras do projeto prevalecem): `rust-cli-skills:rust-errors`, `rust-testing` e `rust-idiomatic` para o núcleo; `superpowers:test-driven-development`; `superpowers:systematic-debugging`; MCP `mantine` para a interface.

Related: [Workflow](../workflow.md) · [Arquitetura](../arquitetura.md) · [Planos](INDEX.md)
