---
title: Sistema — regras e lógica
date: 2026-12-13
tags: [sistema, indice, regras]
---

# Sistema — regras e lógica

Como o Bosco funciona por dentro: as regras em vigor, as lógicas e os diagramas. As telas mostram como cada coisa aparece; estas notas dizem o que acontece. Quando uma regra muda, a nota é reescrita: aqui só fica o que vale hoje.

```mermaid
flowchart LR
    CFG[Configuração<br/>perfil, blocos, grade,<br/>matérias, filas, revisão] --> PLANO[Plano<br/>fases e eventos]
    PLANO --> MOTOR{{Motor}}
    CFG --> MOTOR
    MOTOR --> DIA[Hoje<br/>blocos e tarefas]
    MOTOR --> CAL[Calendário<br/>semana, mês, ano]
    MOTOR --> METAS[Metas<br/>viabilidade]
    DIA -->|feita, não feita,<br/>arrastada| MOTOR
    CAL -->|simulado, folga, troca,<br/>edição em níveis| MOTOR
    SIM[Simulados<br/>acertos por assunto] --> REV[Revisão sugerida]
    PEND[Pendências] -.assunto adiado.- REV
    DIA --> REV
    IA[IA via MCP] --> OPS[(Operações<br/>e histórico)]
    OPS -.toda mudança.- MOTOR
```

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
- [Diagnóstico](diagnostico.md): registro de erros que a pessoa manda ao suporte (proposta)

## Princípios

1. **Avisa, não bloqueia.** Plano que não cabe, meta que estoura, edição que passa de um evento: aviso em vermelho, e a pessoa segue se quiser.
2. **O passado não muda.** O feito fica registrado na data em que foi feito; o motor só mexe de hoje em diante.
3. **Tudo se desfaz.** Toda mudança, da pessoa ou da IA, é uma operação no histórico; um lote desfaz de uma vez.
4. **Só a matéria afetada se move.** Um atraso empurra a fila daquela matéria, não o plano inteiro.
5. **Nada fixo de um vestibular.** Matérias, fases, eventos, partes da prova e escala de nota são da pessoa; o ENEM é só o modelo pronto.
6. **Sem punição.** Não há sequência de dias; o dia completo fica dourado e os outros ficam como estão.

Related: [Índice](../INDEX.md) · [Mapa da configuração](../design/mapa-telas.md)
