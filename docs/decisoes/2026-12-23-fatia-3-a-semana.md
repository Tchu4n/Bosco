---
title: Fatia 3, a Semana
date: 2026-12-23
tags: [decisao, semana, motor, dados]
---

# Fatia 3, a Semana

Decisões que surgiram ao construir o [Plano 4](../planos/2026-12-22-fatia-3-a-semana.md). As D1 a D10 estão no plano, e as respostas do dono em [A Semana — respostas do dono](2026-12-22-semana-respostas-do-dono.md).

**Decisão do dono**
- **Mudar outro dia não tira do Hoje a tarefa em andamento** (2026-12-23). Se o tempo livre muda de lugar e a tarefa sairia de um bloco de hoje que já começou, ela é presa ali na mesma gravação, e o Desfazer a solta. A semana pode ficar com menos tempo livre do que o configurado. "Hoje vai ser folga" continua soltando as abertas.

**Decisões da execução**
- **A Atrasada que sairia do Hoje é presa no bloco de onde veio**, como no Desfazer do toast do arrasto. Presa no bloco atual, ela tomaria a vez da tarefa em andamento.
- **O que não muda nada não é gravado:** o núcleo recusa com "Nada a fazer", para o Desfazer nunca desfazer um passo invisível. Escolher o que o bloco já tem abre a janela, porque dá para ampliar uma troca de "só esta semana".
- **Dentro da fase Só simulados ou Folga não se marca simulado nem folga.** Se um dia assim chegar por importação, o tipo do dia aparece por cima da fase.
- **Um bloco posto em "Livre" num dia de simulado não gasta o tempo livre**, porque o simulado não gasta. Na folga, gasta.
- **Mudar a Semana marca os dias passados sem pendência como respondidos**, como já acontece ao marcar uma tarefa.
- **Enquanto uma mudança da Semana está sendo gravada, Desfazer e Refazer não fazem nada**, e ir do Hoje à Semana fecha o aviso do Hoje: um Desfazer antigo desfaria outra mudança.

**Para quem mexer nisto depois**
- **A ordem do Desfazer importa.** O Desfazer do app é sempre do último lote, então as mudanças na grade saem na ordem inversa da gravação. O Histórico (fatia 4), se desfizer fora de ordem, precisa rever isso: vale a mudança gravada por último. (Resolvido no [Plano 5](2026-12-24-configuracao-filas.md): a linha só se desfaz se nada mudou depois a mesma coisa.)
- **Quem renumerar blocos ou remover matéria** (Configuração) reescreve `mudancas` e `dias_especiais` no mesmo lote.
- **Quem remover uma fase ou mudar o início dela** (Planejamento) atualiza, no mesmo lote, a data guardada das mudanças "Até o fim da fase", para a do fim da fase naquele momento.
- **O `bosco-mcp` antigo recusa o banco da versão 5:** a atualização troca o app e o conector juntos.

**Em aberto, para o dono**
- Mudar outro dia pode pôr uma tarefa nova num bloco de hoje que já começou ou já terminou.
- Com o "Ficou de ontem" ainda sem resposta (o app aberto na Semana à meia-noite), mudar um dia pode tirar ou pôr tarefas na pergunta; as que saem voltam para a fila.
- Entre dois blocos (ex.: 11:00), uma Atrasada que já aparece no bloco seguinte ainda pode sair do Hoje.
- Um dia dourado que ganha uma tarefa nova continua dourado.
- Uma tarefa presa num dia da reta final aparece na Semana, mas não no Hoje.
- Num domingo livre que recebeu uma troca, repetir a mesma matéria "daqui pra frente" grava um passo sem efeito visível.

Related: [Plano 4](../planos/2026-12-22-fatia-3-a-semana.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Motor](../sistema/motor.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Modelo de dados](../sistema/modelo-de-dados.md)
