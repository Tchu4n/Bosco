---
title: Próximas fatias
date: 2026-12-26
tags: [planos, caminho]
---

# Próximas fatias

O que já foi entregue, o que falta e em que ordem. Cada fatia vai de ponta a ponta (tela, ponte, núcleo, banco) e tem um [plano](planos/INDEX.md) próprio. A ordem do que falta é a prevista hoje; o dono confirma ao abrir cada plano.

```mermaid
flowchart LR
    subgraph PRONTO[Pronto]
        F1[Assistente inicial<br/>e o Hoje] --> F2[O dia se<br/>reorganiza] --> F3[Semana] --> F4A[Configuração A<br/>filas e Histórico] --> F4B1[Configuração B1<br/>perfil, matérias e grade] --> F4B2[Configuração B2<br/>datas, blocos e dias]
    end
    F4B2 --> W{{Teste no Windows<br/>e na máquina da cliente}}
    W --> F4C[Configuração C<br/>extras]
    F4C --> F5[Pendências<br/>e sino] --> F6[Revisão e<br/>assunto adiado] --> F7[Metas<br/>e fases]
    F7 --> F8[Simulados e<br/>cronômetro] --> F9[Desempenho] --> F10[IA completa]
```

| Fatia | O que a pessoa passa a fazer | Regras |
|---|---|---|
| **Configuração C: extras** | criar eventos, importar planilha e PDF, duplicar e arquivar planos, ajuda; material, link, anexo e prazo do assunto | [Plano e eventos](sistema/plano-fases-eventos.md), [Diagnóstico](sistema/diagnostico.md) |
| **Pendências e sino** | criar lembretes que insistem até serem feitos; a mensagem de aniversário | [Pendências](sistema/pendencias-notificacoes.md) |
| **Revisão** | receber sugestões do que revisar; tratar o assunto adiado 3 vezes | [Revisão](sistema/revisao.md) |
| **Metas e fases** (tela Planejamento) | ver se o que quer cabe no plano; dividir e mudar as fases. Hoje só a primeira fase pode ter grade própria; quando outra puder, conferir o trecho de Conteúdo que nasce depois de uma Folga: ele herda a grade da fase anterior | [Metas](sistema/metas.md), [Plano e fases](sistema/plano-fases-eventos.md) |
| **Simulados** | registrar provas e listas, com cronômetro | [Simulados](sistema/simulados-e-provas.md) |
| **Desempenho** | ver a evolução em gráficos e gerar o relatório | [Mapa das telas](design/mapa-telas.md) |
| **IA completa** | ligar a IA pelo assistente e montar o plano com um [preset](presets/INDEX.md) | [Assistente de IA](specs/2026-12-14-assistente-ia-design.md) |

## Antes de o instalador ir para a cliente

- [ ] Testar no Windows o que entrou desde a fatia 3 (Semana, filas, Histórico, perfil, matérias, grade, plano, blocos e dias, estudar num dia livre, dividir blocos e aviso no assistente), por cima da versão que ela tem. Com o mouse: arrastar um dia na Semana, arrastar um assunto na fila, soltar um arquivo do Explorador na janela (nada deve acontecer) e arrastar a janela pela barra do topo.
- [ ] Trocar o app e o `bosco-mcp.exe` juntos: o banco está na versão 8.
- [ ] Soma de memória de todos os processos abaixo de 250 MB.

## Previsto, mas ainda sem fatia

- Corrigir três casos raros, achados nos sorteios e na revisão do [Plano 8](planos/2026-12-26-estudar-num-dia-livre.md) e que já existiam antes dele:
  - em Configuração > Plano, mudar as datas pode fazer uma troca de dias voltar e deixar hoje livre; a tarefa já feita hoje some da tela Hoje, mas continua gravada (`datas.rs`, `motor::hoje`);
  - ao mudar as datas antes de o plano começar, ou ao encurtá-lo, a contagem de trocas que param (`trocas_que_param`) difere da que o teste calcula, e falta ver qual das duas está certa;
  - [Hipótese] uma linha do Histórico que levou um Livre de proteção de hoje deixaria de poder ser desfeita no dia seguinte (`historico.rs`, `venceu`).
- Um teto para o ano da data limite: com um ano absurdo digitado por engano (9999), a prévia do assistente leva de 3 a 29 segundos (medido em 2026-12-26).
- Exportar o plano num arquivo de cópia ([ADR-003](stack/adr/ADR-003-dados-sqlite-oplog.md)).
- **Dicas ao passar o mouse, que ensinam o app aos poucos** (pedido do dono em 2026-12-26): em vez de um tutorial com muita informação de uma vez, cada parte da tela explica a si mesma quando o mouse para nela, como nos jogos da Paradox (Hearts of Iron 4, Europa Universalis) e em alguns sites. Falta desenhar: quais partes ganham dica, o texto de cada uma (o [glossário](sistema/glossario.md) já define os termos), quanto tempo o mouse espera, como abrir pelo teclado e como desligar.
- O botão Ano da tela Calendário e a visão do ano.
- A seção Temas da Configuração ([decisão](decisoes/2026-12-08-temas-futuros.md)).
- O "Mais detalhes" do assistente inicial.
- O "Não perguntar de novo" da janela "Ficou de ontem".
- As pílulas do topo e o relógio grande do Hoje.
- Medir o encaixe no CI (meta de 50 ms) e o teste de mutação (`cargo mutants`), previstos na auditoria de 2026-12-14 e nunca ligados.

Related: [Índice](INDEX.md) · [Planos](planos/INDEX.md) · [Sistema](sistema/INDEX.md)
