---
title: "Plano 10: o plano cabe"
date: 2026-12-26
tags: [plano, assistente, motor, cliente]
status: construído e testado no Linux em 2026-12-26; o assistente inicial ainda não foi testado no Windows
---

# Plano 10: o plano cabe

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [ ]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** quem monta o plano no assistente inicial divide o dia como quiser, recebe uma grade em que nenhuma matéria marcada fica esquecida, e é avisado antes do Começar se a lista não couber.

**Arquitetura:** tudo é calculado no núcleo, em `modelos.rs` e `rascunho.rs`. O motor e o banco não mudam. O aviso usa a mesma conta da página Configuração (`rotina::ler`), feita sobre o plano que o rascunho daria.

**Tecnologias:** as de hoje. Nenhuma dependência nova.

**De onde vem:** [auditoria](../auditorias/2026-12-26-estado-do-projeto.md), achados 1 e 2, e a [decisão do dono](../decisoes/2026-12-26-tempo-e-caso-2026.md). Este plano é também o desenho: a mudança de tela é pequena e está descrita em D2, D3 e D4.

## O que já foi provado

Com o motor do app, numa cópia, em 2026-12-26:

- com seis blocos por dia, os 642 assuntos de 2026 terminam até 18/08, com matérias diferentes na tarde ou com uma só (tabela na [decisão](../decisoes/2026-12-26-tempo-e-caso-2026.md));
- a regra da grade (D1) foi testada em 280 combinações: de 3 a 10 blocos por dia, os dois jeitos, com e sem as 4 h livres. Só uma deixou uma matéria sem nenhum assunto: três blocos, todos à noite, uma matéria por noite;
- com um bloco por período, mudar a Revisão para a sexta à noite e Humanas para a quarta à tarde faz Humanas receber assuntos sem atrasar nenhuma outra.

O código da prova está em `.superpowers/sdd/2026-12-26-auditoria-do-projeto/provas/simula/` (fora do GitHub): `dois_casos.rs` e `regra.rs`. É ponto de partida, não código pronto.

**Ainda não provado:** menos de três blocos por dia, a tela e a velocidade da prévia com a conta nova.

## Decisões

- **D1. A grade do ENEM passa a seguir os blocos da pessoa.** Hoje ela só conhece três blocos, e do quarto em diante nascem livres. A regra nova olha o período de cada bloco pela hora em que começa: Manhã antes das 12:00, Tarde antes das 18:00, Noite depois.
  - **Três blocos, um em cada período:** vale a grade da tela aprovada, com duas trocas para Humanas não ficar de fora. Quarta à tarde passa de Revisão a Humanas; sexta à tarde, de Humanas a Linguagens; sexta à noite, de Linguagens a Revisão. **Custo:** a Revisão da semana cai de 4 h para 2 h. Deixá-la na sexta à tarde manteria as 4 h, mas o tempo livre passaria a tirar a manhã de Matemática da sexta, e ela terminaria em 30/08 em vez de 13/07.
  - **Dois blocos por dia,** em qualquer período: Matemática em quatro dias, e Química, Física, Biologia, Linguagens e Humanas uma vez por semana, com Revisão na sexta. Com um bloco só, Matemática todo dia, como hoje; o aviso (D4) diz o que ficou de fora. *(acrescentado na construção: sem isto, quem estuda só à tarde e à noite perderia Matemática)*
  - **Com mais blocos, de segunda a quinta:** Matemática fica com a manhã, ou só com o primeiro bloco do dia se não houver manhã ou se só houver manhã. Linguagens fica com um bloco na segunda: o segundo da manhã, se houver, senão o último do dia. Os outros se dividem entre Química, Física, Humanas e Biologia, na proporção 5, 4, 4 e 3.
  - **Com mais blocos, na sexta:** Matemática na manhã; depois um bloco de Revisão, e o resto alterna Humanas e Linguagens. O tempo livre sai do fim da semana, e assim ele nunca tira o único bloco de uma matéria.
  - **Dia de estudo desmarcado:** a grade se reparte só entre os dias úteis marcados. O primeiro faz o papel da segunda e o último, o da sexta, em que as matérias que ainda não apareceram entram logo depois da Revisão. Se nesse dia só sobrar uma vaga, a matéria que falta fica com ela, e a semana fica sem Revisão. Estar na grade não garante receber assunto: o tempo livre sai dos últimos blocos da semana, e com um dia útil desmarcado, em alguns formatos (como manhã dividida e uma tarde), as 4 h livres do modelo ainda deixam Biologia sem bloco. O aviso de D4 diz isso, e diminuir o tempo livre resolve. *(acrescentado na construção: a revisão mostrou que tirar um dia podia apagar uma matéria)*
  - **Sábado:** Simulado de manhã e à tarde; noite livre. Domingo: livre. Como hoje.
  - Matéria desmarcada continua virando Livre, e matéria acrescentada pela pessoa continua sem bloco na grade. O aviso (D4) passa a dizer isso.
- **D2. Botão Dividir em cada bloco,** no passo 4 do assistente ("Como é o seu dia de estudo?"), ao lado da lixeira. Abre "Em 2 blocos" e "Em 3 blocos": a Tarde das 14:00 às 18:00 vira Tarde 1, Tarde 2 e Tarde 3, com partes iguais, e a pessoa ajusta os horários depois. Hoje isso exige redigitar os horários de todos os blocos seguintes. Só no assistente: na Configuração, dividir mexeria numa grade que já tem tarefas.
- **D3. Escolha "Quando um período tem mais de um bloco",** também no passo 4: **Matérias diferentes** (padrão) ou **Uma matéria só**. Só aparece no modelo ENEM e quando muda a grade: o núcleo compara as duas e responde em `Previa.escolhe_uso`. *(ajustado na construção: a regra era "dois ou mais blocos na tarde ou na noite", e em dias sem manhã, como duas tardes, o botão acendia sem mudar nada; para esses dias, a troca é em Configuração > Grade semanal)* Depois do Começar, cada bloco pode ser trocado em Configuração > Grade semanal, como hoje.
- **D4. Aviso de que não cabe,** sem bloquear. Aparece na prévia, à direita, a partir do passo 4, e no Resumo, com o botão Ajustar, que leva ao passo 4. Textos:
  - "Física e Química passam de 4 de setembro, véspera da reta final. Divida os blocos ou diminua o tempo livre."
  - No plano do zero o conselho é "Divida os blocos, estude em mais dias ou diminua o tempo livre.". No ENEM a grade deixa o domingo livre, então marcar mais dias não resolveria. *(ajustado na revisão final)*
  - "Humanas não termina: faltam blocos na grade.", a frase que a Configuração já usa. Neste caso o conselho termina com "Se ainda faltar, depois do Começar troque um bloco em Configuração > Grade semanal.", a única saída para matéria acrescentada pela pessoa. *(acrescentado na construção)*
  - Em vermelho, como manda o [princípio 1](../sistema/INDEX.md).
  - Sem assuntos no rascunho, não há o que avisar.
- **D5. O modelo continua nascendo com três blocos.** A auditoria recomendava seis, mas o dono decidiu que o tempo é de quem estuda. **Custo:** quem colar uma lista grande vê o aviso e precisa dividir os blocos; são dois cliques por bloco.
- **D6. O cronograma de 2026 vira teste de aceite,** com os assuntos que já estão em `tests/fixtures/enem_medicina.json`. Não é o plano de 2027.
- **D7. Quem faz** está na tabela. A revisão tenta primeiro o Antigravity, pela ponte; sem login ou sem cota, um revisor do Claude Code.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 teste do CI | Sonnet | Sonnet |
| 1 grade · 2 aviso no núcleo | Opus | Opus |
| 3 passo 4 · 4 aviso na tela | Sonnet | Opus |
| 5 revisão final | — | Opus |

Ordem: 0 e 1 juntas; depois 2, 3, 4 e 5, uma por vez.

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- `motor.rs`, as operações e o banco não mudam.
- Um `rascunho.json` gravado pela versão de hoje continua abrindo: campo novo com `#[serde(default)]`, e `VERSAO` continua 1.
- Quem já tem um plano não vê diferença: a grade só é montada no Começar.
- Pare e pergunte ao dono se a tarefa pedir mudança no motor, no banco ou dependência nova.

## Foco da revisão

1. **Matéria do modelo desmarcada** → os blocos dela ficam livres, e as outras não mudam de lugar (tarefa 1).
2. **Só blocos à tarde e à noite, ou só um bloco** → nada quebra, e o que ficar de fora aparece no aviso (tarefas 1 e 2).
3. **Rascunho antigo, começado antes desta versão** → abre com "Matérias diferentes" (tarefa 1).
4. **Dividir um bloco curto demais, ou um cuja hora ainda está errada** → o núcleo recusa e nada some da tela (tarefa 3).
5. **Início no passado** → o aviso conta de hoje, e não do início, como o Hoje vai contar (tarefa 2).

## Tarefa 0: o teste que deixa o CI vermelho

**Arquivos:** `app/tests/semana.spec.ts:391`.

- [x] Reproduzir a falha: rodar só esse teste, repetido 30 vezes, com o processador carregado. Se não falhar aqui, provar a corrida segurando o `setTimeout` da página por 200 ms e registrar isso no relatório.
- [x] Entre o clique e o `type`, esperar o texto ficar todo selecionado: `selectionStart` 0 e `selectionEnd` igual ao tamanho do valor. O app não muda.
- [x] O mesmo teste passa 30 vezes nas condições em que falhava.

## Tarefa 1: a grade segue os blocos

**Arquivos:** `crates/bosco-nucleo/src/modelos.rs`, `rascunho.rs`; testes em `tests/modelos.rs` e `tests/rascunho.rs`.

**Entrega:**

- `pub enum UsoDoPeriodo { #[default] Variado, UmaMateria }`, em `modelos.rs`;
- `Rascunho.uso_do_periodo: UsoDoPeriodo`, com `#[serde(default)]`;
- `modelos::grade(modelo, materias, blocos: &[Bloco], dias, uso)`, no lugar da quantidade de blocos.

- [x] Testes que falham, com letras como no teste de hoje (1 a 6 = Matemática, Física, Química, Biologia, Linguagens, Humanas; uma palavra por dia, de segunda a sexta):
  - três blocos do modelo → `125 134 162 143 15R`;
  - `06:00, 08:25, 14:00, 15:20, 16:40, 19:00`, Variado → `153264 114322 116346 112633 11R656`;
  - os mesmos, UmaMateria → `153333 112222 116666 114443 11R656`;
  - de 3 a 10 blocos, nos dois usos, toda célula tem conteúdo, as seis matérias aparecem na semana e, no Variado, de segunda a quinta, nenhum período de até quatro blocos repete Química, Física, Humanas ou Biologia no mesmo dia. A exceção das três noites fica escrita no teste;
  - Física desmarcada → só as células dela viram Livre;
  - `rascunho.json` sem `uso_do_periodo` → Variado.
- [x] Atualizar `grade_enem_igual_a_tela` e `grade_enem_respeita_dias_e_blocos_escolhidos`: a primeira muda nas três células de D1, e a segunda deixa de esperar o quarto bloco livre.
- [x] Implementar, regenerar `bindings.ts` e atualizar a grade de `app/src/exemplo-assistente.tsx`, que a repete para os testes de tela.

## Tarefa 2: o aviso, no núcleo

**Arquivos:** `crates/bosco-nucleo/src/rascunho.rs`, `app/src-tauri/src/lib.rs`; testes em `tests/rascunho.rs`.

**Entrega:** `Rascunho::previa(&self, agora: DateTime) -> Previa` e `Previa.fim: Option<FimDoPlano>`. O `fim` sai de `rotina::ler` sobre o plano que `Rascunho::operacoes` montaria num banco vazio; é `None` se o rascunho ainda tem erro.

- [x] Testes que falham:
  - **caso de 2026:** os 642 assuntos do fixture nas seis matérias do modelo (História, Filosofia e Sociologia em Humanas; Português em Linguagens), 04/01 a 07/11/2027, seis blocos, 4 h livres, nos dois usos → `passam` e `nao_terminam` vazios, e `termina` até 19/08/2027 *(corrigido na construção: 18/08 era da grade montada à mão; a de D1 põe Biologia na quinta)*;
  - o mesmo com três blocos → `passam` tem Física, Química, Biologia e Humanas, e `nao_terminam` está vazio;
  - matéria acrescentada com um assunto → aparece em `nao_terminam`;
  - sem assuntos → `passam` e `nao_terminam` vazios; com erro de data → `fim` é `None`;
  - o `fim` da prévia é igual ao de `rotina::ler` depois de `criar_plano`, na mesma hora, inclusive com início no passado.
- [x] Implementar e regenerar `bindings.ts`.
- [x] Medir a prévia do caso de 2026 em `--release`. Acima de 100 ms, parar e avisar: ela roda a cada mudança no assistente.

## Tarefa 3: dividir os blocos e escolher o jeito

**Arquivos:** `modelos.rs`, `app/src-tauri/src/lib.rs`, `app/src/componentes/CamposDoDia.tsx`, `app/src/telas/assistente/Dia.tsx`; testes em `tests/modelos.rs` e `app/tests/assistente.spec.ts`.

**Entrega:** `modelos::dividir_bloco(bloco: &Bloco, partes: u8) -> Result<Vec<Bloco>, Erro>` e o comando `dividir_bloco`. `CamposDoDia` recebe `dividir` como opção; sem ela, o botão não aparece, e a Configuração fica como está.

- [x] Testes do núcleo que falham: Tarde 14:00–18:00 em 3 → Tarde 1 14:00–15:20, Tarde 2 15:20–16:40, Tarde 3 16:40–18:00; Manhã 06:00–10:50 em 2 → 06:00–08:25 e 08:25–10:50; quando a conta não é exata, o último fica com a sobra; menos de um minuto por parte, ou fim antes do início → `BlocoInvalido`.
- [x] Testes de tela que falham: dividir a Tarde em 3 mostra cinco blocos, com a Noite no lugar e com as horas dela; dá para fazer tudo pelo teclado; a escolha de D3 só aparece depois da divisão e muda a prévia; se o comando falhar, os blocos continuam e a tela avisa; em Configuração > Blocos e dias não há Dividir.
- [x] O selo de cada bloco segue a hora de início, e não a posição: hoje o segundo bloco sempre ganha o de tarde.
- [x] Implementar com os componentes que já existem.

## Tarefa 4: o aviso na tela

**Arquivos:** `app/src/telas/assistente/Previa.tsx`, `Resumo.tsx`, `textos.ts`, `app/src/exemplo-assistente.tsx`; testes em `app/tests/assistente.spec.ts`.

- [x] Testes que falham: com `fim` que passa, a prévia mostra o aviso no passo 4 e no 5, e não no 3; o Resumo mostra o aviso com Ajustar, que leva ao passo 4; o Começar continua ativo; com tudo cabendo, nenhum aviso; um nome e três nomes saem com a concordância certa; data limite no lugar da reta final, quando não há reta final.
- [x] Implementar com a frase de D4, `lista` e o formato de data que já existem.

## Tarefa 5: revisão, app compilado e notas

- [x] Revisão do conjunto, com o foco acima.
- [x] No app compilado, com dados separados dos do dono: montar o caso de 2026 pelo assistente, nos dois jeitos, a partir dos três blocos; ver o aviso aparecer e sumir; Começar; conferir Hoje, Calendário > Semana e Configuração > Grade semanal com seis blocos por dia, em 1366 × 768 e em 4K.
- [x] Notas: regras "Dia" e "Resumo" de [Assistente inicial](../sistema/assistente-inicial.md); a tabela do modelo onde ela aparece; os três blocos no texto do [modelo de Medicina](../presets/enem-medicina.md), que passa a perguntar como a pessoa divide o dia; `design/mapa-telas.md`; índices e este plano.
- [x] `scripts/portoes.sh` com código 0, `vault_lint` sem erros e `git add`.
- [x] Depois do push do dono: CI verde e instalador do Windows gerado (2026-12-27, `334cb09`).

## Fora deste plano

- O teste no Windows, que depende do dono e continua obrigatório antes de o instalador ir à cliente ([Próximas fatias](../proximas-fatias.md)).
- Os outros achados da auditoria: a questão errada, a reta final personalizada antes do início, o botão "Depois" que apaga a lista, os menus sem função e as notas desatualizadas.
- Dividir um bloco em Configuração, importar a planilha e escolher quantos blocos um assunto ocupa no assistente.

Related: [Planos](INDEX.md) · [Decisão](../decisoes/2026-12-26-tempo-e-caso-2026.md) · [Assistente inicial](../sistema/assistente-inicial.md) · [Motor](../sistema/motor.md)
