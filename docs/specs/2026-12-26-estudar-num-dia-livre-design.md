---
title: "Spec: estudar num dia livre"
date: 2026-12-26
tags: [spec, calendario, semana, motor]
status: aprovada em 2026-12-26
---

# Estudar num dia livre

Sugestão do dono em 2026-12-26, com este caso: hoje é sábado, um dia livre, e a pessoa quer usá-lo para melhorar o cronograma.

## Intenção

Sobrou um dia livre e a pessoa tem vontade de adiantar. Hoje ela só consegue trocar esse dia com outro da semana, o que muda a folga de lugar, e só de amanhã em diante. Com esta parte ela abre o dia livre no Calendário, escolhe o que estudar nele e vê, antes de gravar, quanto o plano adianta.

## Metas, não-metas, anti-metas

- **Metas:**
  - usar um dia livre, inclusive o de hoje, para adiantar assuntos escolhidos pela pessoa;
  - mostrar primeiro as matérias que não terminam a tempo;
  - ver o efeito antes de gravar, e desfazer depois.
- **Não-metas:**
  - mudar os dias de estudo de todas as semanas: isso é o cartão "Blocos e dias" da Configuração;
  - dia de estudo, folga, simulado, reta final ou fase Folga;
  - escolher lembretes: a página Pendências ainda não existe. Quando existir, eles podem entrar na mesma lista;
  - um botão no Hoje ou uma ferramenta nova para a IA.
- **Anti-metas:**
  - encher o dia sozinho;
  - uma matéria terminar mais tarde por causa de uma escolha;
  - mudar o tempo livre planejado da semana.

## Como fica para a pessoa

### Onde abre

Em **Calendário, visão Semana**, no menu que já abre ao clicar no nome do dia ("Sáb 26").

- Num dia livre, o menu mostra **Dia livre** no lugar de "Dia normal", e ganha **Estudar neste dia…** no fim da lista.
- O item aparece de hoje até a data limite, só em fase de Conteúdo.
- Se hoje é o dia livre e todos os blocos já acabaram, o item fica apagado: "Os blocos de hoje já acabaram."

### A janela "Estudar no sábado, 26 de dezembro"

> **Manhã** · 6:00 às 10:50 — já acabou
> **Tarde** · 14:00 às 16:30 — [ Física: Leis de Newton ▾ ]
> **Noite** · 19:00 às 21:00 — [ Escolher assunto ▾ ]
>
> Física termina 5 dias antes (13 nov).
>
> [ Cancelar ]  [ Aplicar ]

- Uma linha por bloco do dia, um assunto por bloco, como num dia de estudo. Tudo começa vazio, e a pessoa preenche só o que quiser.
- O bloco de hoje que já acabou aparece apagado. O que está em andamento e vazio pode ser escolhido; se já tem tarefa, fica travado, como na Semana.
- **A lista tem busca e vem agrupada por matéria.** Primeiro as que não terminam a tempo, em vermelho, com a data ("Física · termina 18 nov, depois da reta final"); depois as outras, na ordem da Configuração.
- **Em cada matéria aparecem só os assuntos planejados para depois daquele dia,** na ordem da fila, com a data de cada um. O primeiro é o próximo. O que já está planejado para antes não aparece, porque escolhê-lo o atrasaria.
- O assunto de vários blocos entra uma parte por vez, na ordem, e só com as partes planejadas para depois do dia: se a parte 1 está na sexta e a 2 na segunda, o sábado oferece a "parte 2 de 2". Escolhido em dois blocos, ocupa as duas próximas. Sem mais partes, ele sai da lista dos outros blocos.
- **O efeito** aparece embaixo a cada escolha, com as frases da [Grade semanal](2026-12-24-configuracao-rotina-design.md#cartão-grade-semanal), que trazem a data. Se nenhuma previsão muda: "Nenhuma matéria muda de data", a frase que já existe.
- Sem nada para oferecer: "Todos os assuntos já estão planejados para antes deste dia." O Aplicar fica apagado enquanto nada mudou.

### Depois de aplicar

- **Calendário:** o dia mostra as tarefas nos blocos delas, e o "Livre" tracejado sai enquanto houver tarefa.
- **Hoje:** se o dia é hoje, a página passa a mostrar os blocos escolhidos, como já faz com um dia livre que tem tarefa marcada.
- **Aviso** com Desfazer: "3 tarefas no sábado 26".
- **Histórico:** "Planejou sábado 26".
- **Abrir de novo** mostra o que está marcado. Trocar um assunto ou deixar o bloco vazio devolve o anterior à fila. Tarefa já feita aparece travada. (Mudou na D10 do [plano](../planos/2026-12-26-estudar-num-dia-livre.md): na lista, só a tarefa tirada volta para a fila.) A lista é montada como se as tarefas abertas do dia tivessem voltado para a fila, e a que já está no dia sempre continua disponível para ele.
- **Tarefa não feita no bloco dela** fica onde está e não pula para o bloco seguinte, como toda [tarefa presa](../sistema/dia-e-tarefas.md#arrasto-entre-blocos).
- Uma tarefa que ficou aberta no fim do dia aparece no "Ficou de ontem" do dia seguinte, como qualquer outra.

## Regras que não podem quebrar

1. **Só o dia aberto recebe.** O dia continua fora dos dias de estudo: a grade, as outras semanas e o tempo livre planejado não mudam. Para o "No próximo tempo livre" do "Ficou de ontem", o que foi posto no dia conta como ocupado, como já é hoje.
2. **Ninguém vai para depois.** Uma parte só pode ser escolhida se está planejada para depois do dia, ou se ainda não tem data. A que já está no dia pode ficar ou mudar de bloco. Só tirar uma tarefa do dia, por vontade da pessoa, a manda de volta para a fila, e o efeito mostra isso.
3. **A fila anda no lugar do que saiu.** Os assuntos seguintes da matéria ocupam os blocos que ficaram vagos, e é isso que adianta o plano. **Nenhuma matéria termina mais tarde.** Três casos sem ganho para os seguintes: a matéria sem bloco na grade, a tarefa que estava marcada fora dos blocos da matéria, e a que vem de outro dia livre. Na semana de dois dias trocados, em que a fila segue a ordem de antes da troca, dois assuntos da mesma matéria podem inverter os dias entre si.
4. **Uma parte nunca fica em dois lugares.** A que já estava marcada para outro dia sai de lá no mesmo passo.
5. **A tarefa conta a duração do bloco em que foi posta.** É diferente do "Ficou de ontem", que conserva a duração de origem: ali a tarefa sobrou de outro bloco; aqui a pessoa está montando o dia. A que já estava no dia e não foi mexida conserva a dela.
6. **Bloco de hoje que já acabou não recebe,** pela [regra do Motor](../sistema/motor.md#mexer-na-fila-com-o-dia-em-andamento), e hoje segue protegido: nenhuma tarefa de um bloco já começado sai.
7. **Com o "Ficou de ontem" sem resposta,** a mudança que mexeria nele é recusada com "Primeiro responda o que ficou de ontem."
8. O que não muda nada não é gravado. Aplicar é um passo só do Desfazer, e desfazer devolve o estado idêntico.
9. O efeito mostrado sai do núcleo, com as mesmas operações que serão gravadas.
10. Se o plano mudou com a janela aberta (a IA, por exemplo), o núcleo confere de novo ao aplicar. A escolha que não vale mais é recusada: "O plano mudou. Confira de novo.", com a lista relida.

## Caminhos considerados

| Caminho | O que custa |
|---|---|
| **Marcar as tarefas no dia livre (escolhido pelo dono)** | Usa a tarefa presa, que já existe no banco, no Hoje e no "Ficou de ontem". Sem mudança no banco |
| Trocar o dia livre com outro | Já existe. Só muda a folga de lugar, e não vale para hoje |
| Um tipo novo de dia, "de estudo", que o Bosco enche pela grade | A pessoa não escolhe o que fazer, e pede mudança no banco. O domingo costuma não ter matérias na grade |

**Prova (2026-12-26):** no plano de teste do núcleo, marcar num domingo livre três tarefas dos dias seguintes fez Matemática terminar 3 dias antes e Física, 5. As outras matérias não mudaram. No Hoje, as três apareceram nos blocos certos.

## O que já existe e o que falta

| Peça | Situação |
|---|---|
| Prender uma tarefa num dia fora dos dias de estudo | existe (`Operacao::Agendar`) |
| Hoje, Semana e "Ficou de ontem" mostrarem essa tarefa | existe |
| Medir o efeito, com as frases | existe para as outras mudanças; falta ligar a este lote |
| Dizer o que pode ser escolhido e montar o lote | falta, no núcleo |
| A janela, o item do menu e a coluna sem "Livre" | falta, na tela |
| A linha do Histórico | falta |

**Cuidado para quem constrói:** todo lote da pessoa pode levar também "dias até ontem respondidos" (`ontem::dias_sem_aberta`), e hoje o Histórico chama de "Respondeu o que ficou de ontem" qualquer lote com essa operação e tarefas presas (`acao_no_dia`, em `historico.rs`). O lote novo precisa se distinguir sem mudar o formato do banco.

## Fica para quem constrói

Nomes de funções e comandos, a forma do pedido entre a tela e o núcleo, e o componente da lista. A regra de quais partes valem e em que ordem entram fica no núcleo.

Related: [Dia e tarefas](../sistema/dia-e-tarefas.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Motor](../sistema/motor.md) · [Próximas fatias](../proximas-fatias.md)
