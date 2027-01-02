---
title: Próximas fatias
date: 2027-01-02
tags: [planos, caminho]
---

# Próximas fatias

O que já foi entregue, o que falta e em que ordem. Cada fatia vai de ponta a ponta (tela, ponte, núcleo, banco) e tem um [plano](planos/INDEX.md) próprio. A ordem do que falta é a prevista hoje; o dono confirma ao abrir cada plano.

```mermaid
flowchart LR
    subgraph PRONTO[Pronto]
        F1[Assistente inicial<br/>e o Hoje] --> F2[O dia se<br/>reorganiza] --> F3[Semana] --> F4A[Configuração A<br/>filas e Histórico] --> F4B1[Configuração B1<br/>perfil, matérias e grade] --> F4B2[Configuração B2<br/>datas, blocos e dias] --> F5[Pendências, sino e<br/>questão errada] --> F6[Revisão e dia<br/>de revisão] --> F8A[Simulados 1<br/>provas e evolução]
    end
    F8A --> F8B[Simulados 2<br/>cronômetro e erros] --> F4C[Configuração C<br/>extras]
    F4C --> F7[Metas<br/>e fases] --> F9[Desempenho] --> F10[IA completa]
```

**Por que esta ordem:** no [teste de 2026-12-27](auditorias/2026-12-27-teste-no-windows.md), a cliente disse o mínimo para começar a usar: pendências, revisão e simulado. Em 2027-01-01 o dono decidiu seguir daí.

| Fatia | O que a pessoa passa a fazer | Regras |
|---|---|---|
| **Simulados, parte 2** | cronômetro, tela cheia, tempo por lista e erros por assunto, que viram sugestão de revisão. Ainda sem desenho | [Simulados](sistema/simulados-e-provas.md#parte-2-planejada) |
| **Configuração C: extras** | [montar as filas com a IA](specs/2027-01-01-ia-monta-as-filas-design.md) (proposta, a primeira), criar eventos, importar planilha e PDF, duplicar e arquivar planos, ajuda; material, link, anexo e prazo do assunto | [Plano e eventos](sistema/plano-fases-eventos.md), [Diagnóstico](sistema/diagnostico.md) |
| **Metas e fases** (tela Planejamento) | ver se o que quer cabe no plano; dividir e mudar as fases. Hoje só a primeira fase pode ter grade própria; quando outra puder, conferir o trecho de Conteúdo que nasce depois de uma Folga: ele herda a grade da fase anterior | [Metas](sistema/metas.md), [Plano e fases](sistema/plano-fases-eventos.md) |
| **Desempenho** | ver a evolução em gráficos e gerar o relatório | [Mapa das telas](design/mapa-telas.md) |
| **IA completa** | ligar a IA pelo assistente e montar o plano com um [preset](presets/INDEX.md) | [Assistente de IA](specs/2026-12-14-assistente-ia-design.md) |

## O teste no Windows

> **Suspenso em 2027-01-01, por decisão do dono:** a cliente pensa em trocar o Windows pelo Pop!_OS (Linux). A troca não está decidida, então o CI continua testando nos dois sistemas. O instalador para Linux fica por último (decisão do dono, no mesmo dia): até lá, cada parte é testada no computador dele, que já roda Linux. Se ela trocar, falta também o teste no Pop!_OS e levar os dados dela (pasta `dev.bosco.estudos`) **antes** de apagar o Windows, porque o app ainda não exporta o plano. A memória não precisa ser medida na máquina dela (decisão do dono, que já usa o Bosco no Linux); a IA dele também ligou no Bosco pelo Linux em 2027-01-01.

Feito em 2026-12-27, por cima da versão anterior: [o que passou e o que não](auditorias/2026-12-27-teste-no-windows.md). Falta conferir no próximo:

- [ ] O aviso "Mudanças não salvas" em Configuração > Blocos e dias, agora em amarelo: a pessoa vê?
- [ ] O assistente inicial, do começo ao fim.
- [ ] Um assunto criado pela IA aparece com o app aberto, sem fechar.
- [ ] Pendências, o sino e a questão errada ([Plano 12](planos/2026-12-27-pendencias.md)), a [Revisão](planos/2027-01-01-revisao.md), e [Simulados](planos/2027-01-01-simulados.md), ainda sem teste no Windows. O banco passa à versão 11.

Em toda entrega, trocar o app e o `bosco-mcp.exe` juntos: os dois precisam conhecer a mesma versão do banco.

## Previsto, mas ainda sem fatia

- O [assunto adiado](sistema/revisao.md#assunto-adiado) 3 vezes, que ficou fora da fatia Revisão.
- Corrigir três casos raros, achados nos sorteios e na revisão do [Plano 8](planos/2026-12-26-estudar-num-dia-livre.md) e que já existiam antes dele:
  - em Configuração > Plano, mudar as datas pode fazer uma troca de dias voltar e deixar hoje livre; a tarefa já feita hoje some da tela Hoje, mas continua gravada (`datas.rs`, `motor::hoje`);
  - ao mudar as datas antes de o plano começar, ou ao encurtá-lo, a contagem de trocas que param (`trocas_que_param`) difere da que o teste calcula, e falta ver qual das duas está certa;
  - [Hipótese] uma linha do Histórico que levou um Livre de proteção de hoje deixaria de poder ser desfeita no dia seguinte (`historico.rs`, `venceu`).
- Exportar o plano num arquivo de cópia ([ADR-003](stack/adr/ADR-003-dados-sqlite-oplog.md)).
- **Testes do núcleo mais rápidos no Windows** (medido em 2026-12-27): `historico.rs` e `oplog.rs` levam 4 dos 12 minutos dos portões no CI do Windows, e segundos no Linux. [Hipótese] é a gravação em disco de cada passo. Não há teste repetido que valha tirar; o ganho está em gravar mais barato nos sorteios.
- O botão Ano da tela Calendário e a visão do ano.
- A seção Temas da Configuração ([decisão](decisoes/2026-12-08-temas-futuros.md)).
- Na prévia do assistente inicial, os meses "Dez" e "Jan" se sobrepõem quando o plano começa nos últimos dias do mês (visto em 2026-12-27, início em 28/12; `Previa.tsx`).
- O "Mais detalhes" do assistente inicial.
- A mensagem de aniversário no Hoje.
- O "Não perguntar de novo" da janela "Ficou de ontem".
- As pílulas do topo e o relógio grande do Hoje.
- Medir o encaixe no CI (meta de 50 ms) e o teste de mutação (`cargo mutants`), previstos na auditoria de 2026-12-14 e nunca ligados.

Related: [Índice](INDEX.md) · [Planos](planos/INDEX.md) · [Sistema](sistema/INDEX.md)
