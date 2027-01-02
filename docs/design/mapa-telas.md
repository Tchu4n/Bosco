---
title: Mapa da configuração e do planejamento
date: 2026-12-12
tags: [design, v2, configuracao, metas, fases]
---

# Mapa da configuração e do planejamento

> [!NOTE]
> **Situação em 2027-01-02:** o desenho cobre o app inteiro, mas só existem no código o assistente inicial, o Hoje, o Calendário (Semana e o botão Mês), [Pendências](#pendências) com o sino, [Simulados](#simulados) (parte 1) e, na Configuração, Perfil, "Plano", "Blocos e dias", "Grade semanal", "Matérias e cores", "Cursos e filas" e "Histórico de alterações". [Simulados](#simulados) está em construção. O resto é o que vai ser construído: ver [Próximas fatias](../proximas-fatias.md).

Regras que cada tela fixou. Este mapa é vivo: cada tarefa do plano acrescenta a sua parte. A origem das regras está na spec.

## Menu
- O item do menu se chama **Planejamento** (ícone `flag-banner`) e fica entre Calendário e Pendências. A escolha do nome foi do dono, em 2026-12-12.
- **Menu lateral, ao trocar de página:** a marca branca do item desliza do item de antes até o novo, em 200 ms (pedido do dono em 2026-12-24); com `prefers-reduced-motion`, troca na hora.
- O botão do topo do menu o recolhe (só os ícones, com o nome no tooltip) e o abre de novo. A escolha vale para todas as telas e fica guardada no computador, fora do Desfazer. Tela: "Hoje — menu recolhido". Pedido do dono em 2026-12-24, para dar mais espaço ao conteúdo.
- O menu abre e recolhe **com animação**: menu, conteúdo e aviso andam juntos, e os nomes somem e voltam aos poucos. Com animações desligadas no sistema, a troca é instantânea. Ao abrir o app já recolhido, não anima (decisão de 2026-12-24).
- O item tem a troca **Metas | Fases**, no mesmo padrão da troca Semana/Mês/Ano do Calendário.
- O popup "Metas" do Hoje continua e mostra só as metas da semana.

## Dicas

(≠) As imagens não têm o "?" nem o sublinhado. Pedido do dono em 2026-12-26; textos e regras no [desenho das dicas](../specs/2026-12-27-dicas-design.md).

- **"?" ao lado do título:** Hoje, Calendário, Configuração (o painel segue a seção aberta), Pendências e passos 2 a 5 do assistente. Não há "?" no Hoje, no Calendário e em Pendências sem plano, no passo 1 e no Resumo.
- **Palavras marcadas:** simulado e folga (Calendário, frase abaixo do título); Grade semanal e No ritmo atual (cartão Grade semanal); Tempo livre planejado (cartão Blocos e dias e passo 4); Histórico de alterações (título do cartão); "Até quando vale cada opção?" (janela Aplicar a troca, à esquerda do Cancelar); Ficou de ontem (título da janela); Revisão (no "?" do Hoje e de Pendências).
- **Desligar:** a caixinha "Sublinhar as palavras com explicação", no pé do painel do "?", vale para todas as telas e fica guardada no computador, fora do Desfazer. Desligada, a pergunta da janela Aplicar a troca também some.

## Metas
Telas: "Planejamento — metas", "Planejamento — metas, nova meta" e "Planejamento — metas, estourada".

- **Tipos (4):**
  - prazo de matéria (`calendar-check`)
  - quantidade por período (`pencil-simple`)
  - nota-alvo de simulado (`exam`)
  - hábito (`arrows-clockwise`)
- **Estados:**
  - **cabe** (verde): termina antes do alvo;
  - **apertada** (amarela): termina, mas com menos de 1 semana de sobra;
  - **estoura** (vermelha): passa do alvo.
- **Estourar avisa, não bloqueia.** O card mostra o atraso em texto (quebra a linha, não corta) e o botão "Ver saídas". Aberto, ele traz três saídas:
  - estender a projeção;
  - mais blocos para a matéria (mostrando quem perde);
  - aceitar com aviso.
- A barra de viabilidade **nunca passa do trilho**: um atraso de 12 semanas, com previsão depois da prova, enche a barra e o tamanho do atraso fica no texto.
- **Nome da meta:**
  - até 40 caracteres, com contador no campo ("16/40");
  - na lista, cortado com "…" pela largura;
  - a pílula de estado tem largura fixa (104), para as barras ficarem alinhadas.
- A lateral mostra o resumo da viabilidade ("3 de 6 metas cabem") e a legenda dos estados.
- Criar meta: os campos são tipo, nome, alvo, período e matéria. O aviso de que a meta não cabe aparece antes de criar, mas não impede a criação.

## Fases
Telas: "Planejamento — fases", "… dividir o plano" (modal) e "… começa no meio do ano".

- **Faixa:**
  - uma pílula clicável por fase, com largura proporcional aos dias e **mínimo de 40 px**;
  - o que a fase curta ganha sai das outras, na proporção;
  - a régua de meses é calculada fase a fase, então a fase esticada não desloca as datas das outras;
  - a faixa começa no **início do plano**, não em janeiro.
- **Pílula:**
  - o tipo vem do ícone: Conteúdo `book-open`, Só simulados `exam`, Folga `calendar-x` com contorno tracejado;
  - a cor lilás marca só a fase selecionada;
  - abaixo de 100 px, a pílula mostra só o ícone, e o nome inteiro fica na legenda embaixo.
- **Eventos:** reta final e data limite ficam em cima da faixa, com os mesmos ícones das pílulas do topo (`timer`, `star`). Eles substituem o ◆ do plano. A marca de "hoje" também fica em cima, para não cobrir o nome da fase.
- **Detalhe da fase:**
  - à esquerda, "Muda nesta fase"; à direita, em cinza, "Herdado de <fase anterior>";
  - a primeira fase não herda nada e mostra "Define a base";
  - os tipos são Conteúdo, Só simulados e Folga.
- **Dividir o plano:**
  - modelos Semestres, Trimestres, Meses, Ciclos de N semanas e Livre, com a prévia da faixa;
  - a reta final continua como fase própria;
  - cada fase nova começa herdando tudo.

## Edição em níveis
Tela: "Semana — editar, aplicar mudança".

- A célula trocada fica com contorno de 2,5 e um lápis até a troca ser aplicada.
- **"Aplicar a troca"** dá três opções, com "Só esta semana" já marcada:
  - Só esta semana;
  - Daqui pra frente;
  - Até o fim da fase "<fase atual>".
- **Cada opção mostra o efeito calculado antes de aplicar.** Se a opção faz uma matéria passar da reta final, o efeito aparece em vermelho, mas a opção continua disponível (avisa, não bloqueia). O efeito da opção marcada aparece num aviso Info.
- Os dias que já passaram não mudam, e tudo pode ser desfeito.
- O modal encosta à direita (`sobreposicao(direita=True)`) para a célula alterada continuar à vista.

## Estudar num dia livre
Regras em [Dia e tarefas](../sistema/dia-e-tarefas.md#estudar-num-dia-livre). (≠) O desenho não tem imagem do item nem da janela.

- **Onde abre:** em Calendário, visão Semana, no menu do nome do dia ("Sáb 26"). Num dia livre, o menu mostra **Dia livre** no lugar de "Dia normal" e ganha **Estudar neste dia…** no fim. O item só aparece de hoje até a data limite, em fase de Conteúdo, num dia sem folga, simulado nem revisão. Ele só fica apagado com os blocos de hoje todos acabados, com "Os blocos de hoje já acabaram.". Com um bloco ainda em andamento ele abre, mesmo que nenhum possa mudar, e a janela diz "Nenhum bloco deste dia pode mudar agora.".
- **A janela:** "Estudar no sábado, 26 de dezembro" ("Estudar na segunda-feira, 28 de dezembro"). Uma linha por bloco, com o nome, o horário e "Escolher assunto". O bloco de hoje que já acabou fica apagado, com "já acabou". O travado mostra as tarefas, sem seletor. O **X** do campo ("Esvaziar Manhã") tira a tarefa do bloco. Embaixo, o efeito e **Cancelar | Aplicar**.
- **A lista:** busca pelo nome e grupos por matéria. A que não termina a tempo vem em vermelho, com a data no texto ("Física · termina 18 nov, depois da reta final", ou "Física · não termina: faltam blocos na grade"). Cada opção leva a data, se houver, e, se o assunto tem mais de uma parte, "parte 2 de 2".
  - Sem busca, aparecem os 10 primeiros de cada matéria, com o aviso "A lista mostra os 10 próximos de cada matéria. Para os outros, busque pelo nome.". O assunto do próprio bloco aparece sempre e não entra nessa conta. A busca procura em todos, pela matéria e pelo nome, sem ligar para acento. Sem resultado: "Nenhum assunto com esse nome".
- **O efeito** muda a cada escolha, com as frases da Grade semanal, que trazem a data. Se nenhuma previsão muda: "Nenhuma matéria muda de data".
- **Aplicar** fica apagado enquanto nada mudou. Sem nada para oferecer: "Todos os assuntos já estão planejados para antes deste dia.".
- **Falhas:** "Não deu para ler o dia. Tente de novo.", com **Tentar de novo** e sem o efeito; e "Não deu para gravar. Tente de novo.". Em nenhuma as escolhas se perdem.
- **"Ficou de ontem" sem resposta:** a janela abre. Só a escolha que mexeria nele mostra "Primeiro responda o que ficou de ontem.", com o botão **Ir para o Hoje**, e apaga o Aplicar. As escolhas continuam na tela, mas ir para o Hoje fecha a janela sem gravá-las.
- **Depois de aplicar:** a janela fecha, o foco volta ao nome do dia e o aviso diz "3 tarefas no sábado 26" ("1 tarefa…", ou "Nenhuma tarefa…" se o dia ficou vazio), com Desfazer. O cartão "Semana reorganizada" repete o efeito. Na coluna, o "Livre" tracejado sai enquanto o dia tiver tarefa.

## Pendências
Telas: "Pendências", "… vazio", "… novo lembrete", "… nova categoria" e "Hoje — notificações abertas". Regras em [Pendências e notificações](../sistema/pendencias-notificacoes.md); o botão e as questões do Hoje, em [Dia e tarefas](../sistema/dia-e-tarefas.md#questões-no-hoje). Diferenças do desenho estão marcadas com (≠).

### A página
- Abre pelo menu lateral.
- **Topo:** pílulas "Semana 2 de 34" (só dentro do plano), "9 pendências" (tudo o que está aberto) e "2 para hoje" (as abertas do primeiro cartão), o botão **+ Lembrete** e o sino.
- **Filtros:** Todas, Questão e as categorias com algo aberto, com a contagem; a escolhida, ou com algo feito hoje, fica com "0" até o dia virar. Passam para a linha de baixo se não couberem. O filtro vale para todos os cartões, também Encerrados. À direita, **Categorias** (≠, no desenho é "Nova categoria"). Filtro sem nada diz "Nada pendente em <filtro>".
- **Cartões** (o vazio não aparece): (≠) **Para hoje**, com o vencido em vermelho (o desenho diz "Vencem hoje"); (≠) **Questões para refazer**, cartão próprio; **Esta semana**; **Com prazo longo**. **Encerrados** é uma linha fechada no fim, com a contagem. (≠) Sem o cartão "Assunto adiado" ([planejado](../sistema/revisao.md#assunto-adiado)) e sem a frase no rodapé (vai para o "?").
- **Linha:** (≠) círculo de concluir à esquerda, texto, detalhes embaixo, pílula da matéria à direita e menu com Editar e Apagar. A questão tem também **Errei de novo**.
- **Detalhes,** nesta ordem: a categoria ou "Questão"; o link ou referência; o prazo ("vence hoje", "até sex 8", "venceu sáb 9", com o ano quando for outro); a repetição ou, sem ela, "aberta há 3 dias", contados da criação. O ícone da categoria abre a linha; no que venceu, entra o triângulo de aviso, para não depender só da cor. Exemplos: "Questão · PDF, página 4 · aberta há 3 dias", "Isolada · até sex 8 · toda sexta", "Aula · venceu sáb 9 · aberta há 9 dias".
- **Avisos,** também no [bloco do Hoje](../sistema/revisao.md#a-questão-errada): concluir diz "Feita: Questão 12"; Errei de novo, "Volta na semana seguinte: Questão 12". Os dois com Desfazer.
- **Foco:** se a linha some, vai para a seguinte ou, sem ela, para a anterior; sem nenhuma, para o título. Se fica riscada, continua nela.
- **Vazia:** "Nada pendente" com **+ Lembrete**. (≠) Sem plano: o mesmo quadro, com o botão que leva a montar o plano.

### A janela Novo lembrete
- No alto, **Lembrete** ou **Refazer questão** (≠, o desenho tem um tipo só). Ao editar, o tipo aparece e não se troca. Campos em duas colunas; em 1280×720, se não couber, rola por dentro com os botões à vista.
- **Refazer questão:** "Qual questão?", "Matéria", "Link ou referência (opcional)", a linha da volta e **Cancelar | Salvar questão**.
- **Lembrete:** "O que precisa fazer?", "Categoria" e "Matéria (opcional)", "Prazo" e "Repetir", "Repetir até (opcional)" e "Link ou referência (opcional)", **Cancelar | Salvar lembrete**. (≠) Sem anexo nem hora.
- **Repetir:** Não repete, Todo dia, Toda <dia da semana do prazo>, Todo dia <número> do mês. Sem repetição, no lugar de "Repetir até" aparece a chave **Depois do prazo, não vale mais**, desligada.
- **A volta**, só ao criar: "Volta na Revisão: sex 15 jan, Noite.". Sem bloco de Revisão à frente: "Fica em Pendências: não há bloco de Revisão daqui até o fim do plano."
- **Começa com** o Prazo de hoje, a primeira categoria e Não repete. Pelo Hoje, com a matéria da tarefa.
- Salvar avisa "Lembrete salvo" ou "Questão anotada", com Desfazer. Se o lembrete mudou com a janela aberta: "Este lembrete mudou. Confira de novo.".
- **Categorias:** a lista, um lápis para mudar nome e ícone, e **Nova categoria**, com o nome (contador de 24) e um dos oito ícones. Sem apagar.

### Painel do sino
- Em qualquer tela. Os itens para hoje com o círculo, a linha "3 questões para refazer", que leva à página, e os botões **+ Lembrete** e **Pendências**. Lista longa rola por dentro. Sem nada, "Nada para hoje"; antes de haver plano, só isso, sem botões. (≠) Sem abas nem "marcar como lida".
- O que se conclui ali fica riscado até o painel fechar, sem aviso: o círculo desmarca. O que já estava feito antes de abrir não aparece.
- Esc fecha e devolve o foco ao sino, também ao fechar a janela aberta pelo painel.

## Revisão no Hoje
Regras em [Revisão](../sistema/revisao.md#sugestões-de-revisão).

- Cada sugestão é uma **linha igual à da questão**, sem janela de confirmar. As imagens do Hoje mostram isso desde 2027-01-01. **Não valem mais** as telas "Hoje — confirmar revisão" e "Hoje — revisão marcada": são de quando a sugestão era uma pílula com a janela "Marcar esta revisão?".
- **Título "Para revisar",** embaixo das tarefas do bloco. Cada linha: círculo (revisei), nome, detalhe, **Rever de novo** e **✕** (Não precisa). No bloco de Revisão a linha leva também a pílula da matéria, depois das questões.
- **Detalhe:** "vista há 7 dias", "vista ontem"; no que voltou, "rever de novo · vista há 14 dias".
- Nome que não cabe é cortado com "…", e o inteiro aparece ao parar o mouse; os botões ficam dentro do bloco.
- **Respondidas:** "1 respondida hoje", "3 respondidas hoje", fechada. Aberta, cada linha riscada com "revisada", "vai rever" ou "dispensada"; desmarcar devolve. No bloco que tem também questões, o leitor de tela distingue: "3 respondidas hoje, questões" e "2 respondidas hoje, revisões".
- **Avisos,** com Desfazer: "Revisada: X", "Volta na semana seguinte: X", "Revisão dispensada: X".
- **Erro:** "Esta revisão mudou depois".
- **Foco:** como na questão. Depois de responder, vai para a próxima linha; sem ela, para "N respondidas hoje".
- Sem sugestão nem resposta, não há título. Nenhuma explicação solta na tela: ela fica no "?" do Hoje e na palavra marcada **Revisão**.

## Simulados
Regras em [Simulados](../sistema/simulados-e-provas.md). Telas: "Simulados", "… vazio", "… Treinamento ENEM", "… ENCCEJA · Fatec · UERJ", "… registrar simulado", "… Treinamento ENEM, registrar lista" e "… nova categoria". Elas são a origem; diferenças marcadas com (≠).

### A página
- Abre pelo menu lateral.
- **Topo:** (≠) só a pílula "Semana 2 de 34", o botão **Registrar simulado** e o sino. Sem "4 simulados em 2027" nem "33 semanas até a reta final"; e (≠) nas listas o botão é o mesmo, não "Registrar lista".
- **Categorias:** uma pílula por categoria, **+ Nova categoria** e, à direita, (≠) o **✎** de editar a aberta, no lugar de "Nível da categoria".
- **Tabela com áreas:** Prova, Data, uma coluna por área e Total, com "—" no que não foi feito. (≠) A mais recente em cima, sem coluna Tempo e sem o texto no rodapé (vai para o "?"). Com muitas áreas, rola para o lado dentro do cartão, com a coluna Prova parada. Nome que não cabe é cortado com "…".
- **Linha aberta** (≠): clique, Enter ou Espaço abrem a linha, com cada registro: data, áreas, tempo e o menu **Editar** e **Apagar**.
- **Tabela sem áreas:** (≠) Prova, Data, Acertos, Acerto, Tempo e, só com meta, **Resultado** (o desenho diz "Diagnóstico"), com ícone e texto. Os limites não mudam em Configuração.
- **Gráfico** "Acertos por área" ("Acertos" sem áreas), embaixo da tabela: (≠) em porcentagem, de 0 a 100%, e não em acertos de 0 a 45, sem frase embaixo. O nome e o último valor ficam no fim de cada linha, sem se sobrepor. Parar o mouse ou o teclado num ponto diz "ENEM 2011 Regular · Matemática: 20 de 25 (80%)".
- (≠) Sem os cartões **Cronômetro** e **Tempo por lista**: [parte 2](../sistema/simulados-e-provas.md#parte-2-planejada).
- **Vazios:** sem registro na categoria, "Nenhum simulado registrado" com **Registrar simulado**; (≠) sem categoria nenhuma, **Usar as do ENEM** e **Nova categoria**, sem o botão de registrar; sem plano, o quadro leva a montar o plano.

### A janela Registrar simulado
- Campos: Categoria (a da página) e Prova; Data (hoje) e Tempo (opcional); **Acertos**, um campo por área com "de 45" e o total ("82 de 115"); **Cancelar | Registrar**.
- (≠) Sem "do cronômetro" no Tempo e sem **Erros por assunto**. A lista usa esta mesma janela, sem o diagnóstico.
- (≠) A data é só o campo digitado, sem calendário.
- Campo ruim diz o motivo embaixo e não grava: "Use só números inteiros.", "No máximo 45.", "Use 5h12, 5:12 ou 45 min.".
- A sugestão de nome, "Já tem Linguagens e Humanas." e o aviso da 2ª vez estão nas [regras](../sistema/simulados-e-provas.md#as-linhas-da-tabela).
- **Editar** abre a mesma janela preenchida, com a categoria parada. Os avisos estão no [Histórico](../sistema/operacoes-desfazer-ia.md#simulados).
- Abrir uma janela fecha o aviso com Desfazer, e o aviso espera enquanto ela está aberta.

### A janela da categoria
- Nome, a escolha **Com áreas** ou **Prova inteira**; em cada área, nome, cor, questões e o botão de tirar (**+ Área** some com 10); na prova inteira, questões e meta de tempo.
- (≠) Sem nível de dificuldade, "Como pontua" e "Dias de prova"; "Partes da prova" virou áreas, e a meta de tempo só existe sem áreas.
- A área com resultado não tem o botão de tirar ("Já tem resultado, mesmo que apagado."), e com registro a escolha do formato fica desligada ("Já tem registro, mesmo que apagado.").
- Ao editar, **Apagar** fica dentro da janela.

### No Hoje
- (≠) O desenho não mostra: o bloco de Simulado diz "Simulado", com **Registrar simulado**; no dia de simulado e na reta final, o botão fica ao lado da frase do dia ([regras](../sistema/dia-e-tarefas.md#simulado-no-hoje)).

## Configuração
Telas: "Configuração — perfil e plano", "… blocos, grade, matérias", "… nova matéria" (modal), "… filas e histórico" e "… revisão".

- **Seções, nesta ordem:** Perfil, Plano, Blocos e dias, Grade semanal, Matérias e cores, Cursos e filas, Revisão, Histórico e Temas ("em breve").
- **Perfil:**
  - nome e aniversário;
  - o nome alimenta as saudações, e o aniversário abre uma mensagem no Hoje.
- **Plano:**
  - nome, início, **data limite** e (≠) **reta final** (ver [Plano, blocos e dias](#plano-blocos-e-dias-decisões-de-2026-12-25));
  - mudar uma data recalcula a previsão de todas as matérias;
  - "Duplicar plano" copia fases, grade, metas e filas, e só as datas mudam;
  - os planos arquivados ficam listados, com "Duplicar" e "Abrir";
  - (≠) "Duplicar plano", "Salvar como modelo", "Arquivar plano" e os arquivados não aparecem até existirem;
  - fases e metas ficam em Planejamento, não aqui.
- **Blocos e dias:** os blocos com nome, início e fim, os dias ativos (de Seg a Dom) e (≠) o tempo livre em horas por semana. (≠) **Sem "Dias livres por semana"**, que está no desenho: ele repete os dias de estudo.
- **Grade:**
  - a célula Treino é uma **atividade fixa**: não vem da fila e volta toda semana no mesmo bloco;
  - o botão "+ Atividade fixa" fica no card. Ver [Perfil, grade e matérias](#perfil-grade-e-matérias).
- **Revisão** ([regras](../sistema/revisao.md#intervalos)):
  - cartão **Intervalos das revisões**: um campo por revisão (Rev 1, Rev 2…), em dias, de 1 a 365, em ordem crescente, até 6. De fábrica, 7 e 30. (≠) As telas do assistente ("Mais detalhes, revisão") ainda mostram 1, 7, 15 e 30;
  - **+** acrescenta um campo e cada um tem o botão de tirar; com seis o + some, e sem nenhum fica só ele;
  - **Salvar** e "Mudanças não salvas", como em Blocos e dias;
  - erros no campo: "De 1 a 365 dias." e "Cada revisão vem depois da anterior.". No Desfazer recusado: "Os intervalos mudaram depois";
  - o cartão "Ordem das sugestões" saiu do desenho até a parte 2 dos Simulados, que traz a outra fonte; a explicação fica no "?".
- **Nova matéria** (pedido do dono, 2026-12-12):
  - nome livre, com até 24 caracteres e contador, cortado com "…" nas telas estreitas;
  - **ícone**: 48 ícones genéricos em 8 campos do conhecimento (Exatas, Natureza, Humanas, Linguagens, Tecnologia, Artes, Saúde, Negócios e direito), com busca. O app não é só para o ENEM: serve também a um curso online ou a um semestre de faculdade;
  - **cor**: as 7 cores de matéria do assistente e os 12 pastéis predefinidos (tokens `paleta/…`). (≠) **Sem o círculo de cores nem hex**, que estão no desenho: vão com os Temas (2026-12-24);
  - a prévia mostra a pílula com o nome, o ícone e a cor escolhidos;
  - curso ou fila: (≠) a matéria nasce com a fila vazia e sem bloco; o cronograma é importado depois, em Cursos e filas (2026-12-24).

### Perfil, grade e matérias
Telas: "Configuração — perfil e plano", "… blocos, grade, matérias", "… grade, escolher célula", "… nova matéria" e "… nova atividade fixa". Textos e regras na [spec](../specs/2026-12-24-configuracao-rotina-design.md). Diferenças do desenho estão marcadas com (≠).

- Nas **Seções** abrem **Perfil**, **Plano**, **Blocos e dias**, **Grade semanal** e **Matérias e cores**, além de Cursos e filas, Revisão e Histórico; IA e Temas continuam com "Em breve".
- (≠) Ao lado das Seções, **um grupo de cartões por vez**: Perfil em cima e Plano embaixo; Blocos e dias em cima, depois Grade semanal e Matérias e cores; ou Cursos e filas ao lado do Histórico (o grupo que abre). Clicar numa seção mostra o grupo e leva o foco ao cartão.
- **Perfil:** grava ao sair do campo, com Enter ou ao fechar a janela, sem botão Salvar, com o aviso "Perfil salvo" e Desfazer. Valor inválido não grava, e o erro aparece embaixo do campo.
- **Matérias e cores:** uma pílula por matéria (clicar edita) e "+ Matéria". A que não está em nenhuma célula diz "sem bloco na grade". O assistente inicial usa a mesma janela. **Apagar matéria** fica na janela de editar e confirma ali mesmo, dizendo o que sai e o que fica.
- **Grade semanal:** blocos nas linhas, segunda a domingo nas colunas, sem as trocas com fim, o que o "?" da tela explica ([Edição em níveis](../sistema/edicao-em-niveis.md#configuração--grade-semanal)).
- (≠) **Quando termina**, embaixo da tabela (não está no desenho): até quando o plano recebe assunto, quando termina no ritmo atual e uma data por matéria. Se passa, vermelho com ícone e texto, dizendo quem passa ([Motor](../sistema/motor.md#quando-termina)).
- (≠) **Confirmação no menu:** clicar na célula abre o menu do Calendário; escolher um item não grava, e o mesmo menu mostra a troca, a data em que passa a valer, o efeito e **Cancelar | Trocar**.
- (≠) **Nova atividade fixa:** nome, dias (só os de estudo) e bloco, com o efeito antes de criar. **Sem duração e sem "Vale em"**: a atividade ocupa o bloco inteiro.
- No menu da célula da Semana, "+" e "+ atividade fixa" abrem a Configuração com a janela correspondente.

### Plano, blocos e dias (decisões de 2026-12-25)
Telas: "Configuração — perfil e plano" e "… blocos, grade, matérias". Textos na [spec](../specs/2026-12-25-configuracao-plano-e-blocos-design.md). Regras em [Plano, fases e eventos](../sistema/plano-fases-eventos.md#mudar-o-nome-as-datas-e-a-reta-final) e [Motor](../sistema/motor.md#rotina-blocos-dias-e-tempo-livre). Diferenças do desenho estão marcadas com (≠).

- **Cartão Plano:** Nome do plano, Início, Data limite e (≠) **Reta final** (Sem, ou o dia em que começa; o desenho a deixa só em Planejamento). O nome grava como no Perfil. (≠) Uma data não grava ao ser escolhida: o cartão mostra o efeito embaixo, com o vermelho da Grade semanal para quem passa, e **Cancelar | Mudar datas**. Data de outro ano leva o ano.
  - (≠) Os campos de data são os do assistente (digitados, sem calendário). Clicar no dia, no mês ou no ano seleciona só aquela parte, e as outras não mudam. A **Reta final** fica na linha de baixo, com uma chave de liga e desliga. Desligada, o plano fica sem reta final e o campo, cinza, não se edita; ligada de novo, volta a data de antes, ou o campo pede uma. No dia da data limite ela só se lê, com "Só muda até a véspera da data limite". Sem os três botões de plano (Duplicar, Modelo, Arquivar) até existirem.
- **Cartão Blocos e dias:** os campos do passo "Dia" do assistente, menos o Dividir e a escolha de como usar o período: uma linha por bloco (nome, início e fim, lixeira), **+ Bloco**, os dias de estudo e o tempo livre.
  - (≠) As mudanças ficam no cartão até salvar, com "Mudanças não salvas" sempre à vista, em amarelo e com ícone, mesmo com os botões abaixo da borda; embaixo, "Vale a partir de: Hoje | Amanhã", o efeito e **Cancelar | Salvar**. Sair da seção descarta. Se os blocos gravados mudarem por outro caminho (a IA, o Desfazer do menu), o cartão mostra os gravados e diz "Os blocos mudaram. Confira de novo.".
  - Mudando só nomes, o efeito diz "Só o nome muda."; com tempo livre novo, de quando ele vale ("O tempo livre novo vale de seg 28 dez.").
  - Depois de criar um bloco, o aviso leva ao próximo passo: "Bloco Tarde 2 criado, ainda sem matéria. Escolha na Grade semanal.".
- Depois de gravar, nos dois cartões, o aviso traz **Desfazer**.
- **"Ficou de ontem":** em "Num dia que eu escolher", os blocos são os do dia escolhido.

### Filas e histórico (decisões de 2026-12-24)
Tela: "Configuração — filas e histórico". Regras na [spec](../specs/2026-12-24-configuracao-filas-design.md). Diferenças do desenho estão marcadas com (≠).

- O item **Configuração** do menu abre a tela, com as pílulas do topo (plano, início, reta final, data limite). Sem plano, o mesmo convite do Hoje vazio.
- Os dois cartões ficam lado a lado, cada um rolando por dentro, também em 1280 × 720. Clicar em Histórico leva o foco ao cartão dele.
- (≠) O título "Cursos e filas · Química" é um **botão com seta** que abre a lista de matérias. Abre na matéria da tarefa atual do Hoje; sem ela, na primeira. Matéria sem assunto: "Química ainda não tem assuntos."
- **Linha da fila:** posição, nome, tipo e, à direita, "concluído 5 jan", "marcado para sáb 26" (quando todas as partes que faltam estão presas a um dia; mostra o da primeira), "atual · 1 bloco" ou "próximo · 1 bloco" (em amarelo), "1 de 3 blocos feitos" ou "2 blocos"; a data que não é deste ano leva o ano. (≠) No lugar do curso ("Ferretto") vai o **tipo** (Aula, Questões…), porque curso não existe nos dados.
  - Concluídos primeiro, pela data em que terminaram e sem alça; depois os abertos, na ordem da fila. O número é o da linha. A tela abre com a linha amarela à vista.
  - Há uma linha amarela só: "atual" é a mesma tarefa com o selo ATUAL no Hoje; sem tarefa atual nesta matéria, "próximo" é o primeiro aberto que ainda tem parte sem dia marcado. (≠) O desenho diz "agora".
  - Só assunto sem parte feita tem alça. Arrastar muda a ordem (perto da borda, a lista rola); pelo teclado, a alça abre um menu: uma acima, uma abaixo, para o começo, para o fim. "No começo" é antes de todos os abertos.
  - Reordenar grava na hora, com o aviso "Fila de Química reordenada" e Desfazer. Clicar na linha abre **Editar assunto**.
- **Histórico:** uma linha por mudança, da mais nova para a mais velha: o que foi, quem fez (você ou IA via MCP) e quando. 50 por vez, com "Mostrar mais".
  - (≠) A linha **não diz o efeito** que a mudança teve: ele não é guardado.
  - O Desfazer da linha que não pode fica apagado e diz por quê (ver [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md#desfazer-uma-linha-do-histórico)).

## Aniversário
Tela: "Hoje — aniversário".

- A mensagem aparece **uma vez**, na primeira abertura do Bosco no dia do aniversário cadastrado no Perfil, sobre o Hoje.
- Usa o mesmo molde da celebração de dia completo, mas em lilás (`ligado`), para não confundir com o dia dourado. Tem o ícone `cake` e só o botão Fechar.

## Programar assuntos e montar a grade (2026-12-12)
Telas: "Configuração — novo assunto", "… importar cronograma" e "… grade, escolher célula".

- **Novo assunto** (na fila de uma matéria):
  - campos: nome, **matéria** (seletor), tipo (Aula, Questões, Leitura, Projeto), quantos blocos ocupa e onde entra na fila ("no fim", o padrão, "no começo" ou "depois de…", com busca);
  - (≠) **sem material, link, anexo nem prazo**, que estão no desenho mas só aparecem quando existirem de verdade (2026-12-24);
  - a mesma janela é **Editar assunto**, com **Apagar assunto**, que mostra o efeito e pede confirmação ali mesmo. Assunto com parte feita não troca de matéria nem de lugar, não fica com menos blocos que a última parte feita e não é apagado ("Já tem parte feita. Para encerrar, diminua os blocos."). Concluído: só nome, tipo e mais blocos;
  - a matéria vem preenchida com a da fila de onde a janela abriu e pode ser trocada no seletor (pílula com `caret-down`). Pedido do dono em 2026-12-14;
  - o efeito na previsão da matéria aparece antes de salvar ("Química termina 1 semana depois").
- **Importar cronograma:**
  - entrada por lista colada ou por arquivo (planilha, texto ou PDF). (≠) Por enquanto só a lista colada: a aba **Arquivo não aparece** (2026-12-24);
  - cada linha vira um assunto, e a contagem do começo ("Semana 1 —", "1.", "01)", "1 -") é tirada do nome; o número que faz parte do nome fica ("3 leis de Newton"). Só sai número de 1 a 3 algarismos seguido de separador (`.`, `)`, `-`, `–`, `—` ou `:`) e de espaço (depois do `)`, o espaço é dispensável), com ou sem "Semana" antes: "1914 - Primeira Guerra", "1.1 Razões" e a linha que é só "1." ficam como estão. Vale também para a lista colada do assistente e do Hoje;
  - a prévia numerada mostra quantos assuntos foram encontrados;
  - dá para escolher os blocos por assunto e onde os assuntos entram na fila;
  - o efeito na previsão aparece antes de confirmar, e a importação pode ser desfeita pelo Histórico.
- **Célula da grade:**
  - um clique abre um menu logo abaixo da célula, que fica com um anel em volta;
  - no menu: as matérias como pílulas (a atual tem o anel), "+" para criar uma matéria, atividade fixa, revisão, simulado e livre;
  - a escolha vale para toda semana (depois de [confirmar no próprio menu](#perfil-grade-e-matérias)). Para mudar uma semana só, a pessoa usa a tela Semana, com a edição em níveis.

## Plano genérico (2026-12-12)
Spec: plano genérico. Telas: "Configuração — novo evento", "Simulados — ENCCEJA · Fatec · UERJ" e "Hoje — semana de evento". Também mudaram: Configuração — perfil e plano, Planejamento — fases, Mês e ano e Simulados — nova categoria.

- **Eventos:**
  - uma data com nome, que vale para o plano todo ou para uma matéria;
  - a data limite é o evento obrigatório que fecha o plano;
  - no Plano, cada linha mostra o escopo, a data e a previsão ("Matemática termina 11 ago, 11 dias antes");
  - os eventos aparecem na faixa de fases, com ícone e nome, e no calendário do Mês e ano;
  - um evento de matéria aparece no Hoje **só na semana do evento**, como aviso Info no topo dos blocos.
- **Reta final:** continua sendo uma fase do tipo "Só simulados", e (≠) tem um campo no cartão Plano para a [data dela](#plano-blocos-e-dias-decisões-de-2026-12-25).
- **"Salvar como modelo"** fica ao lado de "Duplicar plano". Por enquanto, o único modelo pronto é o ENEM.
- **Simulados:** as categorias são da pessoa; o que vale está em [Simulados](#simulados).
- **A faixa de fases** marca "hoje" com um traço sem rótulo, explicado na legenda junto com "evento". O rótulo batia no evento da mesma semana.

## Assistente de configuração inicial (aprovado pela cliente em 2026-12-14)
Spec: [assistente](../specs/2026-12-13-assistente-configuracao-design.md). Regras em [Assistente inicial](../sistema/assistente-inicial.md). Telas: "Assistente — 1 Perfil", "— 2 Datas" (e "plano curto", "reta final personalizada"), "— 3 Matérias" (e "do zero"), "— 4 Dia", "— 5 Assuntos", "— Resumo", "— Mais detalhes" (e "eventos"), "Hoje — primeiro dia" e "Hoje — vazio, configuração pela metade".

- Tela cheia, sem o menu: perguntas à esquerda (860), prévia do plano à direita (580). Indicador "N de 5" e Sair no topo.
- A prévia cresce a cada passo (saudação → faixa do plano → matérias → semana → assuntos). A parte do passo atual fica num card com contorno; o resto, esmaecido. No Resumo, tudo aparece sem destaque. Nada na prévia é clicável.
- Pular por enquanto nas telas 1, 4 e 5. Continuar em verde, Voltar à esquerda.
- Matérias do modelo vêm marcadas (Caixa de marcar) com ícone e cor sugeridos; o lápis troca. Do zero, a pessoa escreve o nome.
- Assuntos: por matéria, Importar cronograma, Digitar ou Depois (padrão). O cartão "Planejar com a sua IA" (`sparkle`) aparece sempre; com 6 meses ou mais, em destaque e recomendando.
- Plano com menos de 4 semanas: aviso em vermelho, sem bloquear.
- Primeiro Hoje: a matéria que ficou para depois aparece como "sem assuntos ainda", com "Adicionar assuntos"; sem pendência nem notificação.
- Saiu no meio: o Hoje vazio vira "Seu plano está quase pronto", com "Continuar configuração".

### Mudanças de 2026-12-14 (pedidas pelo dono, aprovadas)
- **"Marcos" virou "Eventos"** em todas as telas e regras.
- **Reta final no passo 2:** uma chave de liga e desliga, e ao lado Padrão · Personalizada, cinza com ela desligada. Ligar de novo traz a escolha de antes. Padrão começa 9 semanas antes da data limite e acompanha a data. Personalizada pede a data de início ou quantas semanas antes; o 2º semestre encolhe para caber. Desligada: o plano todo é de conteúdo, e a reta final pode ser criada depois no cartão Plano da Configuração. Plano do zero e plano curto vêm com ela desligada.
- **Tempo livre planejado no passo 4** (e em Configuração → Blocos e dias): quanto (horas) e por qual período (semana, mês ou fase). (≠) Por enquanto, só por semana. Regra no [motor](../sistema/motor.md#tempo-livre-planejado).
- **Dividir, no passo 4** (≠, fora do desenho): botão redondo ao lado da lixeira de cada bloco, com o menu "Em 2 blocos" e "Em 3 blocos". Abaixo dos dias de estudo, quando muda a grade, a escolha "Quando um período tem mais de um bloco": Matérias diferentes ou Uma matéria só.
- **Aviso de que não cabe** (≠, fora do desenho): caixa vermelha embaixo da semana, na prévia dos passos 4 e 5, e no topo do Resumo, com Ajustar. Regra em [Assistente inicial](../sistema/assistente-inicial.md#regras).
- **Resumo:** além de Começar, tem **Configurar mais detalhes** (secundário).
- **Mais detalhes** (opcional): lista com Eventos, Fases, Metas, Atividades fixas, Simulados, Lembretes, Revisão e Conectar a IA. Cada linha abre a seção, que usa as mesmas janelas da Configuração; uma seção já feita mostra o resumo ("3 eventos") e Editar. Concluir leva ao Hoje a qualquer momento. Na seção Eventos, a faixa da prévia mostra os eventos só com ícone, porque os nomes estão na lista.
- **Fim do dia com tarefa aberta** (tela "Hoje — ficou de ontem"): na abertura seguinte, a janela "Ficou de ontem" (ícone `person-simple-run`) pergunta: No próximo tempo livre · Num dia que eu escolher · A fila anda, com o efeito de cada opção e um aviso Info para a opção marcada. A caixa "Não perguntar de novo" vem desmarcada. Regra em [Dia e tarefas](../sistema/dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta).

## Telas que faltavam (2026-12-14)
Pedido do dono: fechar todas as telas do computador.

- **Mais detalhes, uma tela por seção:** Fases, Metas, Atividades fixas, Simulados, Lembretes e Revisão, além de Eventos. Todas usam o molde do assistente: topo "Mais detalhes · <seção>", Voltar, Pular por enquanto e Salvar. A prévia destaca a parte que a seção muda: a faixa do plano em Fases e Eventos, a semana em Atividades fixas (a atividade fica escura, como a pílula Treino). Nas outras seções, nada fica em destaque.
  - Metas começa vazia, com os 4 tipos e um exemplo de cada; Criar abre a janela Nova meta já com o tipo.
  - Lembretes traz as categorias do modelo ENEM (Aula, Anki, Isolada) já ligadas; quem não usar desliga (planejado: hoje categoria não se desliga nem se apaga).
  - Simulados (planejado) traz as três categorias do modelo ENEM, com Editar.
- **Ficou de ontem:**
  - "dia escolhido": abaixo da opção aparecem o dia (campo de data) e o bloco. Se o bloco estourar, aparece um aviso vermelho, mas a escolha continua possível (avisa, não bloqueia);
  - "várias tarefas": cada tarefa tem o próprio destino (Tempo livre · Escolher dia · Fila anda), e "Para todas" aplica um destino a todas de uma vez. O aviso mostra o efeito somado.
- **Registrar simulado e registrar lista:** uma janela só, descrita em [Simulados](#a-janela-registrar-simulado).
- **Dias que passaram:** na página Calendário, a coluna fica cinza, com o texto legível e os ícones apagados. No calendário do Mês, o número perde o círculo e o negrito; o dourado continua dourado.
- **Lembrar o último mês:** caixinha no pé do calendário do botão Mês, desligada de fábrica. Ligada, ele reabre no último mês visto; desligada, no mês de hoje. Desmarcar já volta ao mês de hoje. Fica guardada neste computador, fora do Desfazer, como o menu recolhido.
- **Calendário do Mês (e o do "Ficou de ontem"):** o dia sob o mouse fica em `ligado`, para mostrar qual será escolhido; o dia que não se escolhe não muda.
- **Semana — dois dias trocados:** depois de arrastar um dia sobre outro, a janela "Aplicar a troca" pergunta o alcance ([edição em níveis](../sistema/edicao-em-niveis.md)); aplicada, um toast traz Desfazer. O dia se pega por qualquer parte (nome, cartão ou espaço vazio); os seis pontinhos são a dica e o caminho pelo teclado. Hoje e os dias que passaram não se arrastam.
- **Nova atividade fixa:** nome, dias e bloco, com o efeito na matéria que perde o tempo. (≠) Sem duração nem "Vale em", que estão no desenho (2026-12-24).
- **Nova categoria de lembrete:** nome e ícone; a categoria vira um filtro em [Pendências](#pendências).
- **Gerar relatório:** período, o que entra (caixas), a prévia do texto, e os botões Copiar texto e Baixar arquivo. Nada sai do Bosco sem a pessoa copiar ou baixar.

## Assistente de conectar a IA (2026-12-14)
Spec: [assistente de IA](../specs/2026-12-14-assistente-ia-design.md). Telas: "Assistente IA — 1 App ou terminal", "— 2 Qual IA" (e "Claude"), "— 3 Instalar" (esperando, achei, terminal), "— 4 Entrar", "— 5 Conectar" (antes, conectado, erro), "— 6 Pronto" e "Configuração — IA".

- Mesmo molde do assistente inicial, com "N de 6". À direita, o painel **Sua IA no Bosco**: Modo, IA, Instalada, Conta e Ligada ao Bosco. O item feito ganha contorno, valor e check; o que falta fica tracejado e esmaecido, com "a fazer". No passo 6, o painel lista o que a IA pode fazer.
- Opções de rádio para App ou Terminal e Gemini ou Claude, cada uma com a vantagem ou o custo embaixo. Escolher Claude mostra o aviso azul do plano Pro, sem bloquear.
- Instalar: sistema detectado com troca (Windows, Mac, Linux), passos numerados, e uma caixa tracejada "Esperando a instalação…" com **Já instalei**. Ao achar, a caixa vira o aviso azul "Achei o …". No terminal, a linha de instalação fica num quadro com **Copiar**.
- Conectar: um botão; conectado vira aviso azul; erro vira aviso vermelho que diz o que fazer, com **Tentar de novo** e **Fazer manualmente**.
- Pronto: três pedidos de exemplo (o primeiro em destaque), **Abrir minha IA** e a nota do Histórico ("IA via MCP").
- **Configuração → IA** (entre Histórico e Temas): estado da ligação, Testar, Desconectar (vermelho) e Conectar outra IA.
- **Qual IA:** nota embaixo das opções: o Bosco funciona com qualquer IA local que aceite conectores; o assistente ensina duas.
- **Presets** (tela Pronto e Configuração → IA): cartão lilás com selo, nome, chip "preset", descrição e **Usar preset**. Fica acima dos pedidos de exemplo. Primeiro preset: [ENEM Medicina](../presets/enem-medicina.md).
- **Primeiro dia:** o sino fica quieto, sem número nem anel (nada aconteceu ainda). Parâmetro `notif` em `hoje_base`.

## Cronômetro em tela cheia (2026-12-14)
Tela: "Simulados — cronômetro em tela cheia". Pedido da cliente. **Planejado** (parte 2 dos Simulados).

- Botão de tela cheia (`corners-out`) no card Cronômetro, ao lado de pausar e parar.
- Tela sem menu: "Cronometrando", o nome da prova, o tempo em 160 px (o mesmo desenho do relógio do Hoje: branco, contorno navy de 6 e sombra lilás), a barra da meta, a linha da meta e os controles. "Sair da tela cheia" (`corners-in`) e "Esc" no canto.
- O tempo de 160 px é a única exceção da escala de texto.

Related: [Design](INDEX.md) · [Handoff](HANDOFF.md) · [Assistente inicial](../sistema/assistente-inicial.md)
