---
title: "Spec: Revisão"
date: 2027-01-01
tags: [spec, revisao, hoje]
status: aprovada em 2027-01-01, com o dia de revisão; construída
---

# Revisão

No teste de [2026-12-27](../auditorias/2026-12-27-teste-no-windows.md), a cliente disse o mínimo para começar a usar: pendências, revisão e simulado. [Pendências](2026-12-27-pendencias-design.md) está pronta. Esta é a segunda; Simulados vem em seguida.

## Intenção

A pessoa vê um assunto novo atrás do outro e não volta aos da semana passada. Com esta parte, o Hoje lembra o que revisar, na hora em que ela já está naquela matéria.

Três fatos guiam o desenho:

- **Ela revisa dentro do bloco da matéria.** Depois da aula e das questões do dia, pega o que viu na semana anterior naquela matéria.
- **Se não fixou, volta na semana seguinte,** quantas vezes precisar.
- **Quatro revisões por assunto não aconteceram.** A planilha de 2026 tem quatro colunas de revisão por linha, e nenhuma foi marcada em 150 linhas, 29 delas com aula, teoria e exercícios feitos. Com 642 assuntos, seriam 2.568 revisões.

Por isso o Bosco sugere pouco e não cobra dívida.

## Metas, não-metas, anti-metas

- **Metas:**
  - sugerir no Hoje, no bloco da matéria, o que foi visto na semana passada;
  - usar também o bloco de Revisão, depois das questões erradas;
  - trazer de volta na semana seguinte o que não ficou bom;
  - deixar a pessoa mudar os intervalos.
- **Não-metas:**
  - sugerir pelos erros dos simulados: entra com a fatia Simulados, na frente das outras;
  - o "assunto adiado" 3 vezes: precisa que o motor conte adiamentos;
  - marcar uma revisão para outro dia;
  - mini simulado do que já foi visto.
- **Anti-metas:**
  - lista de revisões atrasadas que só cresce;
  - tomar o lugar de um assunto novo ou mudar uma previsão.

## Como fica no Hoje

```text
┌ Tarde 1 ───────────────────────────────────────────────┐
│ ◯ Fundamentos da termologia           [Física]  1h20    │
│                                                         │
│ Para revisar                                            │
│ ◯ Dilatação linear     vista há 7 dias  [Rever de novo] ✕│
│ ◯ Escalas termométricas vista há 8 dias [Rever de novo] ✕│
└─────────────────────────────────────────────────────────┘
```

- **No bloco de uma matéria:** até 2 assuntos dessa matéria, embaixo das tarefas. Vale a matéria que a grade de hoje dá ao bloco, não a da tarefa arrastada para ele.
- **No bloco de Revisão:** primeiro as questões erradas, como hoje. Se sobrar vaga até completar 5 linhas, entram assuntos das matérias sem bloco hoje, com a pílula da matéria.
- **Círculo:** revisei.
- **Rever de novo:** não ficou bom. Volta na semana seguinte.
- **✕ (Não precisa):** dispensa esta revisão. A próxima do mesmo assunto continua valendo.
- **Depois de responder,** a linha sai, a próxima sugestão entra, e a resposta vai para a linha fechada "3 respondidas hoje", onde dá para desmarcar. É o que já acontece com a questão errada, também no foco do teclado e no texto cortado com "…".
- **Não deu tempo:** nada a fazer.

As três ações têm aviso com Desfazer e linha no Histórico: "Revisou Dilatação linear", "Vai rever Dilatação linear", "Dispensou a revisão de Dilatação linear".

## Regras

1. **Assunto visto** é o que tem todas as partes feitas. Conta a data mais recente entre elas. Desmarcar uma parte tira a sugestão; marcar de novo recomeça a conta pela data nova.
2. **Quando volta:** 7 e 30 dias depois, por padrão.
3. **Cada sugestão vale 7 dias corridos,** contado o primeiro, ou até abrir a próxima do mesmo assunto. Passou, sai sem cobrar.
4. **Uma resposta vale para as sugestões do assunto que já tinham aberto** naquele dia. As que ainda vão abrir continuam.
5. **Rever de novo** volta na segunda-feira seguinte, como a questão errada, e não vence: fica até ser revisto ou dispensado. Enquanto espera, o assunto não ganha outra sugestão.
6. **Ordem:** primeiro o "Rever de novo", pelo clique mais antigo; depois a que vence antes; no empate, a ordem das matérias na Configuração e a da fila.
7. **Mais de um bloco no dia,** da mesma matéria ou de Revisão: a lista é uma só e aparece no bloco em andamento; antes ou entre eles, no próximo; depois do último, nele. É a regra das questões. Um assunto aparece num lugar só por dia.
8. **Só em dia de estudo.** O dia livre trocado com um de estudo conta; o de "Estudar neste dia", folga, simulado, reta final e fora do plano não mostram sugestão. O [dia de revisão](#dia-de-revisão) mostra. O bloco que o tempo livre deixou sem assunto não recebe sugestão, e a matéria dele conta como sem aquele bloco. O "Rever de novo" espera.
9. **Não muda** fila, grade, previsão, dia dourado, "Ficou de ontem" nem o sino, e não é recusada por haver "Ficou de ontem" sem resposta. O tempo dela não entra na conta do bloco.
10. **Matéria apagada** esconde as sugestões; trazê-la de volta pelo Histórico as devolve. O assunto só pode ser apagado depois de desmarcado, e leva as respostas junto: um assunto novo nunca herda as de outro. Trocar o plano inteiro troca também as respostas e os intervalos.

## Dia de revisão

Pedido do dono em 2027-01-01: o descanso fica vazio, mas a pessoa pode trocá-lo por revisão quando quiser.

**Dia sem nada é tempo livre.** É o dia em que nenhum bloco tem assunto, atividade fixa, revisão ou simulado: um sábado fora dos dias de estudo, ou um dia de estudo que ficou todo vazio. Nele o Bosco não sugere nada sozinho.

- **Como trocar o dia:** Calendário > Semana, clique no nome do dia, opção **Dia de revisão**. Ela aparece nos dias sem nada, de hoje até a data limite, em fase de Conteúdo. Grava na hora, com aviso, Desfazer e linha no Histórico, como Folga e Simulado. Para voltar, escolher "Dia livre" ou "Dia normal" no mesmo menu.
- **Como trocar só um bloco:** já existe. Num dia de estudo, o menu do bloco tem a opção Revisão.
- **No Hoje,** todos os blocos daquele dia são de Revisão. Valem as regras de sempre: questões erradas primeiro, até 5 linhas por vez, a lista no bloco em andamento. Como nenhuma matéria tem bloco, entram assuntos de todas.
- **Vale só naquela data.** Não muda fila, grade nem previsão, e não empurra o descanso para outro dia.
- **Não recebe assunto novo:** "Estudar neste dia…" não abre nele, e o "Ficou de ontem" não o oferece como próximo tempo livre.

## Configuração > Revisão

A seção deixa de ser "Em breve" e ganha o cartão **Intervalos das revisões**: um campo por revisão, em dias, de 1 a 365, em ordem crescente, até 6. Dá para acrescentar e tirar. Sem nenhum, o Bosco só traz o "Rever de novo". Mudar os intervalos vale na hora para tudo o que já foi visto; por isso um assunto já revisado pode voltar uma vez a mais. Entra no Histórico e se desfaz.

O cartão "Ordem das sugestões" do desenho espera a fatia Simulados, que traz a outra fonte.

## O banco muda

Passa à versão 10: uma tabela com cada resposta (assunto, dia e qual foi) e os intervalos do plano. O plano de hoje entra com 7 e 30. Como nas outras vezes, o app e o `bosco-mcp` são trocados juntos.

## Caminhos considerados

- **Só no bloco de Revisão,** como as [regras](../sistema/revisao.md) dizem. Costuma haver um por semana, já ocupado pelas questões erradas, e não é como a cliente revisa.
- **Cada revisão vira tarefa com data,** como no desenho ("Marcar esta revisão?"). Cria dívida e disputa lugar com assunto novo.
- **Sugestão no bloco da matéria, que passa sozinha (escolhido).** Usa o momento em que ela já está na matéria. Em troca, um assunto pode passar sem revisão, e o Bosco não avisa.

## O que muda em relação às telas e às regras

| Onde | Antes | Aqui |
|---|---|---|
| Hoje | pílula com ✕ e a janela "Marcar esta revisão?" | linha com círculo, igual à da questão, sem janela |
| Hoje | questão errada também no bloco da matéria | continua só no bloco de Revisão |
| Regra dos intervalos | 1, 7, 15 e 30 dias, contados da aula | 7 e 30, contados da última parte feita |
| Regra das pendentes | as que passaram do dia continuam na lista | saem depois de 7 dias |
| Regra dos dias seguidos | o mesmo assunto não é sugerido em dias seguidos | fica à vista até ser respondido ou vencer |
| Regra das sugestões | só no bloco de Revisão | no bloco da matéria e no de Revisão |
| Configuração, Revisão | intervalos e ordem | só intervalos |
| Calendário, menu do dia | livre ou normal, simulado e folga | também dia de revisão, nos dias sem nada |

## Como saber que está pronto

- Um assunto terminado na segunda, 4 de janeiro, aparece a partir da segunda, 11, no bloco da matéria, e some na segunda, 18.
- "Rever de novo" na quarta, 13, volta na segunda, 18, e continua nas semanas seguintes até ser revisto ou dispensado.
- Com três questões erradas, o bloco de Revisão mostra as três e até dois assuntos.
- Com os 642 assuntos do modelo, nenhum bloco de matéria mostra mais de 2 sugestões. Parando de estudar por 37 dias, só sobra o "Rever de novo".
- Um assunto de duas partes feitas fora de ordem conta pela data mais recente.
- Um teste com sorteio responde das três formas, muda os intervalos e desfaz, e a fila, a previsão, os dias dourados e o "Ficou de ontem" não mudam.
- Desfazer, Refazer e a linha do Histórico funcionam nas três ações, também depois de fechar e abrir o app.
- Um sábado livre vira dia de revisão, mostra as questões e os assuntos de todas as matérias, e nenhuma previsão muda. Desfazer o devolve.
- Funciona só com o teclado e em 1280×720.

## Decisões aprovadas pelo dono em 2027-01-01

1. **No bloco da matéria,** e não só no de Revisão.
2. **7 e 30 dias** no lugar de 1, 7, 15 e 30. Dá para voltar às quatro em Configuração.
3. **Sugestão que passa sem cobrar.**
4. **O banco passa à versão 10.**

Related: [Revisão](../sistema/revisao.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Pendências, a spec](2026-12-27-pendencias-design.md) · [Simulados](../sistema/simulados-e-provas.md) · [Próximas fatias](../proximas-fatias.md)
