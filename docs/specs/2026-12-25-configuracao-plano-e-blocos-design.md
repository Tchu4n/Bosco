---
title: "Spec: Configuração, parte B2 (plano, blocos e dias)"
date: 2026-12-25
tags: [spec, configuracao, plano, blocos, datas]
status: rascunho, à espera da aprovação do dono
---

# Configuração, parte B2: plano, blocos e dias

Segunda metade da parte B da Configuração. A primeira é a [B1](2026-12-24-configuracao-rotina-design.md) (perfil, matérias e grade).

## Intenção

A vida muda no meio do plano: a prova é adiada, o trabalho passa a tomar as manhãs, o sábado deixa de ser dia de estudo. Hoje isso só se resolve refazendo o plano. Com esta parte a pessoa muda as datas e os horários, vê antes o efeito na previsão, e o que ela já estudou continua como foi.

## Metas, não-metas, anti-metas

- **Metas:**
  - mudar o nome do plano, a data limite e a reta final, e o início enquanto nada foi feito;
  - criar, mudar e tirar blocos, escolher os dias de estudo e o tempo livre planejado;
  - ver o efeito antes de gravar;
  - guardar quantos minutos cada tarefa feita levou, para o Desempenho.
- **Não-metas:**
  - dividir o plano e mudar as outras fases (Planejamento);
  - eventos, duplicar, arquivar e "Salvar como modelo" (parte C);
  - horários diferentes por dia da semana ou por fase;
  - tempo livre por mês ou por fase;
  - reabrir um plano que já passou da data limite;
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
| Início | enquanto nenhuma tarefa nem atividade foi feita; depois, "O plano já começou" | de hoje em diante, antes da data limite e da reta final |
| Data limite | até o dia dela, inclusive; depois, "O plano terminou em 7 nov" | de hoje em diante, depois do início e da reta final |
| Reta final | enquanto ela não começou; depois, "A reta final já começou" | Sem, ou de amanhã até a véspera da data limite, depois do início |

- **Mudar a data limite leva a reta final junto,** com a mesma distância em dias, se ela ainda não começou. Se com isso ela cairia hoje ou antes, ou no início do plano ou antes, o cartão diz "Não sobra tempo antes da reta final" e pede outra data para ela ou "Sem".
- A fase de Conteúdo antes da reta final estica ou encolhe para encostar nela. Uma fase futura que ficaria sem nenhum dia sai, e o efeito avisa: "A fase 2º semestre sai do plano."
- Menos de 4 semanas entre o início e a data limite: aviso, sem bloquear, como no assistente.
- **Tarefas presas** a um dia depois da nova data limite, ou dentro da nova reta final, voltam para a fila. O efeito diz quantas.

### Cartão Blocos e dias

- Os mesmos campos do passo "Dia" do assistente: uma linha por bloco (nome, início e fim, lixeira), **+ Bloco** com a ajuda (?), os dias de estudo e o tempo livre em horas por semana.
- As mudanças ficam no cartão até a pessoa salvar, porque trocar dois horários de lugar passa por um momento em que eles se sobrepõem. Embaixo aparecem o efeito e os botões **Cancelar** e **Salvar**:

> **Vale a partir de amanhã, sáb 26 dez.** Os dias que já passaram ficam como estavam.
> Matemática termina 2 semanas depois (26 ago).
> 2 tarefas marcadas para a Noite voltam para a fila.

- **Quando começa a valer:** hoje, se nada de hoje começou nem foi marcado, nem pelos horários de antes nem pelos novos; senão, amanhã. No plano que ainda não começou, vale desde o início.
- **Mudar só o nome de um bloco** vale no app inteiro, também nos dias que passaram, como o nome da matéria. O efeito diz "Só o nome muda."
- **Bloco ou dia novo entra vazio,** e o aviso leva ao próximo passo: "Bloco Tarde 2 criado, ainda sem matéria. Escolha na Grade semanal." O dia que volta a ser de estudo traz de volta as matérias que tinha.
- **Tirar um bloco:** daquela data em diante ele some do Hoje, do Calendário e da Grade. O que foi feito nele continua no Calendário, nos dias em que foi feito, com o nome e o horário.
- Os blocos ficam sempre em ordem de horário. Dois blocos não podem se sobrepor, e o plano precisa de pelo menos um bloco e um dia de estudo: os mesmos erros do assistente, no mesmo lugar.
- Sem o campo "Dias livres por semana", que está no desenho: ele repete os dias de estudo.
- Sair da seção com mudança sem salvar pergunta: "Descartar as mudanças nos blocos?"

### No Histórico

| Mudança | Linha |
|---|---|
| nome | "Mudou o nome do plano" |
| datas | "Mudou a data limite para 21 nov", "Mudou o início para 11 jan", "Mudou a reta final para 19 set", "Tirou a reta final"; mais de uma, "Mudou as datas do plano" |
| blocos, dias ou tempo livre | "Mudou os blocos", "Mudou os dias de estudo", "Mudou o tempo livre"; mais de um, "Mudou a rotina" |

O que não dá para desfazer sozinho deixa o botão apagado:

| Caso | Frase |
|---|---|
| as mesmas datas mudaram depois | "As datas mudaram depois" |
| os blocos, os dias ou o tempo livre mudaram depois | "A rotina mudou depois" |
| a rotina nova já começou a valer, e um bloco já começou ou algo foi feito nela | "Já começou a valer" |
| a data de antes já passou, ou a reta final já começou | "Este dia já passou" |

O Desfazer do menu e o Ctrl+Z, que tiram sempre a última mudança, continuam valendo para todas.

## Regras que não podem quebrar

1. **O passado não muda.** Nenhuma feita sai nem muda de dia ou de bloco, e um dia que passou mostra os blocos, os horários e os dias de estudo que valiam nele. A única exceção é o nome do bloco.
2. **Hoje não muda depois que começou.** Se um bloco de hoje já começou ou algo foi marcado hoje, a rotina nova vale de amanhã.
3. **Nenhuma tarefa aponta para um bloco que não existe no dia dela.** A tarefa presa a um bloco que continua vai com ele, mesmo que ele mude de lugar na ordem; a de um bloco que saiu volta para a fila.
4. **A grade continua ligada ao bloco certo.** Criar um bloco no meio do dia não empurra as matérias dos outros, e tirar um bloco não apaga a linha dele na grade: o Desfazer a traz de volta.
5. **Toda fase tem pelo menos um dia,** as fases ficam em ordem e sem buraco, e a última acaba na data limite. Se a fase que sai tem grade própria e a seguinte a herdava, a grade passa para a seguinte.
6. **"Até o fim da fase" continua seguindo a fase** quando a data de fim ou de início dela muda.
7. **Mudança que mexeria no "Ficou de ontem" ainda sem resposta espera a resposta,** com o botão "Ir para o Hoje".
8. O que não muda nada não é gravado. Cada ação é um passo do Desfazer, e desfazer devolve o estado idêntico.
9. O efeito mostrado é o que será gravado: sai do núcleo, com as mesmas operações numa cópia.

## Caminhos considerados

**Como guardar horários, dias e tempo livre**
- **Uma rotina com data de início (escolhido).** O plano guarda uma lista: "desta data em diante, estes blocos, estes dias e este tempo livre". Cada dia usa a última que já valia nele. O passado fica certo sem nenhum caso especial, e a duração de uma tarefa feita é a do bloco naquele dia.
- Trocar a lista atual e gravar a duração em cada feita, como a nota do [Desempenho](../sistema/desempenho.md) previa. É menor, mas os dias passados mostrariam os horários novos, o que foi feito num bloco tirado ficaria sem lugar no Calendário, e o gráfico "Blocos por dia da semana" mudaria sozinho.
- Marcar cada bloco com data de entrada e de saída, como a matéria apagada. Resolve criar e tirar, mas não resolve mudar o horário, os dias nem o tempo livre.

**Como ligar a grade ao bloco**
- **Cada bloco leva o número da linha dele na grade (escolhido).** A posição na lista continua em ordem de horário, como o motor espera, e a linha nunca muda nem é reusada.
- Renumerar a grade a cada mudança. A grade não tem data, então os dias passados seriam renumerados junto.

**Como gravar os blocos**
- **Salvar no fim (escolhido),** com o efeito à vista.
- Gravar cada campo: trocar dois horários daria erro no meio do caminho, e cada tecla seria um passo do Desfazer.

**Reta final no cartão Plano**
- **Entra agora (escolhido).** O desenho a deixa em Planejamento, que só vem depois de três fatias. Sem ela aqui, quem mudasse a data limite não teria como acertar a reta final.
- Só ir junto com a data limite, sem campo próprio.

## Limites para quem constrói

- **Modelo:** `Plano.blocos`, `dias_ativos` e `tempo_livre_minutos_semana` dão lugar a `rotinas: Vec<Rotina>`, com `desde`, em ordem de data e nunca vazia num plano criado. `Bloco` ganha `linha: u8`. `Celula.bloco` e `MudancaNaGrade::Celula.bloco` passam a querer dizer **a linha**; `Tarefa.bloco`, `Agendada.bloco` e `AtividadeFeita.bloco` continuam sendo **a posição no dia**.
- **A tradução de linha para posição fica num lugar só,** `montar_semana` (`motor.rs`), dia a dia, porque uma semana pode ter duas rotinas. Linha sem bloco naquele dia é ignorada. Quem grava célula (`semana.rs`, `rotina.rs`) traduz no sentido contrário.
- **`blocos_do_plano` passa a receber o dia.** Hoje é chamada em `motor`, `semana`, `rotina`, `ontem`, `operacoes` e `historico`: cada chamada tem de dizer de que dia fala. `Semana.blocos` passa a existir por dia.
- **Tempo livre numa semana com duas rotinas:** vale o da rotina do domingo, para a semana toda. É o mesmo limite que já existe: pode deslocar o tempo livre de um dia que já passou na mesma semana.
- **Operações novas:** uma para as rotinas e uma para nome, datas e fases, cada uma com o valor de antes como inversa. `DefinirPlano` fica para criar e importar o plano; o que está gravado no histórico precisa continuar sendo lido, desfeito e refeito. Uma segunda mudança com o mesmo `desde` substitui a primeira.
- **Um lote de rotina** tem a operação das rotinas e, para as presas de `desde` em diante, `Desagendar` e `Agendar` com a posição nova. A presa guarda a duração com que foi planejada.
- **Desfazer pelo Histórico uma linha antiga** que prende tarefa ou marca atividade num dia cuja rotina mudou: a posição gravada pode ser de outro bloco. Traduzir pela linha ou recusar; nunca prender no bloco errado.
- **`Ate::FimDaFase` guarda o início da fase.** Se o início muda, as mudanças que a seguem são regravadas no mesmo lote.
- **Dias de simulado, folgas e mudanças na grade** que ficarem fora das novas datas não são apagados: deixam de valer e voltam se a data voltar.
- **O banco sobe para a versão 8.** As tabelas `bloco` e `dia_ativo` e o tempo livre viram a primeira rotina, com `desde` no início do plano e `linha` igual à posição de hoje.
- **Conferir a versão do banco dentro de cada gravação,** pendência da [B1](../decisoes/2026-12-25-configuracao-rotina.md): um `bosco-mcp` aberto durante a migração não pode mais gravar com o esquema velho. Vale da versão 8 em diante; para a passagem da 7 para a 8, continua o aviso de fechar o Claude antes de atualizar.
- O arquivo JSON do `bosco-mcp --importar` continua aceito no formato de hoje.
- Os campos do passo "Dia" do assistente viram um componente usado nos dois lugares, sem duas listas de regras. Nenhuma dependência nova.

## Como saber que está pronto

- Mudanças sorteadas de rotina e de datas, misturadas com as da Semana, da fila, da grade e com feitas, avançando os dias: desfazer tudo volta ao idêntico; nenhuma feita muda; e cada dia que passou mostra os mesmos blocos, horários, matérias e dias de estudo de antes, fora o tempo livre da semana em curso.
- Nenhuma tarefa, presa ou não, num bloco que não existe no dia dela.
- Um bloco criado antes da Manhã, e outro entre a Manhã e a Tarde: as matérias de cada bloco continuam nele, no Hoje, no Calendário e na Grade.
- Mudar de rotina numa quarta: segunda e terça com os blocos antigos, de quinta em diante com os novos, na mesma tela da Semana.
- Encurtar o plano até sumir uma fase do meio, esticar de volta, e tirar e pôr a reta final.
- Um banco da versão 7 abre com a mesma previsão, e o histórico dele desfaz e refaz igual.
- Tudo o que o mouse faz, o teclado também faz.
- No app compilado, com uma cópia do plano: adiar a data limite, criar um bloco e dar matéria a ele, tirar a Noite com tarefa feita nela, ver o feito no Calendário e desfazer tudo.

## Decisões minhas, para o dono conferir

- A rotina nova vale de amanhã se hoje já começou.
- A reta final tem campo no cartão Plano e acompanha a data limite.
- O início só muda enquanto nada foi feito.
- Depois da data limite, o plano não reabre por aqui; para refazer, "Duplicar plano" vem na parte C.
- Bloco e dia novos entram vazios.
- O nome do bloco muda também nos dias que passaram.
- "Duplicar plano", "Salvar como modelo" e "Arquivar plano" não aparecem até existirem.

Related: [Parte B1, perfil, matérias e grade](2026-12-24-configuracao-rotina-design.md) · [Parte A, filas e histórico](2026-12-24-configuracao-filas-design.md) · [Plano, fases e eventos](../sistema/plano-fases-eventos.md) · [Motor](../sistema/motor.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Desempenho](../sistema/desempenho.md) · [Mapa das telas](../design/mapa-telas.md) · [Próximas fatias](../proximas-fatias.md)
