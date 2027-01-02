---
title: Glossário
date: 2026-12-13
tags: [sistema, glossario]
---

# Glossário

Inclui os nomes das partes que ainda não existem no código; a [tabela do Sistema](INDEX.md#o-que-já-existe) diz quais são.

| Termo | Significado |
|---|---|
| **Plano** | O planejamento de um objetivo (ex.: ENEM 2027): nome, início, fases, eventos e data limite. Um ativo por vez. |
| **Data limite** | O evento obrigatório que fecha o plano (a prova, o fim do semestre). |
| **Fase** | Trecho do plano com tipo próprio (Conteúdo, Só simulados, Folga); muda o que quiser e herda o resto da anterior. |
| **Reta final** | A última fase do plano, quando é do tipo Só simulados. Opcional. |
| **Evento** | Data com nome (prova, entrega, inscrição), do plano todo ou de uma matéria. |
| **Próximo evento relevante** | A fase Só simulados que ainda não começou; senão a data limite. Referência das previsões e das pílulas "N semanas até…". |
| **Tempo livre planejado** | Horas por período que o motor deixa sem assunto novo; absorve atrasos antes de empurrar a fila. Ver **tempo livre**. |
| **Bloco** | Faixa de horário do dia (ex.: Manhã 06:00–10:50). Quantidade e horários configuráveis. |
| **Rotina** | Os blocos, os dias de estudo e o tempo livre que valem de uma data em diante ([Motor](motor.md#rotina-blocos-dias-e-tempo-livre)). |
| **Linha** | O número de um bloco na grade semanal. Nunca muda, mesmo que o bloco mude de posição no dia ([Modelo de dados](modelo-de-dados.md)). |
| **Grade semanal** | O que cada célula (dia × bloco) recebe: matéria, atividade fixa, revisão, simulado ou livre. Pertence a uma fase. |
| **Atividade fixa** | Célula que não vem da fila e volta toda semana no mesmo bloco (ex.: Treino). Dá para [marcar como feita no Hoje](dia-e-tarefas.md#atividade-fixa-no-hoje). |
| **Célula** | Um dia × um bloco da grade. |
| **Matéria** | Nome, ícone e cor escolhidos pela pessoa; tem uma fila. |
| **Matéria apagada** | Matéria com data de exclusão; some dali em diante, e o que foi feito fica ([Motor](motor.md#matéria-apagada)). |
| **Fila** | Os assuntos de uma matéria, em ordem. |
| **Assunto** | Unidade de conteúdo da fila, de uma matéria (escolhida ao criar): tipo (Aula, Questões, Leitura, Projeto), blocos que ocupa, material, prazo opcional. |
| **Parte** | Cada bloco que um assunto ocupa: um assunto de 3 blocos tem as partes 1, 2 e 3, feitas uma a uma. |
| **Curso** | Origem de uma fila, importada de um cronograma (lista colada, planilha, texto ou PDF). |
| **Tarefa** | Um assunto encaixado num bloco de um dia: Pendente, Atual, Feita ou Atrasada. |
| **Atrasada** | Tarefa arrastada de um bloco anterior do mesmo dia. |
| **Tarefa presa** | No código, `Agendada`. Parte de um assunto presa a um dia e bloco, fora do fluxo da fila. Não é arrastada. |
| **Assunto adiado** | Assunto que a pessoa deixou para depois 3 vezes seguidas (planejado: nada conta isso ainda); ganha um card com saídas. Chamado de "assunto emperrado" até 2026-12-14. |
| **Revisão sugerida** | Assunto já visto que o Hoje lembra de rever, no bloco da matéria ou no de Revisão. Vence sem cobrar ([Revisão](revisao.md#sugestões-de-revisão)). |
| **Rever de novo** | Resposta a uma revisão que não ficou boa: o assunto volta na semana seguinte e não vence. Na questão errada, o botão é **Errei de novo**. |
| **Dia completo** | Dia em que todas as tarefas propostas foram feitas no mesmo dia; fica dourado. |
| **Meta** | Prazo de matéria, quantidade por período, nota-alvo ou hábito; cabe, apertada ou estoura. |
| **Pendência** | O que está aberto na página [Pendências](pendencias-notificacoes.md): lembrete ou questão para refazer. |
| **Lembrete** | Algo a fazer com prazo, categoria criada pela pessoa, matéria opcional e, se quiser, repetição; insiste depois do prazo, a não ser que deixe de valer. Não é Tarefa: não vem da fila. No código, `Lembrete` cobre os dois tipos: `Tarefa` (o lembrete comum) e `Questao`. |
| **Questão para refazer** | Uma questão que a pessoa errou e anotou; volta nos blocos de Revisão até ser refeita. |
| **Vez** | A data a que uma conclusão se refere: no lembrete, o dia em que ele cai; na questão, o dia que a tela mostrava ([Pendências](pendencias-notificacoes.md#como-o-prazo-funciona)). |
| **Simulado** | Nos registros, uma vez que a pessoa sentou para fazer uma prova, uma área dela ou uma lista: prova, data, tempo e acertos. Também o nome do dia e do bloco reservados para isso ([Simulados](simulados-e-provas.md)). |
| **Categoria de simulado** | Provas que se comparam (ENEM, Treinamento ENEM): tem áreas, ou nenhuma, e aí tem questões e, se quiser, meta de tempo. Separada da categoria de lembrete. |
| **Área** | Divisão da prova de uma categoria (nome, cor, questões), como as 4 do ENEM. |
| **Edição em níveis** | Mudar a grade com alcance escolhido: só esta semana, até o fim da fase ou daqui pra frente. |
| **Mudança de célula** | Trocar o conteúdo de um bloco na Semana, com um dos três alcances. |
| **Dias trocados** | Dois dias da mesma semana que trocam de lugar inteiros, com as matérias e os assuntos, com um dos três alcances. |
| **Dia de folga** | Um dia marcado na Semana como folga: sem assunto, e gasta o tempo livre da semana. |
| **Dia de revisão** | Um dia sem nada que a pessoa trocou por revisão na Semana: todos os blocos são de Revisão, sem assunto novo. Não muda a fila nem as previsões ([Edição em níveis](edicao-em-niveis.md#o-dia-de-revisão)). |
| **Fase Folga** | Um trecho inteiro do plano sem estudo. Diferente do dia de folga. |
| **Dia livre** | Dia fora dos dias de estudo: sem bloco de matéria. Pode receber matérias numa troca de dias, ou tarefas por [Estudar neste dia](dia-e-tarefas.md#estudar-num-dia-livre). |
| **Tempo livre** | Os minutos por semana sem assunto novo (o tempo livre planejado). Folga, dia de revisão e "Livre" num bloco gastam esse tempo. O dia inteiro sem nada também é tempo livre, e pode virar dia de revisão. |
| **Operação** | Cada mudança registrada no histórico; tudo pode ser desfeito. |
| **Lote** | As operações de uma ação só: gravam todas ou nenhuma, e se desfazem num passo. |

Related: [Sistema](INDEX.md) · [Modelo de dados](modelo-de-dados.md)
