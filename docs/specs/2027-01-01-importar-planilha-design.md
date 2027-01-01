---
title: "Spec: Configuração C, parte 5: colar a planilha"
date: 2027-01-01
tags: [spec, configuracao, filas, importar]
status: proposta, para depois da parte da IA
---

# Configuração C, parte 5: colar a planilha

> **Passou para depois em 2027-01-01.** A cliente vai montar o plano com a IA dela, então [A IA monta as filas](2027-01-01-ia-monta-as-filas-design.md) vem primeiro; lá está a divisão da Configuração C. Esta parte serve a quem não usa IA e ainda não foi aprovada.

## Intenção

Hoje a pessoa importa uma matéria por vez, com um assunto por linha. Na planilha dela as matérias vêm misturadas, uma linha por matéria em cada semana, e vários assuntos na mesma célula. Ela teria de separar tudo à mão antes de colar.

Com esta parte ela seleciona as células na planilha, copia, cola no Bosco, confere e importa todas as matérias com um clique.

## Metas, não-metas, anti-metas

- **Metas:**
  - colar células de qualquer planilha e distribuir os assuntos pelas matérias do plano;
  - separar os assuntos que estão juntos numa célula;
  - mostrar, antes de gravar, quantos assuntos vão para cada matéria e quando cada uma termina;
  - desfazer a importação inteira de uma vez.
- **Não-metas:**
  - abrir um arquivo (ver [Caminhos considerados](#caminhos-considerados));
  - ler as cores das células, e por isso saber o que já foi estudado;
  - ler datas, semanas, revisões e acertos da planilha: quem dá a data é o motor;
  - criar matéria a partir da planilha;
  - achar assuntos repetidos;
  - colar a planilha pelo Hoje: a janela de lá é de uma matéria só e continua igual;
  - ferramenta nova para a IA.
- **Anti-metas:**
  - importar calado para a matéria errada, ou sumir com linhas sem dizer;
  - piorar a lista colada de hoje, que continua igual.

## Como fica para a pessoa

**Onde fica.** No mesmo botão **Importar cronograma**, sem botão novo: em Configuração > Cursos e filas e no passo 5 do assistente inicial.

**Lista ou planilha.** O Bosco olha o que foi colado. Se a maioria das linhas tem duas colunas ou mais com palavras, a janela passa ao modo planilha; senão, é a lista de hoje. Colunas vazias ou só com números não contam, e por isso uma lista numerada vinda de um PDF continua sendo lista. O texto apagado do campo ensina: "Um assunto por linha, ou cole as células da sua planilha".

```text
┌ Importar cronograma ──────────────────────────────── ✕ ┐
│ Planilha colada · 149 linhas, 8 colunas   [Colar outra] │
│                                                         │
│ Coluna da matéria        Coluna do assunto              │
│ [ 1ª · MAT, FIS, QUI ▾ ] [ 2ª · Razão / Proporção ▾ ]   │
│                                                         │
│ Assuntos juntos na mesma célula? Separar por            │
│ ( Não separar ) ( / ) (• / ou , )                       │
│                                                         │
│ Na planilha      Vai para              Assuntos         │
│ MAT              [ Matemática ▾ ]      214              │
│ FIS              [ Física ▾ ]           96              │
│ Redação          [ Não importar ▾ ]     31              │
│ 12 linhas sem assunto                                   │
│                                                         │
│ Prévia de [ MAT ▾ ]                    214 encontrados  │
│ 01 Razão    02 Proporção    03 Regra de três   …        │
│                                                         │
│ Blocos por assunto [1]   Onde entra [no fim da fila ▾]  │
│ ⓘ Matemática termina em 13 jul                         │
│   Física termina em 2 ago                               │
│                                                         │
│                       [✕ Cancelar] [✓ Importar 310]     │
└─────────────────────────────────────────────────────────┘
```

1. **Colunas.** O Bosco escolhe sozinho: a da matéria é a que tem mais células com nome de matéria do plano; a do assunto é a que tem mais texto entre as outras. Cada opção mostra a posição e os primeiros valores. Em "Coluna da matéria" há também **Nenhuma: tudo vai para Física** (a matéria de onde a janela abriu), que já vem escolhida quando nenhum nome é reconhecido.
2. **Separar por:** Não separar, `/`, ou `/` e `,`. Começa em "Não separar", e a prévia mostra na hora o que muda.
3. **Na planilha → Vai para.** Uma linha por nome encontrado na coluna da matéria, na ordem em que aparecem. O que o Bosco reconhece já vem escolhido; o resto vem como **Não importar**, em amarelo, e não impede de importar os outros. Dois nomes podem ir para a mesma matéria (História e Filosofia para Humanas). Embaixo, quantas linhas não tinham assunto.
4. **Prévia,** um nome da planilha por vez, com os assuntos já limpos e na ordem. Mostra também os que estão em Não importar, para a pessoa ver o que fica de fora.
5. **Blocos por assunto** e **Onde entra** valem para todas as matérias. "Onde entra" oferece só o fim e o começo da fila.
6. **O efeito** usa as frases e as cores que a fila já tem. Vêm primeiro as matérias que não têm bloco na grade e as que passam da data; aparecem três, e o resto vira "e mais 5 matérias". Avisa e deixa importar.
7. **Importar 310 assuntos** grava tudo num passo só. O aviso diz "310 assuntos importados em 2 matérias", com Desfazer, e o Histórico ganha uma linha: "Importou 310 assuntos em 2 matérias".

No assistente não há "Blocos por assunto", "Onde entra" nem efeito, como já é hoje: os assuntos vão para o rascunho de cada matéria marcada, e a prévia do plano, ao lado, mostra o resultado. Depois de importar, cada matéria mostra quantos recebeu.

Nada é lembrado de uma colagem para outra.

## Regras

1. **Ler as células.** Linhas separadas por quebra e colunas por tabulação, que é como os programas de planilha copiam. Uma célula entre aspas pode ter quebras dentro, e aspas dobradas viram uma. Ela só vale se fecha no fim da célula, sem tabulação nem aspa solta no meio; fora disso, as aspas são parte do nome. Uma aspa esquecida nunca junta linhas de matérias diferentes.
2. **Linha sem assunto** não vira assunto: entra na contagem "linhas sem assunto". Se ela traz o nome de uma matéria reconhecida, vale como título, e as linhas de baixo sem matéria são dela. "Semana 2" sozinho não muda nada.
3. **Célula de matéria vazia repete a de cima.** É assim que chega uma célula mesclada. Antes da primeira matéria, a linha aparece como "(sem matéria)", em Não importar. O cabeçalho ("Matéria", "Assunto") também aparece na tabela, em Não importar.
4. **Reconhecer a matéria:** nome igual ao do plano, sem contar maiúsculas, acentos, ponto final e espaços das pontas; ou três letras ou mais que sejam o começo de **uma** matéria só ("Mat." é Matemática). Se começa duas, a pessoa escolhe. No assistente, os nomes são os das matérias marcadas no rascunho.
5. **Separar assuntos.** A quebra de linha dentro da célula sempre separa, também na lista de uma coluna só. `/` e `,` só quando a pessoa escolhe, e nunca dentro de parênteses nem entre dois algarismos ("1/2", "1,5"). Pedaço vazio sai.
6. **Limpar o nome** é a regra de hoje ("Semana 1 —", "1."), aplicada a cada pedaço depois de separar.
7. **A ordem** é a da planilha, dentro de cada matéria.
8. **Tudo ou nada.** Se uma matéria de destino saiu do plano com a janela aberta, nada grava, e a linha dela volta para Não importar. Se saiu só a matéria de onde a janela abriu, as outras continuam valendo. Nome sem nenhum assunto não atrapalha.
9. **As regras da fila continuam:** uma tarefa de hoje que já começou não sai do bloco, o bloco que já começou e estava vazio recebe o assunto novo, e "Primeiro responda o que ficou de ontem" aparece nos mesmos casos.
10. **O efeito mostrado é o que será gravado,** com as mesmas operações numa cópia.
11. Ler, reconhecer, separar e limpar ficam no núcleo. A tela só mostra e manda as escolhas.

O banco não muda, e nenhuma dependência entra.

## Caminhos considerados

- **Colar as células (escolhido).** Serve para Excel, LibreOffice e Google Planilhas, no Linux e no Windows, sem dependência nova. Custa à pessoa abrir a planilha, selecionar e copiar. Perde as cores.
- **Abrir o arquivo .xlsx,** como na aba Arquivo do desenho. Pede duas dependências novas (ler planilha e a janela de escolher arquivo) e ainda assim precisa das mesmas escolhas de coluna e matéria. Se fizer falta, entra depois por cima do que esta parte constrói.
- **PDF.** Um PDF com texto já se resolve copiando e colando como lista. O escaneado precisaria de leitura de imagem: fica para a IA.
- **Deixar só para a IA.** Ela já cria assuntos pelo conector, mas nem todo mundo usa, e conferir centenas de assuntos numa conversa é pior que numa tabela.

## O que muda em relação às telas desenhadas

| Tela | Desenhado | Aqui |
|---|---|---|
| Configuração, importar cronograma | abas Colar lista e Arquivo | sem abas; a janela reconhece a planilha colada |
| Configuração, importar cronograma | uma matéria | uma ou várias; a pílula da matéria sai do título no modo planilha |
| Configuração, importar cronograma | efeito de uma matéria | até três, com as que têm problema primeiro |
| Assistente, 5 Assuntos | um Importar cronograma por matéria | igual, e colar a planilha em qualquer uma preenche todas |

## Como saber que está pronto

- Uma planilha de teste, inventada, com matérias intercaladas, células mescladas, título de semana e assuntos com `/` e `,`, entra inteira com uma colagem, e cada assunto cai na matéria certa e na ordem.
- "MAT", "fis" e "Quimica" são reconhecidas; "Redação", sem matéria igual no plano, fica em Não importar até a pessoa escolher.
- "Funções (1º grau, 2º grau) / Juros de 1,5%" vira dois assuntos, com as duas opções de separar.
- O número do botão é a soma das linhas com matéria escolhida. As de Não importar e as linhas sem assunto aparecem com a contagem, e nenhuma linha colada fica sem aparecer.
- Uma aspa aberta no começo de um assunto não junta as linhas de baixo.
- "1.", tabulação e "Cinemática" continua sendo uma lista.
- Um Ctrl+Z, ou o Desfazer da linha do Histórico, devolve todas as filas como estavam, também depois de fechar e abrir o app.
- A lista de uma coluna dá os mesmos nomes de antes, nos três lugares onde se cola. A única diferença é a célula com quebra de linha dentro, que hoje deixa aspas sobrando no nome.
- Com 642 assuntos em 8 matérias, sobre um plano que já tem outros 642, a prévia e o efeito aparecem em menos de 1 segundo no app compilado, no computador do dono.
- Colar funciona no app compilado, no Linux, com células copiadas de um programa de planilha e do Google Planilhas. O Excel só dá para conferir no computador da cliente.
- Tudo funciona só com o teclado e em 1280×720: a tabela e a prévia rolam, e os botões continuam à vista.

## Fica para quem constrói

Nomes no código, altura de cada lista, os textos de erro e a ordem das tarefas, com uma exceção: a primeira é provar, no app compilado, que as tabulações e as quebras chegam inteiras ao colar.

## Decisões para o dono conferir

1. **Colar em vez de abrir o arquivo.** É a decisão principal. Custo de errar: baixo, porque a leitura de arquivo entra depois sem refazer a janela.
2. **Não separar é o ponto de partida.** Separar por vírgula sem perguntar cortaria nomes como "Grécia, Roma e Idade Média".
3. **O que já foi estudado não vem marcado.** A cor da célula não é copiada, e o plano de 2027 vai ser todo reajustado.

Related: [Configuração, parte A](2026-12-24-configuracao-filas-design.md) · [Plano, fases e eventos](../sistema/plano-fases-eventos.md) · [Assistente inicial](../sistema/assistente-inicial.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Auditoria do projeto](../auditorias/2026-12-26-estado-do-projeto.md) · [Próximas fatias](../proximas-fatias.md)
