---
title: Pendências, sino e questão errada
date: 2027-01-01
tags: [decisao, pendencias, notificacoes, revisao, dados]
---

# Pendências, sino e questão errada

Decisões que surgiram ao construir o [Plano 12](../planos/2026-12-27-pendencias.md). O desenho aprovado pelo dono está na [spec](../specs/2026-12-27-pendencias-design.md), e as regras, em [Pendências e notificações](../sistema/pendencias-notificacoes.md).

**As regras**
- **Lembrete que já foi feito naquela data não aceita a mesma data de novo.** Editar o prazo para um dia já marcado é recusado; antes o lembrete sumia da tela.
- **Encerrados** vai do mais novo ao mais antigo.
- **A linha riscada fica no lugar até o dia virar.** Por isso a página só diz "Nada pendente" quando não há nem riscadas de hoje.
- **Sem bloco de Revisão na grade,** também na reta final, as questões que já podem voltar contam no sino todo dia.
- **Matéria ou categoria usada só por um lembrete apagado continua em uso** e não pode ser apagada: o Desfazer do lembrete precisa dela.

**O Histórico**
- **A última resposta vale.** Desfazer "Errei de novo" ou uma desmarcação é recusado quando a questão já foi respondida depois: a resposta mais nova sumiria.
- **Desfazer a edição de um lembrete** que volta a ser de uma vez só, já feito, deixa o lembrete feito, como qualquer outro.

**As telas**
- **Uma gravação espera a outra.** Marcar dois lembretes seguidos com o banco ocupado grava os dois; dois toques na mesma linha valem um.
- **"Este lembrete foi apagado."** aparece quando a IA apaga o lembrete que a pessoa está editando: sem a frase, Salvar seria recusado sem saída.
- **A matéria opcional que saiu do plano** vira "Nenhuma" na janela, e o lembrete pode ser salvo. Na questão, a matéria é obrigatória.
- **"Repetir até" não tem o botão de calendário,** só a data digitada.
- **Categorias** se criam na página Pendências, não na janela do lembrete.
- **Com uma janela aberta, o aviso de baixo não aparece:** o Desfazer dele ficaria por cima dela.
- **O foco volta para a linha,** ou para a seguinte quando a linha sai, para quem usa só o teclado.

**Para quem mexer nisto depois**
- **O banco passou à versão 9.** O `bosco-mcp` antigo recusa o banco novo: a atualização troca o app e o conector juntos.
- **O motor não lê lembretes.** O sino, a página e o Hoje saem de uma leitura só, `lembretes::ler`, com a mesma hora; não refazer a conta na tela.
- **O número de um lembrete novo conta também os apagados,** para uma linha antiga do Histórico não alcançar outro lembrete. Importar um plano recomeça a conta, e as linhas de antes são recusadas.

Related: [Plano 12](../planos/2026-12-27-pendencias.md) · [Spec](../specs/2026-12-27-pendencias-design.md) · [Pendências e notificações](../sistema/pendencias-notificacoes.md) · [Revisão](../sistema/revisao.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Configuração, parte A](2026-12-24-configuracao-filas.md)
