---
title: Edição em níveis
date: 2026-12-13
tags: [sistema, edicao, grade]
---

# Edição em níveis

> [!NOTE]
> **Situação em 2027-01-01:** **pronto**, na Semana e na Configuração.

Mudar a grade tem quatro portas, cada uma com um alcance. Blocos, dias de estudo e tempo livre mudam pela [rotina](motor.md#rotina-blocos-dias-e-tempo-livre); nome, datas e reta final, pelo [Plano](plano-fases-eventos.md#mudar-o-nome-as-datas-e-a-reta-final).

| Onde | O que muda | Alcance |
|---|---|---|
| Configuração → Grade semanal | o que uma célula recebe (matéria, atividade fixa, revisão, simulado, livre) | toda semana (sem fim), respeitando as mudanças que têm fim |
| Calendário → Semana, trocar uma célula | a matéria de um bloco (uma **mudança de célula**) | a pessoa escolhe (abaixo) |
| Calendário → Semana, arrastar um dia sobre outro | os dois dias trocam de lugar, com as matérias e os assuntos (**dias trocados**) | a pessoa escolhe (abaixo) |
| Calendário → Semana, clique num dia | dia normal (ou dia livre), simulado, folga ou [dia de revisão](#o-dia-de-revisão) | só aquele dia |

## Configuração → Grade semanal

É uma mudança de célula **sem fim**, o mesmo registro do "Daqui pra frente"; a posição na lista e o dia em que começa estão no [Motor](motor.md#mudar-a-grade-pela-configuração).

- A escolha **vence as mudanças sem fim** feitas antes naquela célula e **não toca nas que têm fim** ("Só esta semana" e "Até o fim da fase").
- A tabela mostra só o que se repete sem data de fim: a grade do plano (a da última fase de Conteúdo), já com as mudanças "Daqui pra frente". As que têm fim são exceções e não aparecem.
- Dia que não é de estudo, depois das trocas sem fim, não abre ("Dia livre"). Numa semana com dois dias trocados, a matéria nova acompanha o dia dela.
- Se o bloco tem uma mudança com fim daqui em diante, a confirmação avisa o que continua ali ("Em ter 5 jan continua Biologia, como você trocou no Calendário.").
- Uma célula só abre se ainda há, até a data limite, um dia de conteúdo em que a mudança valeria. Na reta final nenhuma abre: "Não há mais dias de conteúdo: a grade não muda mais."
- **Atividade fixa:** ocupa o bloco inteiro, com nome de até 24 caracteres. Para tirar, a pessoa escolhe outra coisa na célula; fora da tabela e de toda mudança daqui em diante, ela some do menu.
- Uma troca sem fim passa por cima da grade de todas as fases seguintes. Hoje nenhuma tela cria fase com grade própria; a fatia das fases terá de decidir isso.
- Caso raro aceito: depois de trocar um bloco só numa semana, depois trocar aqueles dias "Daqui pra frente" e depois mudar a mesma célula na grade, a troca daquela semana se perde, sem aviso.

## O menu do dia livre

Num dia livre (fora dos dias de estudo), o menu do nome do dia mostra **Dia livre** no lugar de "Dia normal" e ganha **Estudar neste dia…** no fim da lista. Tirar a folga, o simulado ou a revisão de um dia livre diz que ele "voltou a ser dia livre".

Estudar neste dia não muda a grade nem os dias de estudo: só prende tarefas naquele dia. O item só aparece de hoje até a data limite, em fase de Conteúdo, num dia sem folga, simulado nem revisão. Ele só fica apagado quando o dia é hoje e todos os blocos já acabaram. O que vale na janela está em [Estudar num dia livre](dia-e-tarefas.md#estudar-num-dia-livre).

## O dia de revisão

O menu do nome do dia tem também **Dia de revisão**, só num dia **sem nada**, de hoje até a data limite, em fase de Conteúdo. Nele o Hoje traz só o que há para revisar ([Dia e tarefas](dia-e-tarefas.md#dia-de-revisão)).

- **Sem nada** é o dia livre sem tarefa, ou o dia de estudo em que nenhum bloco tem assunto, atividade fixa, Revisão ou Simulado: são todos Livre, ou de matéria que o tempo livre ou o fim da fila deixou sem assunto. Num dia de folga, vale o que ele teria sem ela. No de simulado a opção não aparece: antes, a pessoa o volta a normal.
- Quem decide é o núcleo (`pode_revisar`, em `semana.rs`), e a gravação recusa com a mesma regra.
- Grava na hora, com aviso ("Sábado 16 é dia de revisão"), Desfazer e linha no Histórico, e **não muda fila, grade nem previsão**. Exceção: saindo de uma folga, ou desfeito pelo Histórico num dia que voltou a ter matéria, a previsão pode mudar, como ao mexer na folga.
- O dia já marcado sempre pode voltar a dia livre ou normal, mesmo que a grade tenha mudado. Desfazer pelo Histórico a linha que o tirou o marca de novo e, como na folga, solta a tarefa presa nele depois.
- Para trocar só um bloco, o menu do bloco já tem Revisão.

## Os três alcances

Trocar uma célula e trocar dois dias abrem a mesma janela, "Aplicar a troca", com as mesmas três opções. "Só esta semana" vem marcada.

| Alcance | Até quando vale |
|---|---|
| **Só esta semana** | só aquele dia (célula) ou até o mais tarde dos dois dias (troca) |
| **Até o fim da fase** | até o fim da fase em que a mudança foi feita; **acompanha a fase** se a data de fim ou de início dela mudar depois. Se a fase for removida (também numa mudança de datas do plano), vale a data de fim que ela tinha |
| **Daqui pra frente** | sem fim: atravessa as fases de Conteúdo seguintes até a data limite, por cima da grade de cada fase, e continua na projeção depois dela, para a previsão não mudar de repente ali |

"Até o fim da fase" só aparece quando o dia (ou os dois dias da troca) está numa fase, e mostra a data de fim que a fase tem agora ("Vale até 27 jun").

```mermaid
flowchart TD
    C[Clique na célula] --> M[Menu: matérias, revisão,<br/>simulado, livre,<br/>atividades fixas já existentes]
    M --> X[Célula alterada<br/>contorno grosso + lápis]
    DD[Arrastar um dia<br/>sobre outro] --> X2[Os dois dias ficam com<br/>contorno grosso + lápis]
    X --> A[Aplicar a troca]
    X2 --> A
    A --> O{Alcance}
    O -->|padrão| S[Só esta semana]
    O --> D[Daqui pra frente]
    O --> F[Até o fim da fase]
    S --> EF[Cada opção mostra o efeito<br/>calculado antes de aplicar]
    D --> EF
    F --> EF
    EF --> V{Alguma matéria perde e<br/>passa do próximo evento?}
    V -->|sim| VM[Efeito em vermelho;<br/>a opção continua disponível]
    V -->|não| OK[Efeito neutro]
    VM --> AP[Aplicar → motor reencaixa]
    OK --> AP
```

## Como as mudanças valem

O motor lê a Semana assim: começa com a grade da fase de cada dia e aplica as mudanças que cobrem aquela semana, **na ordem em que foram gravadas**. Vale a gravada por último.

```mermaid
flowchart TD
    G[Grade da fase de cada dia] --> L[Mudanças gravadas,<br/>da mais antiga para a mais nova]
    L --> Q{A mudança cobre<br/>esta semana?}
    Q -->|não| N[Ignora]
    Q -->|sim| T{Tipo}
    T -->|mudança de célula| CE[Troca o conteúdo do bloco<br/>nos dias da semana iguais ao do início]
    T -->|dias trocados| TR{Os dois dias estão no período<br/>da mudança e em fase de Conteúdo?}
    TR -->|sim| TD2[Os dois dias trocam inteiros,<br/>com o que já estiver neles]
    TR -->|não| IG[Naquela semana os dois dias<br/>ficam como estavam]
    CE --> P[Próxima mudança]
    TD2 --> P
    N --> P
    IG --> P
    P --> F2[Fase Só simulados ou Folga:<br/>a fase manda sobre as mudanças na grade]
    F2 --> E[Dia especial por cima de tudo:<br/>simulado, folga ou revisão, só naquela data]
```

- A mudança de célula troca a matéria do bloco inteiro (uma matéria por bloco). Se a grade da fase não tem a célula, ela passa a ter. A mudança aponta a [linha](modelo-de-dados.md) do bloco, não a posição: num dia em que a linha não tem bloco, ela é ignorada.
- A troca de dois dias é guardada como **regra** ("a terça recebe o que a quinta teria"), não como cópia das células. Numa fase seguinte com grade própria, a terça recebe a quinta **da fase nova**.
- A troca vale numa semana em que os dois dias estão dentro do período dela **e** em fase de Conteúdo (ou na projeção, depois do plano). Na semana em que a reta final começa numa quarta, por exemplo, uma troca entre terça e quinta não vale: os dois dias ficam como estavam.
- Exemplo da ordem: "toda terça à tarde vira Física" e, depois, "terça e quinta trocam só esta semana". Nesta semana, a Física vai para a quinta.
- Dia de simulado, de folga e de revisão valem só naquela data e ficam por cima de tudo, inclusive da fase. Na fase Só simulados ou Folga, a fase manda sobre as mudanças na grade, e o app não deixa marcar nenhum dos três.

## Trocar dois dias

- Qualquer dia pode ser trocado com qualquer outro da **mesma semana**, inclusive um dia fora dos dias de estudo (o dia livre não é necessariamente o domingo; pode receber matérias, por exemplo para recuperar uma matéria atrasada). Os dois dias precisam estar numa fase de Conteúdo.
- Troca de **amanhã em diante**.
- **Na semana dos dois dias arrastados, em qualquer alcance:** os dias trocam de lugar inteiros, com as matérias e os assuntos. A terça recebe exatamente o que a quinta teria, e a quinta o que a terça teria. O tempo livre daquela semana segue a mesma ordem.
- **Nas semanas seguintes** de "Até o fim da fase" ou "Daqui pra frente": as matérias trocam, mas os assuntos seguem a ordem da fila (senão ela embaralharia por meses).
- Vão junto, só nas duas datas mostradas: as tarefas presas (para a outra data, no mesmo bloco, com a mesma duração) e o tipo do dia (simulado, folga ou revisão).
- Com um dia livre, troca também o fato de ser **dia de estudo**: o dia livre ganha os blocos e as matérias, e o outro fica livre. Dia de estudo é o dia de onde ele veio, depois das trocas que valem na semana dele.

```mermaid
flowchart LR
    A[Terça 12 ⇄ quinta 14<br/>arrastados] --> B{Semana}
    B -->|a dos dois dias| C[Trocam inteiros:<br/>matérias + assuntos,<br/>tarefas presas, tipo do dia]
    B -->|as seguintes, se o alcance<br/>for além de uma semana| D[Trocam as matérias;<br/>cada fila segue a sua ordem]
```

## O que pode mudar, e desde quando

O passado não muda; muda uma regra.

- Os dias que já passaram aparecem só com o que foi feito, sem nada clicável.
- **Hoje:** só os blocos que ainda não começaram podem trocar de matéria. O bloco em andamento fica com a Atual e o cronômetro. Se a mudança (menos a do tipo do próprio dia de hoje) tiraria uma tarefa aberta de um bloco de hoje que já começou, ela fica presa ali na mesma gravação, e o Desfazer a solta; a Atrasada fica presa no bloco de onde veio, como no Desfazer do arrasto; a semana pode ficar com menos tempo livre do que o configurado. Decisão do dono em 2026-12-23. O bloco de hoje que já acabou [não recebe tarefa nova](motor.md#mexer-na-fila-com-o-dia-em-andamento) (2026-12-26). Célula de dia livre, de folga, de simulado ou de revisão não troca de matéria. A exceção é mudar os **blocos** com "Hoje": a tarefa de um bloco tirado, ou levado para um horário que já passou, [pula para o próximo](dia-e-tarefas.md#mudar-os-blocos-de-hoje).
- **Simulado, folga ou dia de revisão:** de hoje em diante. "Hoje vai ser folga" é aceito: o que já foi feito hoje continua feito.
- **Trocar dois dias:** de amanhã em diante.
- **Desfazer depois da meia-noite** é aceito. O Desfazer (rodapé, toast, Ctrl+Z) é sempre do último lote: o que foi feito depois da mudança é desfeito antes dela. Para tirar só uma mudança do meio, há a [linha do Histórico](operacoes-desfazer-ia.md#desfazer-uma-linha-do-histórico). O "Ficou de ontem" já respondido não reabre.

## Regras

- O padrão é **Só esta semana**, o menor alcance.
- Toda edição pode ser desfeita e refeita, e o Desfazer volta ao estado idêntico.
- "Até o fim da fase" para no fim da fase (e acompanha a fase). "Daqui pra frente" atravessa as fases de Conteúdo seguintes, por cima da grade de cada uma, mas não entra na reta final nem na Folga.
- "Daqui pra frente" não cria fases: dividir a fase a cada mudança criaria fases que a pessoa não pediu. Mudar a estrutura de uma vez (grade nova com atividades, tempo livre e metas próprios a partir de uma data) continua sendo criar uma fase.
- Escolher **Livre** num bloco de matéria gasta o tempo livre da semana, como a folga (ver [Motor](motor.md#tempo-livre-planejado)). Num bloco que já é tempo livre, trocar a matéria não muda nada. O bloco de matéria trocado por Livre também é próximo tempo livre no "Ficou de ontem" (2026-12-24; ver [Dia e tarefas](dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)).
- Escolher o que a célula **já tem** também abre a janela, porque permite ampliar uma troca de "só esta semana". A opção que não muda nada não grava ("Nada a fazer: a semana já está assim.").
<a id="o-efeito-tem-duas-medidas"></a>
- **O efeito tem duas medidas** por matéria: `dias` (diferença da data de término) e `blocos` (diferença de partes encaixadas de hoje até o último dia que ainda recebe assunto antes do próximo evento). A matéria entra no efeito se qualquer uma mudou. Quem perde mostra o tempo ("Química é adiada 1 semana", ou "Química não termina antes da reta final"); quem ganha mostra os blocos ("Física adianta 1 bloco"); quem só termina antes mostra os dias ("Física termina 2 dias antes").
- **Quem perde** (calculado no núcleo, `perde`): `dias` > 0, ou `blocos` < 0, ou a matéria terminava e deixou de terminar.
- Na Semana, a matéria que perde e passa do próximo evento fica em vermelho no efeito; é aviso, não trava. A fila tem a sua regra (ver [Motor](motor.md#regras)).

Related: [Sistema](INDEX.md) · [Motor](motor.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Dia e tarefas](dia-e-tarefas.md) · [Glossário](glossario.md)
