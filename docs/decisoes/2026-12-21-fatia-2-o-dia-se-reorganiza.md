---
title: Fatia 2, o dia se reorganiza
date: 2026-12-21
tags: [decisao, motor, hoje, dados]
---

# Fatia 2, o dia se reorganiza

Decisões do [Plano 3](../planos/2026-12-20-fatia-2-o-dia-se-reorganiza.md), aprovadas pelo dono em 2026-12-21 (D1 a D8), e as que surgiram durante a execução.

- **A fatia 2 virou duas.** A Semana, com edição em níveis, troca de dias e dia de simulado ou folga, vai para o Plano 4. As fatias seguintes andam uma casa.
- **Três coisas novas no banco (migração 4):** a tarefa presa a um dia e bloco, os dias dourados e até que dia o "Ficou de ontem" foi respondido.
- **O arrasto entre blocos é calculado, não gravado.** O Desfazer do toast prende a tarefa no bloco de onde ela saiu. Toda tarefa presa fica no seu bloco ([dia e tarefas](../sistema/dia-e-tarefas.md#arrasto-entre-blocos)).
- **"Ficou de ontem":** abre ao abrir o app e quando a data muda; sem tempo livre até a data limite, "No próximo tempo livre" faz a tarefa voltar para a fila; "Não perguntar de novo" fica escondido até a Configuração existir.
- **Várias tarefas abertas (decisão do dono, 2026-12-22):** o tempo livre da semana do próximo tempo livre recebe as que cabem, pelos blocos livres em ordem; as outras vêm marcadas com "A fila anda". Se alguma matéria passar da data limite, a janela avisa em vermelho, e Aplicar continua disponível.
- **A tarefa presa guarda a própria duração (decisão do dono, 2026-12-22)**, numa coluna da migração 4: o rodapé soma as durações, e o tempo livre desconta o que já está preso em cada bloco.
- **"Ficou de ontem" olha no máximo 14 dias para trás**; tarefa aberta há mais tempo volta para a fila sem perguntar. Escrever qualquer coisa num dia sem pendência marca os dias anteriores como respondidos.
- **A pílula da tarefa Atual conta desde o começo do bloco.** O relógio grande do Hoje mostra só a hora (confirmado pelo dono em 2026-12-21).
- **Dia completo** gravado no mesmo lote da marcação; a frase sai de uma lista de domínio público que o dono pode trocar.
- **Calendário do Mês** nesta fatia, para o dourado aparecer.
- **Barra de título sem faixa nova:** a janela se arrasta pela barra de pílulas e pelo topo do menu; minimizar, maximizar e fechar ficam depois do sino.
- **Testes visuais rodam localmente com o Brave da máquina**, por uma configuração temporária fora do repositório, em vez de baixar o Chromium do Playwright (sugestão do dono, 2026-12-22). O CI continua usando o Chromium.

Related: [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Motor](../sistema/motor.md) · [Modelo de dados](../sistema/modelo-de-dados.md) · [Um bloco, uma matéria](2026-12-20-um-bloco-uma-materia.md)
