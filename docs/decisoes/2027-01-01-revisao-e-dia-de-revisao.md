---
title: Revisão no Hoje e dia de revisão
date: 2027-01-01
tags: [decisao, revisao, calendario, dados]
---

# Revisão no Hoje e dia de revisão

Decisões que surgiram ao construir o [Plano 13](../planos/2027-01-01-revisao.md). O desenho aprovado pelo dono está na [spec](../specs/2027-01-01-revisao-design.md), e as regras, em [Revisão](../sistema/revisao.md).

**O dia de revisão**
- **Pedido do dono:** um dia sem nada é tempo livre, e a pessoa pode trocá-lo por revisão no Calendário.
- **Marcar não muda nenhum outro dia.** O plano dizia que o dia gastaria o tempo livre "como na folga". Com blocos de tamanhos diferentes, isso faria outro dia receber assunto. Por isso ele entra na conta do tempo livre como dia normal e só depois perde os blocos.
- **Dia de folga pode virar revisão direto,** se estaria vazio sem a folga. Dia de simulado, não: antes a pessoa o volta a normal.
- **Saindo de uma folga a previsão pode mudar,** como ao tirar a folga: ela gastava o tempo livre.
- **O dia já marcado sempre pode voltar,** mesmo que a grade tenha mudado e ele já não fosse ficar vazio.
- **"Nada para revisar hoje."** só aparece depois de a lista ser lida, para não piscar ao abrir.

**As telas**
- **O "?" do Hoje trocou um item.** Cabem cinco: saiu "Ver outra semana" e entrou "Para revisar:".
- **A resposta leva o dia em que a lista foi lida,** e não o do clique. Vale também quando o dia vira e só a leitura nova falha: a lista na tela ainda é a de ontem. "Rever de novo" também leva esse dia, mas é gravado no dia do clique, para não voltar na mesma hora.
- **O segundo clique de um clique duplo não conta,** porque a linha seguinte já subiu para aquele lugar.
- **Nos intervalos, o que a pessoa digita fica como está,** com o erro embaixo. Só um número inteiro de 1 a 365 é salvo.
- **Ao mudar as datas do plano,** a frase do que sai passou a dizer "folga, simulado ou revisão": a conta já incluía os três.

**Para quem mexer nisto depois**
- **O banco passou à versão 10.** O `bosco-mcp` antigo recusa o banco novo: a atualização troca o app e o conector juntos.
- **Apagar um assunto não apaga as respostas dele.** Elas ficam sem dono, e o número delas não é dado a outro assunto.
- **Resposta com data de amanhã,** de um relógio que voltou, esconde o assunto até esse dia chegar, em vez de perguntar de novo.
- **O motor não lê revisões.** O que aparece no Hoje sai da mesma leitura dos lembretes, `lembretes::ler`, com a mesma hora.

**Aceito por enquanto,** igual em "Blocos e dias": desfazer pelo teclado antes de o Salvar dos intervalos terminar deixa o cartão com os números antigos até a pessoa sair da seção.

Related: [Plano 13](../planos/2027-01-01-revisao.md) · [Spec](../specs/2027-01-01-revisao-design.md) · [Revisão](../sistema/revisao.md) · [Edição em níveis](../sistema/edicao-em-niveis.md#o-dia-de-revisão) · [Motor](../sistema/motor.md) · [Pendências, sino e questão errada](2027-01-01-pendencias.md)
