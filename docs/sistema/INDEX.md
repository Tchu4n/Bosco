---
title: Sistema — regras e lógica
date: 2026-12-13
tags: [sistema, indice, regras]
---

# Sistema — regras e lógica

Como o Bosco funciona por dentro: as regras em vigor, as lógicas e os diagramas. As telas mostram como cada coisa aparece; estas notas dizem o que acontece. Quando uma regra muda, a nota é reescrita: aqui só fica a regra que vale hoje, já programada ou não.

```mermaid
flowchart LR
    ASS[Assistente inicial<br/>perfil, blocos, grade,<br/>matérias, fases] --> PLANO[Plano]
    CFG[Configuração<br/>filas, grade, matérias,<br/>perfil, datas, blocos] --> PLANO
    EVE[Configuração<br/>eventos] --> PLANO
    PLANO --> MOTOR{{Motor}}
    MOTOR --> DIA[Hoje<br/>blocos e tarefas]
    MOTOR --> CAL[Calendário<br/>semana e mês]
    MOTOR --> METAS[Metas<br/>viabilidade]
    DIA -->|feita, não feita,<br/>arrastada| MOTOR
    CAL -->|simulado, folga, revisão, troca,<br/>edição em níveis| MOTOR
    SIM[Simulados<br/>erros por assunto] --> REV[Revisão sugerida]
    PEND[Pendências] -.assunto adiado.- REV
    PEND -->|questão errada| DIA
    DIA --> REV
    IA[IA via MCP] --> OPS[(Operações<br/>e histórico)]
    OPS -.toda mudança.- MOTOR
    classDef futuro stroke-dasharray:6 4
    class METAS,SIM,REV,EVE futuro
```

As caixas tracejadas ainda não existem no código. Onde cada regra está programada: [mapa do núcleo](../arquitetura.md#mapa-do-núcleo).

## O que já existe

Situação em 2027-01-02. Cada nota começa dizendo o que falta nela.

| Regra | Situação |
|---|---|
| [Motor](motor.md) | pronto |
| [Dia e tarefas](dia-e-tarefas.md) | pronto |
| [Edição em níveis](edicao-em-niveis.md) | pronto |
| [Operações, desfazer e IA](operacoes-desfazer-ia.md) | em parte: falta quase tudo da IA |
| [Assistente inicial](assistente-inicial.md) | em parte: faltam o "Mais detalhes", ligar a IA e importar arquivo |
| [Plano, fases e eventos](plano-fases-eventos.md) | em parte: faltam os eventos e mudar as fases do meio |
| [Diagnóstico](diagnostico.md) | em parte: falta a tela |
| [Revisão](revisao.md) | em parte: a questão errada, as sugestões, os intervalos e o dia de revisão estão prontos; os erros dos simulados e o assunto adiado são planejados |
| [Metas](metas.md) | planejado |
| [Pendências e notificações](pendencias-notificacoes.md) | pronto |
| [Simulados](simulados-e-provas.md) | parte 1 pronta (registrar, tabela e gráfico); parte 2 planejada (cronômetro, erros por assunto) |
| [Desempenho](desempenho.md) | planejado |

A ordem do que falta está em [Próximas fatias](../proximas-fatias.md).

## Notas

- [Assistente inicial](assistente-inicial.md): primeiro uso, reta final, grade do modelo ENEM, aviso de que não cabe, Mais detalhes
- [Glossário](glossario.md): o vocabulário do sistema
- [Modelo de dados](modelo-de-dados.md): as peças do sistema e como se ligam
- [Plano, fases e eventos](plano-fases-eventos.md): estrutura do plano, herança entre fases, data limite
- [Motor de reorganização](motor.md): como o plano se reencaixa a cada evento
- [Edição em níveis](edicao-em-niveis.md): grade, dia, semana e o alcance de cada mudança
- [Dia e tarefas](dia-e-tarefas.md): estados da tarefa, arrasto entre blocos, estudar num dia livre, dia completo
- [Revisão](revisao.md): bloco de revisão, questão errada, sugestões e respostas, intervalos, assunto adiado
- [Metas](metas.md): tipos, estados e saídas quando estoura
- [Pendências e notificações](pendencias-notificacoes.md): lembretes, questão errada, prazo e repetição, sino
- [Simulados](simulados-e-provas.md): categorias e áreas, registros, linhas da tabela, resultado das listas, evolução
- [Operações, desfazer e IA](operacoes-desfazer-ia.md): a camada única de mudanças
- [Diagnóstico](diagnostico.md): registro de erros que a pessoa manda ao suporte
- [Desempenho](desempenho.md): que dados a tela e as outras vão precisar

## Princípios

1. **Avisa, não bloqueia.** Plano que não cabe, meta que estoura, edição que passa de um evento: aviso em vermelho, e a pessoa segue se quiser.
2. **O passado não muda.** O feito fica registrado na data em que foi feito; o motor só mexe de hoje em diante.
3. **Tudo se desfaz.** Toda mudança, da pessoa ou da IA, é uma operação no histórico; um lote desfaz de uma vez.
4. **Só a matéria afetada se move.** Um atraso empurra a fila daquela matéria, não o plano inteiro.
5. **Nada fixo de um vestibular.** Matérias, fases, eventos e categorias e áreas de simulado são da pessoa; o ENEM é só o modelo pronto.
6. **Sem punição.** Não há sequência de dias; o dia completo fica dourado e os outros ficam como estão.

Related: [Índice](../INDEX.md) · [Arquitetura](../arquitetura.md) · [Mapa das telas](../design/mapa-telas.md)
