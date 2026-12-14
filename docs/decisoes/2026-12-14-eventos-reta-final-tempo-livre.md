---
title: Eventos, reta final opcional, tempo livre e Mais detalhes
date: 2026-12-14
tags: [decisao, assistente, plano, motor]
---

# Eventos, reta final opcional, tempo livre e Mais detalhes

Pedidos do dono em 2026-12-14. A cliente aprovou as telas do assistente no mesmo dia. O dono confirmou também: tempo livre nos últimos blocos de matéria do período; o X da janela "Ficou de ontem" faz a fila andar; a caixa "Não perguntar de novo".

- **"Marcos" agora é "Eventos"**, nas telas e nas regras. A nota do sistema virou [Plano, fases e eventos](../sistema/plano-fases-eventos.md).
- **Novo assunto tem seletor de matéria**, preenchido com a matéria da fila de onde a janela abriu.
- **Reta final: Sem · Padrão · Personalizada**, já no passo 2 do assistente.
- **Tempo livre planejado:** horas por período que o motor não enche e que absorvem atrasos ([motor](../sistema/motor.md#tempo-livre-planejado)). Fica nos últimos blocos de matéria do período.
- **Assistente simples + Mais detalhes opcional:** o Resumo oferece "Configurar mais detalhes", que percorre o que ficou de fora, reaproveitando as janelas da Configuração.
- **Tarefa que fica aberta no fim do dia:** o Bosco pergunta se ela vai para o próximo tempo livre, para um dia escolhido ou se a fila anda. Antes, ela voltava sozinha para a fila. O arrasto entre blocos do mesmo dia continua automático.
- **Toda data é um campo de data** (seletor, com o formato dia / mês / ano), nunca um campo de texto.
- **O aviso Info ficou azul** (tokens `info/cor` e `info/fundo`, contraste AA), para ser visto como importante.
- **O celular saiu do plano.** O Bosco é só para o computador.
- **IA:** o Bosco aceita qualquer IA local com conector; o assistente ensina Gemini (Antigravity) e Claude. Presets de pedido pronto, começando pelo ENEM Medicina, feito a partir das tabelas de 2026. A documentação de como a IA usa o Bosco fica para quando o código existir.
- **Auditoria final aplicada** ([relatório](../design/auditoria/AUDITORIA.md)): foco de teclado em anel navy tracejado; botão desabilitado; X de fechar continua rosa; texto secundário mais escuro; prévia sem esmaecer texto; excesso planejado em âmbar ("a mais"); gráficos gerais com cor própria; escala de texto (9 passos) e de cantos (6); alvos de 24 px; topo do Hoje com "Mês" e "Metas da semana"; "ENEM" e "Boas-vindas". Cores escolhidas pela pessoa ficam fora da análise.
- **"Assunto emperrado" virou "Assunto adiado"** (dono): diz o fato, sem julgar.
- **Cronômetro em tela cheia** (pedido da cliente) e "Fazer à mão" virou **"Fazer manualmente"**. A cliente aprovou o restante da revisão.

Related: [Decisões](INDEX.md) · [Spec do assistente](../specs/2026-12-13-assistente-configuracao-design.md)
