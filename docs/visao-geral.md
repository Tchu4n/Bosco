---
title: Visão geral
date: 2026-12-08
tags: [visao, produto]
---

# Visão geral

## O que é

Um app de planejamento de estudos que monta o ano inteiro (macro) e a semana/dia (micro), e **se reorganiza sozinho** quando acontece um imprevisto. Objetivo central: *a pessoa gasta tempo estudando, não se organizando para estudar.*

## Para quem

- **Caso principal e primeiro:** Fulana, estudando para o ENEM 2027 (início em janeiro/2027, prova na 1ª semana de novembro).
- **Depois:** qualquer estudo (outro vestibular, um curso online, um semestre de faculdade). Por isso tudo que é específico dela (matérias, cores, cursos, blocos, fases, eventos, categorias) é **configuração**, nunca código fixo.

## Por quê

Em 2026 o plano dela era um cronograma fechado em planilha. Imprevistos quebravam tudo e reorganizar exigia reescrever à mão todas as semanas seguintes. Lembretes ("refazer questão errada", "Treinamento Enem segunda", "isoladas") viviam em observações soltas e eram esquecidos.

## Hierarquia de planejamento

```mermaid
flowchart TD
    A[Plano<br/>ex.: ENEM 2027<br/>fechado pela data limite] --> F[Fases<br/>conteúdo · só simulados · folga]
    A --> MC[Eventos<br/>provas, entregas]
    F --> W[Semana<br/>grade semanal da fase]
    W --> D[Dia<br/>normal · simulado · folga · revisão]
    D --> B[Blocos do dia<br/>configuráveis, ex.: manhã/tarde/noite]
    B --> T[Tarefas<br/>assunto da fila da matéria]
```

## Linha do tempo do caso principal (2027)

```mermaid
gantt
    dateFormat YYYY-MM-DD
    title Plano Fulana — ENEM 2027
    section Fases
    1º semestre (Conteúdo)       :a1, 2027-01-04, 2027-06-30
    2º semestre (Conteúdo)       :a2, 2027-07-01, 2027-09-04
    Reta final (Só simulados)    :crit, s1, 2027-09-05, 2027-11-06
    section Eventos
    ENEM (data limite)           :milestone, 2027-11-07, 0d
```

## Metas

O que já existe e o que falta está em [Próximas fatias](proximas-fatias.md).

- Reorganização automática em cascata ao marcar atraso, folga ou dia de simulado.
- Aviso quando uma matéria não termina antes do próximo evento (avisa, não bloqueia).
- Lembretes com categoria, data limite e recorrência.
- Registro de simulados e de desempenho, com visual (calendário, gráficos).
- Importar cronogramas de cursos (Ferretto, Mente Matemática) sem digitar à mão, com ajuda de IA.
- Funciona no computador. O celular saiu do plano por decisão do dono em 2026-12-14.

## Não-metas

- Substituir o Anki (ela faz os cards à mão de propósito; o app só lembra).
- Pomodoro ou técnicas de estudo prescritas.
- Gerar conteúdo de estudo.

## Anti-metas (falharia mesmo "funcionando")

- Organizar no app dar mais trabalho que a planilha.
- Configurabilidade que obriga a configurar tudo antes de usar (precisa vir com um modelo pronto).
- Lembretes demais, que viram ruído (ela pediu: só o importante).

Related: [Arquitetura](arquitetura.md) · [Sistema: regras e lógica](sistema/INDEX.md) · [Decisão: público e configurabilidade](decisoes/2026-12-08-publico-e-configurabilidade.md)
