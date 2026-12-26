---
name: orquestracao-antigravity
description: Como dividir trabalho no Bosco entre o Claude Code e o Antigravity (agy), com o Antigravity primeiro para poupar a cota do Claude Code. Use antes de delegar qualquer parte a um agente (explorar muitos arquivos, desenhar uma fatia, revisar tarefa ou plano, depurar algo que resistiu à primeira tentativa, auditar o vault, decidir algo caro de desfazer) e quando o dono falar em agy, Antigravity, Gemini, cota, conselho ou multiagente.
---

# Orquestração com o Antigravity

O Claude Code manda; o Antigravity vem primeiro, **só quando o Claude Code chama**. Nenhum hook, agenda ou CI o aciona. Numa tarefa grande, o Claude Code manda o Antigravity usar os agentes dele, que seguem as mesmas [regras](regras.md) e a mesma [tabela](modelos.tsv).

**Leia [regras.md](regras.md) e [modelos.tsv](modelos.tsv) antes de delegar.** Eles são a fonte única: o script os envia ao Antigravity com `--equipe`.

## Passo a passo

1. Dê a nota (risco, complexidade, dúvida) e escreva ao dono a linha de aviso.
2. Junte as perguntas do mesmo assunto num pedido só. Cada chamada custa perto de 14 mil tokens antes de ler qualquer coisa.
3. Chame a ponte, com o pedido pela entrada padrão. Passe `timeout` de 600000 ao Bash, ou rode em segundo plano.
4. Confira no código o que voltou, antes de repetir ou agir. Procure pelo nome da função: no teste de 2026-12-24 as conclusões estavam certas, mas o número da linha errou por 5 a 20 em arquivos grandes.

| Preciso de | Comando (`.claude/scripts/agy-ponte.sh …`) |
|---|---|
| ler muito código ou desenhar | `consultar explorar 9`, `consultar desenho 8` |
| segunda cabeça num defeito | `consultar depurar 8`, com o sintoma, o que já foi tentado e os arquivos |
| revisar o que ainda não foi para o commit | `revisar 7`; motor, histórico, operações, migração ou segurança: `revisar 9` |
| revisar o plano inteiro | `revisar 9 --base origin/main --equipe` |
| conferir as notas com o código | `auditar-vault 7`; muitas notas: `auditar-vault 10 --equipe` |
| decisão cara de desfazer | `conselho` |
| várias perguntas de arquitetura no mesmo plano | `ancora-iniciar`, depois `ancora-continuar` |
| ver o que resta | `estado-cotas`; o que já foi usado: `.claude/state/agy-uso.jsonl` |

**`--equipe`** só quando há duas ou mais partes grandes e independentes: cada agente dele também gasta a cota. A nota da ordem é o teto da nota das partes. Tem 15 minutos, então rode em segundo plano, e exige 30% de cota do Gemini. O chefe é sempre Gemini, porque só ele escolhe o modelo de cada agente, e só entre os Gemini. Precisa de Claude 5.5 e Gemini juntos? São duas chamadas do Claude Code.

**Conselho:** escreva a sua posição antes de chamar. Depois mostre ao dono a sua, as duas cadeiras e onde discordam. Uma rodada só; quem decide é o dono, se a decisão for dele.

## Quanto custa

As cotas do Antigravity são pequenas. Medido em 2026-12-24: uma revisão (`revisar 7`), um conselho, duas perguntas de arquitetura e uma equipe de três agentes Carbon High gastaram **48% da cota de 5 horas do Gemini**. Só a cadeira do Opus 5.5 gastou 10% da outra cota. Depois, um mapa do código com Sonnet 5.5 (`explorar 6`) gastou 19% dela, e a conferência de uma spec com Opus 5.5 (`desenho 8`), 47%.

- Reserve o Antigravity para a leitura e a revisão que mais poupam o Claude Code, com os arquivos já indicados no pedido.
- Pedido pequeno rende mais. Em 2026-12-26, cinco pedidos com muitos arquivos (`auditar-vault 8`, `depurar 8`, `explorar 9`) passaram do tempo, gastaram 35% da cota do Gemini e não trouxeram nada. Oito pedidos com `consultar explorar 7`, um ou dois arquivos citados cada e a frase "Responda direto, sem abrir outros arquivos" levaram de 34 a 92 segundos e gastaram perto de 1% cada.
- `agy-uso.jsonl` guarda a cota antes de cada chamada; a diferença entre duas linhas é o gasto real. Os tokens anotados são só do chefe, não dos agentes dele.

## Quando a cota acaba

A ponte lê a cota antes de cada chamada e sai com um código:

| Código | O que fazer |
|---|---|
| 0 | conferir e usar |
| 11 (cota) | com `--equipe`, tentar sem ela; senão, fazer com o modelo da coluna `claude_code`, em agente novo |
| 15 (a tabela manda ficar) | o mesmo que 11; `root` = você mesmo, sem agente |
| 10 (ausente, sem login ou pausada) | seguir só com o Claude Code e avisar o dono uma vez |
| 12 (tempo) ou 14 (vazio) | uma nova tentativa com pedido menor; depois, como 11 |

Quando a cota da primeira opção fica abaixo de 30%, a ponte usa a coluna `agy_reserva` se a cota dela estiver mais cheia. Para trocar antes, com o Claude mais cheio: `AGY_COTA_TROCA=50` na frente do comando. **A revisão não tem reserva:** quem escreve é Claude, então Claude 5.5 não vale como outra família.

## O que fica sempre no Claude Code

- Decidir, juntar o trabalho, mexer em arquivos, rodar os portões e falar com o dono.
- **Escrever código.** O Antigravity ainda não escreve. A tabela só muda depois de uma tarefa piloto aprovada pelo dono, com escrita numa cópia e só os arquivos permitidos trazidos de volta.
- Nada da cliente nem dados pessoais no pedido: o texto vai para o Google.

## Segurança

Nunca rode `agy` direto no projeto. O modo "plan" e o `--sandbox` dele não impedem a escrita (testado na versão 1.6.4). A ponte o prende numa caixa que tem uma cópia do que o git conhece, sem o resto do disco, e abre só o chaveiro onde está o login. Se a versão do `agy` mudar, rode `preflight` e `.claude/scripts/testar-agy-ponte.sh`.

Se sair um modelo novo, avise o dono e mude a linha em `modelos.tsv` com ele.
