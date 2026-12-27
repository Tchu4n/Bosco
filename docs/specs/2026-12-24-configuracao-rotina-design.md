---
title: "Spec: Configuração, parte B1 (perfil, matérias e grade)"
date: 2026-12-24
tags: [spec, configuracao, materias, grade, perfil]
status: aprovada em 2026-12-24, com as duas mudanças que o dono pediu
---

# Configuração, parte B1: perfil, matérias e grade

A parte B da Configuração foi dividida em duas, e o dono pediu o desenho desta primeira em 2026-12-24. A B2 (nome e datas do plano, blocos e dias de estudo) tem spec própria depois. A [parte A](2026-12-24-configuracao-filas-design.md) já está pronta.

## Intenção

Depois do Começar, a pessoa ainda não consegue mudar o nome dela, criar ou renomear uma matéria, nem trocar o que cada bloco da semana recebe para sempre. Hoje isso só muda refazendo o plano. Com esta parte ela muda, vê antes o efeito na previsão e volta atrás se errar.

## Metas, não-metas, anti-metas

- **Metas:**
  - mudar nome e aniversário;
  - criar uma matéria, editar nome, ícone e cor, e apagar guardando o que já foi feito nela;
  - ver, na Grade semanal, até quando o plano recebe assunto e quando ele termina no ritmo atual;
  - mudar o que uma célula da grade recebe toda semana, inclusive uma atividade fixa nova;
  - ver o efeito antes de gravar o que muda a previsão.
- **Não-metas:**
  - nome e datas do plano, blocos, dias de estudo e tempo livre (parte B2);
  - eventos, duplicar e arquivar plano (parte C);
  - fases e grade própria de cada fase (Planejamento);
  - uma lista de matérias apagadas, para trazer uma de volta (o Histórico já desfaz);
  - escolher qualquer cor pelo círculo ou por código (vai com os Temas);
  - a mensagem de aniversário no Hoje;
  - ferramentas novas para a IA no `bosco-mcp`.
- **Anti-metas:**
  - perder o registro do que a pessoa estudou: as métricas e o relatório final contam com ele;
  - bloco, aviso ou pergunta sobre uma matéria apagada;
  - uma mudança na grade que não aparece em lugar nenhum;
  - apagar, sem a pessoa pedir, o que ela trocou no Calendário para uma semana só.

## Como fica para a pessoa

### A página Configuração

Telas: "Configuração — perfil e plano", "… blocos, grade, matérias", "… grade, escolher célula", "… nova matéria" e "… nova atividade fixa".

- No cartão **Seções**, acendem **Perfil**, **Grade semanal** e **Matérias e cores**. Plano, Blocos e dias, Revisão, IA e Temas continuam apagados, com "Em breve".
- Ao lado das Seções aparece um grupo de cartões por vez. Clicar numa seção mostra o grupo dela e leva o foco ao cartão:

| Grupo | Cartões |
|---|---|
| Perfil | Perfil |
| Grade e matérias | Grade semanal em cima, Matérias e cores embaixo |
| Filas | Cursos e filas ao lado do Histórico, como hoje |

- A página continua abrindo em Cursos e filas.

### Cartão Perfil

- Campos **Nome** (até 40 letras; pode ficar vazio) e **Aniversário** (dia e mês; pode ficar vazio).
- Grava ao sair do campo, com Enter ou ao fechar a janela, com o aviso "Perfil salvo" e Desfazer. Valor inválido não grava, e o erro aparece embaixo do campo.
- O texto de apoio era só "O nome aparece nas saudações."; saiu em 2026-12-27, com as outras [frases soltas](2026-12-27-dicas-design.md). A frase sobre a mensagem de aniversário entra quando ela existir.

### Cartão Matérias e cores

- Cada matéria é uma pílula com ícone, cor e nome. Clicar nela abre **Editar matéria**. O botão **+ Matéria** abre **Nova matéria**.
- A matéria que não aparece em nenhuma célula do cartão Grade semanal traz ao lado "sem bloco na grade": os assuntos dela não têm onde entrar.
- As duas janelas são a mesma: nome (até 24 letras, sem repetir; "física" e "Física" contam como o mesmo nome), ícone, cor e a prévia da pílula. O ícone e a cor vêm sugeridos na matéria nova.
  - **Ícones:** os 48 do desenho, em 8 campos, com busca.
  - **Cores:** as 7 cores de matéria que o assistente já oferece e os 12 pastéis do desenho.
  - O assistente inicial usa a mesma janela, para não haver duas listas diferentes.
- A matéria nasce com a fila vazia e sem bloco. O aviso depois de criar diz isso e leva ao próximo passo: "Redação criada. Escolha um bloco para ela na Grade semanal."
- Mudar nome, ícone ou cor vale em todo o app, inclusive nas tarefas já feitas. Não muda a previsão.
- **Apagar matéria** fica na janela de editar e pede confirmação ali mesmo, dizendo o que sai e o que fica: "12 assuntos saem da fila e 3 blocos por semana ficam livres. As 5 tarefas que você já fez continuam guardadas." Se outra matéria muda de data, a frase do efeito aparece junto.
- A matéria apagada some das listas, dos menus, da grade e das previsões. O que foi feito nela continua no Calendário, com nome e cor, e entra no Desempenho e no relatório. O nome dela fica livre para uma matéria nova.

| A matéria | Apagar |
|---|---|
| tem ou não parte feita | sim |
| tem tarefa no "Ficou de ontem" sem resposta | primeiro responde, com o botão "Ir para o Hoje" |
| é a única do plano | não: "O plano precisa de pelo menos uma matéria." |

### Cartão Grade semanal

- Uma tabela: os blocos nas linhas, os dias de segunda a domingo nas colunas. Cada célula mostra a pílula da matéria, a atividade fixa, Revisão, Simulado ou "—" (livre).
- **O que a tabela mostra** é a rotina sem data para acabar: a grade do plano, já com as trocas "Daqui pra frente" feitas no Calendário (Semana). As trocas que têm fim ("Só esta semana" e "Até o fim da fase") são exceções e não aparecem aqui. Uma nota embaixo da tabela diz isso.
- Num dia que não é de estudo, as células não abrem. A dica diz "Dia livre". Um domingo que a pessoa trocou com a terça "Daqui pra frente" é dia de estudo, e a terça não.
- **Quando termina:** embaixo da tabela, uma linha por informação, com o rótulo à esquerda e as matérias em colunas. Era texto corrido; o dono achou confuso com oito matérias (2026-12-27).

| Rótulo | O que diz |
|---|---|
| Assuntos até | **31 ago**, véspera da reta final |
| No ritmo atual, termina em | **8 set**, 8 dias depois |
| Terminam depois | Química **8 set** |
| Terminam a tempo | Matemática **12 ago**, Física **3 jul** |

  - O que passa fica em vermelho, com ícone, e na linha "Terminam depois". Linha sem matéria não aparece.
  - Matéria sem bloco que chegue ao fim vai para "Não terminam: faltam blocos na grade", a primeira das linhas de matéria, e o plano fica sem data. Matéria com a fila vazia vai para "Sem assuntos".
  - A data é a mesma previsão das outras telas. Sem reta final, vale a data limite. A confirmação de uma troca mostra a data antes e depois: "O plano termina em 19 ago, em vez de 12 ago."
- Clicar numa célula abre o menu logo abaixo dela, igual ao do Calendário: as matérias, "+" (nova matéria), as atividades fixas, "+ atividade fixa", Revisão, Simulado e Livre.
- Escolher um item não grava ainda. O menu passa a mostrar a confirmação:

> **Terça · Tarde: Química → Física**
> Vale toda semana, a partir de ter 29 dez.
> Química termina 1 semana depois (19 ago). Física termina 3 dias antes (30 jun).
> [Cancelar] [Trocar]

- As frases do efeito são as mesmas da [fila](2026-12-24-configuracao-filas-design.md): a data em que cada matéria termina, com o mesmo vermelho. A troca vale toda semana, então o que importa é a data do fim, e não os blocos ganhos ou perdidos (ajuste na execução, 2026-12-25; antes o desenho pedia as frases da janela "Aplicar a troca" do Calendário).
- Se esse bloco já tem uma troca com fim daqui em diante, a confirmação avisa: "Em ter 5 jan continua Biologia, como você trocou no Calendário." ou "Até 30 jun continua Biologia, como você trocou no Calendário."
- Numa semana em que a pessoa trocou dois dias de lugar, a matéria nova acompanha o dia dela: se terça e quinta estão trocadas, a mudança da terça aparece na quinta.
- Escolher o que a célula já tem fecha o menu, sem gravar.
- Escolher "+" (nova matéria) abre a janela dela e, ao criar, volta à confirmação da célula com a matéria nova. São dois passos do Desfazer.
- Tudo funciona pelo teclado, como no menu do Calendário.

### Nova atividade fixa

- Abre pelo botão **+ Atividade fixa** do cartão ou pelo menu da célula, que já traz o dia e o bloco marcados.
- Campos: nome (até 24 letras; a atividade que o plano já tem com nome maior, vinda do assistente, continua valendo no menu da célula), dias (um ou mais, só os de estudo) e bloco. O efeito aparece antes de criar.
- **Sem duração e sem "Vale em"**, que estão no desenho. Um bloco recebe uma coisa só, então a atividade ocupa o bloco inteiro. Para um treino de 40 minutos, a pessoa vai criar um bloco de 40 minutos, na parte B2.
- Para tirar uma atividade, a pessoa escolhe outra coisa na célula. Quando ela não está mais na tabela nem em nenhuma troca daqui em diante, some do menu.

### No Calendário (Semana)

No menu da célula, "+" (matéria) e "+ atividade fixa" hoje estão apagados com "Chega com a Configuração". Passam a levar à página Configuração, com a janela correspondente aberta.

### No Histórico

| Mudança | Linha |
|---|---|
| perfil | "Mudou o perfil" |
| matéria nova | "Criou a matéria Redação" |
| matéria editada | "Editou a matéria Redação" |
| matéria apagada | "Apagou a matéria Redação" |
| grade | "Terça à tarde virou Física, toda semana" |
| atividade fixa em mais de um dia | "Pôs Treino na grade em 3 dias" |

O Desfazer da linha segue a regra da parte A: tira só aquela mudança, e fica apagado com o motivo se a mesma coisa mudou depois ("Esta matéria mudou depois"). A linha que criou uma matéria só se desfaz enquanto a matéria não tem assunto nem bloco ("Esta matéria já está em uso"). Linha de assunto ou tarefa de uma matéria apagada fica com o botão apagado: "A matéria foi apagada".

## Regras que não podem quebrar

1. **O passado não muda.** Nenhuma feita sai, muda de dia, de bloco ou de matéria.
2. **A grade nova começa na primeira semana em que não mexe em bloco que já começou.** Se a pessoa muda "quinta de manhã" numa quinta às 10h, vale a partir da quinta seguinte. O mesmo vale se a quinta desta semana está trocada com hoje. No plano que ainda não começou, vale desde a primeira quinta dele.
3. **A tarefa em andamento fica no Hoje** quando a grade muda, e um bloco que já começou não ganha nem perde tarefa, com a mesma proteção da fila. A exceção é apagar a matéria dela: a tarefa sai, porque foi a pessoa que pediu.
4. **O que a pessoa vê na tabela depois de trocar é o que ela escolheu.** A escolha vence as trocas "Daqui pra frente" feitas antes naquela célula e não toca nas que têm fim.
5. **Apagar uma matéria guarda o passado e limpa o futuro.** A matéria ganha a data em que foi apagada; nada é removido. Daquele dia em diante os blocos dela valem como livres e a fila não anda. Antes dele, o feito e o planejado ficam como eram. O Desfazer devolve tudo igual.
6. **Mudança que mexeria no "Ficou de ontem" ainda sem resposta espera a resposta,** com o botão "Ir para o Hoje", como na fila.
7. **O que não muda nada não é gravado.** Uma célula só abre se ainda há, até a data limite, um dia de conteúdo em que ela valeria. Quando nenhuma abre, porque a reta final ou a data limite chegou, o cartão diz "Não há mais dias de conteúdo: a grade não muda mais."
8. Cada ação é um passo só do Desfazer, e desfazer devolve o estado idêntico.
9. O efeito mostrado é o mesmo que será gravado: sai do núcleo, com as mesmas operações numa cópia.

## Caminhos considerados

**Como guardar a mudança da grade**
- **Como uma troca duradoura (escolhido).** É o mesmo registro do "Daqui pra frente" do Calendário, posto na lista antes das trocas que têm fim. Tem data de início, então o passado e os blocos já começados ficam protegidos, e o efeito e o Desfazer já existem.
- Reescrever a grade da fase. Parece mais direto, mas ela não tem data de início: mudaria também a parte de hoje que já passou. E uma troca "Daqui pra frente" antiga continuaria por cima, escondendo a mudança.

**Como confirmar a troca de uma célula**
- **No próprio menu (escolhido):** um clique a mais, e a célula continua à vista.
- A janela "Aplicar a troca" do Calendário: ela pergunta até quando vale, e aqui é sempre toda semana.
- Gravar na hora, com Desfazer: mais rápido, mas a pessoa só veria o efeito depois.

**Como apagar uma matéria** (o dono pediu para poder apagar a que tem algo feito, guardando o registro)
- **Marcar com a data (escolhido):** nada é removido, então o registro, a grade antiga e o Desfazer saem de graça. A mesma regra serve para matéria com ou sem parte feita.
- Marcar só com sim ou não: a grade dos dias passados perderia os blocos dela, e o gráfico "Blocos por dia da semana" ficaria errado.
- Remover e copiar o que foi feito para outro lugar: duas fontes para a mesma conta, e o Desfazer teria de juntar as duas.

## Limites para quem constrói

- **A troca duradoura já existe:** `MudancaNaGrade::Celula` com `Ate::Sempre`, e `InserirMudancaNaGrade` com posição (`operacoes.rs`). A posição certa é logo depois da última troca sem fim que mexe naquela célula (inclusive uma troca de dias); sem nenhuma, no começo da lista. Assim as trocas com fim continuam por cima. Se outra troca sem fim da mesma célula só começa mais adiante, a mudança entra também logo depois dela, a partir daquela data.
- **O `desde` é uma data do dia da semana da célula,** nunca o início do plano direto: a mudança vale nos dias da semana iguais ao do `desde`. Ele não passa da data limite nem cai fora de fase de Conteúdo.
- **Caso raro aceito:** se a pessoa trocou um bloco só numa semana, depois trocou aqueles dias "Daqui pra frente" e depois mudou a mesma célula na grade, a troca daquela semana se perde. A confirmação não mostra o aviso de que ela continua.
- **As duas proteções não são iguais:** usar a da fila (`fila::proteger`), que também segura as feitas de hoje e recusa com o "Ficou de ontem" sem resposta. A da Semana (`manter_no_bloco`) sozinha não basta.
- **Fase com grade própria (Planejamento, futuro):** uma troca sem fim passa por cima da grade de todas as fases seguintes. Hoje nenhuma tela cria fase com grade própria. Quem criar terá de fazer a grade da fase vencer o que foi mudado aqui antes dela.
- **Cuidado com duas mudanças iguais na lista** (Física, depois Química, depois Física de novo): a inversa tira a última igual (`DesfazerMudancaNaGrade`), e o Desfazer da primeira linha não mudaria nada visível. Nesse caso o botão fica apagado, com "A grade mudou depois". Vale também para uma linha de troca de célula feita na Semana.
- **Mudar uma matéria precisa de operação nova** (`DefinirMateria`), que serve para editar e para apagar. `RemoverMateria` fica só para desfazer a criação e para a troca de plano.
- **Quem trata a matéria apagada é o motor,** num lugar só (`montar_semana` e o começo de `encaixar`), pela data. Provado em 2026-12-24 numa cópia do núcleo, com 4.500 planos sorteados: nenhuma feita some ou muda, a grade dos dias passados fica igual, nada da matéria aparece dali em diante e o desfazer volta ao idêntico.
- **Livre e o tempo livre planejado:** vale a regra de hoje. Bloco de matéria trocado por Livre gasta o tempo livre da semana; célula que é Livre na grade da fase não gasta ([Motor](../sistema/motor.md#tempo-livre-planejado)). O bloco de matéria apagada também não gasta.
- **O Histórico hoje recusa desfazer sozinhos** o perfil e a criação de matéria (`Impedimento::CriouOPlano`). Isso muda aqui.
- **A versão do banco sobe para 7,** com uma coluna nova, `materia.apagada` (a data, ou vazio), e uma tabela nova, `atividade_feita`. O `bosco-mcp` antigo recusa o banco. O app e o conector são trocados juntos.
- **A cor continua guardada como nome** (`materia/mat`, `paleta/rosa`), nunca como código ([decisão D3](../decisoes/2026-12-18-fatia-1-dados-e-assistente.md)). O texto sobre o pastel precisa passar no contraste AA.
- O nome da matéria é gravado sem espaços nas pontas e comparado sem diferença de maiúsculas, no núcleo. Hoje `CriarMateria` compara o texto exato. O conector acha a matéria pelo nome exato.
- Toda regra no núcleo; a tela só mostra o que ele devolve, inclusive quais células abrem e se a matéria pode ser apagada.
- O que muda do desenho (grupos de cartões, sem duração, sem "Vale em", sem círculo de cores, confirmação no menu) é anotado no [mapa das telas](../design/mapa-telas.md).

## O que o Desempenho vai precisar

O dono pediu para olhar as telas "Desempenho" e "Desempenho — gerar relatório" antes, para não perder dado agora.

| O que a tela mostra | De onde vem | Situação |
|---|---|---|
| Ritmo: assuntos concluídos por semana | as feitas, com o dia | guardado, inclusive de matéria apagada |
| Ritmo: ideal e total | assuntos do plano; o de matéria apagada só conta se foi concluído | guardado |
| Previsão e dias de folga | o motor, matéria por matéria | pronto; é a mesma conta de "Quando termina" |
| Blocos por dia da semana (% concluídos) | o planejado de cada dia que passou | a grade nova tem data de início e a matéria tem data de saída, então o planejado antigo não muda; o Histórico guarda cada mudança com a hora |
| Questões por semana | quantas questões por dia | não existe; chega com Metas e Simulados |
| Acerto por assunto, simulados | erros por assunto | não existe; chega com Simulados. O assunto de matéria apagada continua no banco, então o acerto dele não se perde |
| Horas estudadas (não está no desenho) | a duração do bloco no dia em que foi feito | a feita não guarda a duração. **A B2, que muda os horários, tem de guardar** |

### As outras telas que usam dados

Conferidas em 2026-12-24, a pedido do dono, contra os desenhos e o que o banco guarda.

| Tela | O que ela usa | Situação |
|---|---|---|
| Calendário → Mês, dias que passaram | as feitas | guardado; a matéria apagada mantém a cor |
| Calendário → Mês, "Previsão por matéria" (ainda não existe) | o motor | a mesma conta de "Quando termina", sem as apagadas |
| Hoje → "Revisão sugerida" | o dia em que cada assunto foi feito (1, 7, 15 e 30 dias) | guardado. A sugestão tem de pular matéria apagada |
| Planejamento → Metas, prazo de matéria | a previsão do motor | pronto. A fatia Metas decide o que fazer com a meta de uma matéria apagada |
| Planejamento → Metas e Hoje → "Metas da semana": questões e hábitos | quantas questões, e em que dias o hábito foi cumprido | não existe; chega com Metas |
| Planejamento → Fases | uma grade por fase | a troca sem fim da Grade semanal passa por cima das fases seguintes. Hoje só há uma grade; a fatia das fases tem de decidir isso |
| Simulados e cronômetro | acertos, tempo e erros por assunto | não existe; chega com Simulados, em tabelas próprias |
| Pendências → "Assunto adiado" | quantas vezes seguidas o assunto foi adiado | **ninguém conta hoje**: a resposta "A fila anda" grava só que o dia foi respondido. A contagem começa quando a fatia Revisão existir |
| Hoje → atividade fixa (Treino) | em que dias foi feita | não aparecia no Hoje nem podia ser marcada; **entra nesta etapa** (ver abaixo) |

**A atividade fixa no Hoje** (aprovada pelo dono em 2026-12-24). Esta etapa é a primeira que deixa criar uma atividade fixa, e o Hoje mostraria o bloco dela vazio, sem nome. Ela passa a aparecer no bloco com o nome e o círculo de marcar, e o banco guarda o dia, o bloco, o nome e a duração. Sem marcar, não vira Atrasada, não entra no "Ficou de ontem" e não impede o dia dourado. Só dá para marcar a de hoje; depois de marcada, ela continua lá mesmo se a grade mudar.

Um limite que já existe: o tempo livre da semana é contado do fim para o começo, então uma mudança na quinta, ou apagar uma matéria, pode deslocar o tempo livre de um dia que já passou **na mesma semana**. As semanas anteriores não mudam.

## Como saber que está pronto

- Mudanças sorteadas (perfil, matérias, grade), misturadas com as da Semana, da fila e com feitas: desfazer tudo volta ao estado idêntico, nenhuma feita muda, a grade dos dias passados não muda, e nada de matéria apagada aparece dali em diante.
- Trocar uma célula que já tem trocas dos três alcances e uma troca de dias, em várias ordens: a tabela mostra a escolha, e as trocas com fim continuam valendo, fora o caso raro aceito.
- Mudar a grade não tira nem põe tarefa num bloco de hoje que já começou, também quando hoje está trocado com outro dia.
- Na última semana antes da reta final, nenhuma célula aberta grava uma mudança que o Calendário nunca mostraria.
- Um banco da versão 6 abre, e o histórico dele desfaz e refaz igual.
- Tudo o que o mouse faz, o teclado também faz.
- As telas ficam abaixo de 2% de diferença do desenho, fora o que esta spec muda.
- No app compilado, com uma cópia do plano: criar uma matéria, dar um bloco a ela, trocar uma célula, pôr uma atividade fixa, apagar uma matéria com tarefa feita, ver o feito no Calendário e desfazer tudo pelo Histórico.

## Decisões do dono (2026-12-24)

- Dá para apagar uma matéria com algo já feito, guardando o registro para as métricas e o relatório final.
- A Grade semanal mostra o dia em que o plano acaba e o dia projetado, com alerta se passar.
- A atividade fixa pode ser marcada no Hoje, e o dia fica guardado.

## Decisões minhas, para o dono conferir

- "O dia em que acaba" é o último dia que recebe assunto: a véspera da reta final ou, sem ela, a data limite. É a mesma régua do vermelho nas outras telas.
- Ao apagar uma matéria, os blocos dela ficam livres, em vez de irem para outra matéria.
- A atividade fixa ocupa o bloco inteiro.
- A tabela mostra só a rotina sem data de fim: vence as trocas "Daqui pra frente" e respeita as de "Só esta semana" e "Até o fim da fase".
- Pôr Livre na grade gasta o tempo livre planejado, igual ao Calendário.
- O círculo de cores fica para os Temas; entram os 12 pastéis.
- O Perfil grava ao sair do campo, sem botão Salvar.

Related: [Parte A, filas e histórico](2026-12-24-configuracao-filas-design.md) · [Mapa das telas](../design/mapa-telas.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Motor](../sistema/motor.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Modelo de dados](../sistema/modelo-de-dados.md)
