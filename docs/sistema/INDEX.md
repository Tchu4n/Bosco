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
    CFG[Configuração<br/>filas, grade,<br/>matérias, perfil] --> PLANO
    ROT[Configuração<br/>datas, blocos e eventos] --> PLANO
    PLANO --> MOTOR{{Motor}}
    MOTOR --> DIA[Hoje<br/>blocos e tarefas]
    MOTOR --> CAL[Calendário<br/>semana e mês]
    MOTOR --> METAS[Metas<br/>viabilidade]
    DIA -->|feita, não feita,<br/>arrastada| MOTOR
    CAL -->|simulado, folga, troca,<br/>edição em níveis| MOTOR
    SIM[Simulados<br/>acertos por assunto] --> REV[Revisão sugerida]
    PEND[Pendências] -.assunto adiado.- REV
    DIA --> REV
    IA[IA via MCP] --> OPS[(Operações<br/>e histórico)]
    OPS -.toda mudança.- MOTOR
    classDef futuro stroke-dasharray:6 4
    class METAS,SIM,REV,PEND,ROT futuro
```

As caixas tracejadas ainda não existem no código. Onde cada regra está programada: [mapa do núcleo](../arquitetura.md#mapa-do-núcleo).

## O que já existe

Situação em 2026-12-25. Cada nota começa dizendo o que falta nela.

| Regra | Situação |
|---|---|
| [Motor](motor.md) | pronto, menos a parte B2 (em construção) |
| [Dia e tarefas](dia-e-tarefas.md) | pronto, menos a parte B2 (em construção) |
| [Edição em níveis](edicao-em-niveis.md) | pronto, menos a parte B2 (em construção) |
| [Operações, desfazer e IA](operacoes-desfazer-ia.md) | em parte: falta quase tudo da IA |
| [Assistente inicial](assistente-inicial.md) | em parte: faltam o "Mais detalhes", ligar a IA e importar arquivo |
| [Plano, fases e eventos](plano-fases-eventos.md) | em parte: as datas, os blocos e as fases ainda não mudam depois do Começar |
| [Diagnóstico](diagnostico.md) | em parte: falta a tela |
| [Revisão](revisao.md) | planejado |
| [Metas](metas.md) | planejado |
| [Pendências e notificações](pendencias-notificacoes.md) | planejado |
| [Simulados](simulados-e-provas.md) | planejado |
| [Desempenho](desempenho.md) | planejado |

A ordem do que falta está em [Próximas fatias](../proximas-fatias.md).

## Notas

- [Assistente inicial](assistente-inicial.md): primeiro uso, reta final, tempo livre, Mais detalhes
- [Glossário](glossario.md): o vocabulário do sistema
- [Modelo de dados](modelo-de-dados.md): as peças do sistema e como se ligam
- [Plano, fases e eventos](plano-fases-eventos.md): estrutura do plano, herança entre fases, data limite
- [Motor de reorganização](motor.md): como o plano se reencaixa a cada evento
- [Edição em níveis](edicao-em-niveis.md): grade, dia, semana e o alcance de cada mudança
- [Dia e tarefas](dia-e-tarefas.md): estados da tarefa, arrasto entre blocos, dia completo
- [Revisão](revisao.md): bloco de revisão, sugestões, confirmação, assunto adiado
- [Metas](metas.md): tipos, estados e saídas quando estoura
- [Pendências e notificações](pendencias-notificacoes.md): lembretes, insistência, sino
- [Simulados](simulados-e-provas.md): categorias, partes da prova, nota, nível, diagnóstico
- [Operações, desfazer e IA](operacoes-desfazer-ia.md): a camada única de mudanças
- [Diagnóstico](diagnostico.md): registro de erros que a pessoa manda ao suporte
- [Desempenho](desempenho.md): que dados a tela e as outras vão precisar

## Princípios

1. **Avisa, não bloqueia.** Plano que não cabe, meta que estoura, edição que passa de um evento: aviso em vermelho, e a pessoa segue se quiser.
2. **O passado não muda.** O feito fica registrado na data em que foi feito; o motor só mexe de hoje em diante.
3. **Tudo se desfaz.** Toda mudança, da pessoa ou da IA, é uma operação no histórico; um lote desfaz de uma vez.
4. **Só a matéria afetada se move.** Um atraso empurra a fila daquela matéria, não o plano inteiro.
5. **Nada fixo de um vestibular.** Matérias, fases, eventos, partes da prova e escala de nota são da pessoa; o ENEM é só o modelo pronto.
6. **Sem punição.** Não há sequência de dias; o dia completo fica dourado e os outros ficam como estão.

Related: [Índice](../INDEX.md) · [Arquitetura](../arquitetura.md) · [Mapa das telas](../design/mapa-telas.md)
