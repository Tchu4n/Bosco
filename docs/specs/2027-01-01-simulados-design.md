---
title: "Spec: Simulados"
date: 2027-01-01
tags: [spec, simulados]
status: aprovada pelo dono em 2027-01-01
---

# Simulados

É o último dos três itens que a cliente disse serem o mínimo para começar a usar: pendências, revisão e simulado ([teste de 2026-12-27](../auditorias/2026-12-27-teste-no-windows.md)). Os outros dois estão prontos.

## Intenção

A pessoa faz uma prova antiga, anota quanto acertou em menos de um minuto e vê se está melhorando em cada área.

Quatro fatos, da entrevista e da planilha de 2026, guiam o desenho:

- **O histórico do ENEM é uma das tabelas mais importantes** para ela. Serve para estimar o resultado real.
- **Preencher tomava tempo demais:** o mês, qual prova, a cor de cada uma.
- **Ela quase nunca fez a prova inteira de uma vez.** Registrou Linguagens, Humanas e Matemática em dias diferentes, às vezes Matemática junto com Natureza, e às vezes só parte das questões de uma área.
- **Nenhum resultado foi nota.** Todos são acertos. O tempo só interessa nas listas de treinamento.

## Duas partes

| Parte | O que entra | Quando |
|---|---|---|
| **1, este desenho** | categorias prontas, registrar, tabela, evolução em gráfico, resultado das listas pelo tempo, mudar e apagar | agora |
| **2, desenho próprio** | cronômetro, tela cheia, gráfico "Tempo por lista", erros por assunto levando a sugestões de revisão | em seguida |

A parte 1 já serve sozinha: o tempo pode ser digitado. A questão errada já tem lugar, em Pendências.

## Metas, não-metas, anti-metas

- **Metas:**
  - registrar uma prova, ou só uma área dela, com poucos campos;
  - juntar as áreas da mesma prova numa linha, com o total;
  - mostrar a evolução de cada área;
  - já vir com as categorias do ENEM prontas, e deixar criar outras.
- **Não-metas:**
  - dizer qual prova fazer em cada semana;
  - alvo de acertos: entra com [Metas](../sistema/metas.md), como nota-alvo;
  - nota com escala própria, como a redação ou o ENCCEJA de 60 a 180;
  - mini simulado do que já foi visto;
  - registrar pela IA.
- **Anti-metas:**
  - cobrar simulado que não foi feito;
  - mudar fila, grade ou previsão;
  - estragar o que foi digitado: na planilha, acertos como "19/11" viraram datas.

## A página Simulados

Abre pelo menu lateral.

```text
[ENEM] [Treinamento ENEM] [ENCCEJA · Fatec · UERJ] [+ Nova categoria]        ✎

PROVA                 DATA       Linguagens  Humanas  Natureza  Matemática  TOTAL
ENEM 2011 Regular     sáb 30 jan   35/45      27/45      —        20/25     82/115  ⌄
ENEM 2010 Regular     sáb 23 jan   30/45      36/45    24/45      26/45     116/180 ⌄

┌ Acertos por área ─────────────────────────────────────────────────────────┐
│ uma linha por área, em % de acerto, da prova mais antiga para a mais nova │
└───────────────────────────────────────────────────────────────────────────┘
```

- **Uma linha por prova,** a mais recente em cima. As áreas feitas em dias diferentes ficam na mesma linha, com a data do último registro. No mesmo dia, o criado por último fica em cima.
- **Clicar na linha** abre embaixo cada registro dela: data, áreas, tempo, e o menu com **Editar** e **Apagar**.
- **Total** soma só o que foi feito: "82/115", e não "82/180".
- **Tempo** fica na linha aberta, em cada registro. Nas [listas](#listas-e-tempo) ele tem coluna.
- **Sem registro na categoria:** o quadro "Nenhum simulado registrado", com o botão **Registrar simulado**.
- **Sem categoria nenhuma:** o quadro oferece **Usar as do ENEM** e **Nova categoria**, e o botão de registrar não aparece.
- **Sem plano:** o quadro leva a montar o plano, como em Pendências.

## Registrar

Botão **Registrar simulado**, no topo. A janela já vem com a categoria aberta e a data de hoje.

```text
Registrar simulado
Categoria [ENEM ▾]          Prova [ENEM 2011 Regular    ]
Data      [30/01/2027]      Tempo (opcional) [        ]
Acertos                                        82 de 115
 Linguagens   [35] de [45]
 Humanas      [27] de [45]
 Natureza     [  ] de [45]
 Matemática   [20] de [25]
                                    Cancelar | Registrar
```

- **Área em branco é área que não foi feita.** Zero é zero acerto.
- **O "de 45" já vem da categoria** e pode mudar só naquele registro.
- **Prova:** ao digitar, aparecem as que já existem, primeiro as que têm área faltando. Escolher uma mostra "Já tem Linguagens e Humanas.".
- **Na categoria com meta de tempo,** o nome já vem com o número seguinte ao do registro mais recente: depois da "Lista 5", "Lista 6". A primeira é "Lista 1". Se o último nome não termina em número, o campo vem vazio.
- **Data** de hoje para trás, também de antes do plano: as provas de 2026 podem entrar.
- **Tempo** aceita "5h12", "5:12" e "45 min". Número sozinho é minuto.
- **Sem nenhum acerto** também vale: a prova fica como feita, com "—".
- **Editar** abre a mesma janela com tudo preenchido. A categoria não muda: quem errou apaga e registra de novo. A área preenchida mostra o "de N" gravado; a que estava em branco, o da categoria.
- Salvar avisa "Simulado registrado", com Desfazer.

### Quando as áreas se juntam

1. Registros da mesma categoria com o mesmo nome, sem diferenciar maiúsculas nem espaços a mais, são da mesma prova. Vale a grafia do primeiro.
2. Em ordem de data, e depois de criação, cada registro entra na **primeira** linha dessa prova que ainda não tem nenhuma das áreas dele. Se todas têm, começa outra: "ENEM 2011 Regular · 2ª vez".
3. Ocupa uma linha só dele o registro sem acertos e o de categoria sem áreas. A lista refeita vira "Lista 3 · 2ª vez".

| Registros, em ordem de data | Linhas |
|---|---|
| Linguagens; depois Humanas | uma, com as duas |
| Linguagens; Linguagens; Humanas | 1ª vez com Linguagens e Humanas; 2ª vez com Linguagens |
| Lista 3 com 10 de 15; Lista 3 com 13 de 15 | "Lista 3" e "Lista 3 · 2ª vez" |

Nada disso é gravado: mudar o nome ou a data junta ou separa na hora, e um registro com data mais antiga pode passar a ser a 1ª vez. A janela avisa antes de salvar, já com a data escolhida: "Este registro vai para a 2ª vez. Para somar ao que já anotou, edite aquele registro.". É o caso de quem faz 25 questões de Matemática num dia e as outras 20 no outro.

## Evolução

- **Uma linha por área,** com a cor dela, em **porcentagem**. Assim 20 de 25 e 26 de 45 ficam na mesma régua.
- Da mais antiga para a mais nova, até as 12 últimas linhas com acertos, na mesma ordem de datas. A área que não foi feita não vira zero: a linha pula aquela prova.
- O nome e o último valor ficam no fim de cada linha, sem se sobrepor. Parar o mouse ou o teclado num ponto diz "ENEM 2011 Regular · Matemática: 20 de 25 (80%)".
- Aparece quando alguma área tem dois resultados. Na categoria sem áreas, há uma linha só, "Acertos".

## Listas e tempo

Na categoria sem áreas, as colunas são Prova, Data, Acertos, Acerto (em %) e Tempo. Ela pode ter **meta de tempo** e, com ela, ganha a coluna **Resultado**:

| Acerto | Tempo | Resultado |
|---|---|---|
| 75% ou mais | até a meta | Dentro do tempo, verde |
| 75% ou mais | acima da meta | Acertou, passou do tempo, amarelo |
| menos de 60% | menos de 5/8 da meta (25 de 40 min) | Rápida, abaixo de 60%, vermelho |
| outro caso, ou sem tempo, ou sem acertos | | — |

A conta não arredonda: 60% exatos, ou 25 min exatos com meta de 40, não são "Rápida". Cada resultado tem ícone e texto, para não depender só da cor. Os limites são fixos nesta parte; só a meta muda.

## Categorias

- **As prontas,** no plano criado com o modelo ENEM ou pelo botão **Usar as do ENEM**:

| Categoria | Áreas | Questões | Meta de tempo |
|---|---|---|---|
| ENEM | Linguagens, Humanas, Natureza, Matemática | 45 em cada | — |
| Treinamento ENEM | nenhuma | 15 | 40 min |
| ENCCEJA · Fatec · UERJ | Matemática | 30 | — |

- **Nova categoria e Editar (✎):** nome, áreas (nome, cor e questões) ou nenhuma, e, sem áreas, questões e meta de tempo.
- Mudar as questões vale só para os próximos registros.
- A área que já tem resultado muda de nome e cor, mas não sai. Pelo mesmo motivo, a categoria com registros não passa de "com áreas" para "sem áreas", nem o contrário, e a com áreas fica com pelo menos uma.
- **Apagar** esconde a categoria com os registros dela. O Desfazer e o Histórico trazem tudo de volta.
- **Limites:** nome da categoria até 40 letras, sem repetir; prova até 60; área até 24, sem repetir na categoria; até 10 áreas; de 1 a 1.000 questões; acertos de 0 ao total; tempo de 1 minuto a 24 horas.

## No Hoje

- Num dia de estudo, o bloco que a grade marca como **Simulado** passa a dizer isso, com o botão **Registrar simulado**. Hoje a tela não recebe essa informação, e o sábado do modelo ENEM é todo assim.
- No dia marcado como simulado e na reta final, o mesmo botão fica ao lado da frase do dia.
- O botão abre a página Simulados com a janela de registrar; sem categoria nenhuma, só a página, com o quadro que oferece as do ENEM. Não registrar não deixa pendência.

## Regras de gravação

- Registrar, mudar e apagar, e o mesmo para categorias, têm Desfazer, Refazer e linha no Histórico: "Registrou ENEM 2011 Regular", "Editou ENEM 2011 Regular", "Apagou ENEM 2011 Regular", "Criou a categoria de simulado UERJ", "Criou as categorias de simulado do ENEM". Editar e apagar a categoria seguem o mesmo modelo.
- Desfazer pela linha segue as [regras dos lembretes](../sistema/operacoes-desfazer-ia.md#lembretes-e-categorias): é recusado se o registro ou a categoria mudou depois, se a categoria criada já tem registro, mesmo apagado, ou se o nome dela já é de outra.
- São categorias separadas das de lembrete: o mesmo nome pode existir nas duas.
- Não muda fila, grade, previsão, dia dourado, sino nem "Ficou de ontem", e não é recusado por haver "Ficou de ontem" sem resposta.
- Importar um plano inteiro troca também os simulados, como já acontece com os lembretes.

## O banco muda

Passa à versão 11: as categorias com as áreas, e os registros com os acertos de cada uma. Nenhuma tabela de hoje muda. O plano que já existe entra sem categoria, porque o app não guarda de que modelo ele nasceu: a pessoa usa **Usar as do ENEM**. O app e o `bosco-mcp` são trocados juntos.

## Caminhos considerados

- **Um registro por prova inteira,** com as datas de cada dia, como no desenho. Quem faz uma área por semana teria de reabrir o mesmo registro toda vez.
- **Uma linha por registro,** sem juntar. É o mais simples, mas o total da prova, que serve para estimar o resultado, não aparece.
- **Um registro por vez que sentou, juntado na tela (escolhido).** Registrar é sempre igual e o total sai sozinho. Em troca, o nome precisa ser o mesmo; por isso a janela sugere os que já existem.
- **Tudo numa parte só,** com cronômetro e erros por assunto. A cliente esperaria mais para começar a anotar.

## O que muda em relação às telas e às regras

| Onde | Antes | Aqui |
|---|---|---|
| Nível (Básico, Intermediário, Avançado) | na categoria e em cada prova; o gráfico só compara o mesmo nível | sai: a própria categoria já separa o que se compara |
| Como pontua | acertos, nota ou feito/não feito | acertos; sem acertos, é só "feita" |
| Dias de prova | campo da categoria | sai: cada registro tem a sua data |
| Categoria com provas diferentes | cada linha com as áreas daquela prova | as áreas são da categoria; só o número de questões muda por registro |
| Tabela | a mais antiga em cima | a mais recente em cima, e a linha abre |
| Gráfico | acertos, de 0 a 45 | porcentagem |
| Limites do resultado das listas | mudam em Configuração | fixos, menos a meta |
| Meta de tempo | em toda categoria | só nas sem áreas; a do ENEM entra com o cronômetro |
| Tempo na tabela do ENEM | coluna "5h12 / 4h48" | na linha aberta |
| Cronômetro, Tempo por lista e Erros por assunto | na tela | parte 2 |
| Textos embaixo da tabela e do gráfico | soltos | no "?" da tela |
| Hoje | nada sobre simulado no bloco | nome e botão |

## Como saber que está pronto

- Com o plano do ENEM novo, registrar a primeira prova leva só o nome e os acertos.
- Linguagens num dia e Humanas em outro, com o mesmo nome, ficam numa linha com o total das duas. As três situações da [tabela das linhas](#quando-as-áreas-se-juntam) dão o que ela diz.
- Matemática com 20 de 25 entra no total e no gráfico como 80%.
- Apagar o registro do meio, ou mudar o nome ou a data dele, refaz as linhas certas; Desfazer devolve tudo igual.
- Cada resultado das listas aparece, também no limite exato, com 20 questões e meta de 40 min: 15 acertos, 12 acertos, 25 min e 40 min.
- Uma prova de 2026 pode ser registrada; uma de amanhã, não.
- "19" de "30" continua sendo 19 de 30 depois de fechar e abrir.
- Um teste com sorteio registra, muda, apaga e desfaz, e a fila, a previsão, os dias dourados e o "Ficou de ontem" não mudam.
- Um plano da versão 10 abre sem perder nada.
- Com 100 registros, a página abre sem demora visível.
- Funciona só com o teclado e em 1280×720.

## Decisões do dono (2027-01-01)

1. **Duas partes,** com o cronômetro e os erros por assunto na segunda.
2. **Um registro por vez que sentou,** e a tela junta as áreas da mesma prova.
3. **Sem nível, nota com escala e dias de prova** por enquanto, e meta de tempo só nas listas.
4. **O banco passa à versão 11.**

Related: [Simulados](../sistema/simulados-e-provas.md) · [Revisão](../sistema/revisao.md) · [Pendências, a spec](2026-12-27-pendencias-design.md) · [Mapa das telas](../design/mapa-telas.md) · [Próximas fatias](../proximas-fatias.md)
