---
title: Plano, fases e eventos
date: 2026-12-13
tags: [sistema, plano, fases, eventos]
---

# Plano, fases e eventos

> [!NOTE]
> **Situação em 2026-12-24:** **em parte.** O assistente cria um plano com data limite e fases, e a fase sem grade própria herda a da anterior. As fases vêm prontas do modelo. Ainda não existem: dividir o plano (semestres, trimestres, meses, ciclos), mudar o plano ou as fases depois do Começar, fase com atividades, metas ou matérias próprias, eventos, salvar como modelo, duplicar e arquivar.

## Plano

- Tem nome, início e a **data limite** (obrigatória). Mudar uma data recalcula a previsão de todas as matérias.
- Começa pelo **modelo ENEM** ou **do zero**. "Salvar como modelo" guarda a estrutura (matérias, blocos, grade, fases, tipos de meta, categorias de simulado), sem o progresso.
- **Duplicar plano** copia fases, grade, metas e filas; só as datas mudam. Serve para refazer um ano.
- Um plano ativo por vez; os outros ficam arquivados, com "Duplicar" e "Abrir".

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
- Uma mudança "até o fim da fase" na [edição em níveis](edicao-em-niveis.md) acompanha a fase: se a data de fim dela mudar, a mudança muda junto. "Daqui pra frente" atravessa as fases de Conteúdo, por cima da grade de cada uma; fase Só simulados ou Folga manda e nada disso vale nela.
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
