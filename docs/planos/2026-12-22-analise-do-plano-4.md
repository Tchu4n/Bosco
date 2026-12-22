---
title: "Análise crítica do Plano 4"
date: 2026-12-22
tags: [plano, analise, semana]
---

# Análise crítica do Plano 4 (fatia 3, a semana)

Data de referência: 2026-12-22. Fontes lidas: o plano, `docs/sistema/` (edição em níveis, motor, dia e tarefas, modelo de dados, plano/fases/eventos, operações, glossário), as decisões de 2026-12-14, 12-20 e 12-21, o ADR-003, o handoff, o mapa das telas, as 5 telas "Semana*", e o código de `motor.rs`, `ontem.rs`, `mes.rs`, `operacoes.rs`, `banco.rs`, `modelo.rs`, `modelos.rs`, `bosco-mcp/src/main.rs`, `Casca.tsx`, `tauri.conf.json`, `capabilities/default.json` e `app/tests/visual.spec.ts`.

Marcas: **[fato]** está escrito num documento ou no código; **[inferência]** é dedução minha a partir disso; **[suposição]** não foi verificada.

---

## 1. Veredito

**Sim, com correções.** O modelo (lista de mudanças em ordem de gravação, dia especial por cima, efeito calculado pela mesma função que grava) é bom e as contas dos testes conferem com a fixture. Mas há **um defeito bloqueante**: com a regra "os assuntos vão junto" (ordem de origem), o código atual que descobre "para qual bloco a feita foi planejada" deixa de bater com o encaixe. Na prática, no dia trocado, marcar a Matemática como feita faz aparecer uma tarefa nova no mesmo bloco, o dia nunca fica dourado e o "Ficou de ontem" pergunta por uma tarefa que nunca foi mostrada. O plano não tem teste para isso. Os outros riscos altos: a ordem do curso fica embaralhada para sempre numa troca "daqui pra frente" (pergunta ao dono), a troca numa semana em que um dos dois dias já é reta final não tem regra, as pílulas da Semana erram ("Semana 37 de 34") ao navegar para o futuro, e o `mask` proposto para os testes visuais não funciona neste projeto (o Plano 3 já descobriu isso).

---

## 2. Modelo reconstruído

### 2.1 Dados novos (migração 5)

- `Plano.mudancas: Vec<MudancaNaGrade>`, **em ordem de gravação**. Dois tipos:
  - `Celula { desde, ate: Option, bloco, conteudo }`: nos dias com o mesmo dia da semana de `desde`, entre `desde` e `ate` (sem `ate`, para sempre, inclusive na projeção depois do plano), o bloco `bloco` recebe `conteudo`.
  - `Troca { desde, ate: Option, a, b }` (dias da semana): numa semana em que os dois dias estão entre `desde` e `ate`, os dois dias trocam **inteiros** (células, o fato de ser dia de estudo e, pela regra D4, a posição na ordem de encaixe).
- `Plano.dias_especiais: Vec<DiaEspecial { dia, tipo: Simulado | Folga }>`, em ordem de dia. `Normal` não é guardado.
- Duas tabelas novas (`mudanca_na_grade`, `dia_especial`), regravadas por inteiro a cada lote, como as outras **[fato: `tabelas::gravar` regrava tudo; ADR-003]**.

### 2.2 A grade de um dia `d` (função única `grade_do_dia`)

1. Pega a semana de `d` (segunda a domingo).
2. Para cada dia `x` da semana: a grade da fase de `x` se a fase é de Conteúdo; vazia se é Só simulados, Folga ou sem fase; depois da última fase, a grade da última fase de Conteúdo **[fato: `grades_do_plano`]**. Cada dia guarda também a sua "origem" (o próprio dia da semana) e se é dia de estudo (`dias_ativos`).
3. Aplica as `mudancas` que cobrem a semana, **na ordem de gravação**. A célula muda um bloco (bloco inexistente é ignorado; célula ausente passa a existir). A troca permuta os dois registros de dia.
4. Se `d` é dia especial, a grade de `d` fica vazia.
5. **LACUNA (achado A3):** o que a troca faz numa semana em que um dos dois dias está em fase Só simulados ou Folga.

### 2.3 Encaixe da semana

- As células de matéria da semana entram numa lista; o tempo livre tira as últimas da lista até somar os minutos da semana, já descontados os minutos de matéria dos dias de Folga (D3).
- **Ordem da lista:** hoje é (dia, bloco) **[fato: `celulas_da_semana` faz `sort_unstable`]**. O plano muda para (dia de origem, bloco), o que faz "os assuntos irem junto com o dia".
- **LACUNA (achado A2):** se essa ordem de origem vale só na semana das duas datas mostradas ou em toda semana de uma troca longa.
- O bloco para o qual cada feita foi planejada (`planejados`) é calculado dia a dia, supondo que o dia pega as primeiras partes da fila que ainda não foram feitas **[fato: `motor::planejados`]**. Isso só é verdade com a ordem do calendário (achado A1).

### 2.4 Operações e lotes

| Ação na tela | Lote gravado | Inversa |
|---|---|---|
| Trocar célula | `MudarGrade(Celula)` com `ate` = o dia, o fim da fase ou nenhum | `DesfazerMudancaNaGrade` (tira a última igual) |
| Trocar dias | `MudarGrade(Troca)` + `Desagendar`/`Agendar` das presas das duas datas + `DefinirTipoDia` nas duas datas se os tipos diferem | as inversas, na ordem contrária |
| Simulado ou folga | `DefinirTipoDia` + `Desagendar` das presas do dia | idem |

- Desfazer é sempre do último lote; um lote novo apaga o que podia ser refeito; refazer reaplica os dados, sem validar **[fato: `banco.rs`, `voltar` e `gravar_lote_em`]**. Portanto a ordem da lista volta igual depois de desfazer e refazer **[inferência]**.
- Recusas no núcleo: `DiaPassado`, `BlocoJaComecou`, `DiaNaoTrocavel`, `MudancaInexistente`.

### 2.5 Invariantes que o sistema precisa manter

1. **O passado não muda:** nenhuma operação nova cobre um dia antes de hoje. Hoje, só os blocos que não começaram trocam de matéria; a troca de dias começa amanhã; o tipo do dia começa hoje. Exceção aceita: desfazer ou refazer depois da meia-noite.
2. **Precedência = ordem de gravação.** Ela se mantém depois de desfazer e refazer.
3. **Desfazer volta ao estado idêntico** (lista, ordem, presas, tipos).
4. **Dia especial vence tudo; fase que não é de Conteúdo vence as mudanças.**
5. **"Daqui pra frente" vale também na projeção** depois do plano; mudança com fim não vale.
6. **O efeito mostrado é o aplicado:** mesma função, mesmo plano. Se o plano mudou entre mostrar e aplicar, o núcleo recusa ou recalcula.
7. **Uma matéria por bloco.**
8. **O Hoje, a Semana, o Mês e o "Ficou de ontem" mostram o mesmo dia:** uma `grade_do_dia` e uma ordem de encaixe para todos. Isso vale também para o bloco planejado de uma feita. **É aqui que o plano quebra (A1).**
9. **Uma só função diz se o dia é de estudo** (`dia_de_estudo`).
10. **A folga gasta o tempo livre da semana dela, o simulado não**, e nada passa para a semana seguinte.
11. **Nas pílulas, N ≤ M** ("Semana N de M"). O plano quebra isso (A4).
12. Toda escrita é operação com inversa, em `BEGIN IMMEDIATE`.

### 2.6 Desfazer depois da meia-noite: verifiquei e está bom

Como o desfazer é sempre do último lote **[fato]**, desfazer ontem uma troca obriga a desfazer antes tudo o que veio depois, inclusive as feitas e a resposta do "Ficou de ontem" **[inferência]**. Então o dia passado só "volta ao de antes" junto com o que foi feito nele, e o caso fica coerente. O teste `desfazer_depois_da_meia_noite` basta. O risco reaparece só com o Histórico fora de ordem (fatia 4), e o plano já registra isso.

### 2.7 Contas da fixture: conferidas

Conferi as contas uma por uma e todas batem:

- as pílulas dão 2 de 34 e 33; na reta final, 44 e 7;
- Química termina em 03/08 sem mudança, em 10/08 com "só esta semana" e em 21/03/2028 com "até o fim da fase", com `blocos` −20;
- os quatro casos de `folga_gasta_o_tempo_livre` dão o resultado esperado;
- `apertada` termina em 31/08.

Datas: 01/09/2027 é quarta, 07/11/2027 é domingo, e 30/06/2027 é quarta.

**[inferência, `modelos.rs`]** No plano real da cliente (modelo ENEM, reta final padrão = data limite − 63 dias), a reta final começa no **domingo 05/09/2027**. A semana de 30/08 tem então seis dias de Conteúdo e um de reta final. Isso torna A3 e A4 casos reais, não só de laboratório.

### 2.8 O que está bom e não muda

- A lista de regras em vez de copiar células ou dividir fases.
- O dia especial como camada por cima.
- `semana::operacoes` como fonte única do efeito e do lote.
- A recusa quando o bloco começa entre abrir a janela e aplicar.
- O arrasto nativo com `Menu` pelo teclado (D5).
- `dragDropEnabled: false` com a recusa de arquivo no documento.
- A fixture `banco_v4.db` gerada antes de mudar `VERSAO`.
- `proximo_evento`.
- A navegação (D9).
- A ordem das tarefas.

---

## 3. Achados

| ID | Severidade | Onde | Problema | Cenário que falha | Correção proposta |
|---|---|---|---|---|---|
| A1 | **Bloqueante** | D4, Tarefa 2 (`motor::planejados`, `ocupadas`, `ontem::abertas`) | Com a ordem de origem, um dia trocado pode pegar uma parte da fila que não é a primeira ainda não feita. Mas `planejados` supõe que o dia pega as primeiras. A feita do dia trocado fica sem bloco planejado, o bloco fica "desocupado" e o encaixe põe outra parte nele. | Troca terça 12 ↔ quinta 14 "só esta semana", com Matemática todo dia de manhã. A terça mostra o assunto que a quinta teria (M4), como na tela "dois dias trocados". Em 12/01 a pessoa marca M4 como feita. `planejados(12/01)` liga a primeira parte não feita (M2) à Manhã, e M2 não é feita no dia, então a Manhã fica livre. O encaixe dá M2 à quinta, M3 à quarta e **M5 à Manhã da terça**. O Hoje mostra uma tarefa nova no bloco recém-concluído, o dia nunca fica dourado, o Mês ganha um ponto a mais, e o "Ficou de ontem" de 13/01 pergunta por M5. | `planejados(dia)` passa a ser o encaixe do começo do dia: o encaixe de `dia` com o plano sem as feitas de `dia`. Cada feita de `dia` ocupa o bloco que esse encaixe deu à parte dela. É a frase que `dia-e-tarefas.md` já usa ("como o encaixe do começo do dia"), então nenhuma regra muda. Custo: um encaixe a mais quando hoje tem feitas, sem recursão (o encaixe de dentro não tem feitas no dia). O bench da Tarefa 2 mede. Testes novos em `hoje.rs` e `ontem.rs` (seção 7). |
| A2 | Alta | D4 ("Até o fim da fase e Daqui pra frente… os assuntos que a quinta teria") | Aplicar a ordem de origem em **toda** semana de uma troca longa embaralha a ordem do curso para sempre, para toda matéria que está nos dois dias ou entre eles. A regra 3 do motor diz que "a ordem da fila é a do curso". A resposta do dono ("vão junto, como na tela") foi sobre a tela, que mostra uma semana. | Troca terça ↔ quinta "daqui pra frente". Em toda semana até 31/08, a Matemática da terça é o 4º assunto da semana, a da quarta o 3º e a da quinta o 2º. A Biologia também: o assunto da quinta vem antes do da terça. Isso dura cerca de 30 semanas. | Pergunta Q1. Recomendação: a ordem de origem vale só na semana das duas datas mostradas (a semana de `desde`); nas outras semanas, a ordem é a do calendário. O custo de implementar é o mesmo, e A1 continua necessária. |
| A3 | Alta | D1 ("Ela só vale numa semana em que os dois dias estão dentro do período dela") e D2 | Não há regra para a semana em que, dentro do período da troca, um dos dois dias está em fase Só simulados ou Folga. "A fase manda" vale por dia, e a troca mexe em dois dias. | Fixture, troca terça ↔ quarta "daqui pra frente". Na semana de 30/08, a terça 31/08 é Conteúdo e a quarta 01/09 é reta final. A terça receberia a quarta (vazia) e perderia o dia; ou a quarta receberia a terça e estudaria na reta final. No plano real, a troca sábado ↔ domingo "daqui pra frente" cai igual em 04/09 e 05/09. | Acrescentar ao D1: "A troca só vale numa semana em que os dois dias estão dentro do período dela **e** os dois estão em fase de Conteúdo (ou na projeção, depois do plano). Fora disso, naquela semana, os dois ficam como estavam." É a mesma condição que o D2 já exige da primeira semana. Teste `troca_na_semana_da_reta_final`. |
| A4 | Alta | D8 e Tarefa 3 (`proximo_evento(plano, agora.date())`) | As pílulas usam o evento de **hoje**, não o da semana mostrada. Ao navegar para depois da reta final, ou estando na semana em que ela começa, N passa de M. | Hoje 11/01, setas até a semana de 13/09: "Semana 37 de 34" e "0 semanas até a reta final". Na semana de 30/08 (fixture e plano real): "Semana 35 de 34". | Escolher o ramo pela semana mostrada: com reta final e `S(mostrada) < S(início da reta final)`, vale o ramo da reta final; senão, o da data limite. `Semana.evento` diz qual ramo valeu. Testes na seção 7. O efeito (`passa_do_evento`, `blocos`) continua usando o evento de hoje, e isso está certo. |
| A5 | Alta | D10, Tarefas 7, 9 e 10 | O `mask` do Playwright só pinta a captura; a referência é a cópia do PNG do design, que não tem a máscara. O Plano 3 já registrou isso em `visual.spec.ts`. Além disso, os PNGs trazem textos que as regras não produzem. | A faixa "Metas da semana" (cerca de 740 × 130 px, uns 7% da tela) mascarada vira um retângulo rosa contra o desenho: mais de 2%, e o teste falha. O cartão "Semana reorganizada" dos três PNGs diz "Sábado virou folga na semana 1", mas a regra daria "Terça e quinta trocaram de lugar…". | Tirar o `mask`. Como no Plano 3, só a página de exemplo desenha, como no PNG, a faixa das Metas, o selo do sino, a linha "ENEM 2009 · 08:00" e o texto exato do cartão. O app não desenha as Metas. Acrescentar à conferência a olho: a Semana real sem Metas, com e sem o cartão. Padrão proposto: a linha do cartão só existe quando o cartão existe. |
| A6 | Média | Tarefa 2 (`dia_de_estudo`) | A definição contradiz o teste. "Está nos `dias_ativos`, ou recebeu, por uma troca, um dia que está" dá `true` para a quarta 13/01, mas `troca_com_dia_livre` espera `false`. | Troca quarta ↔ domingo: a quarta é dia ativo, então a definição dá verdadeiro, e o teste diz falso. O implementador para e pergunta (regra do `CLAUDE.md`), ou o revisor reprova. | Nova definição: "`dia_de_estudo(d)`: o dia de onde `d` veio, depois das trocas que valem na semana de `d`, está nos `dias_ativos` (ou `dias_ativos` vazio)". |
| A7 | Média | Tarefa 11 (atualizar `docs/sistema/`) | `docs/sistema/` é a fonte da verdade, e o `CLAUDE.md` manda parar quando ela contradiz o plano. Até a Tarefa 11, ela ainda diz "arrastar um dia… só aqueles dois dias", "as matérias dos dois dias trocam de lugar", "mudança para o resto do ano é feita criando uma fase" e "dias fora dos dias de estudo não recebem assunto". | O agente da Tarefa 2 lê `motor.md` e `edicao-em-niveis.md`, vê a contradição e para (ou segue a regra velha). Isso se repete em cada tarefa, com um agente novo a cada vez (kit). | Nova **Tarefa 0**, logo depois da aprovação: atualizar `docs/sistema/` e o glossário com D1 a D4, D6 e D7 já corrigidos. A Tarefa 11 só confere. |
| A8 | Média | D7 ("quem passa do próximo evento relevante fica em vermelho") | É ambíguo, e o mapa das telas diz outra coisa: "se a opção **faz** uma matéria passar da reta final". Na fixture, Física, Biologia e Humanas já passam da reta final antes de qualquer mudança. | Célula só esta semana: Física ganha 1 bloco e continua terminando depois da reta final. Com a regra do plano, "Física adianta 1 bloco" sai em vermelho. Com muitas matérias já atrasadas, todo efeito fica vermelho e o aviso perde o sentido. | Fica vermelha só a matéria que **perde** (`dias` > 0 ou `blocos` < 0) e que fica com `passa_do_evento`. Quem ganha ou não muda nunca fica vermelha. Mais um teste Vitest. |
| A9 | Média | D6 (alvo clicável no "bloco sem tarefa (tempo livre…)") e `motor.md` ("a pessoa pode mover [o tempo livre] pela edição em níveis") | Trocar a matéria de um bloco de tempo livre não muda nada: o tempo livre pega os últimos blocos de matéria da semana, qualquer que seja a matéria. E "Livre" escolhido no menu não conta como tempo livre. A promessa do motor fica sem caminho. | Com 600 min de tempo livre, a pessoa clica na sexta de manhã (vazia) e escolhe Física. O efeito diz "Nenhuma matéria mudou de data" e a sexta continua vazia. Se escolhe "Livre" no sábado de manhã, o tempo livre anda para trás e a semana perde mais 290 min. | Pergunta Q2. Recomendação: a célula de matéria trocada para "Livre" gasta o tempo livre da semana, como a folga (mesma conta do D3). O bloco de tempo livre continua clicável, e o efeito explica quando nada muda. |
| A10 | Média | D3 e Tarefas 2 e 4 | (a) Uma presa posta **depois** num dia de Folga ou de Simulado ("Num dia que eu escolher" não recusa esses dias) some do Hoje, que mostra só os blocos com feitas. (b) Ao virar folga, o plano solta "cada tarefa presa do dia", inclusive a presa já feita, o que muda a duração que ela conta. | (a) 16/01 é Simulado. No "Ficou de ontem" de 13/01, a pessoa escolhe 16/01 · Manhã. Em 16/01 o Hoje diz "Hoje é dia de simulado." e não mostra a tarefa; no dia seguinte ela volta como aberta. (b) Às 14:05, com a presa da manhã feita, o dia vira folga e o rodapé muda de minutos. | (a) No Hoje e na Semana, o dia de Folga ou de Simulado mostra os blocos com feitas **ou presas**, como o dia livre com agendada já faz. (b) A folga solta só as presas abertas. |
| A11 | Média | D5 e Tarefa 11 | O motivo do D5 (o WebView2 engole o arrasto) só existe no Windows. O teste Playwright roda no Chromium sem Tauri, e o dono confere no Linux. A primeira prova real seria na máquina da cliente. | O instalador chega à cliente, o arrasto não funciona ou um arquivo solto abre na janela, e a correção só sai no instalador seguinte. | Antes de entregar, conferir no Windows (o dono tem acesso remoto, conforme o commit do spike 5): arrastar dia com o mouse, soltar arquivo do Explorador, arrastar a janela pela barra. |
| A12 | Média | D1 (o que fica gravado) e fatias 4 e 6 | `MudancaNaGrade` guarda o **número** do bloco e a **data** de fim. A Configuração (Plano 5) vai poder remover ou reordenar blocos e mudar as datas das fases. | Plano 5: a pessoa apaga o bloco Tarde. A Noite vira o bloco 1, e "toda terça à tarde vira Física" passa a valer à noite. Planejamento: a fase "Base" passa a ir até 15/07, mas "Até o fim da fase" continua parando em 27/06. | Na nota da decisão: "quem renumera blocos, remove matéria ou muda datas de fase reescreve `mudancas` e `dias_especiais` no mesmo lote". Pergunta Q3, sobre a data de fim seguir a fase. |
| A13 | Média | D10 e Tarefa 11 | O handoff exige que o app funcione de 1280 × 720 a 4K com 150%, e a Semana é a tela mais larga (7 colunas). Nenhum teste ou conferência cobre isso. | Em 1280 × 720, com o menu de 232 px, cada coluna fica com cerca de 120 px. Cartões podem se sobrepor ou criar rolagem horizontal, sem nenhum portão perceber. | Playwright: na cena `semana`, em 1280 × 720, `scrollWidth <= innerWidth` e nenhum cartão sai da coluna. Conferência a olho em 1280 × 720 e em 4K com 150% na Tarefa 11. |
| A14 | Baixa | D7 (textos do efeito) | Três buracos de texto. "Quem mais perde" não tem critério quando uma matéria perde dias e outra perde blocos. "Antes da reta final" está fixo, mas num plano sem reta final o evento é a data limite. Uma matéria com `dias` < 0 e `blocos` = 0 entra no efeito sem texto. | Plano "do zero", sem reta final: "Química não termina antes da reta final". Química com `dias` = 7 e Biologia com `blocos` = −1: qual vai no título? | Quem mais perde: primeiro quem não termina; depois o maior `dias`; no empate, o menor `blocos`. O texto usa "reta final" ou "data limite" conforme `evento`. Matéria com só `dias` < 0: "<Matéria> termina N dias (semanas) antes". |
| A15 | Baixa | Tarefa 5 (`blocos` e `passa_do_evento`) | Os dois cortes não batem: `blocos` conta "até a véspera do próximo evento", e `passa_do_evento` usa "a véspera da reta final, **ou a data limite**". | Plano sem reta final: uma parte encaixada no próprio dia da data limite conta para `passa_do_evento`, mas não para `blocos`. | Uma função só, `ultimo_dia_com_assunto(plano, hoje)`: a véspera da reta final, ou a data limite. As duas medidas usam ela. |
| A16 | Baixa | D3 (folga gasta o tempo livre) | "Os minutos dos blocos de matéria que a folga tirou" não diz o que acontece com o bloco de hoje que já tem feita. | "Hoje vira folga" às 14:05 com a manhã feita: conta 560 min ou 270 min? | Contam os blocos de matéria do dia de folga que não têm feita. |
| A17 | Baixa | D8 (cartão) e D7 (janela) | O cartão "Semana reorganizada" some só com o Desfazer do toast ou com Ctrl+Z, não com o botão do menu nem com o desfazer da IA (`desfazer_ultimo` do MCP). E com a janela aberta, uma mudança de fora deixa o efeito velho. | A IA desfaz a troca, e o cartão continua dizendo "Terça e quinta trocaram de lugar". A IA cria assuntos de Química com a janela aberta: o efeito mostrado já não é o aplicado. | Qualquer desfazer (toast, Ctrl+Z, menu ou mudança de fora vista por `versao_dados`) tira o cartão. Com a janela aberta, `versao_dados` refaz `alcances`. |
| A18 | Baixa | Tarefas 1 e 11, cabeçalho | O `main` está 59 commits atrás da branch do Plano 3 **[fato: `git log`]**, e a fixture v4 precisa do código do Plano 3. A cliente está na v3, e a migração 3 → 5 não é citada. A fixture v3 tem `-wal` e `-shm` ao lado, mas o teste só copia o `.db`. | O dono cria a branch a partir do `main`, e nada compila. Ou o instalador do Plano 4 chega antes do Plano 3, e a migração 3 → 5 nunca foi conferida com mudanças vazias. | A branch sai da ponta do Plano 3 (ou do `main` depois do merge). `banco_v3_migra` passa a esperar a versão 5, com `mudancas` e `dias_especiais` vazios, e continua desfazendo. A `banco_v4.db` é gravada com checkpoint, sem `-wal` nem `-shm`. |

Contagem: **1 Bloqueante, 4 Altas, 8 Médias, 5 Baixas** (18).

---

## 4. Rota recomendada

**Rota escolhida (R1):** o modelo do plano, com estas correções:

- regras em lista, em ordem de gravação;
- `planejados` derivado do próprio encaixe (A1);
- ordem de origem só na semana das datas mostradas, se o dono escolher assim em Q1;
- a troca suspensa nas semanas em que um dos dias não é de Conteúdo (A3);
- pílulas pela semana mostrada (A4);
- cenas visuais desenhadas na página de exemplo, sem `mask` (A5);
- `docs/sistema/` atualizado antes da Tarefa 1 (A7).

Tudo usa o que já existe: `encaixar`, `planejados`, `aplicar_montando`, `livres_da_semana`, a página de exemplo e o `Menu` do Mantine. **Não fazer:** dependência nova de arrasto, cópia de células por semana, fase nova por mudança, nem `mask`.

**Alternativas comparadas** (1 = pior, 5 = melhor):

| Critério | R1: regras + correções | R2: prender as tarefas na troca (agendadas) | R3: copiar as células de cada semana | R4: dividir a fase a cada "daqui pra frente" |
|---|---|---|---|---|
| 1. Aderência às decisões do dono | 5 (assuntos vão junto; troca como regra; atravessa fases) | 2 (no "daqui pra frente" os assuntos das semanas seguintes não vão junto) | 1 (não dá a quarta da fase nova, contra a resposta B) | 1 (cria fases que a pessoa não pediu; muda o passado) |
| 2. Retrabalho nas fatias seguintes | 4 (A12 precisa de cuidado no Plano 5) | 2 (presas não são arrastadas: a Atrasada para nesses dias) | 2 (milhares de linhas para a Configuração reescrever) | 1 (o Planejamento herdaria fases artificiais) |
| 3. Reversibilidade | 5 (uma tabela, um passo de encaixe) | 3 | 2 | 1 |
| 4. Custo de execução e manutenção | 4 (A1 é uma função; bench) | 2 (dezenas de operações por troca) | 2 | 3 |
| 5. Aderência às restrições | 5 | 4 | 4 | 3 (mexe na grade da fase, que é passado) |
| 6. Clareza do pronto | 4 (testes com datas exatas) | 3 | 3 | 2 |
| **Total** | **27** | 16 | 14 | 11 |

**Escolhas menores dentro de R1:**

- **Arrasto:** o nativo com `Menu` (o do plano) ganha do `@dnd-kit/core`, porque não tem dependência e já tem teclado pelo menu. O `@dnd-kit` só entra se A11 mostrar que o nativo falha no Windows, e mesmo assim com o OK do dono e o tamanho medido no pull request.
- **`planejados`:** "encaixe do começo do dia" (A1) ganha de recalcular `planejados` pela ordem da semana à mão, porque é a mesma regra escrita no sistema e serve a qualquer ordem que o dono escolher em Q1.

**Condições de reversão:**

- Se o bench da Tarefa 2 em release, no ENEM Medicina com 50 mudanças, passar de 50 ms por causa do encaixe a mais de A1: trocar por um cálculo de `planejados` que percorre a semana na mesma ordem do encaixe, numa passada só.
- Se o dono responder Q1 com "toda semana": manter a ordem de origem sempre (custo igual; A1 continua necessária).
- Se a conferência no Windows (A11) falhar: propor o `@dnd-kit` com o custo medido.

---

## 5. Plano corrigido (delta)

Só o que muda. Pronto para colar.

**Cabeçalho:** depois de "Roda numa branch própria, criada pelo dono", acrescentar: "a partir da ponta da branch do Plano 3 (ou do `main` depois do merge do Plano 3)." (A18)

**D1:**
- Em "Como o motor lê", substituir o item da troca por: "A troca troca os dois dias inteiros, com o que já estiver neles, inclusive o fato de ser dia de estudo. Ela só vale numa semana em que os dois dias estão dentro do período dela **e** os dois estão em fase de Conteúdo (ou na projeção, depois do plano). Fora disso, naquela semana, os dois dias ficam como estavam." (A3)
- Acrescentar no fim do D1: "O fim de 'Até o fim da fase' é gravado como data e não acompanha a fase se ela mudar depois (ver Q3). Quem renumerar blocos, remover matéria ou mudar datas de fase (Configuração, Planejamento) reescreve `mudancas` e `dias_especiais` no mesmo lote." (A12)

**D2:** sem alteração.

**D3:**
- Trocar "As tarefas presas daquele dia… são soltas" por "As tarefas presas **abertas** daquele dia… são soltas". (A10b)
- Trocar "Contam os minutos dos blocos de matéria que a folga tirou" por "Contam os minutos dos blocos de matéria do dia de folga que não têm feita, pela duração de cada bloco". (A16)
- Trocar, em "Hoje vira folga", "só os blocos com as feitas" por "só os blocos com feitas ou com tarefas presas". O mesmo vale para o dia de simulado e para a coluna da Semana. (A10a)

**D4:**
- Em "Como os assuntos vão junto", acrescentar: "A ordem de origem vale [só na semana das duas datas mostradas | em toda semana do período], conforme a resposta à Q1. Nas outras semanas, a ordem é a do calendário." (A2)
- Acrescentar: "O bloco para o qual uma feita foi planejada sai do encaixe do começo do dia dela (o plano sem as feitas daquele dia), para o Hoje, o Mês e o 'Ficou de ontem' concordarem com a ordem de origem." (A1)
- Trocar a definição de `dia_de_estudo` por: "o dia de onde ele veio, depois das trocas que valem na semana dele, está nos dias de estudo". (A6)

**D5:** acrescentar: "Antes de o instalador ir para a cliente, o dono confere no Windows o arrasto com o mouse, o arquivo solto na janela e o arrastar da janela pela barra." (A11)

**D6:** depois de "O bloco sem tarefa… ganha um alvo clicável…", acrescentar a regra escolhida na Q2. Na recomendação: "Escolher **Livre** num bloco de matéria gasta o tempo livre da semana, como a folga. Num bloco de tempo livre, o efeito diz quando nada muda: 'Esse bloco é tempo livre: continua sem assunto novo.'" (A9)

**D7:**
- Trocar "quem passa do próximo evento relevante fica em vermelho" por "fica em vermelho a matéria que perde (`dias` > 0 ou `blocos` < 0) e passa do próximo evento relevante; quem ganha ou não muda nunca fica vermelha". (A8)
- Acrescentar: "Quem mais perde: primeiro quem não termina, depois o maior `dias` e, no empate, o menor `blocos`. Os textos dizem 'reta final' ou 'data limite' conforme o `evento`. Uma matéria só com `dias` < 0 mostra '<Matéria> termina N dias antes' (semanas quando múltiplo de 7)." (A14)
- Acrescentar: "Com a janela aberta, uma mudança vinda de fora (`versao_dados`) recalcula as opções." (A17)

**D8:**
- Trocar a regra do ramo das pílulas por: "Com reta final e a segunda da semana mostrada antes da segunda da semana em que a reta final começa, valem as fórmulas 'Antes da reta final'. Senão, as da data limite. O evento das pílulas é o da semana mostrada, não o de hoje." (A4)
- Trocar "o Desfazer (no toast ou Ctrl+Z) tira o cartão" por "qualquer desfazer (toast, Ctrl+Z, botão do menu ou mudança vinda de fora) tira o cartão". (A17)

**D9:** sem alteração.

**D10:**
- Substituir o item "Mascarado (`mask`)" por: "Sem `mask`, como no Plano 3: a página de exemplo desenha, como no PNG, a faixa das Metas da semana, o selo do sino, a linha 'ENEM 2009 · 08:00' e o texto exato do cartão 'Semana reorganizada'. O app não desenha as Metas." (A5)
- Acrescentar em "O dono confere a olho": "a Semana sem Metas, com e sem o cartão (padrão: a linha do cartão só existe quando ele existe); a Semana em 1280 × 720 e em 4K com escala de 150%." (A5, A13)

**Restrições globais:** sem alteração.

**Foco da revisão:** acrescentar o item 6: "**Feita em dia trocado:** marcar a tarefa no dia que recebeu a troca não cria tarefa nova no bloco; o dia fica dourado; o 'Ficou de ontem' não pergunta por ela → testes na tarefa 2." (A1)

**Nova Tarefa 0 (antes da 1): atualizar a fonte da verdade.** Aplicar D1 a D4, D6 e D7 (já corrigidos) em `modelo-de-dados.md`, `edicao-em-niveis.md`, `motor.md` e `dia-e-tarefas.md`, e os termos novos no glossário. Pronto: `scripts/portoes.sh` → 0 e nenhuma frase de `docs/sistema/` contradiz o plano. (A7)

**Tarefa 1:**
- No Passo 1, acrescentar: "`banco_v3_migra` passa a esperar a versão 5, com `mudancas` e `dias_especiais` vazios, e o desfazer do último lote antigo continua funcionando."
- Em "Criar", acrescentar: "a `banco_v4.db` é gravada com checkpoint (sem `-wal` nem `-shm`)." (A18)

**Tarefa 2:**
- Em "Produz", acrescentar: "`planejados` passa a vir do encaixe do começo do dia (o plano sem as feitas do dia)." (A1)
- Trocar a definição de `dia_de_estudo` (como no D4). (A6)
- Em `celulas_da_semana`: "ordena pelo dia de origem só [na semana das datas | em toda semana], conforme Q1" (A2); "desconta da semana os minutos dos blocos de matéria sem feita de cada dia de Folga" (A16).
- Em `Situacao`: "num dia de Folga ou de Simulado, o `hoje` traz os blocos com feitas ou com presas". (A10a)
- Testes novos (falhando primeiro):
  - `feita_no_dia_trocado`: troca terça 12 ↔ quinta 14 só esta semana, hoje 12/01. Depois de marcar a Matemática da manhã, o bloco da Manhã tem uma tarefa só, e ela é feita. Com as três feitas, `tudo_feito()` é verdadeiro. O `ficou_de_ontem` em 13/01 é `None`. (A1)
  - `troca_na_semana_da_reta_final`: troca terça ↔ quarta desde 12/01, sem fim. A terça 31/08 tem Matemática · Química · Biologia, e a quarta 01/09 é reta final, sem nada. (A3)
  - `presa_em_dia_especial_aparece`: com uma presa em 16/01 e 16/01 como Simulado, o `hoje` de 16/01 traz o bloco com a presa. (A10a)
  - Se Q1 = "só na semana das datas": `troca_daqui_pra_frente_ordem_do_curso`: na troca terça ↔ quinta sem fim, na semana de 18/01, as Matemáticas de terça, quarta e quinta seguem a ordem da fila. (A2)
- No Passo 4, o número do bench vai no pull request com e sem a correção de A1.

**Tarefa 3:**
- Trocar "os números seguem as fórmulas do D8, com `proximo_evento(plano, agora.date())`" por "os números seguem as fórmulas do D8 corrigido, pelo ramo da semana mostrada". (A4)
- Testes novos, com hoje em 11/01:
  - mostrada 23/08: `RetaFinal`, 34 de 34, 1;
  - mostrada 30/08: `DataLimite`, 35 de 44, 9;
  - mostrada 13/09: `DataLimite`, 37 de 44, 7.
- `presa_aparece` também num dia de Folga. (A10a)

**Tarefa 4:** `folga_solta_presa` ganha uma presa já feita no mesmo dia, que **não** entra no lote. (A10b)

**Tarefa 5:**
- `blocos` e `passa_do_evento` usam a mesma `ultimo_dia_com_assunto(plano, hoje)`.
- Teste: num plano sem reta final, uma parte no dia da data limite conta nos dois. (A15)

**Tarefa 6:** sem alteração.

**Tarefa 7:**
- As cenas da página de exemplo desenham as Metas, o selo e o texto do cartão como no PNG, sem `mask`. (A5)
- Teste Vitest: "o desfazer do menu e uma mudança vinda de fora tiram o cartão". (A17)

**Tarefa 8:** sem alteração.

**Tarefa 9:**
- Testes Vitest:
  - "'Física adianta 1 bloco' com `passa_do_evento` não fica vermelho; Química que perde e passa fica" (A8);
  - "quem mais perde vai no título" e "plano sem reta final diz 'data limite'" (A14);
  - "com a janela aberta, `versao_dados` refaz `alcances`" (A17).
- A cena `semana-editar` copia o texto do PNG. (A5)

**Tarefa 10:**
- Sem `mask` nas cenas `semana` e `semana-trocados`. (A5)
- Playwright: na cena `semana` em 1280 × 720, `scrollWidth <= innerWidth`. (A13)

**Tarefa 11:**
- Trocar "Atualizar `docs/sistema/`" por "Conferir que `docs/sistema/` (atualizado na Tarefa 0) bate com o que foi entregue". (A7)
- Acrescentar: "No Windows, antes da cliente: o arrasto com o mouse, o arquivo do Explorador e o arrastar da janela" (A11); "a olho: a Semana em 1280 × 720 e em 4K com 150%, e sem Metas, com e sem o cartão" (A5, A13).
- Na máquina da cliente: "o banco dela migra da versão 3 (ou 4) para a 5". (A18)
- A nota da decisão registra A12.

**Fora desta fatia:** sem alteração.

**Perguntas abertas:** acrescentar Q1, Q2 e Q3 (seção 6).

---

## 6. Perguntas ao dono

**Q1. Numa troca "Até o fim da fase" ou "Daqui pra frente", os assuntos vão junto com o dia em toda semana, ou só na semana dos dois dias que a pessoa arrastou?**
- **Toda semana (como está no plano):** a terça sempre recebe os assuntos que a quinta teria. Para toda matéria que está nos dois dias ou entre eles (Matemática todo dia), a ordem do curso fica trocada toda semana até o fim (o 4º assunto na terça, o 3º na quarta, o 2º na quinta).
- **Só na semana dos dois dias (recomendado):** a semana que ela está vendo fica igual à tela "dois dias trocados". Das semanas seguintes em diante, as matérias trocam de dia, mas os assuntos seguem a ordem do curso.
- **Só no "Só esta semana":** nas trocas longas, os assuntos seguem a ordem do curso desde a primeira semana. A primeira semana fica diferente da tela.
- **Recomendação:** só na semana dos dois dias.
- **Custo de adiar:** a Tarefa 2 não pode começar, porque a ordem do encaixe depende disso.

**Q2. Como a pessoa move o tempo livre na Semana?** O motor promete que ela "pode mover pela edição em níveis", mas hoje nenhuma escolha move.
- **"Livre" num bloco de matéria gasta o tempo livre da semana, como a folga (recomendado):** marcar a sexta à tarde como Livre libera aquele bloco e devolve o mesmo tempo ao fim da semana. É a mesma conta do D3.
- **Deixar como está nesta fatia:** "Livre" tira um bloco de matéria sem mexer no tempo livre, e a semana perde mais tempo do que a pessoa pediu. A promessa fica para o Plano 5.
- **Bloco de tempo livre sem alvo clicável:** some o caso confuso, mas contradiz o D6 e a tela.
- **Recomendação:** a primeira.
- **Custo de adiar:** baixo para a Tarefa 2 (é uma linha em `celulas_da_semana`), mas a Tarefa 9 precisa da resposta para o texto do efeito.

**Q3. Se a pessoa mudar depois a data de fim de uma fase, uma mudança "Até o fim da fase" acompanha a fase nova?**
- **Não, a data fica fixa (como está no plano):** é simples, e o Histórico mostra "até 27 jun". Se a fase for estendida, a mudança para antes do fim.
- **Sim, acompanha:** a mudança guarda qual fase ela segue, não a data. A migração 5 precisa disso agora, ou uma migração 6 depois.
- **Recomendação:** data fixa. A Configuração (Plano 5) mostra um aviso quando uma mudança termina no fim antigo de uma fase alterada.
- **Custo de adiar:** escolher "acompanha" depois da migração 5 entregue custa uma migração nova com dado real da cliente.

---

## 7. Riscos residuais e validação

### Riscos que sobram

- **Desempenho com A1:** cada encaixe com feitas hoje faz mais um encaixe. O "Ficou de ontem" refaz até 14 dias, e `alcances` faz quatro encaixes. Provavelmente cabe nos 50 ms, mas só o bench diz **[suposição]**. O bench também roda na máquina do dono, não na Ryzen 3 com 4 GB da cliente.
- **Histórico fora de ordem (fatia 4):** "tira a última igual" só é segura com desfazer em ordem. O plano já registra.
- **Projeção e "até o fim da fase" na última fase de Conteúdo:** depois da data limite, a projeção volta à grade base, então o "termina" projetado muda. Isso só aparece em vermelho, depois do evento, e eu aceito.
- **Assuntos fora da ordem do curso na própria semana da troca:** a tela aprovada já mostra isso (Geometria plana na terça antes da quarta). O dono aceitou, mas vale confirmar no teste a olho.
- **WebView2 de outras versões do Windows:** só a máquina da cliente prova de vez.
- **Presas de semanas seguintes numa troca longa** ficam no dia original como tarefa a mais num bloco de outra matéria. Isso é coerente com a regra 1 do motor, mas pode surpreender.

### Checagens mínimas, por correção

| Correção | Prova |
|---|---|
| A1 | `feita_no_dia_trocado` (Tarefa 2); todos os testes existentes de `hoje.rs`, `ontem.rs`, `dia_completo.rs` e `mes.rs` passam sem mudar o que esperam; bench no pull request |
| A2 | `troca_daqui_pra_frente_ordem_do_curso` (se Q1 = semana das datas); `troca_so_esta_semana` continua igual |
| A3 | `troca_na_semana_da_reta_final` |
| A4 | os três testes de pílula (23/08, 30/08, 13/09) na Tarefa 3; Vitest das setas mostra N ≤ M em todas as semanas da fixture |
| A5 | testes visuais sem `mask` abaixo de 2% nas quatro cenas; conferência a olho da Semana sem Metas |
| A6 | `troca_com_dia_livre` passa com a definição nova |
| A7 | revisor da Tarefa 0: nenhuma contradição entre `docs/sistema/` e o plano |
| A8 | Vitest do vermelho só para quem perde |
| A9 | conforme Q2: teste em `motor_regras.rs` "Livre gasta o tempo livre" ou texto do efeito |
| A10 | `presa_em_dia_especial_aparece`; `folga_solta_presa` com presa feita fora do lote |
| A11 | conferência no Windows registrada no pull request |
| A12 | a nota da decisão registra a regra; resposta da Q3 |
| A13 | asserção Playwright em 1280 × 720; conferência em 4K com 150% |
| A14, A15 | Vitest dos textos; teste de corte no plano sem reta final |
| A16 | caso "folga de hoje às 14:05 com a manhã feita" em `folga_gasta_o_tempo_livre` |
| A17 | Vitest do cartão e da janela com `versao_dados` |
| A18 | `banco_v3_migra` esperando 5; `banco_v4_migra`; a branch criada da ponta do Plano 3 |

### Autoverificação

- **Todo achado tem cenário e correção:** sim.
- **Nenhuma correção reabre decisão fechada:** "os assuntos vão junto" continua na semana mostrada (Q1 só pergunta das outras semanas); "daqui pra frente atravessa as fases" continua (A3 só define a semana em que um dia já é reta final); folga gasta e simulado não gasta continua.
- **Números e datas citados estão no contexto ou foram calculados dele:** 1280 × 720, 4K, 2%, 50 ms, 232 px, 63 dias e as datas da fixture. O início da reta final do plano real (05/09/2027) é inferência de `modelos.rs`.
- **A rota diz o que fazer, com o que já existe, e o que não fazer:** sim (seção 4).
- **Com o delta, a fatia se executa sem voltar a perguntar regra:** sim, exceto Q1, Q2 e Q3.


Related: [Plano 4: fatia 3, a semana](2026-12-22-fatia-3-a-semana.md) · [Planos](INDEX.md)
