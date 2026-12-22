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
| **Atual** | a primeira tarefa aberta do bloco de agora que não é Atrasada; a pílula conta o tempo desde o começo do bloco ("0:32 de 1h10") e continua depois da duração. O relógio grande do Hoje mostra só a hora |
| **Feita** | concluída; continua visível, riscada |
| **Atrasada** | veio arrastada de um bloco anterior do mesmo dia (contorno laranja, bonequinho correndo) |

## Arrasto entre blocos

Decisão D3 do Plano 3, 2026-12-21.

- Tarefa aberta quando o bloco acaba aparece no **próximo bloco do mesmo dia** como Atrasada. O arrasto é calculado na hora de desenhar o Hoje; nada é gravado. Se o bloco que acabou é o último do dia, a tarefa fica nele e vai para o "Ficou de ontem" no dia seguinte.
- Um toast avisa uma vez por tarefa, com os nomes como a pessoa os escreveu: "Manhã não terminou · Cálculo mental foi para Tarde". Ele espera a janela "Ficou de ontem" fechar, e sai da fila se a tarefa deixou de estar arrastada.
- O **Desfazer** do toast prende a tarefa no bloco de onde ela saiu (grava uma tarefa presa). Ela não é mais arrastada, e o Ctrl+Z desfaz isso.
- Toda tarefa presa a um dia e bloco (pelo Desfazer, pelo "Ficou de ontem" ou por um dia escolhido) fica no bloco dela e não é arrastada; se ficar aberta, volta no "Ficou de ontem".
- A Atrasada diz "Arrastada de <Bloco> · <duração>" e entra na conta do bloco. A duração de uma tarefa é a do bloco para o qual ela foi planejada, mesmo depois de marcada como feita em outro bloco.
- O bloco para o qual uma feita foi planejada não depende de onde ela foi marcada: as feitas do dia de uma matéria ocupam, na ordem da fila, os blocos dessa matéria no dia. Assim, com a matéria na Manhã e na Tarde, a Atrasada da Manhã feita na Tarde devolve a Manhã, e a tarefa da Tarde continua a Atual, sem novo arrasto.
- Se o bloco passa a ter mais tarefa do que tempo, o rodapé avisa com o ícone de alerta: "4h50 de 4h00 — 50 min a mais". É aviso, não trava.
- A Atrasada marcada como feita fica feita no bloco em que foi marcada.

## Fim do dia com tarefa aberta

Decisão do dono em 2026-12-14. Tela: "Hoje — ficou de ontem".

- Na próxima abertura do Bosco, ou quando a data muda com o app aberto, a janela **Ficou de ontem** pergunta, para cada tarefa aberta, para onde ela vai:
  - **No próximo tempo livre:** o primeiro tempo livre planejado ou dia livre que vier. A fila não muda;
  - **Num dia que eu escolher:** dia e bloco escolhidos pela pessoa;
  - **A fila anda:** volta para o início da fila da matéria, e a previsão da matéria recua.
- Conta como aberta o que o motor punha naquele dia, mais as tarefas presas a ele, menos o que foi feito, em todos os dias depois do último já respondido (sem resposta nenhuma, só ontem; no máximo os últimos 14 dias). Decisão D4 do Plano 3.
- Marcar uma tarefa ou criar assunto, quando nenhum dia passado ficou aberto, grava no mesmo lote que os dias até ontem estão respondidos: um assunto criado depois nunca aparece aberto num dia que já passou.
- O próximo tempo livre é o primeiro bloco liberado pelo tempo livre, de agora em diante e ainda não terminado, ou o primeiro bloco de um dia fora dos dias de estudo, o que vier antes. Uma tarefa presa num dia fora dos dias de estudo aparece no Hoje desse dia.
- "Num dia que eu escolher" vale de hoje até a data limite, sem os blocos de hoje que já acabaram (ficam desabilitados); se o bloco já tem tarefa, aparece um aviso vermelho e a escolha continua possível.
- O aviso Info só mostra o efeito que o núcleo calculou: enquanto calcula, ou com a escolha sem data, fica vazio; se a escolha não pode ser gravada, diz por quê.
- Cada opção mostra o efeito antes de aplicar ("Matemática termina 1 dia depois"), comparado com o plano em que a tarefa tivesse sido feita. Uma tarefa presa num bloco da própria matéria ocupa o lugar do próximo assunto, e a fila dela anda um bloco depois; o efeito mostra isso.
- Se não houver tempo livre até a data limite, a primeira opção aparece com aviso, mas segue disponível (avisa, não bloqueia): escolhida, a tarefa volta para a fila ("Não há tempo livre até a data limite: a tarefa volta para a fila.").
- Já vem marcada "No próximo tempo livre" quando existe tempo livre; senão, "A fila anda".
- Fechar a janela no X equivale a "A fila anda", a regra antiga.
- "Não perguntar de novo" grava a escolha como padrão, que pode ser mudado em Configuração. Fica escondido até a Configuração existir (Plano 5).
- Uma tarefa aberta que já estava presa a um dia é solta antes de ir para o destino escolhido.
- A resposta grava até que dia o "Ficou de ontem" foi respondido, no mesmo lote.
- Tudo pode ser desfeito.

## Dia completo

- **Tudo o que foi proposto para o dia, concluído no mesmo dia** → mensagem de parabéns com uma frase de uma figura, e o dia fica **dourado** no calendário do Mês. Conta tudo o que o Hoje mostra, Atrasadas e tarefas presas incluídas; um dia sem tarefa nunca fica dourado.
- O dourado é gravado no mesmo lote da marcação que fecha o dia; desmarcar no mesmo dia ou desfazer tira o dourado. A janela abre uma vez, na marcação (D6 do Plano 3).
- A frase vem de uma lista curta de frases de domínio público, escolhida pelo dia; a citação do Hoje usa a mesma lista.
- Arrastar entre blocos do mesmo dia não tira o dourado; só conta o fim do dia.
- Não há contador de dias seguidos, e os dias não completos não ganham marca.

## Outros avisos do Hoje

- **Saudação** com o nome do Perfil e uma frase de contexto do momento do dia, mais uma citação do dia.
- **Aniversário:** na primeira abertura do dia do aniversário, uma mensagem aparece uma vez, sobre o Hoje.
- **Semana de evento de matéria:** aviso no topo dos blocos.
- **Revisão sugerida** dentro do bloco de revisão (ver [Revisão](revisao.md)).
- O Hoje não tem gráficos.

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Revisão](revisao.md) · [Pendências e notificações](pendencias-notificacoes.md)
