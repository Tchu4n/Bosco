---
title: Estado do projeto em 2026-12-26
date: 2026-12-26
tags: [auditoria, cliente, regras, documentacao]
---

# Estado do projeto em 2026-12-26

Auditoria do início do projeto até o commit `0406946`, pedida pelo dono. O método está no [Plano 9](../planos/2026-12-26-auditoria-do-projeto.md). Nada no código nem nas regras mudou por causa dela.

> **Duas correções no mesmo dia.** O dono perguntou se a planilha de 2026 foi usada e entendida. A primeira correção, que tratava cada linha da planilha como um assunto, estava errada: a linha é a visão da semana, e a cliente divide os assuntos por dia. Vale o que está abaixo. O achado 1, a decisão 1 e a ordem proposta foram refeitos com a rotina que ela descreve na entrevista.

> **Depois do relatório, no mesmo dia,** o dono respondeu: os dois jeitos de usar a tarde têm que ser possíveis, quem monta o tempo é a pessoa, e Humanas entram. Isso responde à decisão 1 e às perguntas 1 e 7. Com Humanas incluídas, o caso de 2026 também cabe em seis blocos por dia. Vale a [decisão](../decisoes/2026-12-26-tempo-e-caso-2026.md), e os ajustes estão no [Plano 10](../planos/2026-12-26-o-plano-cabe.md).

**Palavras usadas aqui:** *fatia* é uma parte do app entregue de uma vez; *motor* é a parte que distribui os assuntos nos dias; *CI* é a checagem automática do GitHub, que também gera o instalador do Windows; *tarefa presa* é a que ficou marcada para um dia e bloco e não anda com a fila.

## A resposta curta

| Pergunta | Resposta | Por quê |
|---|---|---|
| O app segue o que foi definido? | **Sim, com falhas** | As regras prontas estão no código e quase todas têm teste. Há um defeito grave no modelo ENEM e alguns casos raros |
| A documentação está em dia? | **Em parte** | Links, índices e regras estão bons. Faltam atualizações do último plano e há notas antigas passando por atuais |
| Estamos de acordo com a entrevista? | **Em parte** | A dor nº 1 está resolvida. O segundo tema dela, a questão errada, ainda não existe |
| As decisões do caminho servem a ela? | **Quase todas** | "Um assunto por bloco" não serve com três blocos por dia. Com a tarde dividida em três blocos curtos, serve para Matemática e Ciências da Natureza |
| Estamos no caminho certo? | **Em parte** | A base é boa. A ordem do que falta deixa para o fim o que ela mais pediu, e ela começa em 04/01/2027 |

**O que fazer primeiro:** consertar o teste que deixa o CI vermelho (sem isso não sai instalador); fazer o modelo ENEM do assistente nascer com blocos em que a lista dela cabe, sem zerar Humanas; avisar no assistente quando não couber; testar no Windows. Depois, a questão errada.

## Achados graves

### 1. Com os três blocos por dia do modelo, o plano dela não cabe, e o app não avisa

**Como ela planeja.** A planilha é a visão da semana: uma linha por matéria, com vários assuntos separados por barra ou vírgula, e um verde quando viu a aula. Dali ela escreve num papel o que cabe em cada dia. No exemplo que deu na entrevista, uma segunda-feira tem três assuntos, um de Física, um de Química e um de Biologia. Quando algo atrasa, ela empurra o assunto, não a linha. Por isso o assunto separado é a unidade certa, e os 642 do nosso [modelo de Medicina](../presets/enem-medicina.md) são uma boa aproximação.

**Por que não cabe.** O motor põe um assunto por bloco ([Motor](../sistema/motor.md)), e o modelo tem três blocos por dia. A tarde inteira fica com um assunto só, quando ela costuma ver mais de um. Até o fim de setembro, ela precisa de cerca de dez assuntos de Ciências da Natureza por semana.

**O que resolve sem mudar o motor.** Dividir a manhã em dois blocos e a tarde em três, saída que o dono já tinha indicado em [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md).

| Simulação com o motor do app, começando em 04/01/2027, cada assunto separado | Terminam a tempo | Passam |
|---|---|---|
| Modelo ENEM do assistente, três blocos por dia | Matemática e Linguagens | todas as outras |
| Rotina dela: Matemática de terça a quinta; Física, Química e Biologia de segunda a quinta à tarde; Humanas na sexta | Matemática 10/06, Física 16/08, Biologia 21/06, Química 29/09 | Humanas |
| A mesma, com Química no lugar de uma das tardes de Biologia | Matemática 10/06, Química 05/08, Física e Biologia 16/08 | Humanas |

A última opção cabe até com a reta final em 05/09 e com as 4 h de tempo livre, que saem da sexta de Humanas. Cada bloco da tarde fica com 1h20 para aula e questões: se isso basta, só ela pode dizer.

**O que é dedução nossa, e não está na planilha:** qual matéria cai em cada dia. A grade usada antes nesta auditoria, com uma matéria por tarde, foi montada por nós. Ela também fala em "dia de física", então a tarde pode variar.

**O que falta no app:**

- **O assistente inicial não avisa quando o plano não cabe.** O aviso só existe na página Configuração, no fim do cartão Grade semanal.
- **O modelo ENEM já nasce sem caber** para uma lista do tamanho da dela, e o texto do modelo de Medicina para a IA repete os três blocos.
- **Copiar da planilha dá trabalho.** O app recebe uma matéria por vez e um assunto por linha; na planilha as matérias vêm intercaladas e os assuntos, juntos na mesma linha.

**O sinal já tinha aparecido.** Nos testes dos Planos 6 e 7 surgiram previsões para 2028 e 2029. O Claude conferiu que a conta estava certa e não perguntou se o plano devia caber.

### 2. No modelo ENEM, Humanas nunca recebe assunto

**O que a pessoa vê.** Em Configuração > Grade semanal, Humanas aparece na sexta à tarde. Logo abaixo, a mesma página diz "Humanas não termina: faltam blocos na grade". Confirmado no app compilado, com o plano criado pelo assistente sem mudar nada.

**Por quê.** As 4 horas de tempo livre que já vêm marcadas saem sempre dos últimos blocos da semana. No modelo, esses blocos são Linguagens na sexta à noite e Humanas na sexta à tarde, que é o único dela. As duas regras estão certas sozinhas; a soma é que falha.

### 3. A questão errada ainda não existe, e o plano dela começa em 9 dias

É o tema que ela mais repetiu na entrevista: a questão errada voltar na semana seguinte, com a matéria, até ser refeita, com espaço no plano. Hoje isso está na segunda fatia que falta, depois da Configuração C, que só atende um dos cinco pedidos mais fortes dela: importar a planilha. A regra escrita também perdeu detalhes:

- a questão virou um lembrete comum, sem lugar no plano. O desenho do Hoje a mostra dentro da "Revisão sugerida" da tarde, mas [Revisão](../sistema/revisao.md) não a cita entre as fontes. Nos requisitos de 08/12 ela estava lá, como "questões pendentes"; na regra de 14/12 virou "revisões pendentes", que é outra coisa, e não achei decisão que explique a troca;
- [Pendências](../sistema/pendencias-notificacoes.md) diz que o lembrete insiste até ser feito. Ela disse que, passado o prazo final, deixa de valer.

## Achados importantes

**No app**

| Onde | O que acontece | Prova |
|---|---|---|
| Assistente inicial, passo 2, "Personalizada" | uma reta final marcada para antes do início faz o plano inteiro virar reta final, sem aviso. Em Configuração > Plano o mesmo erro é recusado | `rascunho.rs`, `modelos.rs`, `datas.rs` |
| Assistente inicial, passo 5, botão "Depois" | apaga sem perguntar a lista de assuntos já colada | `Assuntos.tsx` |
| Menu lateral e topo do Hoje | Planejamento, Pendências, Simulados, Desempenho, o sino e "Metas da semana" parecem ativos e não fazem nada. Na Configuração, o que falta aparece apagado, com "em breve" | visto no app |
| Calendário > Semana | com os assuntos deixados para "Depois", os blocos ficam em branco sem dizer que falta assunto; o bloco de tempo livre também aparece vazio, sem nome | visto no app; `DiaDaSemana.tsx` |
| Registro de falhas | [Diagnóstico](../sistema/diagnostico.md) promete anotar cada falha, mas os erros da tela não são registrados. Se algo quebrar no computador dela, faltará pista | busca em `app/src` |
| Hoje, depois de mexer no começo da fila da mesma matéria (por exemplo, arrastar outro assunto para o primeiro lugar) | a tarefa em andamento fica presa: se não terminar, fica para trás na Manhã em vez de passar para a Tarde. Ela pediu que passasse. São duas regras escritas que se atrapalham ([Dia e tarefas](../sistema/dia-e-tarefas.md)) | reproduzido no motor |
| Hoje, num dia da reta final | uma tarefa marcada para aquele dia aparece na Semana, mas o Hoje só diz que é dia de simulados. No dia seguinte ela volta no "Ficou de ontem". Já estava anotado como [aberto para o dono](../decisoes/2026-12-23-fatia-3-a-semana.md) | reproduzido no motor |

**No projeto**

- **O CI está vermelho nos dois últimos envios, e por isso eles não têm instalador do Windows.** O último que saiu não tem o "Estudar neste dia". A falha é do Claude Code: um teste do campo de busca dessa janela digita antes de o app terminar de selecionar o texto. Foi dado como pronto porque passou no computador do dono. [Inferência] Uma pessoa não digita tão rápido a ponto de ver o defeito. O conserto provável é uma linha no teste.
- **52 das 73 tarefas construídas (Planos 4 a 8) nunca passaram pela mão dela.** O dono decidiu testar em lotes e adiar o Windows; o custo é descobrir tarde o que ela não quer.
- **O `CLAUDE.md` diz que `scripts/portoes.sh` confere as oito regras do código.** Ele confere três delas, e só em parte. As outras dependem de quem revisa.
- **Trazer a planilha do curso sem redigitar foi adiado três vezes.** Colar uma lista já funciona e ajuda muito.

## A documentação

Um agente que nunca viu o projeto, só com `docs/`, respondeu por inteiro a 5 de 10 perguntas de programador e em parte às outras 5. A checagem automática dos links não achou erro. O que falta:

- **Desatualizado:** o [índice](../INDEX.md) aponta o Plano 7 como o último; o diagrama de [Próximas fatias](../proximas-fatias.md) não tem o Plano 8; a [Arquitetura](../arquitetura.md) cita `SemanaDoBanco.tsx`, que não existe; a [spec do dia livre](../specs/2026-12-26-estudar-num-dia-livre-design.md) chama de "falta" o que já foi feito; o guia do design cita notas que não existem.
- **Ausente:** o motivo da ordem das fatias; um roteiro para mudar o banco; a nota de decisões do Plano 8; a ligação entre o começo do plano dela (04/01) e o que precisa estar pronto até lá.
- **Contraditório:** o relógio grande do Hoje, o "Não perguntar de novo" e quem cria a branch têm versões diferentes em notas diferentes.

## O que ela pediu, item por item

**Força:** A = disse que é essencial ou repetiu; B = pediu; C = citou de passagem. A lista foi tirada da entrevista, do áudio e da planilha, sem dados pessoais.

| Situação | Força A | Força B e C |
|---|---|---|
| **Pronto** | reorganizar sozinho; folga para imprevistos; ver o que fazer em cada dia; dia de simulado sem estudo; marcar como feito; não ter Pomodoro, cartões próprios nem registro de atraso (ver a pergunta 6) | os três blocos com horário dela; tarefa que passa para o bloco seguinte (menos no caso acima); assunto longo em vários blocos; Matemática todos os dias; folga em qualquer dia; seguir ou encurtar a ordem do curso; cor da matéria |
| **Em parte** | terminar antes da prova; aviso de que não cabe; vários assuntos por semana na mesma matéria (só com blocos menores); montar sem redigitar; ver quando termina; assunto difícil tomar mais tempo; lista semanal de treinamento; ver o que já terminou, com a data | semanas dentro do mês; simulados desde janeiro, mas sem dizer qual prova; provas isoladas; cálculo mental e redação a partir de maio; etapas do assunto; calendário sempre ao lado; guia da rotina; IA; pedidos dos testes |
| **Só no plano** | **questão errada; pendências ao abrir o app; prazo final do que é adiado; histórico de simulados** | rever os erros do simulado; lembretes repetidos, só os importantes, com categorias e hora; botão ao lado do OK para criar a pendência; tabelas de treinamento e provas, e gastar menos tempo preenchendo; contador "30 de 50"; metas; gráficos |
| **Sem fatia** | nenhuma | intercalar o mesmo assunto dia sim, dia não; mini simulado do que já viu; relógio na tela |
| **Contrariado** | nenhuma | nenhuma |
| **Fora, por decisão do dono** | nenhuma | ver no celular |

**Feito sem ela pedir:** desfazer uma linha antiga do Histórico, estudar num dia livre e as animações. São úteis e foram aprovados pelo dono, mas passaram na frente da questão errada. Das 48 tarefas que mudam o app, 15 de 21 atenderam pedidos fortes até o Plano 4, e 11 de 27 nos Planos 5 a 8 [Inferência: a classificação é da auditoria].

## O que está bom e deve ficar

- A reorganização funciona: depois de 12 dias sem marcar nada, o "Ficou de ontem" mostrou só as duas tarefas do último dia de estudo e reorganizou o resto com um clique.
- Um plano novo fica pronto em sete cliques, e folga ou simulado, em dois.
- Quase toda mudança mostra o efeito antes de gravar e pode ser desfeita. Nenhuma perda foi achada no plano já gravado.
- De 58 regras conferidas (edição, histórico, assistente, diagnóstico e dados), 51 estão iguais ao código; 5 estão em parte, 1 é diferente e 1 não tem teste.
- As recusas dela foram respeitadas. Não há nome nem dado pessoal dela no repositório nem no histórico do git.

## Achados menores

- **Casos raros confirmados no motor**, quase todos já anotados nas decisões: um bloco de hoje já começado pode receber uma segunda tarefa; mudar a data da prova devolve à fila uma tarefa marcada, com aviso; adiar o início antes de o plano começar pode desfazer uma troca de dias sem aviso; o "Ficou de ontem" às vezes diz "o bloco já tem tarefa" num bloco vazio. Nenhum apaga dados.
- **Achados que caíram na conferência:** três suspeitas sobre o motor não se confirmaram, entre elas a de que uma tarefa já feita poderia sumir facilmente do Hoje. Sobra um caso raríssimo, já em [Próximas fatias](../proximas-fatias.md).
- **Textos:** no Histórico, "Tudo pode ser desfeito." aparece acima de botões apagados. Corrigido em 2026-12-27: a frase saiu.
- **Trocar dois dias iguais** grava um passo sem efeito no Histórico.
- **Banco ocupado no Windows:** em dois testes do CI, com vários programas gravando sem parar, a espera de 5 segundos não bastou. Só importa quando a IA gravar junto com o app. Corrigido em 2026-12-27 ([decisão](../decisoes/2026-12-27-gravar-sem-esperar-o-disco.md)).
- **Ficou sem resposta:** o contador de atraso por matéria, que ela sugeriu em 22/12, não está em nenhuma lista.

## Decisões para o dono

Uma por vez, na ordem em que fazem diferença. O debate ouviu três opiniões separadas: a do Claude Code, a do Gemini e a do Claude do Antigravity.

### 1. Como fazer a lista dela caber

| Caminho | A favor | Contra |
|---|---|---|
| **Blocos menores no modelo ENEM** (recomendado): duas manhãs e três tardes, com aviso no assistente quando não couber | cada assunto continua separado, como no papel dela; o motor e o banco não mudam; Matemática e Ciências da Natureza cabem | o dia passa a ter seis blocos, e ela pensa em três; Humanas ainda precisa de uma decisão |
| Cada matéria diz quantos assuntos cabem por bloco | o dia continua com três blocos | mexe no motor e no banco; é preciso rever tarefa presa, "Ficou de ontem" e o tempo de cada tarefa |
| Uma linha da planilha vira um assunto só | é rápido de colar | ela volta a dividir a semana no papel, e o app não sabe empurrar um assunto só |

O debate, em duas rodadas, recomendou juntar linhas ao colar. Ele não tinha esta leitura da entrevista. A recomendação de agora é do Claude Code. As três opiniões já concordavam em não mexer no motor antes de 04/01.

**Custo de errar:** baixo. Os blocos podem ser mudados depois em Configuração, e o motor pode mudar com mais calma se ela não gostar de seis blocos.

### 2. A ordem do que falta

As três opiniões concordam: a Configuração C sai da frente, menos a importação da planilha. Proposta:

1. CI verde; modelo ENEM com blocos menores, sem zerar Humanas; aviso no assistente quando não couber; teste no Windows.
2. Questão errada, pendências e sino.
3. Registro simples de simulados: prova, data, acertos e tempo.
4. Importar a planilha do curso, separada do resto da Configuração C.
5. Revisão; depois Metas e fases.
6. Cronômetro e o resto de Simulados; Desempenho; o resto da Configuração C; IA.

**Custo de errar:** baixo. A ordem pode mudar de novo entre uma fatia e outra. O item 1 é o que precisa estar pronto antes de 04/01.

### 3. A questão errada: lembrete ou lugar no plano

As três opiniões acabaram iguais: ela aparece como sugestão no bloco de Revisão da semana seguinte, com a matéria, e volta até ser refeita. O bloco de Revisão já está reservado, então nenhuma matéria perde tempo. Falta decidir um limite, para muitas questões não lotarem o único bloco da semana. Sobre o prazo, a proposta é separar os dois casos: a questão errada volta até ser refeita; a tarefa adiada com prazo final deixa de valer depois dele. **Custo de errar:** médio, porque muda uma regra escrita, mas nada foi construído ainda.

## Perguntas para a cliente

1. *(respondida pelo dono em 26/12: os dois jeitos têm que ser possíveis)* Numa tarde comum, você vê um assunto de cada matéria ou uma matéria só?
2. Quando um plano não couber até a prova, prefere cortar assunto, apertar os dias ou só ser avisada?
3. A questão errada: quantas vezes deve voltar, e quando sai da lista? Você refaz no caderno ou só quer o lembrete?
4. Uma tarefa que passou do prazo final some ou fica marcada como perdida?
5. O lembrete precisa tocar na hora marcada, ou basta aparecer na tela?
6. "Atual" e "Atrasada" aparecem sozinhos no Hoje. Isso ajuda ou incomoda?
7. *(respondida pelo dono em 26/12: entram)* História, Filosofia e Sociologia entram no plano, ou só pela prova isolada?
8. Os simulados começam em janeiro mesmo? O que precisa estar no app até lá?

## O que esta auditoria não verificou

- Se ela estudou o que não marcou. Na versão mais nova, 61 das 153 linhas estão marcadas; o resto pode ter sido feito sem marcar.
- O Windows e o computador dela. Nada do que entrou desde a Semana foi testado lá.
- A opinião dela sobre o que foi construído depois do teste de 22/12: a comparação é com o que ela disse na entrevista.
- Combinados feitos só em conversa. "Não achei registro" não prova que não foi dito.
- Parte das 84 telas em imagem: foram abertas as principais.
- Segurança e velocidade, que ficaram fora do pedido.

As provas de cada achado estão na pasta de trabalho do Plano 9, só no computador do dono: ela não vai para o GitHub.

Related: [Plano 9](../planos/2026-12-26-auditoria-do-projeto.md) · [Próximas fatias](../proximas-fatias.md) · [Motor](../sistema/motor.md) · [Pendências](../sistema/pendencias-notificacoes.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md)
