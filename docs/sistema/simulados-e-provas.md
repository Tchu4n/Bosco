---
title: Simulados
date: 2026-12-13
tags: [sistema, simulados]
---

# Simulados

> [!NOTE]
> **Situação em 2027-01-02:** a **parte 1** (tudo até [Parte 2](#parte-2-planejada)) está **em construção** ([Plano 14](../planos/2027-01-01-simulados.md), [spec](../specs/2027-01-01-simulados-design.md)). No código já existem o [dia de simulado](#dia-de-simulado), o bloco Simulado na Semana e a fase Só simulados, que ficam sem assunto novo. A [parte 2](#parte-2-planejada) é **planejada**.

A pessoa faz uma prova antiga, anota quanto acertou em menos de um minuto e vê se está melhorando em cada área. Como cada coisa aparece está no [Mapa das telas](../design/mapa-telas.md#simulados).

Nível (Básico, Intermediário, Avançado), nota com escala ou "feito ou não feito" e dias de prova saíram por decisão do dono em 2027-01-01.

## Registro

**Um registro é uma vez que a pessoa sentou** para fazer uma prova, uma área dela ou uma lista.

| Campo | Regra |
|---|---|
| **Categoria** | não muda na edição; quem errou apaga e registra de novo |
| **Prova** | o nome, até 60 letras. Pontas, quebras de linha e espaços repetidos saem ao gravar |
| **Data** | de 1º de janeiro de 2000 até hoje, também antes do começo do plano |
| **Tempo** | opcional, de 1 minuto a 24 horas. Aceita "5h12", "5:12" e "45 min"; número sozinho é minuto |
| **Acertos** | um por área feita, de 0 ao total. **Área em branco é área que não foi feita;** zero é zero acerto |

- O total de questões ("de 45") vem da categoria e pode mudar só naquele registro. Ao editar, a área preenchida mostra o "de N" gravado, e a que estava em branco, o da categoria.
- Registro sem nenhum acerto também vale: a prova fica como feita, com "—".

## Categorias

A categoria junta provas que se comparam. Ela tem um nome e **áreas** (nome, cor e questões), ou **nenhuma**: aí a prova é inteira, com um total de questões e, se a pessoa quiser, **meta de tempo**.

O plano criado com o modelo ENEM já traz as três abaixo. O botão **Usar as do ENEM** as cria para quem não tem categoria nenhuma.

| Categoria | Áreas | Questões | Meta de tempo |
|---|---|---|---|
| ENEM | Linguagens, Humanas, Natureza, Matemática | 45 em cada | — |
| Treinamento ENEM | nenhuma | 15 | 40 min |
| ENCCEJA · Fatec · UERJ | Matemática | 30 | — |

- **Limites:** nome até 40 letras, sem repetir; área até 24, sem repetir na categoria; até 10 áreas; de 1 a 1.000 questões.
- Mudar as questões vale só para os próximos registros.
- A área que já tem resultado muda de nome, cor e ordem, mas não sai. A categoria com registros não passa de "com áreas" para "sem áreas", nem o contrário. A com áreas fica com pelo menos uma.
- "Já tem resultado" e "já tem registro" contam **também o que foi apagado**: senão, trazê-lo de volta apontaria para uma área que saiu.
- A área tem um número próprio, e o registro aponta para ele: mudar o nome ou a ordem não mexe no que já foi anotado.
- **Apagar é marcar,** na categoria e no registro. Apagar a categoria esconde os registros dela, e o nome fica livre.
- São categorias separadas das de [lembrete](pendencias-notificacoes.md#categorias): o mesmo nome pode existir nas duas.

## As linhas da tabela

Cada linha é uma prova. A linha abre e mostra cada registro, com data, áreas e tempo.

1. Registros da mesma categoria com o mesmo nome, sem diferenciar maiúsculas nem espaços a mais, são da mesma prova. Vale a grafia do primeiro.
2. Em ordem de data, e no empate de criação, cada registro entra na **primeira** linha dessa prova que ainda não tem nenhuma das áreas dele. Se todas têm, começa outra: "ENEM 2011 Regular · 2ª vez".
3. Ocupa uma linha só dele o registro sem acertos e o de categoria sem áreas. A lista refeita vira "Lista 3 · 2ª vez".

| Registros, em ordem de data | Linhas |
|---|---|
| Linguagens; depois Humanas | uma, com as duas |
| Linguagens; Linguagens; Humanas | 1ª vez com Linguagens e Humanas; 2ª vez com Linguagens |
| Lista 3 com 10 de 15; Lista 3 com 13 de 15 | "Lista 3" e "Lista 3 · 2ª vez" |

- A data da linha é a do último registro dela. A mais recente fica em cima; no empate, a que tem esse registro criado por último.
- O **Total** soma só o que foi feito: "82/115", e não "82/180".
- A porcentagem é sempre **para baixo**: 59 de 99 é 59%.
- **Nada disso é gravado:** mudar o nome ou a data junta ou separa na hora, e um registro com data mais antiga pode passar a ser a 1ª vez.
- Antes de salvar, a janela avisa quando o registro cairia numa 2ª vez: "Este registro vai para a 2ª vez. Para somar ao que já anotou, edite aquele registro.". É o caso de quem faz 25 questões de Matemática num dia e as outras 20 no outro.

## O nome que a janela sugere

- Ao digitar a prova, aparecem os nomes que já existem, primeiro os que têm área faltando e, em cada grupo, o mais recente antes.
- Escolher um mostra o que ele já tem, "Já tem Linguagens e Humanas.". A frase fala da primeira linha da prova com acertos e área faltando; sem nenhuma, da última com acertos. Prova só marcada como feita não mostra a frase.
- Na categoria com meta de tempo, o nome já vem com o número seguinte ao do registro mais recente, pulando os que existem: refeita a Lista 3 depois da 5, vem "Lista 6". Os zeros à esquerda ficam ("Lista 05" → "Lista 06"). A primeira é "Lista 1". Se o último nome não termina em número, o campo vem vazio.

## Listas e resultado

Na categoria sem áreas com meta de tempo, cada linha ganha um resultado, com ícone e texto para não depender só da cor.

| Acerto | Tempo | Resultado |
|---|---|---|
| 75% ou mais | até a meta | Dentro do tempo, verde |
| 75% ou mais | acima da meta | Acertou, passou do tempo, amarelo |
| menos de 60% | menos de 5/8 da meta (25 de 40 min) | Rápida, abaixo de 60%, vermelho |
| outro caso, sem tempo ou sem acertos | | — |

A conta não arredonda: 60% exatos, ou 25 min exatos com meta de 40, não são "Rápida". Os limites são fixos; só a meta muda.

## Evolução

- Uma linha por área, com a cor dela, em **porcentagem**: assim 20 de 25 e 26 de 45 ficam na mesma régua. Na categoria sem áreas há uma linha só, "Acertos".
- Da mais antiga para a mais nova, com as 12 últimas linhas que têm acertos. A linha sem acertos não entra.
- A área que não foi feita não vira zero: o gráfico pula aquela prova.
- Aparece quando alguma área tem dois resultados.

## No Hoje

O bloco de Simulado e o dia de simulado ganham o botão **Registrar simulado**: [Dia e tarefas](dia-e-tarefas.md#simulado-no-hoje). Não registrar não deixa pendência.

## Regras que não podem quebrar

1. Registrar, mudar e apagar **nunca muda** fila, grade, previsão, dia dourado, sino nem "Ficou de ontem", e não é recusado por haver "Ficou de ontem" sem resposta. O motor não lê simulados.
2. Toda mudança entra no [Histórico](operacoes-desfazer-ia.md#simulados) e se desfaz.
3. Importar um plano inteiro troca também os simulados, como os lembretes. Ver o [Modelo de dados](modelo-de-dados.md#simulados).
4. O nome de prova e o de categoria não entram no [registro de erros](diagnostico.md).

Ficam de fora: dizer qual prova fazer em cada semana, alvo de acertos (entra com [Metas](metas.md)), nota com escala própria, mini simulado do que já foi visto, registrar pela IA e cobrar o que não foi feito.

## Dia de simulado

Marcar um dia como **simulado** tira os assuntos daquele dia (eles voltam às filas) e reserva o dia para a prova.

## Parte 2, planejada

Ainda não existe nem tem desenho próprio. Vem depois da parte 1.

- **Cronômetro** para qualquer simulado ou lista: grava o tempo sozinho e compara com a meta da categoria. A meta do ENEM entra com ele.
- **Tela cheia** (pedido da cliente, 2026-12-14): só a prova, o tempo, a barra da meta e os controles (pausar, parar, registrar acertos). Esc ou "Sair da tela cheia" voltam, e o tempo continua contando.
- **Gráfico "Tempo por lista".**
- **Erros por assunto,** que levam a [sugestões de revisão](revisao.md#erros-dos-simulados).

Related: [Sistema](INDEX.md) · [Revisão](revisao.md) · [Motor](motor.md) · [Modelo de dados](modelo-de-dados.md) · [Spec](../specs/2027-01-01-simulados-design.md)
