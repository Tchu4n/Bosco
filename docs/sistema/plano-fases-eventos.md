---
title: Plano, fases e eventos
date: 2026-12-13
tags: [sistema, plano, fases, eventos]
---

# Plano, fases e eventos

> [!NOTE]
> **Situação em 2026-12-26:** **em parte.** O assistente cria um plano com data limite e fases, e a fase sem grade própria herda a da anterior. As fases vêm prontas do modelo, e a Configuração [muda o nome, as datas e a reta final](#mudar-o-nome-as-datas-e-a-reta-final). Ainda não existem: dividir o plano (semestres, trimestres, meses, ciclos), mudar as outras fases depois do Começar, fase com atividades, metas ou matérias próprias, eventos, salvar como modelo, duplicar e arquivar.

## Plano

- Tem nome, início e a **data limite** (obrigatória). Mudar uma data recalcula a previsão de todas as matérias ([regras](#mudar-o-nome-as-datas-e-a-reta-final)).
- Começa pelo **modelo ENEM** ou **do zero**. "Salvar como modelo" guarda a estrutura (matérias, blocos, grade, fases, tipos de meta, categorias de simulado), sem o progresso.
- **Duplicar plano** copia fases, grade, metas e filas; só as datas mudam. Serve para refazer um ano.
- Um plano ativo por vez; os outros ficam arquivados, com "Duplicar" e "Abrir".

## Mudar o nome, as datas e a reta final

É o cartão Plano da Configuração. A **reta final** continua sendo uma fase: é a **última** fase do plano, quando é do tipo Só simulados. Uma fase Só simulados no meio (plano importado) é uma fase como as outras.

- **Nome:** até 40 letras, sem ficar vazio; não muda a previsão. Um nome do assistente que já passa de 40 continua valendo; o limite só pega quando a pessoa muda o nome.

| Campo | Quando abre | O que aceita |
|---|---|---|
| Início | até a véspera do primeiro dia do plano; depois, "O plano já começou" | de hoje em diante, antes da reta final e da data limite |
| Data limite | até o dia dela, inclusive; depois, "O plano terminou em 7 nov" | de hoje em diante, depois do início e até 31/12/2150 |
| Reta final | até a véspera da data limite | Sem, ou de amanhã até a véspera da data limite, depois do início |

- **A data limite leva a reta final junto,** com a mesma distância em dias, se ela ainda não começou. Se com isso ela cairia hoje ou antes, ou no início do plano ou antes: "Não sobra tempo antes da reta final", e a pessoa escolhe outra data para ela ou a desliga.
- **Prova adiada durante a reta final:** ela não anda sozinha, e as semanas novas ficam nela. O efeito avisa: "As semanas novas são de reta final. Para voltar a receber assuntos, mude a data dela." Uma data nova, ou a reta final desligada, abre um trecho de conteúdo de amanhã até a nova reta final, ou até a data limite; os dias de reta final que passaram ficam como foram.
- **Fases:** a de Conteúdo antes da reta final estica ou encolhe para encostar nela. Toda fase tem pelo menos um dia, elas ficam em ordem e sem buraco, e a última acaba na data limite. Só a de Conteúdo estica: se a última antes do fim é de outro tipo (Folga, por exemplo), entra depois dela um trecho com o nome da última de Conteúdo. A fase futura que ficaria sem dia sai, com aviso ("A fase 2º semestre sai do plano."); se ela tem grade própria e a seguinte a herdava, a grade passa para a seguinte.
- **Tarefas presas** a um dia que saiu do plano, ou que caiu na nova reta final, voltam para a fila. A folga, o simulado e o dia de revisão marcados ali saem. O efeito diz quantos. As mudanças na grade fora das novas datas ficam guardadas: deixam de valer e voltam se a data voltar.
- **Dois dias trocados** no Calendário, com a reta final ou o fim da fase caindo entre eles, deixam de valer naquela semana, e o efeito diz quais. A troca "Só esta semana" cortada só pela data limite continua, porque a previsão repete a grade depois do plano. Na semana em que a reta final entra: ver [Motor](motor.md#reta-final-numa-semana-com-dois-dias-trocados).
- **O efeito avisa quem deixa de caber,** pelas datas novas, mesmo que a previsão da matéria não mude de dia.
- Menos de 4 semanas entre o início e a data limite: aviso, sem bloquear.
- O passado não muda. Depois da data limite o plano não reabre, e o plano começado não recomeça.

## Fases

Uma fase é um trecho do plano. A pessoa divide o plano por um modelo (Semestres, Trimestres, Meses, Ciclos de N semanas) ou livremente.

| Tipo | O que acontece |
|---|---|
| **Conteúdo** | o motor encaixa assuntos das filas |
| **Só simulados** | sem assunto novo; só simulados (a reta final do ENEM é uma fase assim) |
| **Folga** | sem estudo |

Cada fase pode mudar a grade, as atividades fixas, as metas, as matérias ativas e o tipo. **O que ela não muda, herda da anterior.** A primeira fase define a base.

```mermaid
flowchart LR
    F1["Fase 1 · 1º semestre<br/>define a base:<br/>grade, atividades, metas"] --> F2["Fase 2 · Revisão geral<br/>muda: grade<br/>herda: o resto"]
    F2 --> F3["Fase 3 · Redação<br/>muda: matérias ativas<br/>herda: grade da fase 2"]
    F3 --> F4["Fase 4 · Reta final<br/>tipo Só simulados"]
    F4 --> DL(("★ data limite"))
```

- Fase nova (ao dividir) começa herdando tudo.
- Uma mudança "até o fim da fase" na [edição em níveis](edicao-em-niveis.md) acompanha a fase: se a data de fim ou de início dela mudar, a mudança muda junto. "Daqui pra frente" atravessa as fases de Conteúdo, por cima da grade de cada uma; fase Só simulados ou Folga manda e nada disso vale nela.
- Um plano pode começar no meio do ano: a faixa de fases começa no início do plano.

## Eventos

- Data com nome (prova, entrega, inscrição), do **plano todo** ou de **uma matéria**.
- **Previsão por evento de matéria:** o motor diz se a fila termina antes ("Matemática termina 11 ago, 11 dias antes"). Se não termina, avisa.
- Uma meta de prazo pode apontar para um evento.
- O **próximo evento relevante** (a fase Só simulados que ainda não começou, senão a data limite) é a referência das pílulas "N semanas até…" e da previsão das matérias.
- Evento de matéria aparece no Hoje **só na semana do evento**, como aviso no topo dos blocos.

```mermaid
flowchart TD
    M[Evento de matéria] --> P{A fila da matéria<br/>termina antes?}
    P -->|sim| OK[Previsão: termina N dias antes]
    P -->|não| AV[Aviso na matéria,<br/>no Plano e nas Metas]
    M --> S{É a semana<br/>do evento?}
    S -->|sim| H[Aviso no topo do Hoje]
```

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Metas](metas.md)
