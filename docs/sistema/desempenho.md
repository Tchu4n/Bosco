---
title: Desempenho
date: 2026-12-24
tags: [sistema, desempenho, dados]
---

# Desempenho

> [!NOTE]
> **Situação em 2027-01-01:** **planejado.** Não há tela nem código. A duração da feita já é guardada, desde a versão 8 do banco. Esta nota diz que dados ela e outras telas vão precisar, para nada se perder antes (conferido contra os desenhos, a pedido do dono).

Telas: "Desempenho" e "Desempenho — gerar relatório". "Guardado" é o que o banco já guarda.

| O que a tela mostra | De onde vem | Situação |
|---|---|---|
| Ritmo: assuntos concluídos por semana | as feitas, com o dia | guardado, inclusive de matéria apagada |
| Ritmo: ideal e total | assuntos do plano; o de matéria apagada só conta se foi concluído | guardado |
| Previsão e dias de folga | o motor, matéria por matéria | pronto; é a mesma conta de [Quando termina](motor.md#quando-termina) |
| Blocos por dia da semana (% concluídos) | o planejado de cada dia que passou | a mudança na grade e a [rotina](motor.md#rotina-blocos-dias-e-tempo-livre) têm data de início e a matéria, data de saída, então o planejado antigo não muda; o Histórico guarda cada mudança com a hora |
| Questões por semana | quantas questões por dia | não existe; chega com [Metas](metas.md) e [Simulados](simulados-e-provas.md) |
| Acerto por assunto, simulados | erros por assunto | não existe; chega com a parte 2 dos Simulados, e os piores entram nas [sugestões de revisão](revisao.md#erros-dos-simulados). O assunto de matéria apagada continua no banco, então o acerto dele não se perde |
| Horas estudadas (não está no desenho) | os minutos de cada feita | [guardado](modelo-de-dados.md) na feita desde a versão 8; nas de antes, 0 quer dizer a duração do bloco dela naquele dia (uma Atrasada feita antes da versão 8 pode contar menos do que o Hoje mostrou) |

Mudar o horário dos blocos não muda as horas do passado: a feita guarda a própria duração, como a atividade fixa.

As revisões respondidas não aparecem em nenhum gráfico nem no relatório. Os dados ficam guardados, com o assunto, o dia e a resposta, se um dia fizerem falta aqui.

## As outras telas que usam dados

| Tela | O que ela usa | Situação |
|---|---|---|
| Calendário → Mês, dias que passaram | as feitas | guardado; a matéria apagada mantém a cor |
| Calendário → Mês, "Previsão por matéria" (ainda não existe) | o motor | a mesma conta de Quando termina, sem as apagadas |
| Hoje → [Revisão sugerida](revisao.md) | o dia em que cada assunto foi feito (7 e 30 dias, por padrão) e as respostas | guardados, as respostas desde a versão 10 do banco. A sugestão pula matéria apagada |
| Planejamento → [Metas](metas.md), prazo de matéria | a previsão do motor | pronto. A fatia Metas decide o que fazer com a meta de uma matéria apagada |
| Planejamento → Metas e Hoje → "Metas da semana": questões e hábitos | quantas questões, e em que dias o hábito foi cumprido | não existe; chega com Metas |
| Planejamento → Fases | uma grade por fase | a troca sem fim da Grade semanal [passa por cima das fases seguintes](edicao-em-niveis.md#configuração--grade-semanal). Hoje só há uma grade; a fatia das fases tem de decidir isso |
| Simulados | acertos e tempo; depois, cronômetro e erros por assunto | acertos e tempo em construção, em tabelas próprias ([Modelo de dados](modelo-de-dados.md#simulados)); o resto é a parte 2 |
| Pendências → "Assunto adiado" | quantas vezes seguidas o assunto foi adiado | **ninguém conta hoje**: a resposta "A fila anda" grava só que o dia foi respondido. A contagem começa com a fatia [Assunto adiado](revisao.md#assunto-adiado) |
| Hoje → atividade fixa (Treino) | em que dias foi feita | [guardado](dia-e-tarefas.md#atividade-fixa-no-hoje), com a duração do bloco |

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md) · [Spec da Configuração B1](../specs/2026-12-24-configuracao-rotina-design.md#o-que-o-desempenho-vai-precisar) · [Próximas fatias](../proximas-fatias.md)
