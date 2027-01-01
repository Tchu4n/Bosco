---
title: Configuração, parte B2 (plano, blocos e dias)
date: 2026-12-26
tags: [decisao, configuracao, plano, blocos, datas, historico, dados]
---

# Configuração, parte B2 (plano, blocos e dias)

Decisões que surgiram ao construir o [Plano 7](../planos/2026-12-25-configuracao-plano-e-blocos.md). O desenho aprovado pelo dono está na [spec](../specs/2026-12-25-configuracao-plano-e-blocos-design.md), e as decisões D1 a D18, no plano.

**Decisões do dono**
- **Ao mudar os blocos, a pessoa escolhe se vale de hoje ou de amanhã.** Com "Hoje", a tarefa do bloco que sai pula para o próximo bloco do dia (2026-12-25).
- **Um bloco de hoje que já acabou não recebe tarefa nova** (2026-12-26). Antes, marcar o domingo como dia de estudo num sábado às 15h punha na Manhã uma tarefa já Atrasada. Vale para fila, grade, blocos, datas, Semana e Histórico; a regra e as exceções estão no [Motor](../sistema/motor.md#mexer-na-fila-com-o-dia-em-andamento). O bloco segurado gasta o tempo livre da semana, como todo Livre.

**Decisões da execução: o dia em andamento**
- **Um bloco de hoje já começado com tarefa não ganha outra no lugar,** nem quando a mudança mexe no tempo livre da semana: ele vira Livre só hoje. A semana pode ficar com menos tempo livre.
- **A Atrasada cujo bloco de destino sai vai para o próximo bloco que não acabou.** Se o destino fica e ela só perderia a vaga, vale a regra de [2026-12-23](2026-12-23-fatia-3-a-semana.md): fica presa no bloco de onde veio.
- **Adiantar o início para hoje enche os blocos que já começaram,** como num plano que já começava hoje: antes, eles estavam vazios. É a exceção à regra do bloco que já acabou.
- **A duração guardada na feita e na presa é sempre a que o Hoje mostrava,** também na que foi gravada antes de os minutos existirem.
- **A atividade fixa num bloco cortado grava o tempo do pedaço,** porque o bloco ficou mais curto. A tarefa guarda a duração de antes do corte.

**Decisões da execução: as datas**
- **Só estica a fase de Conteúdo, ou a reta final que já começou.** Depois de uma Folga ou de outra Só simulados entra um trecho de Conteúdo.
- **A Só simulados do meio que fica por última passa a ser a reta final.** O que estava preso nela sai, e o efeito mostra a data.
- **O efeito avisa da troca de dias que para** nesta semana e na semana em que a reta final entra.
- **"Reta final a partir de amanhã" durante a reta final** é a mesma que continua: não parte a fase em duas.

- **Uma troca de dias "Só esta semana" cortada pela data limite continua valendo; a "Até o fim da fase" para,** porque a fase encolhe.
- **A Grade semanal mudada antes de o plano começar vale desde já,** para não se perder se o início for adiantado.

**Decisões da execução: o Histórico**
- **Uma linha antiga da grade é lida com os blocos da época dela,** mesmo que eles tenham mudado de lugar.
- **O tempo livre se desfaz até a véspera da segunda em que passa a valer,** porque a semana em curso segue com o de antes.
- **Desfazer as datas recusa se uma troca feita depois segue uma fase que deixaria de existir.** A pessoa ainda pode mudar as datas no cartão "Plano".

**Decisões da execução: dados**
- **Importar um plano leva as rotinas do arquivo.** Se ele não traz nenhuma, as do plano de antes saem.
- **O começo do plano não vira rotina na migração:** a primeira mudança copia os blocos do começo para a primeira rotina.

**Aceitos por serem raros**
- Salvou com "Amanhã" e quer "Hoje": o cartão diz que não há nada a mudar. A saída é Desfazer e salvar de novo.
- Uma tarefa marcada como feita com data futura (relógio atrasado, ou plano importado) impede de tirar o bloco dela.
- Uma tarefa presa num dia que já era da reta final volta para a fila quando só a data limite muda.
- Uma feita adiantada some do Hoje se uma troca de dias deixa de valer e hoje vira dia livre. Ela continua gravada.
- Se a IA muda a data limite no meio segundo antes do clique em "Mudar datas", a da pessoa vence. A da IA fica no Histórico.
- Um plano importado com buraco entre as fases continua com o buraco.

Related: [Plano 7](../planos/2026-12-25-configuracao-plano-e-blocos.md) · [Spec](../specs/2026-12-25-configuracao-plano-e-blocos-design.md) · [Configuração, parte B1](2026-12-25-configuracao-rotina.md) · [Motor](../sistema/motor.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Plano, fases e eventos](../sistema/plano-fases-eventos.md)
