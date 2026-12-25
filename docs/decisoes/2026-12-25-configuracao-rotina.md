---
title: Configuração, parte B1 (perfil, matérias e grade)
date: 2026-12-25
tags: [decisao, configuracao, materias, grade, historico, dados]
---

# Configuração, parte B1 (perfil, matérias e grade)

Decisões que surgiram ao construir o [Plano 6](../planos/2026-12-24-configuracao-rotina.md). O desenho aprovado pelo dono, com o porquê de guardar a matéria apagada, está na [spec](../specs/2026-12-24-configuracao-rotina-design.md).

**Decisões do dono (2026-12-24)**
- **Matéria com tarefa feita pode ser apagada,** e o registro de que ela foi feita fica: as métricas e o relatório vão precisar dele.
- **A Grade semanal mostra as duas datas:** até quando o plano prevê assuntos e quando termina no ritmo atual.
- **A atividade fixa pode ser marcada no Hoje.** Daí vem a tabela `atividade_feita`.

**Decisões da execução: a grade**
- **A confirmação da troca diz a data do fim** ("Química termina 1 semana depois"), como na fila. A troca vale toda semana, então os blocos ganhos ou perdidos dizem pouco.
- **Uma troca com fim não se perde** quando a célula muda para sempre: a mudança nova entra em mais de um trecho, se preciso. O caso raro da spec continua.
- **Trocar uma célula que nunca mais apareceria responde "nada a mudar",** em vez de gravar algo que ninguém veria. Num pedido com vários dias, basta um deles assim para nada ser gravado.
- **Atividade com mais de 24 letras** só vale se o plano já a tem; veio do assistente.
- **O Calendário recusa matéria apagada** numa troca, também quando o pedido vem de uma tela que ainda não releu os dados.

**Decisões da execução: apagar e desfazer**
- **Desfazer "Apagou a matéria" não gasta o tempo livre.** O bloco de hoje que já começou só fica como Livre se, sem isso, entraria nele uma tarefa nova.
- **Um bloco nunca fica preso a uma matéria apagada,** nem ao refazer a exclusão.
- **A matéria que volta mostra os blocos dela desde o dia em que foi apagada,** porque há um só campo de data. O Desempenho pode contar esses blocos como não feitos.

**Decisões da execução: janelas abertas**
- **A janela fica com a matéria com que abriu.** Se a IA apaga essa matéria, a janela avisa, guarda o que foi digitado e não grava em outra.
- **Quando a IA grava ou o minuto vira, a janela pede o efeito de novo,** e o anterior fica à vista até a resposta chegar.
- **Trocar de seção limpa a recusa da seção anterior.** Clicar na seção já aberta, não.

**Cuidados para as próximas fatias**
- **O banco está na versão 7.** Um `bosco-mcp` antigo que ficou aberto durante a migração ainda grava, e pode trazer de volta matéria apagada: feche o Claude antes de atualizar. Conferir a versão do banco dentro de cada gravação ficou para a parte B2.
- **O tempo livre conta do fim da semana para o começo.** O último bloco de matéria pode ficar sem assunto, e trocar a matéria dele não muda data nenhuma. A Grade semanal não diz isso.
- **A feita não guarda a duração do bloco.** A B2, que muda os horários, tem de guardar.
- **Aceitos por serem raros:** a frase "Essa matéria não existe mais" pode piscar se a IA apaga a matéria no meio de uma importação; "+ atividade fixa" num domingo trocado só numa semana abre sem o dia marcado; ao desmarcar uma atividade num dia de folga, o foco do teclado se perde.

Related: [Plano 6](../planos/2026-12-24-configuracao-rotina.md) · [Spec](../specs/2026-12-24-configuracao-rotina-design.md) · [Configuração, parte A](2026-12-24-configuracao-filas.md) · [Motor](../sistema/motor.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md)
