---
title: Dia e tarefas
date: 2026-12-13
tags: [sistema, hoje, tarefas]
---

# Dia e tarefas

> [!NOTE]
> **Situação em 2027-01-02:** **pronto**, também [as questões](#questões-no-hoje) e [a revisão](#revisão-no-hoje) no Hoje; o [simulado no Hoje](#simulado-no-hoje) está em construção. Faltam as pílulas do topo, o relógio grande, a mensagem de aniversário, o aviso da semana de evento e o "Não perguntar de novo".

O Hoje mostra os blocos do dia (ex.: Manhã, Tarde, Noite), cada um com suas tarefas. O bloco em andamento fica em destaque ("agora").

## Estados da tarefa

```mermaid
stateDiagram-v2
    [*] --> Pendente
    Pendente --> Atual: o bloco começa e é a próxima
    Atual --> Feita: marcada como feita
    Pendente --> Feita: marcada como feita
    Atual --> Atrasada: o bloco acabou aberta
    Pendente --> Atrasada: o bloco acabou aberta
    Atrasada --> Feita: marcada no bloco seguinte
    Atrasada --> Presa: Desfazer do aviso (volta ao bloco de origem)
    Presa --> Feita: marcada como feita
    Presa --> Pergunta: o dia acabou aberta
    Atrasada --> Pergunta: o dia acabou aberta
    Pendente --> Pergunta: o dia acabou aberta
    Pergunta --> TempoLivre: no próximo tempo livre
    Pergunta --> DiaEscolhido: num dia que eu escolher
    Pergunta --> NaFila: a fila anda
    TempoLivre --> Presa: presa no bloco livre, noutro dia
    DiaEscolhido --> Presa: presa no dia e bloco escolhidos
    [*] --> Presa: escolhida num dia livre
    NaFila --> [*]: volta ao início da fila
    Feita --> [*]
```

| Estado | O que significa |
|---|---|
| **Pendente** | ainda não começou |
| **Atual** | a primeira tarefa aberta do bloco de agora que não é Atrasada; a pílula conta o tempo desde o começo do bloco ("0:32 de 1h10") e continua depois da duração. O relógio grande do Hoje mostra só a hora |
| **Feita** | concluída; continua visível, riscada |
| **Atrasada** | veio arrastada de um bloco anterior do mesmo dia (contorno laranja, bonequinho correndo) |

## Arrasto entre blocos

Decisão D3 do Plano 3, 2026-12-21.

- Tarefa aberta quando o bloco acaba aparece no **próximo bloco do mesmo dia** como Atrasada. O arrasto é calculado na hora de desenhar o Hoje; nada é gravado. Se o bloco que acabou é o último do dia, a tarefa fica nele e vai para o "Ficou de ontem" no dia seguinte.
- Um toast avisa uma vez por tarefa, com os nomes como a pessoa os escreveu: "Manhã não terminou · Cálculo mental foi para Tarde". Ele espera a janela "Ficou de ontem" fechar, e sai da fila se a tarefa deixou de estar arrastada.
- O **Desfazer** do toast prende a tarefa no bloco de onde ela saiu (grava uma tarefa presa). Ela não é mais arrastada, e o Ctrl+Z desfaz isso.
- Toda tarefa presa a um dia e bloco (pelo Desfazer, pelo "Ficou de ontem", por um dia escolhido, pelo bloco cortado com "Hoje", pelo [Estudar num dia livre](#estudar-num-dia-livre) ou pela proteção dos blocos de hoje já começados, na Semana e na fila) fica no bloco dela e não é arrastada; se ficar aberta, volta no "Ficou de ontem".
- A Atrasada diz "Atrasada de <Bloco> · <duração>" (texto trocado a pedido do dono em 2026-12-22) e entra na conta do bloco. A duração de uma tarefa é a do bloco para o qual ela foi planejada, mesmo depois de marcada como feita em outro bloco; a [feita guarda esses minutos](modelo-de-dados.md), e mudar o horário depois não os altera.
- O bloco para o qual uma feita foi planejada não depende de onde ela foi marcada: as partes que o dia tinha na fila da matéria ocupam, em ordem, os blocos dessa matéria no dia, como no começo do dia. Assim, com a matéria na Manhã e na Tarde, a Atrasada da Manhã feita na Tarde devolve a Manhã, e a tarefa da Tarde continua a Atual, sem novo arrasto; e a tarefa da Tarde marcada adiantada fica com a Tarde, sem tirar a Atual da Manhã.
- Se o bloco passa a ter mais tarefa do que tempo, o rodapé avisa com o ícone de alerta: "4h50 de 4h00 — 50 min a mais". É aviso, não trava.
- A Atrasada marcada como feita fica feita no bloco em que foi marcada.

## Mudar os blocos de hoje

Vale quando a pessoa muda os blocos e escolhe **Hoje** ([rotina](motor.md#rotina-blocos-dias-e-tempo-livre)): o que já aconteceu fica, e o resto do dia segue os blocos novos.

| O bloco de hoje | O que acontece |
|---|---|
| já acabou | fica como foi |
| está em andamento e continua valendo nesta hora | mantém o começo e ganha o fim novo |
| está em andamento e passou para mais tarde | vai para o horário novo, com a tarefa dele |
| está em andamento e foi tirado, ou o horário novo já passou | termina agora, e a tarefa aberta pula para o próximo bloco de hoje como Atrasada |
| ainda não começou | segue o horário novo; se a hora de começar já passou, começa agora |
| ainda não começou e foi tirado, ou o horário novo já passou | sai de hoje, e a tarefa volta para a fila |
| é novo | entra vazio, se ainda não acabou |

- O bloco que começa exatamente na hora da mudança conta como ainda não começado.
- **A tarefa que pula** usa o [arrasto](#arrasto-entre-blocos), com o mesmo aviso. O bloco cortado guarda a duração que tinha, então a tarefa e o tempo livre da semana não encolhem com ele. A que estava presa ali não é arrastada: o lote a prende no próximo bloco. Sem outro bloco hoje, a tarefa fica onde estava e aparece no "Ficou de ontem" do dia seguinte. O efeito diz antes de salvar ("Cálculo mental passa da Tarde para a Noite.").
- A tarefa Atrasada cujo bloco de destino sai continua no Hoje, no próximo bloco que não acabou.
- Se a semana perde blocos, o tempo livre pode passar para um bloco de hoje que ainda não começou, como na Grade semanal. O bloco que já começou com tarefa e continua fica com ela, com a [proteção da fila](motor.md#mexer-na-fila-com-o-dia-em-andamento). Se a mudança poria outra tarefa nele, o bloco vira Livre só hoje, na mesma gravação, e o Desfazer o devolve; vale também para a mudança de datas.
- **"Hoje" fica apagado** se tiraria de hoje um bloco que ainda não começou e já tem algo feito ("A Noite de hoje já tem tarefa feita."), ou se o dia ficaria sem nenhum bloco ("Hoje ficaria sem nenhum bloco.").

## Atividade fixa no Hoje

- A atividade fixa aparece no bloco com o nome, a duração do bloco e o círculo de marcar. Não é uma tarefa.
- Só dá para marcar a de hoje. A marcação guarda o dia, o bloco, o nome e a duração do bloco naquele dia (o [Desempenho](desempenho.md) precisa das horas).
- Sem marcar, não vira Atrasada, não é a Atual, não entra no "Ficou de ontem" e não impede o dia dourado. Marcada, também não doura um dia sem tarefa.
- Marcada, continua no Hoje mesmo que a grade mude ou o dia vire folga. Em dia de folga, de simulado, de revisão ou livre, só aparece a marcada.
- Marcar e desmarcar entram no Histórico ("Fez Treino", "Desmarcou Treino") e se desfazem.

## Questões no Hoje

- **Botão Anotar questão errada:** um círculo pequeno com um marcador de página, à direita da matéria, em cada tarefa. Abre a janela já em "Refazer questão", com a matéria preenchida. Continua na tarefa concluída, porque muitas vezes o erro só aparece na correção. A atividade fixa não tem.
- O marcador de página é o ícone da questão no app inteiro: o sino já é o das notificações, e o lápis já quer dizer "editar".
- A etiqueta do bloco de Revisão diz "Noite · Revisão" (ou "Noite · Revisão · agora"), e dentro dele aparecem as questões que voltaram ([Revisão](revisao.md#a-questão-errada)).
- A questão não é tarefa: não vira Atrasada, não entra no "Ficou de ontem", não impede o dia dourado e não doura um dia sem tarefa.

## Revisão no Hoje

Regras em [Revisão](revisao.md#sugestões-de-revisão).

- No bloco de uma matéria, embaixo das tarefas, até 2 assuntos dela já vistos, sob "Para revisar". No bloco de Revisão, eles entram depois das questões.
- A sugestão não é tarefa: não vira Atrasada, não entra no "Ficou de ontem", não impede o dia dourado, não doura um dia sem tarefa e o tempo dela não entra na conta do bloco.

## Simulado no Hoje

**Em construção (Plano 14).** Regras em [Simulados](simulados-e-provas.md).

- Num dia de estudo, o bloco que a grade do dia marca como **Simulado** diz "Simulado", com o botão **Registrar simulado**. Numa troca de dias, vai junto. Se uma tarefa foi arrastada para ele, aparecem os dois.
- No dia marcado como simulado e na reta final, o botão fica ao lado da frase do dia. Folga, dia livre e dia de revisão não têm botão.
- O botão abre a página Simulados com a janela de registrar; sem categoria nenhuma, só a página, com o quadro que oferece as do ENEM.
- O bloco não é tarefa: não muda o dia dourado nem o sino, e não registrar não deixa pendência.

## Dia de folga, de simulado e dia trocado

Decisões do Plano 4, 2026-12-22.

- No Hoje, o dia de folga diz "Hoje é folga: nada planejado. Aproveite para descansar." e o de simulado "Hoje é dia de simulado.". Os dois mostram os blocos que têm feitas ou tarefas presas, como o dia livre com tarefa presa já faz.
- Ao marcar um dia como simulado ou folga, as **tarefas presas abertas** daquele dia são soltas no mesmo lote e voltam para a fila; a presa já feita fica. O Desfazer as prende de novo. "Hoje vai ser folga" mantém o que já foi feito hoje.
- Na troca de dois dias, as tarefas presas vão junto para a outra data, no mesmo bloco e com a mesma duração.
- Marcar a tarefa feita num dia trocado não cria tarefa nova no bloco, o dia fica dourado quando tudo foi feito, e o "Ficou de ontem" não pergunta por ela: o bloco da feita sai do plano do começo daquele dia (ver [Motor](motor.md)).
- Um dia livre que recebeu a troca é dia de estudo no Hoje, no encaixe e no "Ficou de ontem".

```mermaid
flowchart TD
    A[Dia marcado como simulado ou folga] --> B[Os assuntos do dia voltam às filas]
    A --> C{Tarefa presa do dia}
    C -->|aberta| D[Solta e volta para a fila,<br/>no mesmo lote]
    C -->|já feita| E[Fica]
    A --> F{Tipo}
    F -->|folga| G[Gasta o tempo livre da semana]
    F -->|simulado| H[Não gasta]
```

## Dia de revisão

Um dia sem nada que a pessoa trocou por revisão no Calendário ([quando a opção aparece](edicao-em-niveis.md#o-dia-de-revisão)).

- O Hoje diz "Hoje é dia de revisão." e mostra todos os blocos do dia, todos de Revisão. Sem questão nem assunto, acrescenta "Nada para revisar hoje.".
- Valem as [regras da Revisão](revisao.md#sugestões-de-revisão): questões antes, até 5 linhas por vez, no bloco em andamento. Como nenhuma matéria tem bloco, entram assuntos de todas.
- Os horários são os do dia, como em [Estudar num dia livre](#estudar-num-dia-livre).
- Não recebe assunto novo: "Estudar neste dia…" não abre nele, e ele não é próximo tempo livre. Se a pessoa o escolhe no "Ficou de ontem", a tarefa presa aparece no bloco dela.

## Fim do dia com tarefa aberta

Decisão do dono em 2026-12-14. Tela: "Hoje — ficou de ontem".

- Na próxima abertura do Bosco, ou quando a data muda com o app aberto, a janela **Ficou de ontem** pergunta, para cada tarefa aberta, para onde ela vai:
  - **No próximo tempo livre:** o primeiro tempo livre planejado, bloco trocado por Livre ou dia livre que vier. A ordem da fila não muda, mas a data de término pode mudar ([Quando termina](motor.md#quando-termina));
  - **Num dia que eu escolher:** dia e bloco escolhidos pela pessoa;
  - **A fila anda:** volta para o início da fila da matéria, e a previsão da matéria recua.
- Conta como aberta o que o motor punha naquele dia, mais as tarefas presas a ele, menos o que foi feito, em todos os dias depois do último já respondido (sem resposta nenhuma, só ontem; no máximo os últimos 14 dias). Decisão D4 do Plano 3.
- Marcar uma tarefa, criar assunto, mexer na fila, mudar a Semana, os blocos ou as datas, planejar um dia livre, quando nenhum dia passado ficou aberto, grava no mesmo lote que os dias até ontem estão respondidos: um assunto criado depois nunca aparece aberto num dia que já passou, e o dia que passou não ganha tarefa aberta quando o tempo livre muda de lugar.
- O próximo tempo livre é o primeiro bloco liberado pelo tempo livre, de agora em diante e ainda não terminado, ou um bloco de matéria que a pessoa trocou por Livre (também ainda não terminado), ou o primeiro bloco de um dia fora dos dias de estudo, o que vier antes; nunca num dia de simulado, de folga ou de revisão, nem dentro de uma fase Só simulados ou Folga. Uma tarefa presa num dia fora dos dias de estudo aparece no Hoje desse dia.
- O **bloco trocado por Livre** (decisão do dono em 2026-12-24) segue as regras dos outros blocos livres: não vale em dia de folga, de simulado ou de revisão, e conta o que já está preso ali. Só vale o bloco que era de matéria; Treino ou Revisão trocados por Livre, e o bloco que já nasceu livre na grade, não. Numa troca de dias, ele vai junto. A tarefa presa nele aparece no Hoje e na Semana.
- "Num dia que eu escolher" vale de hoje até a data limite, sem os blocos de hoje que já acabaram (ficam desabilitados). Os blocos oferecidos são os do dia escolhido, que podem não ser os de hoje; se o bloco já tem tarefa, aparece um aviso vermelho e a escolha continua possível.
- O aviso Info só mostra o efeito que o núcleo calculou: enquanto calcula, ou com a escolha sem data, fica vazio (guardando o espaço do anterior); se a escolha não pode ser gravada, diz por quê.
- Cada opção mostra o efeito antes de aplicar ("Matemática termina 1 dia depois"), comparado com o plano em que a tarefa tivesse sido feita. Uma tarefa presa num bloco da própria matéria ocupa o lugar do próximo assunto, e a fila dela anda um bloco depois; o efeito mostra isso. Se a tarefa vai para depois do último assunto da matéria (no próximo tempo livre, por exemplo), a matéria passa a terminar no dia da tarefa ([Quando termina](motor.md#quando-termina)), e o efeito diz ("Matemática termina 2 dias depois").
- Se não houver tempo livre até a data limite, a primeira opção aparece com aviso, mas segue disponível (avisa, não bloqueia): escolhida, a tarefa volta para a fila ("Não há tempo livre até a data limite: a tarefa volta para a fila.").
- Já vem marcada "No próximo tempo livre" a tarefa que cabe no tempo livre da semana do próximo tempo livre: em ordem de dia e bloco, cada tarefa vai para o primeiro bloco livre da semana que ainda tem os minutos dela. As que não cabem vêm marcadas "A fila anda"; sem tempo livre nenhum, todas. Decisão do dono em 2026-12-22.
- A tarefa presa guarda a duração do bloco para o qual foi planejada, e é essa duração que ela conta no rodapé do bloco onde está: duas tarefas de 70 min num bloco livre de 4 h dão "2h20 de 4h00". Tarefa presa gravada antes disso conta a duração do bloco em que está. Decisão do dono em 2026-12-22.
- O que já está num bloco livre gasta o tempo dele: as tarefas presas ali (de uma resposta anterior) e as escolhidas nesta janela para aquele dia e bloco. Só as tarefas que ficam em "No próximo tempo livre" ocupam o tempo livre; trocar uma delas solta o lugar.
- Escolhida à mão "No próximo tempo livre" para uma tarefa que não cabe, ela vai para o último bloco livre da semana, e o rodapé do bloco avisa que passou do tempo (avisa, não trava).
- Se as escolhas fazem uma matéria terminar depois da data limite, a janela mostra em vermelho: "<Matéria> passa da data limite: termina <dia mês>, a data limite é <dia mês>." Nos avisos de previsão, aqui e na Semana, a data que não é do ano de hoje leva o ano ("14 jan 2028"). O Aplicar continua habilitado.
- Fechar a janela no X equivale a "A fila anda", a regra antiga.
- "Não perguntar de novo" grava a escolha como padrão, que pode ser mudado em Configuração. Fica escondido até a Configuração ter onde mudar o padrão.
- Uma tarefa aberta que já estava presa a um dia é solta antes de ir para o destino escolhido.
- A resposta grava até que dia o "Ficou de ontem" foi respondido, no mesmo lote.
- **Fila mexida antes da resposta** (decisão de 2026-12-24; só acontece se o dia virar, ou se a resposta for desfeita pela IA, com o app aberto): a mudança na fila, ou o Desfazer de uma linha do Histórico, que trocaria as tarefas que a janela vai perguntar é recusada (`ontem_sem_resposta`), e a tela diz "Primeiro responda o que ficou de ontem.", com um botão que leva ao Hoje. A mudança que não troca essas tarefas passa: um assunto novo no fim, por exemplo, desde que ele não entre num bloco que ficou vazio num dia ainda sem resposta. Mudar a grade, os blocos ou as datas pela Configuração segue a mesma regra (o cartão oferece "Ir para o Hoje"), e não se apaga uma matéria que tem tarefa na pergunta.
- Tudo pode ser desfeito.

Como a janela decide o que vem marcado e o que cada escolha faz:

```mermaid
flowchart TD
    A[Abre o app ou a data muda] --> B{Algum dia depois do último<br/>respondido deixou tarefa aberta?<br/>olha no máximo 14 dias}
    B -->|não| Z[Nada a perguntar]
    B -->|sim| C[Janela Ficou de ontem<br/>uma linha por tarefa aberta]
    C --> D{A tarefa cabe no tempo livre<br/>da semana do próximo tempo livre?<br/>blocos livres em ordem, descontando<br/>o que já está preso neles}
    D -->|cabe| E[Vem marcada<br/>No próximo tempo livre]
    D -->|não cabe ou não há tempo livre| F[Vem marcada<br/>A fila anda]
    E --> G[A pessoa confere ou troca:<br/>tempo livre, dia escolhido no<br/>campo ou no calendário, fila anda]
    F --> G
    G --> H[Aviso calculado pelo núcleo:<br/>efeito em cada matéria, uso do tempo livre,<br/>vermelho se passa da data limite,<br/>laranja se o tempo livre não dá para tudo]
    H --> I{Aplicar ou fechar no X?}
    I -->|Aplicar| J[Um lote: tarefas presas nos novos dias<br/>e dia respondido = ontem]
    I -->|X| K[Um lote: tudo vira A fila anda<br/>e dia respondido = ontem]
    J --> L[Ctrl+Z desfaz o lote<br/>e a janela volta]
    K --> L
```

## Estudar num dia livre

A pessoa abre um dia livre (fora dos dias de estudo), escolhe o que estudar em cada bloco e vê, antes de gravar, quanto o plano adianta. As escolhas viram tarefas presas; o banco não muda. O menu e a janela estão no [Mapa das telas](../design/mapa-telas.md#estudar-num-dia-livre).

**Qual dia abre:** um dia livre, de hoje até a data limite, só em fase de Conteúdo. O dia que ficou livre por uma troca de dias abre. O que tem folga, simulado ou revisão por cima não abre. Hoje livre com todos os blocos já acabados também não: "Os blocos de hoje já acabaram."

**Os blocos:** uma linha por bloco do dia, um assunto por bloco. Tudo começa vazio e a pessoa preenche só o que quiser. O dia já planejado abre com o que está marcado.

- O bloco de hoje que já acabou não recebe. O que está em andamento e vazio pode ser escolhido; se já tem tarefa, fica travado.
- A tarefa já feita aparece travada.
- O bloco com mais de uma tarefa aparece travado, com as duas. Só acontece quando o "Ficou de ontem" pôs mais de uma ali.

**A lista** vem agrupada por matéria: primeiro as que não terminam a tempo, depois as outras, na ordem da Configuração. A data de término e essa ordem são as do plano gravado: não mudam com as escolhas da janela. Se a matéria da tarefa que está no bloco não tem mais nada a oferecer, ela vem em primeiro, só com essa tarefa. Em cada uma, só os assuntos planejados para depois daquele dia, ou ainda sem data, na ordem da fila. Cada um mostra a data; o que não tem aparece sem ela.

- O que está planejado para antes não aparece, porque escolhê-lo o atrasaria.
- Para montar a lista, só a tarefa que a pessoa tirou de um bloco volta para a fila; as que ficam no dia continuam marcadas nele e não voltam à fila para montar a lista. A que saiu do dia continua sempre na lista, e devolvê-la não muda nada.
- O assunto de vários blocos entra uma parte por vez, na ordem, e só com as partes planejadas para depois do dia. Se a parte 1 está na sexta e a 2 na segunda, o sábado oferece a "parte 2 de 2". Escolhido em dois blocos, ocupa as duas próximas. Sem mais partes, sai da lista dos outros blocos.

**Regras que não podem quebrar:**

1. **Só o dia aberto recebe.** Ele continua fora dos dias de estudo: a grade, as outras semanas e o tempo livre planejado não mudam. Para o "No próximo tempo livre" do "Ficou de ontem", o que foi posto no dia conta como ocupado. No mesmo lote, a [proteção do dia em andamento](motor.md#mexer-na-fila-com-o-dia-em-andamento) pode prender uma tarefa de hoje onde ela já está, ou pôr Livre num bloco de hoje que já acabou; isso não entra no "3 tarefas no sábado 26".
2. **Ninguém vai para depois.** Uma parte só pode ser escolhida se está planejada para depois do dia, ou se ainda não tem data. A que já está no dia pode ficar ou mudar de bloco. Só tirar uma tarefa do dia, por vontade da pessoa, a manda de volta para a fila, e o efeito mostra isso.
3. **A fila anda no lugar do que saiu.** Os assuntos seguintes da matéria ocupam os blocos que ficaram vagos, e é isso que adianta o plano. **Nenhuma matéria termina mais tarde** por causa de uma escolha. Se a pessoa tirou uma tarefa do dia, a comparação é com o plano em que ela já voltou para a fila: nenhuma matéria termina depois do que terminaria nesse plano, e a única exceção é passar a terminar no próprio dia aberto. Três casos sem ganho para os seguintes: a matéria sem bloco na grade, a tarefa que estava marcada fora dos blocos da matéria, e a que vem de outro dia livre. Na semana de dois dias trocados, em que a fila segue a ordem de antes da troca, dois assuntos da mesma matéria podem inverter os dias entre si.
4. **Uma parte nunca fica em dois lugares.** A que estava marcada para outro dia sai de lá no mesmo passo.
5. **A tarefa conta a duração do bloco em que foi posta.** É diferente do "Ficou de ontem", que conserva a duração de origem: ali a tarefa sobrou de outro bloco; aqui a pessoa está montando o dia. A que já estava no dia e não foi mexida conserva a dela. As partes de um assunto ficam em ordem: tirar a parte 1 do dia, com a 2 em outro bloco, põe a 1 no lugar da 2, com a duração desse bloco, e é a 2 que volta para a fila. Se os blocos do assunto não mudam, cada parte fica onde estava, mesmo fora de ordem (o "Ficou de ontem" pode deixá-las assim).
6. **Bloco de hoje que já acabou não recebe,** pela [regra do Motor](motor.md#mexer-na-fila-com-o-dia-em-andamento), e hoje segue protegido: nenhuma tarefa de um bloco já começado sai. Aqui a escolha é recusada, e não trocada por Livre.
7. **Com o "Ficou de ontem" sem resposta,** a janela abre, mas a escolha que mexeria nele é recusada com "Primeiro responda o que ficou de ontem.". O aviso é um só, para o conjunto das escolhas: não diz qual delas o causou, e esconde o efeito enquanto aparece. As escolhas ficam, e trocar a que mexeria tira o aviso.
8. O que não muda nada não é gravado. Aplicar é um passo só do Desfazer, e desfazer devolve o estado idêntico.
9. O efeito mostrado sai do núcleo, com as mesmas operações que serão gravadas.
10. Se o plano mudou com a janela aberta (a IA, por exemplo), o núcleo confere de novo ao ler e ao aplicar. Ao ler (`dia_livre::ler`), só a escolha que deixou de valer cai, e as outras ficam. Ao aplicar (`dia_livre::mudar`), uma que não vale recusa o lote inteiro, e a janela lê de novo. Limite conhecido: a janela percebe a mudança de fora em cerca de meio segundo. Se a pessoa aplica nesse intervalo e as escolhas ainda valem, elas são gravadas, e o efeito pode ser outro; o cartão da Semana mostra o que foi gravado.

**O que a janela diz quando uma escolha cai.** O núcleo diz só de que bloco ela caiu (`cairam`); a frase é escolhida em `estudar-no-dia.ts`, e na dúvida é "O plano mudou.":

| Motivo | Frase |
|---|---|
| o bloco acabou | "A manhã já acabou."; o bloco com outro nome fica "O bloco Plantão já acabou." |
| qualquer outro caso em que o assunto deixou de valer | "O plano mudou. Confira de novo." |
| a queda veio de uma escolha da pessoa, com o bloco aberto, o assunto fora do dia e ninguém gravando no meio. Exemplo: ela devolveu uma tarefa ao dia, e outro assunto escolhido voltou a ficar planejado para antes deste dia | "Leis de Newton saiu: agora está planejado para antes deste dia." |
| o dia não pode mais receber nada (só resta fechar) | "Este dia não pode mais receber tarefas." |

Sem nada a mudar, a janela explica por quê: "Os blocos de hoje já acabaram.", ou "Nenhum bloco deste dia pode mudar agora." quando algum está em andamento com tarefa ou já feito.

**Depois de aplicar,** o dia mostra as tarefas nos blocos delas. Cada uma é uma [tarefa presa](#arrasto-entre-blocos) como as outras: se não for feita no bloco, não pula para o seguinte, e a que ficar aberta no fim do dia aparece no "Ficou de ontem". Se o dia é hoje, o Hoje mostra os blocos escolhidos.

Se a pessoa liga aquele dia da semana em Configuração > Blocos e dias, as tarefas marcadas continuam onde estão, mas "Estudar neste dia…" deixa de abrir ali: o dia já é de estudo. Para soltá-las, desfazer a linha no Histórico, ou marcar folga e voltar ao normal.

## Dia completo

- **Tudo o que foi proposto para o dia, concluído no mesmo dia** → mensagem de parabéns com uma frase de uma figura, e o dia fica **dourado** no calendário do Mês. Contam todas as tarefas que o Hoje mostra, Atrasadas e presas incluídas (a [atividade fixa](#atividade-fixa-no-hoje) não conta); um dia sem tarefa nunca fica dourado.
- O dourado é gravado no mesmo lote da marcação que fecha o dia; desmarcar no mesmo dia ou desfazer tira o dourado. Mudar blocos ou datas não põe nem tira o dourado. A janela de parabéns abre uma vez, na marcação (D6 do Plano 3). [Planejar um dia livre](#estudar-num-dia-livre) também não põe nem tira o dourado.
- A frase vem de uma lista curta de frases de domínio público, escolhida pelo dia; a citação do Hoje usa a mesma lista.
- Arrastar entre blocos do mesmo dia não tira o dourado; só conta o fim do dia.
- No calendário do Mês, cada dia mostra um ponto por matéria. Nos dias que passaram, os pontos vêm só do que foi concluído; de hoje até a data limite, do que o motor planejou (D7 do Plano 3).
- Não há contador de dias seguidos, e os dias não completos não ganham marca dourada.

## Outros avisos do Hoje

- **Saudação** com o nome do Perfil e uma frase de contexto do momento do dia, mais uma citação do dia.
- **Aniversário:** na primeira abertura do dia do aniversário, uma mensagem aparece uma vez, sobre o Hoje.
- **Semana de evento de matéria:** aviso no topo dos blocos.
- **Revisão sugerida** no bloco da matéria e no de Revisão: [Revisão no Hoje](#revisão-no-hoje).
- O Hoje não tem gráficos.

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Revisão](revisao.md) · [Pendências e notificações](pendencias-notificacoes.md)
