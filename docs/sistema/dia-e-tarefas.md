---
title: Dia e tarefas
date: 2026-12-13
tags: [sistema, hoje, tarefas]
---

# Dia e tarefas

O Hoje mostra os blocos do dia (ex.: Manhã, Tarde, Noite), cada um com suas tarefas. O bloco em andamento fica em destaque ("agora").

## Estados da tarefa

```mermaid
stateDiagram-v2
    [*] --> Pendente
    Pendente --> Atual: o bloco começa e é a próxima
    Atual --> Feita: marcada como feita
    Pendente --> Feita: marcada como feita
    Atual --> Atrasada: o bloco acabou aberta
    Pendente --> Atrasada: o bloco acabou aberta
    Atrasada --> Feita: marcada no bloco seguinte
    Atrasada --> Pergunta: o dia acabou aberta
    Pendente --> Pergunta: o dia acabou aberta
    Pergunta --> TempoLivre: no próximo tempo livre
    Pergunta --> DiaEscolhido: num dia que eu escolher
    Pergunta --> NaFila: a fila anda
    TempoLivre --> [*]
    DiaEscolhido --> [*]
    NaFila --> [*]: volta ao início da fila
    Feita --> [*]
```

| Estado | O que significa |
|---|---|
| **Pendente** | ainda não começou |
| **Atual** | a que está sendo feita agora, com cronômetro ("0:32 de 1h10") |
| **Feita** | concluída; continua visível, riscada |
| **Atrasada** | veio arrastada de um bloco anterior do mesmo dia (contorno laranja, bonequinho correndo) |

## Arrasto entre blocos

- Tarefa aberta quando o bloco acaba vai para o **próximo bloco do mesmo dia**, e um toast avisa com **Desfazer** ("Manhã não terminou · Cálculo mental foi para a tarde").
- Se o bloco passa a ter mais tarefa do que tempo, o rodapé fica vermelho ("4h50 de 4h00 — passou 50 min"). É aviso, não trava.
- O arrasto entre blocos do mesmo dia continua automático, com toast e Desfazer.

## Fim do dia com tarefa aberta

Decisão do dono em 2026-12-14. Tela: "Hoje — ficou de ontem".

- Na próxima abertura do Bosco, a janela **Ficou de ontem** pergunta, para cada tarefa aberta, para onde ela vai:
  - **No próximo tempo livre:** o primeiro tempo livre planejado ou dia livre que vier. A fila não muda;
  - **Num dia que eu escolher:** dia e bloco escolhidos pela pessoa;
  - **A fila anda:** volta para o início da fila da matéria, e a previsão da matéria recua.
- Cada opção mostra o efeito antes de aplicar ("Matemática termina 1 dia depois"). Se não houver tempo livre até o próximo evento relevante, a primeira opção aparece com aviso, mas segue disponível (avisa, não bloqueia).
- Já vem marcada "No próximo tempo livre" quando existe tempo livre; senão, "A fila anda".
- Fechar a janela no X equivale a "A fila anda", a regra antiga.
- "Não perguntar de novo" grava a escolha como padrão, que pode ser mudado em Configuração.
- Tudo pode ser desfeito.

## Dia completo

- **Tudo o que foi proposto para o dia, concluído no mesmo dia** → mensagem de parabéns com uma frase de uma figura, e o dia fica **dourado** no calendário.
- Arrastar entre blocos do mesmo dia não tira o dourado; só conta o fim do dia.
- Não há contador de dias seguidos, e os dias não completos não ganham marca.

## Outros avisos do Hoje

- **Saudação** com o nome do Perfil e uma frase de contexto do momento do dia, mais uma citação do dia.
- **Aniversário:** na primeira abertura do dia do aniversário, uma mensagem aparece uma vez, sobre o Hoje.
- **Semana de evento de matéria:** aviso no topo dos blocos.
- **Revisão sugerida** dentro do bloco de revisão (ver [Revisão](revisao.md)).
- O Hoje não tem gráficos.

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Revisão](revisao.md) · [Pendências e notificações](pendencias-notificacoes.md)
