---
title: Configuração, parte A (filas e histórico)
date: 2026-12-24
tags: [decisao, configuracao, filas, historico, dados]
---

# Configuração, parte A (filas e histórico)

Decisões que surgiram ao construir o [Plano 5](../planos/2026-12-24-configuracao-filas.md). As D1 a D10 estão no plano, e o desenho aprovado pelo dono está na [spec](../specs/2026-12-24-configuracao-filas-design.md).

**Decisões da execução: a fila**
- **O bloco de hoje que já começou não perde nem ganha tarefa** quando a fila muda. A tarefa em andamento fica presa nele, na mesma gravação.
- **O aviso fica vermelho** quando a matéria passa a terminar depois da reta final ou da data limite, também se ela não tinha data antes, e quando deixa de terminar.
- **Na edição, só valem os campos que a pessoa tocou.** O resto segue a fila, que a IA pode ter mudado com a janela aberta.
- **A janela da fila é a mesma do Hoje e do assistente,** mas o estilo novo e o efeito só aparecem na fila.
- **Com uma janela aberta, Ctrl+Z e Ctrl+Shift+Z não fazem nada,** também no Hoje e na Semana: antes desfaziam por trás dela.
- **Com o "Ficou de ontem" sem resposta, criar, editar e importar são recusados** se mudariam a pergunta. Ir ao Hoje e fechar "Adicionar assuntos" refazem a pergunta.

**Decisões da execução: o Histórico**
- **Desfazer uma linha antiga tira só aquela mudança.** Se a mesma coisa mudou depois, o botão fica apagado e diz por quê.
- **"A fila mudou depois":** reordenar ou trocar de matéria não se desfaz se o vizinho antigo saiu do lugar, porque o assunto iria parar noutro ponto. Só o Apagar volta mesmo assim, no fim da fila.
- **"Este bloco já começou":** desfazer não põe tarefa num bloco de hoje que já começou.
- **Desfazer a conclusão de um dia passado** devolve a tarefa à fila; presa naquele dia, ela sumiria.
- **O dourado volta** ao desfazer uma desmarcação: em um dia que passou, sempre; em hoje, só se nada ficou aberto.
- **O número de um lote nunca é reusado,** mesmo depois de desfazer e gravar outra coisa: o Desfazer da tela poderia tirar uma mudança da IA.

**Depois de usar o app (dono, 2026-12-24)**
- **A linha amarela da fila diz "atual" ou "próximo", nunca "agora".** "Atual" é a mesma tarefa com o selo ATUAL no Hoje; sem ela, "próximo" é o primeiro da fila. Antes, com a tarefa do dia concluída, a fila dizia "agora" num assunto de outro dia.
- **Na Semana, o dia se arrasta por qualquer parte,** não só pelos seis pontinhos.
- **Trocar de mês no calendário do botão Mês desliza os dias** para o lado da seta. O mês atual fica na tela até o novo chegar; antes a janela sumia e voltava.
- **O "Ficou de ontem" não oferece mais um dia livre de dentro de uma fase Só simulados ou Folga,** como manda o [Motor](../sistema/motor.md).
- **Menu lateral:** ao trocar de página, a marca branca desliza do item de antes até o novo, em vez de trocar de uma vez.
- **Calendário do botão "Mês" e do "Ficou de ontem":** o dia sob o mouse se destaca, para mostrar qual o clique vai escolher.
- **As duas animações viraram regra** no [guia de design](../design/DESIGN.md), "Para o código", e valem também no cartão "Seções" da Configuração e nas setas de semana do Calendário. "Esta semana" também desliza; um dia escolhido no Mês, não.

**Para quem mexer nisto depois**
- **O banco passou à versão 6.** O `bosco-mcp` antigo recusa o banco novo: a atualização troca o app e o conector juntos.
- **Nada novo grava `CriarAssunto`:** ele fica só para ler o histórico antigo. A posição é sempre "antes de qual assunto".
- **Antes de uma migração 6 para 7,** conferir a versão do banco dentro da gravação: um conector já aberto durante a migração continua gravando.

**Em aberto, para o dono**
- "Tudo pode ser desfeito.", no Histórico, vinha do desenho, mas há linhas com o botão apagado. Resolvido em 2026-12-27: a frase saiu, com as outras [frases soltas](../specs/2026-12-27-dicas-design.md).
- Criar um assunto que entra num bloco vazio de hoje não tira o dourado do dia.

Related: [Plano 5](../planos/2026-12-24-configuracao-filas.md) · [Spec](../specs/2026-12-24-configuracao-filas-design.md) · [Fatia 3, a Semana](2026-12-23-fatia-3-a-semana.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md)
