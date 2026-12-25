---
title: Desempenho
date: 2026-12-24
tags: [sistema, desempenho, dados]
---

# Desempenho

> [!NOTE]
> **Situação em 2026-12-24:** **planejado.** Não há tela nem código. Esta nota diz que dados ela e outras telas vão precisar, para nada se perder antes (conferido contra os desenhos, a pedido do dono).

Telas: "Desempenho" e "Desempenho — gerar relatório". "Guardado" é o que o banco já guarda; a [matéria apagada](motor.md#matéria-apagada) é planejada (Plano 6).

| O que a tela mostra | De onde vem | Situação |
|---|---|---|
| Ritmo: assuntos concluídos por semana | as feitas, com o dia | guardado, inclusive de matéria apagada |
| Ritmo: ideal e total | assuntos do plano; o de matéria apagada só conta se foi concluído | guardado |
| Previsão e dias de folga | o motor, matéria por matéria | pronto; é a mesma conta de [Quando termina](motor.md#quando-termina) |
| Blocos por dia da semana (% concluídos) | o planejado de cada dia que passou | a mudança na grade tem data de início e a matéria, data de saída, então o planejado antigo não muda; o Histórico guarda cada mudança com a hora |
| Questões por semana | quantas questões por dia | não existe; chega com [Metas](metas.md) e [Simulados](simulados-e-provas.md) |
| Acerto por assunto, simulados | erros por assunto | não existe; chega com Simulados. O assunto de matéria apagada continua no banco, então o acerto dele não se perde |
| Horas estudadas (não está no desenho) | a duração do bloco no dia em que foi feito | a feita não guarda a duração |

> [!WARNING]
> **A Configuração B2, que muda os horários dos blocos, precisa passar a guardar a duração da feita.** Sem isso, as horas do passado mudam junto. A atividade fixa feita já nasce com a duração (planejado, Plano 6).

## As outras telas que usam dados

| Tela | O que ela usa | Situação |
|---|---|---|
| Calendário → Mês, dias que passaram | as feitas | guardado; a matéria apagada mantém a cor |
| Calendário → Mês, "Previsão por matéria" (ainda não existe) | o motor | a mesma conta de Quando termina, sem as apagadas |
| Hoje → [Revisão sugerida](revisao.md) | o dia em que cada assunto foi feito (1, 7, 15 e 30 dias) | guardado. A sugestão tem de pular matéria apagada |
| Planejamento → [Metas](metas.md), prazo de matéria | a previsão do motor | pronto. A fatia Metas decide o que fazer com a meta de uma matéria apagada |
| Planejamento → Metas e Hoje → "Metas da semana": questões e hábitos | quantas questões, e em que dias o hábito foi cumprido | não existe; chega com Metas |
| Planejamento → Fases | uma grade por fase | a troca sem fim da Grade semanal [passa por cima das fases seguintes](edicao-em-niveis.md#configuração--grade-semanal). Hoje só há uma grade; a fatia das fases tem de decidir isso |
| Simulados e cronômetro | acertos, tempo e erros por assunto | não existe; chega com Simulados, em tabelas próprias |
| Pendências → "Assunto adiado" | quantas vezes seguidas o assunto foi adiado | **ninguém conta hoje**: a resposta "A fila anda" grava só que o dia foi respondido. A contagem começa quando a fatia [Revisão](revisao.md#assunto-adiado) existir |
| Hoje → atividade fixa (Treino) | em que dias foi feita | hoje não aparece nem pode ser marcada; [entra no Plano 6](dia-e-tarefas.md#atividade-fixa-no-hoje) |

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md) · [Spec da Configuração B1](../specs/2026-12-24-configuracao-rotina-design.md#o-que-o-desempenho-vai-precisar) · [Próximas fatias](../proximas-fatias.md)
