---
title: Pendências e notificações
date: 2026-12-13
tags: [sistema, pendencias, notificacoes]
---

# Pendências e notificações

> [!NOTE]
> **Situação em 2026-12-24:** **planejado.** Nada disto existe no código; o sino aparece no topo, sem número e sem painel.

## Pendências (lembretes)

- Cada pendência tem **categoria criada pela pessoa** (Questão, Aula, Anki…), data limite, recorrência opcional (diária, semanal, mensal ou texto livre), link ou anexo e, se quiser, uma matéria.
- A lista agrupa por urgência: **Vencem hoje**, **Esta semana**, **Com prazo longo**. Os filtros por categoria mostram a contagem.
- Cada linha mostra a **idade** ("aberta há 2 dias").
- Depois da data limite, a pendência **insiste**: continua avisando até ser feita.
- Uma pendência nasce à mão, de um assunto adiado ou ao não concluir um assunto.

```mermaid
flowchart LR
    N1[Botão Lembrete] --> P[Pendência]
    N2[Assunto adiado:<br/>virar pendência] --> P
    N3[Assunto não concluído:<br/>criar pendência] --> P
    P --> V{Passou da<br/>data limite?}
    V -->|não| L[Lista por urgência]
    V -->|sim| I[Insiste até ser feita]
```

## Notificações

- O **sino** fica na barra superior de toda tela, com o número de não lidas; **pulsa** quando algo vence hoje.
- Abre um painel com abas Não lidas / Todas, marcar uma ou todas como lidas, e atalhos para criar lembrete e ver pendências.
- Geram notificação: pendência que vence, semana reorganizada pelo motor (com Desfazer), aviso de matéria que passa de um evento, meta que estoura.
- Sem plano criado, o sino fica quieto.
- Os lembretes aparecem ao abrir o app. Não há versão de celular (decisão do dono, 2026-12-14).

Related: [Sistema](INDEX.md) · [Revisão](revisao.md) · [Dia e tarefas](dia-e-tarefas.md)
