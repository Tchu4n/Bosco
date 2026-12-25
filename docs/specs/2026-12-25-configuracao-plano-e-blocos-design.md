---
title: "Spec: Configuração, parte B2 (plano, blocos e dias)"
date: 2026-12-25
tags: [spec, configuracao, plano, blocos, datas]
status: aprovada em 2026-12-25, com a escolha entre Hoje e Amanhã pedida pelo dono
---

# Configuração, parte B2: plano, blocos e dias

Segunda metade da parte B da Configuração. A primeira é a [B1](2026-12-24-configuracao-rotina-design.md) (perfil, matérias e grade).

## Intenção

A vida muda no meio do plano: a prova é adiada, o trabalho passa a tomar as manhãs, o sábado deixa de ser dia de estudo. Hoje isso só se resolve refazendo o plano. Com esta parte a pessoa muda as datas e os horários, vê antes o efeito na previsão, e o que ela já estudou continua como foi.

## Metas, não-metas, anti-metas

- **Metas:**
  - mudar o nome do plano, a data limite e a reta final, e o início antes de o plano começar;
  - criar, mudar e tirar blocos, escolher os dias de estudo e o tempo livre planejado;
  - ver o efeito antes de gravar;
  - guardar quantos minutos cada tarefa feita levou, para o Desempenho.
- **Não-metas:**
  - dividir o plano e mudar as outras fases (Planejamento);
  - eventos, duplicar, arquivar e "Salvar como modelo" (parte C);
  - horários diferentes por dia da semana ou por fase;
  - tempo livre por mês ou por fase;
  - reabrir um plano que já passou da data limite, ou recomeçar um que já começou;
  - ferramentas novas para a IA no `bosco-mcp`.
- **Anti-metas:**
  - um dia que já passou mudar de horário, de bloco ou de duração;
  - uma tarefa marcada para um bloco que não existe mais;
  - encher sozinho um bloco ou um dia novo com matérias que a pessoa não escolheu.

## Como fica para a pessoa

Em **Configuração → Seções**, "Plano" e "Blocos e dias" deixam de estar apagados.

| Grupo | Cartões |
|---|---|
| Perfil | Perfil em cima, **Plano** embaixo |
| Grade e matérias | **Blocos e dias** em cima, depois Grade semanal e Matérias e cores |
| Filas | como hoje |

### Cartão Plano

- Campos **Nome do plano**, **Início**, **Data limite** e **Reta final** (Sem, ou o dia em que começa).
- O **nome** grava como no Perfil: ao sair do campo, com Enter ou ao fechar a janela. Não muda a previsão. Vai até 40 letras e não pode ficar vazio.
- Uma **data** não grava ao ser escolhida. O cartão mostra o efeito embaixo e os botões **Cancelar** e **Mudar datas**:

> **Data limite: 7 nov → 21 nov**
> A reta final vai junto: começa em 19 set, em vez de 5 set.
> O plano recebe assuntos até 18 set. No ritmo atual, termina em 12 ago.

- As frases do efeito são as da [Grade semanal](2026-12-24-configuracao-rotina-design.md#cartão-grade-semanal), com o mesmo vermelho para quem passa.

| Campo | Quando abre | O que aceita |
|---|---|---|
| Início | até a véspera do primeiro dia do plano; depois, "O plano já começou" | de hoje em diante, antes da reta final e da data limite |
| Data limite | até o dia dela, inclusive; depois, "O plano terminou em 7 nov" | de hoje em diante, depois do início |
| Reta final | até a véspera da data limite | Sem, ou de amanhã até a véspera da data limite, depois do início |

- **Mudar a data limite leva a reta final junto,** com a mesma distância em dias, se ela ainda não começou. Se com isso ela cairia hoje ou antes, ou no início do plano ou antes, o cartão diz "Não sobra tempo antes da reta final" e pede outra data para ela ou "Sem".
- **Prova adiada durante a reta final:** ela não anda sozinha, e as semanas novas ficam nela. O efeito avisa: "As semanas novas são de reta final. Para voltar a receber assuntos, mude a data dela." Escolher uma data nova, ou "Sem", abre um trecho de conteúdo de amanhã até lá. Os dias de reta final que já passaram ficam como foram.
- A fase de Conteúdo antes da reta final estica ou encolhe para encostar nela. Uma fase futura que ficaria sem nenhum dia sai, e o efeito avisa: "A fase 2º semestre sai do plano."
- Menos de 4 semanas entre o início e a data limite: aviso, sem bloquear, como no assistente.
- **Tarefas presas** a um dia que saiu do plano, ou que caiu dentro da nova reta final, voltam para a fila. Os dias de folga e de simulado marcados ali também saem. O efeito diz quantos.
- **Dois dias trocados na semana em que a reta final entra** voltam ao lugar, como manda a [Edição em níveis](../sistema/edicao-em-niveis.md#como-as-mudanças-valem). O efeito avisa: "A troca de qua 6 com sex 8 deixa de valer: a reta final entra nessa semana." Os blocos de hoje que já começaram ficam como estão.
- Depois de gravar, o aviso traz **Desfazer**. A data de outro ano leva o ano.

### Cartão Blocos e dias

- Os mesmos campos do passo "Dia" do assistente: uma linha por bloco (nome, início e fim, lixeira), **+ Bloco** com a ajuda (?), os dias de estudo e o tempo livre em horas por semana.
- As mudanças ficam no cartão até a pessoa salvar, porque trocar dois horários de lugar passa por um momento em que eles se sobrepõem. Embaixo aparecem a escolha de quando começa, o efeito e os botões **Cancelar** e **Salvar**:

> **Vale a partir de:** ( ) Hoje  (•) Amanhã, sáb 26 dez
> Os dias que já passaram ficam como estão.
> Matemática termina 2 semanas depois (26 ago).
> 2 tarefas marcadas para a Noite voltam para a fila.

- **Quando começa a valer:** a pessoa escolhe **Hoje** ou **Amanhã**, e o efeito muda junto com a escolha. Começa marcado Amanhã. A pergunta só aparece se algum bloco foi criado, tirado ou mudou de horário, com o plano já começado; no que ainda não começou, vale desde o primeiro dia dele.
- **Com "Hoje", o que já aconteceu fica,** e o resto do dia segue os blocos novos:

| O bloco de hoje | O que acontece |
|---|---|
| já acabou | fica como foi |
| está em andamento e continua valendo nesta hora | mantém o começo e ganha o fim novo |
| está em andamento e passou para mais tarde | vai para o horário novo, com a tarefa dele |
| está em andamento e foi tirado, ou o horário novo já passou | termina agora, e **a tarefa aberta pula para o próximo bloco de hoje** como Atrasada |
| ainda não começou | segue o horário novo; se a hora de começar já passou, começa agora |
| ainda não começou e foi tirado, ou o horário novo já passou | sai de hoje, e a tarefa volta para a fila |
| é novo | entra vazio, se ainda não acabou |

- **A tarefa que pula** usa o [arrasto](../sistema/dia-e-tarefas.md#arrasto-entre-blocos) que já existe, com o mesmo aviso, e conserva a duração que tinha. Sem outro bloco hoje, ela fica onde estava e aparece no "Ficou de ontem" do dia seguinte. O efeito diz antes de salvar: "Cálculo mental passa da Tarde para a Noite."
- **"Hoje" fica apagado** se tiraria de hoje um bloco que ainda não começou e já tem algo feito ("A Noite de hoje já tem tarefa feita."), ou se o dia ficaria vazio ("Hoje ficaria sem nenhum bloco.").
- **Os dias de estudo mudam sempre de amanhã em diante.** Para folgar hoje, existe a Folga no Calendário.
- **O tempo livre novo vale da próxima segunda,** porque ele é contado por semana. O efeito diz a data: "O tempo livre novo vale de seg 28 dez."
- No último dia do plano, e depois dele, o cartão não abre: "O plano terminou em 7 nov."
- **Mudar só o nome de um bloco** vale no app inteiro, também nos dias que passaram, como o nome da matéria. O efeito diz "Só o nome muda."
- **Bloco ou dia novo entra vazio,** e o aviso leva ao próximo passo: "Bloco Tarde 2 criado, ainda sem matéria. Escolha na Grade semanal." O dia que volta a ser de estudo traz de volta as matérias que tinha.
- **Tirar um bloco:** daquela data em diante ele some do Hoje, do Calendário e da Grade. O que foi feito nele continua no Calendário, nos dias em que foi feito, com o nome e o horário.
- Os blocos ficam sempre em ordem de horário. Dois blocos não podem se sobrepor, e o plano precisa de pelo menos um bloco e um dia de estudo: os mesmos erros do assistente, no mesmo lugar.
- Sem o campo "Dias livres por semana", que está no desenho: ele repete os dias de estudo.
- Enquanto há mudança sem salvar, o cartão mostra "Mudanças não salvas". Sair da seção as descarta. Se os blocos gravados mudarem por outro caminho (a IA, o Desfazer do menu), o cartão mostra os gravados e diz "Os blocos mudaram. Confira de novo."
- Depois de salvar, o aviso traz **Desfazer**.
- **A janela "Ficou de ontem", no Hoje,** mostra os blocos do dia escolhido: hoje e amanhã podem ter blocos diferentes.

### No Histórico

| Mudança | Linha |
|---|---|
| nome | "Mudou o nome do plano" |
| início, data limite ou reta final | "Mudou as datas do plano" |
| blocos, dias ou tempo livre | "Mudou os blocos e dias" |

O que não dá para desfazer sozinho deixa o botão apagado:

| Caso | Frase |
|---|---|
| o nome ou as datas mudaram depois | "O plano mudou depois" |
| os blocos, os dias ou o tempo livre mudaram depois | "Os blocos mudaram depois" |
| os blocos novos já estão valendo | "Já começou a valer" |
| a data de antes já passou, ou o plano ou a reta final já começou | "Este dia já passou" |

O Desfazer do menu e o Ctrl+Z, que tiram sempre a última mudança, continuam valendo para todas.

## Regras que não podem quebrar

1. **O passado não muda.** Nenhuma feita sai nem muda de dia ou de bloco, e um dia que passou mostra os blocos, os horários e os dias de estudo que valiam nele. A única exceção é o nome do bloco.
2. **Hoje só muda se a pessoa escolher "Hoje",** e mesmo assim nenhum bloco que já acabou muda, nenhum se sobrepõe a outro e nenhuma tarefa some: ela fica, pula de bloco ou volta para a fila. Se a semana perde blocos, o tempo livre pode passar para um bloco de hoje que ainda não começou, como já acontece na Grade semanal. O bloco que já começou com tarefa e continua fica com ela, com a mesma proteção da fila.
3. **Nenhuma tarefa aponta para um bloco que não existe no dia dela.** A tarefa presa a um bloco que continua vai com ele, mesmo que ele mude de lugar na ordem; a de um bloco que saiu volta para a fila.
4. **A grade continua ligada ao bloco certo.** Criar um bloco no meio do dia não empurra as matérias dos outros, e tirar um bloco não apaga a linha dele na grade: o Desfazer a traz de volta.
5. **Toda fase tem pelo menos um dia,** as fases ficam em ordem e sem buraco, e a última acaba na data limite. Se a fase que sai tem grade própria e a seguinte a herdava, a grade passa para a seguinte.
6. **"Até o fim da fase" continua seguindo a fase** quando a data de fim ou de início dela muda.
7. **Mudança que mexeria no "Ficou de ontem" ainda sem resposta espera a resposta,** com o botão "Ir para o Hoje".
8. **A tarefa feita guarda os minutos que o Hoje mostrava nela.** É a duração do bloco para o qual ela foi planejada, também quando foi feita atrasada em outro bloco.
9. **O efeito das datas avisa quem deixa de caber,** mesmo que a previsão da matéria não mude de dia: ele mede pelas datas novas.
10. O que não muda nada não é gravado. Cada ação é um passo do Desfazer, e desfazer devolve o estado idêntico.
11. O efeito mostrado é o que será gravado: sai do núcleo, com as mesmas operações numa cópia.

## Caminhos considerados

**Como guardar horários, dias e tempo livre**
- **Uma rotina com data de início (escolhido).** O plano guarda uma lista: "desta data em diante, estes blocos, estes dias e este tempo livre". Cada dia usa a última que já valia nele, e o passado fica certo sem caso especial.
- Trocar a lista atual e só gravar a duração em cada feita, como a nota do [Desempenho](../sistema/desempenho.md) previa. É menor, mas os dias passados mostrariam os horários novos, o que foi feito num bloco tirado ficaria sem lugar no Calendário, e o gráfico "Blocos por dia da semana" mudaria sozinho.
- Marcar cada bloco com data de entrada e de saída, como a matéria apagada. Resolve criar e tirar, mas não resolve mudar o horário, os dias nem o tempo livre.

**Quando começa a valer**
- **A pessoa escolhe Hoje ou Amanhã (escolhido pelo dono em 2026-12-25).** Custa montar o dia de hoje com um pedaço de antes e outro de depois, mas atende quem muda o horário no próprio dia.
- Sempre amanhã. Uma regra só, mas quem precisa mudar hoje teria de esperar.
- Hoje, só se nada começou ainda. A resposta mudaria conforme a hora, sem a pessoa entender por quê.

**Como ligar a grade ao bloco**
- **Cada bloco leva o número da linha dele na grade (escolhido).** A posição na lista continua em ordem de horário, como o motor espera, e a linha nunca muda, e o número dela não volta enquanto algo na grade aponta para ele: senão um bloco novo nasceria com as matérias de um que a pessoa tirou.
- Renumerar a grade a cada mudança. A grade não tem data, então os dias passados seriam renumerados junto.

**Como gravar os blocos**
- **Salvar no fim (escolhido),** com o efeito à vista.
- Gravar cada campo: trocar dois horários daria erro no meio do caminho, e cada tecla seria um passo do Desfazer.

**Reta final no cartão Plano**
- **Entra agora (escolhido).** O desenho a deixa em Planejamento, que só vem depois de três fatias. Sem ela aqui, quem mudasse a data limite não teria como acertar a reta final.
- Só ir junto com a data limite, sem campo próprio.

## Limites para quem constrói

- **Modelo:** `Plano.blocos`, `dias_ativos` e `tempo_livre_minutos_semana` ficam como os do começo do plano, e entra `rotinas`, com `desde`, em ordem de data e vazia até a primeira mudança. Há no máximo uma que ainda não começou.
- **A linha é um tipo próprio (`Linha(u8)`),** para o compilador apontar cada lugar que a confunde com a posição. `Celula.bloco` e `MudancaNaGrade::Celula.bloco` viram linha; `Tarefa.bloco`, `Agendada.bloco` e `AtividadeFeita.bloco` continuam sendo a posição no dia. A linha fica na `Rotina`, ao lado do bloco, e não dentro de `Bloco`, que também existe no rascunho do assistente e no histórico gravado. No que foi gravado antes, a linha é a posição.
- **O número da próxima linha é calculado:** 1 + a maior em uso nas rotinas, nas mudanças da grade e nas grades das fases. O bloco criado, com matéria, e tirado no mesmo dia ainda aparece nas mudanças, então o número dele não volta. Não há contador guardado, e o Desfazer devolve tudo.
- **A leitura traduz linha em posição num lugar só,** `montar_semana` (`motor.rs`), dia a dia, porque uma semana pode ter duas rotinas. Linha sem bloco naquele dia é ignorada.
- **Quem grava ou compara célula traduz no sentido contrário:** `semana.rs`, `rotina.rs` e também `historico.rs` (`segurar_hoje`, `venceu` e `nome_do_bloco`).
- **`blocos_do_plano` passa a receber o dia.** Hoje é chamada em `motor`, `semana`, `rotina`, `ontem`, `operacoes` e `historico`: cada chamada tem de dizer de que dia fala. `Semana.blocos` passa a existir por dia.
- **"Hoje" grava duas rotinas:** a de hoje, montada pela tabela do cartão, com os dias de estudo de antes; e a de amanhã, como a pessoa a deixou. "Amanhã" grava só a segunda. Outra mudança no mesmo dia parte da rotina de hoje que já está gravada.
- **O bloco que começa exatamente na hora da mudança conta como ainda não começado.** Sem isso, dois blocos se sobrepõem. A regra montada assim passou em 900 mil dias sorteados, com até três mudanças em cada um, sem sobreposição, bloco vazio nem mudança no que já acabou (só com horários), e em 10.800 histórias sorteadas numa cópia do núcleo, com tarefas, trocas e Desfazer.
- **O bloco cortado guarda a duração que tinha,** para a tarefa que pula e o tempo livre da semana não encolherem com ele.
- **A tarefa presa a um bloco cortado** não é arrastada, e `semana::manter_no_bloco` prenderia a que ele perdeu. Ali a proteção não vale: o lote prende a tarefa no próximo bloco, com a mesma duração, se houver um. As feitas, as presas e as atividades de hoje são regravadas com a posição nova do bloco delas.
- **Tempo livre numa semana com duas rotinas:** vale o da rotina da segunda-feira, para a semana toda; na semana em que o plano começa, o da primeira rotina.
- **Operações novas:** uma para as rotinas e uma para nome, datas e fases, cada uma com o valor de antes como inversa. `DefinirPlano` fica como está, para criar e importar o plano; importar esvazia as rotinas antes, no mesmo lote, para a inversa devolver todas. O que está gravado no histórico precisa continuar sendo lido, desfeito e refeito. Uma segunda mudança com o mesmo `desde` substitui a primeira.
- **Um lote de rotina** tem a operação das rotinas, a proteção da fila (`fila::proteger`) e, para as presas de `desde` em diante, `Desagendar` e `Agendar` com a posição nova. A presa guarda a duração com que foi planejada.
- **Desfazer pelo Histórico uma linha antiga** que prende tarefa, marca ou desmarca, num dia cuja rotina mudou: a posição gravada pode ser de outro bloco. Traduzir pela linha ou recusar; nunca prender no bloco errado.
- **O efeito das datas não pode usar `fila::efeitos` como está:** ela mede pelo limite de antes e só lista a matéria cuja data mudou.
- **Mudar o início** move junto o início guardado em `Ate::FimDaFase`, dentro da própria operação de datas. A fase que sai deixa nele a data de fim que tinha. A primeira rotina vale também antes do `desde` dela, então não precisa mudar. Regravar as mudanças da grade não serve: `conferir_mudanca` recusa um `desde` fora do plano.
- **Dias de folga e de simulado que saem** vão no mesmo lote, antes da operação de datas, para o Desfazer os devolver com o plano já de volta. As mudanças na grade fora das novas datas ficam guardadas: deixam de valer e voltam se a data voltar.
- **Minutos da feita:** as que já estão gravadas ficam com a duração do bloco em que foram marcadas, naquele dia.
- **O banco sobe para a versão 8.** Entram as tabelas das rotinas e a coluna dos minutos da feita, e `bloco` muda de nome. Um banco sem dias gravados (do Plano 1) continua sem: ali vazio quer dizer todos os dias.
- **Conferir a versão do banco dentro de cada gravação,** pendência da [B1](../decisoes/2026-12-25-configuracao-rotina.md), nas três entradas de `banco.rs` (`gravar_lote_em`, `desfazer_lote` e `voltar`). O `bosco-mcp` da versão 7 não tem essa conferência, mas lê a tabela que mudou de nome, então falha antes de gravar. [Inferência: provar com um teste.]
- O arquivo JSON do `bosco-mcp --importar` continua aceito no formato de hoje.
- Os campos do passo "Dia" do assistente viram um componente usado nos dois lugares, sem duas listas de regras. Nenhuma dependência nova.

## Como saber que está pronto

- Mudanças sorteadas de rotina e de datas, misturadas com as da Semana, da fila, da grade e com feitas, avançando os dias: desfazer tudo volta ao idêntico; nenhuma feita muda; e cada dia que passou mostra os mesmos blocos, horários, matérias e dias de estudo de antes, fora o tempo livre da semana em curso e a troca de dias da semana em que a reta final entra ou sai. O efeito mostrado é sempre o aplicado.
- Nenhuma tarefa, presa ou não, num bloco que não existe no dia dela.
- Um bloco criado antes da Manhã, e outro entre a Manhã e a Tarde: as matérias de cada bloco continuam nele, no Hoje, no Calendário e na Grade.
- Mudar de rotina numa quarta, com "Amanhã": segunda a quarta com os blocos antigos, de quinta em diante com os novos, na mesma tela da Semana.
- Com "Hoje", às 15h, tirar a Tarde em andamento: a tarefa aberta aparece na Noite como Atrasada, com a mesma duração, e a Tarde fica no Calendário até as 15h. Ctrl+Z devolve tudo.
- O mesmo sem Noite: a tarefa aparece no "Ficou de ontem" do dia seguinte.
- Criar um bloco, dar matéria a ele, tirá-lo e criar outro no mesmo dia: o novo nasce vazio.
- Com uma rotina que mudou ontem, desfazer pelo Histórico uma troca antiga da grade: os blocos de hoje ficam com a matéria certa.
- Plano sem reta final, com a data limite antecipada para antes do fim de Matemática: o efeito avisa em vermelho.
- Adiar a data limite no meio da reta final e escolher outra data para ela: os assuntos voltam a entrar de amanhã em diante.
- Encurtar o plano até sumir uma fase do meio, esticar de volta, e tirar e pôr a reta final.
- Um banco da versão 7 abre com a mesma previsão, e o histórico dele desfaz e refaz igual.
- Tudo o que o mouse faz, o teclado também faz.
- No app compilado, com uma cópia do plano: adiar a data limite, criar um bloco e dar matéria a ele, tirar a Noite com tarefa feita nela, ver o feito no Calendário e desfazer tudo.

## Decisões minhas, para o dono conferir

- Se a reta final entra na semana de dois dias trocados, a troca deixa de valer, com aviso antes (achado da conferência com as regras, depois da aprovação).
- "Hoje" fica apagado se deixaria o dia sem nenhum bloco (achado da prova, depois da aprovação).
- A escolha começa marcada em "Amanhã", e o tempo livre novo vale sempre da próxima segunda.
- Os dias de estudo mudam sempre de amanhã em diante, mesmo com "Hoje".
- Com "Hoje", a mudança só se desfaz enquanto é a última: depois de outra mudança, o Histórico diz "Já começou a valer".
- A reta final tem campo no cartão Plano e acompanha a data limite.
- Se a prova for adiada durante a reta final, a pessoa pode voltar a receber assuntos.
- O início só muda antes de o plano começar.
- Depois da data limite, o plano não reabre por aqui; para refazer, "Duplicar plano" vem na parte C.
- Bloco e dia novos entram vazios.
- O nome do bloco muda também nos dias que passaram.
- "Duplicar plano", "Salvar como modelo" e "Arquivar plano" não aparecem até existirem.

Related: [Parte B1, perfil, matérias e grade](2026-12-24-configuracao-rotina-design.md) · [Parte A, filas e histórico](2026-12-24-configuracao-filas-design.md) · [Plano, fases e eventos](../sistema/plano-fases-eventos.md) · [Motor](../sistema/motor.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Desempenho](../sistema/desempenho.md) · [Mapa das telas](../design/mapa-telas.md) · [Próximas fatias](../proximas-fatias.md)
