---
title: "Plano 4: fatia 3, a semana"
date: 2026-12-22
tags: [plano, nucleo, semana, edicao-em-niveis]
status: rascunho
---

# Plano 4: fatia 3, a semana

> **Rascunho, esperando o dono aprovar as decisões D1 a D10.** Nada daqui foi feito. As decisões que mudam o modelo de dados (D1) ou uma regra de `docs/sistema/` (D2, D3, D4) são do dono, pela regra do `CLAUDE.md`.
>
> **Para agentes:** use superpowers:subagent-driven-development, com o prompt-modelo e o prompt de revisor do [kit](2026-12-14-kit-claude-code.md). Passos com `- [ ]`. Roda numa branch própria, criada pelo dono, depois que o trabalho em andamento em `ontem.rs` entrar.

**Meta:** a pessoa abre o Calendário e vê a semana inteira: em cada dia, a tarefa de cada bloco. Ela troca a matéria de um bloco e escolhe até quando isso vale, vendo antes quanto cada matéria atrasa. Ela marca um dia como simulado ou folga, e troca dois dias de lugar arrastando um sobre o outro (ou pelo teclado). Tudo se desfaz, e o passado não muda.

**Arquitetura:** o motor continua puro. A grade de cada dia passa a ser "a grade da fase, com as mudanças que cobrem aquele dia" (D1): uma função só, `grade_do_dia`, que o Hoje, o encaixe, o tempo livre e o "Ficou de ontem" já usam. Assim, o que a Semana muda aparece no Hoje e no Mês sem código novo lá. Só gravam as escolhas da pessoa, em duas tabelas novas da migração 5, sempre por operação com inversa. O efeito antes de aplicar é calculado aplicando as mesmas operações numa cópia do plano, como o "Ficou de ontem" já faz.

**Ferramentas:** as do Plano 3. Nenhuma dependência nova, se D5 for aprovada: o arrasto usa o arrastar nativo do navegador, e o teclado usa o `Menu` do Mantine. Muda uma linha de configuração do Tauri (`dragDropEnabled: false`), com o motivo no pull request.

**Spec:** [edição em níveis](../sistema/edicao-em-niveis.md), [motor](../sistema/motor.md), [dia e tarefas](../sistema/dia-e-tarefas.md), [modelo de dados](../sistema/modelo-de-dados.md), [plano, fases e eventos](../sistema/plano-fases-eventos.md), [handoff](../design/HANDOFF.md) e [mapa das telas](../design/mapa-telas.md) (seções "Edição em níveis", "Célula da grade" e "Semana — dois dias trocados"). Telas em `docs/design/telas/`: "Semana", "Semana — dia cheio", "Semana — dois dias trocados", "Semana — editar, aplicar mudança", "Semana — vazio"; o menu da célula segue "Configuração — grade, escolher célula".

## As fatias do núcleo

| Fatia | Plano | O que entrega |
|---|---|---|
| 1. Do Hoje vazio ao dia | Plano 2 (concluído) | tabelas do modelo, assistente, assuntos colados ou digitados, Hoje com feita, desfazer e refazer |
| 2. O dia se reorganiza | Plano 3 | barra de título, Atrasada e arrasto entre blocos, cronômetro, "Ficou de ontem", dia completo e o calendário do Mês |
| **3. A semana** | este | Semana com edição em níveis, troca de dias, dia de simulado ou folga, previsões na tela |
| 4. Configuração e filas | Plano 5 | Configuração (perfil e plano, blocos, grade, matérias, filas, histórico), importar planilha e PDF, reordenar fila, eventos |
| 5. Lembretes | Plano 6 | Pendências, notificações e sino, aniversário |
| 6 em diante | depois | Planejamento (fases e metas), revisão, simulados, desempenho, assistente de IA, Mais detalhes |

## Decisões (propostas; o dono aprova)

- **D1. Duas coisas novas no banco (muda o modelo de dados; migração 5).**
  - **Mudança de célula** (`desde`, `ate` opcional, bloco, conteúdo): "neste bloco, nos dias da semana iguais ao de `desde`, de `desde` até `ate`, vale este conteúdo". Os três alcances são a mesma coisa com `ate` diferente:
    - **Só esta semana:** `ate = desde` (só aquele dia);
    - **Até o fim da fase:** `ate` = o último dia da fase que contém `desde`;
    - **Daqui pra frente:** `ate` vazio.
    - Quando duas mudanças cobrem o mesmo dia e bloco, vale a gravada por último. Por isso "só esta semana" por cima de um "daqui pra frente" funciona sem regra nova.
  - **Dia especial** (dia, tipo Simulado ou Folga). O dia normal não é gravado. O [modelo de dados](../sistema/modelo-de-dados.md) já previa o "Dia, com tipo".
  - **A troca de dois dias não ganha tabela:** vira um lote de mudanças "só aquele dia", uma por bloco de cada dia, com o conteúdo do outro (D4).
  - Operações novas, cada uma com a inversa: `MudarCelula` (inversa: `DesfazerMudanca`, que tira a última mudança igual) e `DefinirTipoDia` (inversa: o tipo que o dia tinha).
  - *Por que não:* dividir a fase a cada "daqui pra frente" criaria fases que a pessoa não pediu no Planejamento, e mudar a grade da fase mudaria os dias que já passaram. Guardar a troca como "par de datas" é uma linha só, mas fica difícil de combinar com outras mudanças no mesmo dia.
  - Um banco da versão 4 abre e migra sem perder nada. As operações antigas continuam legíveis.
- **D2. O que pode mudar, e desde quando (o passado não muda; muda uma regra).**
  - Dias que já passaram aparecem só com o que foi feito, sem nada clicável.
  - **Hoje:** só os blocos que ainda não começaram podem trocar de matéria. O bloco em andamento tem a Atual e o cronômetro, e mexer nele mudaria o que já foi marcado.
  - **Marcar simulado ou folga:** de hoje em diante. "Hoje vai ser folga" é um pedido comum: o que já foi feito hoje continua feito.
  - **Trocar dois dias:** de amanhã em diante, entre quaisquer dias da mesma semana, numa fase de Conteúdo, inclusive um dia fora dos dias de estudo (decisão do dono, 2026-12-22: o dia livre não é necessariamente o domingo, e pode receber matérias numa troca, por exemplo para recuperar uma matéria atrasada). O dia livre que recebe a troca vira dia de estudo naquela semana, com os blocos e as matérias do outro dia, e o outro fica livre.
  - Uma mudança de célula não vale dentro de fase Só simulados ou Folga: a fase manda.
  - **"Daqui pra frente"** atravessa as fases de Conteúdo seguintes, mesmo as que têm grade própria (é o que o separa de "Até o fim da fase"). **"Até o fim da fase"** só aparece quando o dia está numa fase, e diz até quando vale ("Vale até 27 jun").
- **D3. Simulado e folga (completa uma regra do motor).**
  - Os dois dias não recebem assunto, e os assuntos voltam às filas, como o [motor](../sistema/motor.md) já diz.
  - As **tarefas presas** daquele dia (do "Ficou de ontem" ou de um dia escolhido) são soltas no mesmo lote e voltam para a fila. O efeito mostra isso, e o Desfazer as prende de novo.
  - Esses dias nunca viram "próximo tempo livre": a pessoa acabou de dizer o que vai fazer neles.
  - **A folga gasta o tempo livre daquela semana** (decisão do dono, 2026-12-22): o motor desconta os minutos dos blocos da folga do tempo livre da semana, e deixa livres nos outros dias só os minutos que faltarem.
  - No Hoje, o dia de folga diz "Hoje é folga: nada planejado. Aproveite para descansar.", e o de simulado diz "Hoje é dia de simulado.".
  - Na Semana, o dia de simulado mostra só o cartão "Simulado". A prova e o horário ("ENEM 2009 · 08:00") são da fatia dos Simulados. A folga usa a coluna tracejada do dia livre, com "Folga" e o ícone `calendar-x` (não tem tela; o dono confere a olho).
- **D4. Trocar dois dias.**
  - Soltar um dia sobre outro abre a mesma janela "Aplicar a troca" do D7, com as três opções e "Só esta semana" marcada: "Só esta semana", "Até o fim da fase" ou "Daqui pra frente", cada uma com o efeito calculado (decisão do dono, 2026-12-22: a pessoa às vezes ajusta uma semana só, às vezes muda de ideia no meio do caminho). Isso muda a regra da [edição em níveis](../sistema/edicao-em-niveis.md), que dizia "só aqueles dois dias".
  - Trocam as matérias de cada bloco (e o tipo do dia); os assuntos seguem a ordem da fila, e o motor reencaixa. É o que faz sentido para "daqui pra frente": toda quarta passa a ter as matérias da sexta, e os assuntos vêm da fila de cada matéria (resolve a pergunta aberta 2).
  - As tarefas presas vão junto com o dia, no mesmo bloco, com a mesma duração.
  - Com um dia livre, a troca vira mudanças de célula "só esta semana" nos dois dias: o dia livre recebe as matérias do outro, e o outro recebe "Livre" em todos os blocos. O motor trata como dia de estudo, naquela semana, o dia livre que tem mudanças de célula com matéria.
  - Um toast diz "<Dia> e <dia> trocaram de lugar", com Desfazer.
- **D5. Arrastar sem biblioteca nova.** O handoff deixou "biblioteca a escolher". Proposta:
  - com o mouse, o arrastar nativo do navegador (HTML5), pela alça ⠿ do dia;
  - pelo teclado e pelo leitor de tela, a alça é um botão "Trocar <terça, 12 de janeiro> com…", que abre um `Menu` do Mantine com os outros dias trocáveis. O resultado é anunciado pelo toast (`aria-live="polite"`);
  - no Windows, o WebView do Tauri engole o arrastar nativo enquanto `dragDropEnabled` está ligado. A janela passa a ter `dragDropEnabled: false`. O app não recebe arquivos arrastados hoje; a importação da fatia 4 pode usar o mesmo arrastar nativo;
  - **Alternativa:** `@dnd-kit/core` (licença MIT), que já tem teclado e anúncios. Custa uma dependência que precisa do OK do dono e do tamanho medido no pull request. Também serviria para reordenar a fila na fatia 4, mas lá também cabem os botões "subir" e "descer".
- **D6. O menu da célula nesta fatia.**
  - Ele segue o da tela "Configuração — grade, escolher célula": abre logo abaixo da célula, que ganha um anel.
  - Traz as matérias como pílulas (a atual com o anel), **Revisão**, **Simulado** (só aquele bloco), **Livre** e as **atividades fixas que já existem** na grade, pelo nome.
  - **"+ matéria"** e **"+ atividade fixa"** aparecem desabilitados, com a dica "Chega com a Configuração", porque precisam das janelas da fatia 4.
  - O bloco de Revisão mostra "Revisão livre", como na tela; as sugestões vêm com a fatia da revisão.
  - O bloco sem tarefa (tempo livre, ou matéria sem assunto) continua vazio, como na tela. Ele ganha um alvo clicável do tamanho do cartão, que mostra o contorno tracejado só no hover e no foco.
  - O rodapé do menu diz "Ao aplicar, você escolhe até quando vale."
- **D7. "Aplicar a troca".**
  - **Duas medidas no efeito** (decisão do dono, 2026-12-22): o núcleo devolve, por matéria, a diferença da data de término (dias ou semanas) e a diferença de blocos encaixados até o próximo evento. A tela usa as duas como na imagem: quem atrasa mostra o tempo ("Química é adiada 1 semana"), quem ganha mostra os blocos ("Física adianta 1 bloco").
  - A janela abre assim que a pessoa escolhe no menu. A célula fica com o contorno de 2,5 e o lápis enquanto a janela está aberta. Cancelar, Esc e o X desfazem a escolha. Uma troca por vez.
  - Mostra as três opções, com "Só esta semana" marcada. Cada uma traz o efeito calculado pelo núcleo. O efeito da marcada vai também para o aviso Info.
  - **Texto do efeito:**
    - "<Matéria> é adiada 1 semana" ou "<Matéria> adianta 2 dias": em semanas quando o número de dias é múltiplo de 7, senão em dias;
    - "Daqui pra frente" começa com "Toda <terça> à <tarde> vira <Física>.";
    - se a matéria passa do **próximo evento relevante** (a reta final, se existir; senão a data limite), o texto fica vermelho: "<Química> termina <3 nov>, depois da <reta final>." A opção continua disponível;
    - "Física adianta 1 bloco", da tela, vira dias (pergunta aberta 3).
  - O modal encosta à direita, como o handoff pede.
- **D8. Previsões na tela.** Na Semana, nesta fatia:
  - as pílulas "Semana 2 de 34", "11 a 17 de janeiro" e "33 semanas até a reta final" ("até a data limite", sem reta final), vindas do núcleo;
  - o efeito de cada opção no "Aplicar a troca" (D7);
  - o cartão Info **"Semana reorganizada"**, que mostra a última mudança feita na Semana e o efeito dela ("Sábado virou folga na semana 1: Química foi adiada 1 semana."). Sem matéria afetada, diz "Nenhuma matéria mudou de data.". Ele vale só enquanto o app está aberto. A notificação do sino com Desfazer, que o motor também cita, fica para a fatia dos lembretes (Plano 6);
  - o cartão "Metas da semana" não aparece até as Metas existirem.
- **D9. Navegação.**
  - O item Calendário do menu abre a Semana de hoje (antes do início do plano, a primeira semana).
  - A barra traz Semana (marcada), Mês, Ano, as setas, Esta semana e o sino:
    - **Mês** abre o calendário que já existe, e clicar num dia abre a semana dele (a promessa do D7 do Plano 3). O mesmo clique vale no Mês do Hoje;
    - **Ano** fica desabilitado, com a dica "Em breve";
    - as setas param no início e na data limite do plano.
  - Sem plano, a Semana mostra o estado vazio da tela, e "Montar grade" volta ao Hoje vazio, que tem o caminho para o assistente.
- **D10. Testes visuais.**
  - **Com teste visual, abaixo de 2%:**
    - "Semana", com o menu do dia aberto no sábado;
    - "Semana — editar, aplicar mudança";
    - "Semana — dois dias trocados", com o toast;
    - "Semana — vazio".
  - O que é de outra fatia fica mascarado (`mask`): a faixa das Metas da semana, o selo do sino e a linha "ENEM 2009 · 08:00" do cartão Simulado.
  - **O dono confere a olho:** "Semana — dia cheio", porque depende da rolagem; o dia de folga, que não tem tela; o arrastar com o mouse; e o menu da célula.
  - Localmente, os testes rodam com o Brave (`/tmp/claude-1000/s/045477508061/scratchpad/brave/visual.sh -g "Semana"`). Quando um falha no CI, as imagens da diferença ficam no artefato `diferencas-visuais-<sistema>`.

## Restrições globais

- Todas as do [Plano 1](2026-12-14-fundacao-e-spikes.md#restrições-globais), do [Plano 2](2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md#restrições-globais), do [Plano 3](2026-12-20-fatia-2-o-dia-se-reorganiza.md#restrições-globais) e do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; tipos TS gerados; sem `unwrap`/`expect` fora de testes; datas em `jiff::civil`; escrita só por operação com inversa, em `BEGIN IMMEDIATE`; cor só por variável do tema; teste primeiro; pronto = `scripts/portoes.sh` com código 0.
- **Uma matéria por bloco continua** ([decisão de 2026-12-20](../decisoes/2026-12-20-um-bloco-uma-materia.md)). A mudança de célula troca a matéria do bloco inteiro; nada aqui mistura matérias.
- **O arrasto entre blocos continua calculado** (D3 do Plano 3), e as tarefas presas continuam como estão, salvo D3 e D4.
- **O passado não muda:** nenhuma operação desta fatia mexe numa feita, e o núcleo recusa mudança em dia que passou ou em bloco de hoje que já começou (`Erro::DiaPassado`, `Erro::BlocoJaComecou`).
- **O efeito é a operação:** o efeito mostrado e o lote gravado saem da mesma função (`semana::operacoes`). A tela nunca calcula efeito.
- **Avisa, não bloqueia:** matéria que passa do próximo evento, bloco cheio por causa de tarefa presa.
- **Textos** em português do Brasil, com os nomes de dia, bloco e matéria como a pessoa os escreveu.
- **Toda ação nova se desfaz e se refaz:** trocar célula (nos três alcances), simulado, folga e troca de dias. Desfazer volta ao estado idêntico.

## Foco da revisão

1. **Fronteira da fase:** "Até o fim da fase" para no último dia da fase; "Daqui pra frente" entra na fase de Conteúdo seguinte, mas não na reta final; a fase seguinte com grade própria continua com a grade dela no "Até o fim" → testes nas tarefas 2 e 4.
2. **Semana com dias passados e hoje:** os dias passados mostram só as feitas, e o núcleo recusa mudá-los; hoje, o bloco que começou não muda; "hoje vira folga" com tarefas já feitas mantém as feitas → testes nas tarefas 3 e 4.
3. **Desfazer e refazer:** cada mudança, em especial um "Daqui pra frente" com um "Só esta semana" por cima, desfeitos um de cada vez, voltam ao estado idêntico; e um banco da versão 4 migra e continua desfazendo → testes nas tarefas 1 e 4.
4. **O efeito mostrado é o aplicado:** a mesma mudança dá o mesmo efeito no `alcances` e no `mudar_semana`, inclusive quando um bloco começa entre abrir a janela e aplicar (aí o núcleo recusa, e a janela diz por quê) → testes nas tarefas 4 e 5.
5. **Tarefas presas em dia mexido:** a presa do "Ficou de ontem" vai junto na troca de dias, é solta quando o dia vira folga, e continua no bloco quando a matéria do bloco muda; o tempo livre não aponta para dia de folga → testes nas tarefas 2 e 4.

---

### Tarefa 1: o que o banco guarda de novo (migração 5)

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{modelo,operacoes,tabelas,banco}.rs`.
- Testar: `crates/bosco-nucleo/tests/{tabelas,oplog,modelo}.rs`, com uma fixture nova: um banco da versão 4.

**Interfaces:**
- Produz:
  - `enum TipoDia { Normal, Simulado, Folga }` e `struct DiaEspecial { dia: Date, tipo: TipoDia }`;
  - `struct MudancaDeCelula { desde: Date, ate: Option<Date>, bloco: u8, conteudo: Conteudo }`, que vale nos dias com o mesmo dia da semana de `desde`, de `desde` até `ate`;
  - no `Plano`: `mudancas: Vec<MudancaDeCelula>`, em ordem de gravação, e `dias_especiais: Vec<DiaEspecial>`, em ordem de dia; os dois com `#[serde(default)]`;
  - as operações `MudarCelula(MudancaDeCelula)`, `DesfazerMudanca(MudancaDeCelula)` (tira a última igual) e `DefinirTipoDia { dia: Date, tipo: TipoDia }` (`Normal` tira o dia da lista), cada uma com a inversa;
  - os erros `MudancaInexistente`, `DiaPassado(Date)`, `BlocoJaComecou(u8)` e `DiaNaoTrocavel(Date)`;
  - a migração 5, com as tabelas `mudanca_de_celula (ordem, desde, ate, bloco, tipo, materia, texto)` (o conteúdo é guardado como na `celula`) e `dia_especial (dia, tipo)`; `VERSAO` passa a 5.

- [ ] **Passo 1: testes que falham:**
  - `banco_v4_migra`: a fixture da versão 4 abre, fica na versão 5, mantém o plano, as agendadas e o histórico, e o `desfazer` do último lote antigo funciona;
  - `ida_e_volta_das_tabelas`: um plano com mudanças (com e sem `ate`, de cada conteúdo) e dias especiais é gravado e lido igual, na mesma ordem;
  - `inversas_novas`: cada operação nova, aplicada e desfeita, volta ao estado idêntico; isso entra também na propriedade do `oplog`;
  - `desfazer_a_ultima_igual`: duas `MudarCelula` iguais e um `DesfazerMudanca` deixam uma;
  - `validar`: `MudarCelula` recusa bloco que não existe, matéria que não existe, `ate` antes de `desde` e `desde` fora do plano; `DefinirTipoDia` recusa dia fora do plano.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 2: o motor com mudanças e dias especiais

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/motor.rs`.
- Testar: `crates/bosco-nucleo/tests/{motor_regras,hoje,ontem}.rs`.

**Interfaces:**
- Consome: a tarefa 1.
- Produz:
  - `grade_do_dia` passa a receber o `Plano` e devolver `Cow<'a, [Celula]>`: a grade da fase com as `mudancas` que cobrem o dia, valendo a última. Num `DiaEspecial`, nada. Numa fase que não é de Conteúdo, as mudanças não valem. Todos os usos atuais (`encaixar`, `hoje`, `livres_da_semana`, `ocupadas`) passam por ela;
  - `Situacao` ganha `Folga` e `Simulado`; `situacao_do_dia` os devolve para um `DiaEspecial`;
  - `pub fn proximo_evento(plano: &Plano) -> (EventoRelevante, Date)`, com `enum EventoRelevante { RetaFinal, DataLimite }`: o início da primeira fase Só simulados, se houver; senão a data limite.

- [ ] **Passo 1: testes que falham:**
  - `so_esta_semana`: Química na terça à tarde, mudada para Física só em 12/01 → em 12/01 a tarde tem Física (o próximo assunto de Física), em 19/01 volta a ter Química, e o próximo assunto de Química passa para o bloco seguinte dela;
  - `daqui_pra_frente`: a mesma mudança sem `ate` → toda terça à tarde tem Física até a data limite, menos na reta final;
  - `ate_o_fim_da_fase`: com `ate` = fim da fase "Base" → a primeira terça da fase seguinte tem a grade dela;
  - `a_ultima_vale`: "daqui pra frente" Física e depois "só esta semana" Biologia em 19/01 → 19/01 tem Biologia, 26/01 tem Física;
  - `folga_sem_assunto`: 16/01 como Folga → nenhuma tarefa nova nesse dia, a fila anda para o próximo bloco da matéria, `hoje` em 16/01 tem `situacao = Folga`, e a agendada desse dia continua lá (soltar é da tarefa 4);
  - `especial_nao_e_tempo_livre`: um dia de Folga e um de Simulado nunca são o `tempo_livre` do "Ficou de ontem";
  - `proximo_evento`: com reta final → `(RetaFinal, início dela)`; sem → `(DataLimite, limite)`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam; o teste de 0,10 ms por encaixe continua abaixo de 50 ms com 50 mudanças no plano.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 3: a Semana no núcleo (leitura)

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/semana.rs`.
- Testar: `crates/bosco-nucleo/tests/semana.rs`.

**Interfaces:**
- Consome: a tarefa 2.
- Produz `pub fn semana(plano: &Plano, dia: Date, agora: DateTime) -> Semana` (`dia` é qualquer dia da semana):
  - `struct Semana { segunda: Date, numero: u32, total: u32, evento: EventoRelevante, semanas_ate_evento: u32, anterior: bool, seguinte: bool, blocos: Vec<String>, materias: Vec<MateriaDaSemana>, atividades_fixas: Vec<String>, dias: Vec<DiaDaSemana> }`;
  - `struct MateriaDaSemana { id: MateriaId, nome: String, cor: String, icone: String }`;
  - `struct DiaDaSemana { dia: Date, tipo: TipoDia, de_estudo: bool, passado: bool, hoje: bool, trocavel: bool, muda_tipo: bool, fase: Option<FaseDoDia>, celulas: Vec<CelulaDaSemana> }`;
  - `struct FaseDoDia { nome: String, fim: Date }`;
  - `struct CelulaDaSemana { bloco: u8, conteudo: Conteudo, editavel: bool, tarefas: Vec<TarefaDaSemana> }`;
  - `struct TarefaDaSemana { tarefa: Tarefa, nome: String, materia: String, materia_cor: String, materia_icone: String, feita: bool, presa: bool }`.

- [ ] **Passo 1: testes que falham:**
  - `semana_de_janeiro`: o plano do exemplo em 11/01/2027 → `numero = 2`, `total = 34`, `semanas_ate_evento = 33`, `evento = RetaFinal`, 7 dias de segunda a domingo, e o domingo com `de_estudo = false`;
  - `celulas_do_dia`: a terça traz um `CelulaDaSemana` por bloco, com a tarefa do motor em cada bloco de matéria; o bloco de Revisão vem sem tarefa; o bloco deixado pelo tempo livre vem vazio;
  - `passado_so_feitas`: na quarta, a segunda e a terça trazem só as feitas, com `editavel = false` e `trocavel = false`;
  - `hoje_bloco_comecado`: às 14:05, os blocos de hoje até a Tarde vêm `editavel = false`, a Noite `true`; hoje vem `muda_tipo = true` e `trocavel = false`;
  - `trocavel`: todos os dias de amanhã em diante, numa fase de Conteúdo, inclusive o dia livre; os dias da reta final não;
  - `presa_aparece`: uma agendada do "Ficou de ontem" vem na célula dela com `presa = true`;
  - `limites`: a semana do início não tem `anterior`, a da data limite não tem `seguinte`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 4: mudar a Semana no núcleo (operações e efeito)

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{semana,ontem}.rs` (o `Efeito` ganha um campo, e a comparação das previsões vira uma função que os dois usam).
- Testar: `crates/bosco-nucleo/tests/semana.rs`, `crates/bosco-nucleo/tests/ontem.rs` (que continua passando).

**Interfaces:**
- Consome: as tarefas 2 e 3.
- Produz:
  - `enum Alcance { SoEstaSemana, DaquiPraFrente, AteOFimDaFase }`;
  - `enum MudancaNaSemana { Celula { dia: Date, bloco: u8, conteudo: Conteudo, alcance: Alcance }, TipoDoDia { dia: Date, tipo: TipoDia }, TrocarDias { a: Date, b: Date } }`;
  - `pub fn operacoes(plano: &Plano, mudanca: &MudancaNaSemana, agora: DateTime) -> Result<Vec<Operacao>, Erro>`:
    - `Celula`: uma `MudarCelula` com o `ate` do alcance;
    - `TipoDoDia`: `DefinirTipoDia`, mais um `Desagendar` por tarefa presa do dia (D3);
    - `TrocarDias`: uma `MudarCelula` só daquele dia por bloco de cada dia, com o conteúdo do outro; `DefinirTipoDia` se os tipos diferem; e `Desagendar` + `Agendar` para cada presa, que vai para o outro dia no mesmo bloco e com os mesmos `minutos` (D4);
    - recusa com `DiaPassado`, `BlocoJaComecou` ou `DiaNaoTrocavel` (D2);
  - `pub fn comparar_previsoes(antes: &Plano, depois: &Plano, hoje: Date) -> Vec<Efeito>`: só as matérias cuja previsão mudou. O `ontem::efeito` passa a usá-la;
  - `Efeito` ganha `passa_do_evento: bool`, que compara com o `proximo_evento`;
  - `pub fn efeito(plano: &Plano, mudanca: &MudancaNaSemana, agora: DateTime) -> Result<Vec<Efeito>, Erro>`, que aplica `operacoes` numa cópia e chama `comparar_previsoes`;
  - `pub fn alcances(plano: &Plano, dia: Date, bloco: u8, conteudo: &Conteudo, agora: DateTime) -> Result<Vec<OpcaoDeAlcance>, Erro>`, com `struct OpcaoDeAlcance { alcance: Alcance, ate: Option<Date>, fase: Option<String>, efeitos: Vec<Efeito> }`. Sem fase no dia, não traz `AteOFimDaFase`.

- [ ] **Passo 1: testes que falham:**
  - `adiada_uma_semana`: terça 12/01 à tarde, de Química para Física, só esta semana → o efeito tem Química com `dias = 7` e Física com dias negativos;
  - `passa_do_evento`: a mesma troca "daqui pra frente", num plano apertado → Química com `passa_do_evento = true`;
  - `tres_alcances`: `alcances` traz as três opções; a de fase vem com `fase = "Base"` e `ate` = o fim dela; num dia depois da última fase, só duas;
  - `efeito_igual_ao_aplicado`: para cada `MudancaNaSemana` de exemplo, as previsões de `encaixar` depois de aplicar `operacoes` são as que `efeito` mostrou;
  - `passado_recusado`: mudar segunda 11/01 na quarta 13/01 → `DiaPassado`; o bloco de hoje que já começou → `BlocoJaComecou`; trocar com um dia da reta final → `DiaNaoTrocavel`; trocar quarta com o domingo livre → o domingo ganha os blocos e as matérias de quarta naquela semana, e a quarta fica livre;
  - `folga_solta_presa`: dia com uma agendada vira Folga → o lote tem o `Desagendar`; desfeito, a agendada volta;
  - `folga_hoje_mantem_feitas`: hoje às 14:05, com a tarefa da manhã feita, vira Folga → a feita continua, e as tarefas da tarde e da noite voltam às filas;
  - `troca_de_dias`: terça ↔ quinta → as matérias de cada bloco trocam; os assuntos seguem a ordem da fila; a presa de terça vai para quinta, no mesmo bloco; o tipo Simulado de sábado vai para terça numa troca terça ↔ sábado;
  - `desfazer_um_de_cada_vez`: "daqui pra frente" e depois "só esta semana" no mesmo bloco; desfazer o segundo volta ao estado depois do primeiro, e desfazer o primeiro volta ao original; refazer reaplica os dois.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 5: comandos do app

**Arquivos:**
- Modificar: `app/src-tauri/src/lib.rs`, `app/src-tauri/tauri.conf.json` (`dragDropEnabled: false`, D5), `app/src/bindings.ts` (gerado), `app/src-tauri/tests/comandos.rs`.

**Interfaces:**
- Consome: as tarefas 3 e 4.
- Produz, com o erro registrado no log como os outros:
  - Leitura: `semana(dia: Date, agora: DateTime) -> Semana` e `alcances(dia: Date, bloco: u8, conteudo: Conteudo, agora: DateTime) -> Vec<OpcaoDeAlcance>`;
  - Gravação: `mudar_semana(mudanca: MudancaNaSemana, agora: DateTime) -> Vec<Efeito>`. Grava o lote de `semana::operacoes` e devolve o efeito calculado com essas mesmas operações, para o cartão "Semana reorganizada".

- [ ] **Passo 1: testes que falham** em `tests/comandos.rs`, pelo IPC de teste:
  - `troca_de_celula_de_ponta_a_ponta`: `alcances` → `mudar_semana` com a opção marcada → `semana` mostra Física na terça à tarde, e `hoje` na terça também; `desfazer` → volta Química;
  - `folga_pelo_comando`: `mudar_semana(TipoDoDia Folga)` → `semana` traz o dia com `tipo = Folga`; `mes` não traz pontos nesse dia;
  - `troca_de_dias_pelo_comando`: `TrocarDias` → `semana` com os dois dias trocados; `desfazer` → volta;
  - `bloco_que_comeca`: `alcances` às 13:59 e `mudar_semana` às 14:00 no bloco da tarde → erro "Esse bloco já começou".
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar; o teste `gera_bindings_ts` regenera `bindings.ts`.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 6: a navegação entre Hoje e Calendário

**Arquivos:**
- Modificar: `app/src/main.tsx`, `app/src/telas/Casca.tsx`, `app/src/componentes/CalendarioDoMes.tsx`, `app/src/telas/escolher-tela.ts`, com os testes.

**Interfaces:**
- Produz: `Casca` ganha `ativo: 'Hoje' | 'Calendário'` e `aoNavegar(item)`; `CalendarioDoMes` ganha `aoEscolherDia(dia: string)`. A tela aberta fica num estado do `App` (sem biblioteca de rotas).

- [ ] **Passo 1: testes que falham** (Vitest):
  - clicar em Calendário marca o item e mostra a Semana; clicar em Hoje volta;
  - no Mês, clicar num dia abre a Semana desse dia (D9), e o foco vai para o título "Semana N";
  - os outros itens do menu continuam sem fazer nada.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam; os testes visuais existentes continuam abaixo de 2%.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 7: a tela Semana (leitura)

**Arquivos:**
- Criar: `app/src/telas/Semana.tsx`, `Semana.module.css`, `semana-do-banco.ts`, `semana-exemplo.ts` e `app/src/componentes/DiaDaSemana.tsx`, com testes.
- Modificar: as páginas de exemplo, com as cenas `semana` e `semana-vazio`; `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `semana`, `versao_dados`.

- [ ] **Passo 1: testes que falham** (Vitest):
  - a barra traz as pílulas "Semana 2 de 34", "11 a 17 de janeiro" e "33 semanas até a reta final", e os botões Semana (marcado), Mês, Ano (desabilitado, "Em breve"), as setas e Esta semana;
  - as setas chamam `semana` da semana vizinha e ficam desabilitadas fora do plano; Esta semana volta para a de hoje;
  - cada dia é uma região com nome ("Terça, 12 de janeiro"); hoje tem o destaque amarelo; o dia livre mostra "Livre" tracejado; o dia de Simulado mostra o cartão "Simulado"; o de Folga mostra "Folga";
  - cada tarefa é um cartão com a pílula da matéria, o nome do assunto e o ícone do bloco; Revisão mostra "Revisão livre", tracejado;
  - os dias passados não têm nada clicável;
  - o cartão "Semana reorganizada" não aparece sem mudança nesta sessão;
  - sem plano, aparece o vazio "Sem grade semanal", e "Montar grade" volta ao Hoje vazio;
  - uma mudança feita pela IA relê a semana (`versao_dados`).
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar seguindo "Semana" e "Semana — dia cheio": as colunas esticam na largura (handoff), e o dia cheio rola na página. Teste visual "Semana — vazio", abaixo de 2%.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 8: simulado, folga e troca de dias

**Arquivos:**
- Criar: `app/src/componentes/MenuDoDia.tsx`, com teste.
- Modificar: `app/src/telas/Semana.tsx`, `app/src/componentes/DiaDaSemana.tsx`, as páginas de exemplo (cenas `semana` com o menu do dia aberto e `semana-trocados`), `app/tests/{visual,semana}.spec.ts`.

**Interfaces:**
- Consome: `mudar_semana`, `semana`, `desfazer`.

- [ ] **Passo 1: testes que falham:**
  - (Vitest) clicar no nome do dia abre um `Popover` com "Sábado, 16 de janeiro", Dia normal, Simulado e Folga (o atual com o check) e "O Bosco reorganiza as matérias sozinho."; escolher chama `mudar_semana` com `TipoDoDia`; Esc fecha e o foco volta;
  - (Vitest) depois de gravar, o cartão "Semana reorganizada" mostra "Sábado virou simulado na semana 2: Química foi adiada 1 semana." com o efeito devolvido, e um toast traz Desfazer;
  - (Vitest) a alça do dia trocável é um botão "Trocar terça, 12 de janeiro com…"; Enter abre o menu com os outros dias trocáveis; escolher quinta chama `mudar_semana` com `TrocarDias`; o toast diz "Terça e quinta trocaram de lugar", com Desfazer, e é anunciado;
  - (Vitest) hoje e os dias passados não têm alça; o dia livre tem; os dias passados não abrem o menu do dia;
  - (Playwright, `semana.spec.ts`) arrastar a alça de terça sobre quinta com o mouse (`dragTo`) chama `mudar_semana` com `TrocarDias`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar como em D3, D4 e D5. Testes visuais "Semana" e "Semana — dois dias trocados", abaixo de 2%, com as máscaras de D10.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 9: trocar a matéria de um bloco

**Arquivos:**
- Criar: `app/src/componentes/MenuDaCelula.tsx` e `app/src/telas/modais/AplicarTroca.tsx`, com testes.
- Modificar: `app/src/telas/Semana.tsx`, `app/src/componentes/DiaDaSemana.tsx`, as páginas de exemplo (cena `semana-editar`), `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `alcances`, `mudar_semana`.

- [ ] **Passo 1: testes que falham** (Vitest):
  - clicar num cartão editável (ou no alvo do bloco vazio) abre o menu da célula com "Terça · Tarde", as matérias como pílulas (a atual com o anel), Revisão, Simulado, Livre e as atividades fixas que existem; "+ matéria" e "+ atividade fixa" desabilitados, com "Chega com a Configuração";
  - escolher Física abre "Aplicar a troca", com Química › Física, "terça 12 · tarde", e o cartão fica com o contorno grosso e o lápis;
  - as opções vêm de `alcances`: "Só esta semana" marcada; "Daqui pra frente" com "Toda terça à tarde vira Física."; "Até o fim da fase "Base"" com "Vale até 27 jun."; o efeito vermelho quando `passa_do_evento`, e a opção continua escolhível; o aviso Info mostra o efeito da marcada;
  - "Os dias que já passaram não mudam. Dá para desfazer depois." aparece embaixo;
  - Aplicar chama `mudar_semana` uma vez com o alcance marcado; Cancelar, Esc e o X não gravam nada e tiram o lápis;
  - se `mudar_semana` falha (o bloco começou), a janela mostra o erro e fica aberta;
  - o efeito em dias: 7 dias → "1 semana", 2 dias → "2 dias", negativo → "adianta".
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar como em D6 e D7: o menu como `Popover` logo abaixo da célula, e a janela como `Modal` encostado à direita. Teste visual "Semana — editar, aplicar mudança", abaixo de 2%.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 10: fechar a fatia

- [ ] Revisão final da branch inteira (subagent-driven-development, `references/final-review.md`), com `ponytail:ponytail-review` e `security-review`.
- [ ] O CI verde no Ubuntu e no Windows, e o instalador gerado.
- [ ] O dono confere a olho, no Linux, contra as imagens: "Semana — dia cheio", o dia de folga, o arrastar com o mouse, o menu da célula e o alvo do bloco vazio.
- [ ] Na máquina da cliente:
  - instalar por cima; o banco dela migra para a versão 5, e o app abre;
  - trocar o `bosco-mcp.exe` da Área de Trabalho pelo do pacote novo, porque o antigo recusa o banco da versão 5;
  - **célula:** trocar a matéria de um bloco de amanhã "só esta semana", ver o efeito, aplicar, conferir no Hoje do dia e desfazer;
  - **folga:** marcar um dia como folga; os assuntos dele vão para os dias seguintes; desfazer;
  - **troca:** arrastar um dia sobre outro com o mouse e depois pelo teclado; desfazer pelo toast.
- [ ] Atualizar `docs/sistema/` com o que esta fatia decidiu: D1 em [modelo de dados](../sistema/modelo-de-dados.md); D2, D6 e D7 em [edição em níveis](../sistema/edicao-em-niveis.md); D3 e D4 no [motor](../sistema/motor.md) e em [dia e tarefas](../sistema/dia-e-tarefas.md); D5 no [handoff](../design/HANDOFF.md) (a linha "Arrastar"). Escrever a nota da decisão em `docs/decisoes/` e trocar a tabela de fatias do [índice](../INDEX.md).

## Fora desta fatia

- Ferramentas do `bosco-mcp` para mudar a semana: a IA continua só com as de hoje.
- "Mês e ano" como tela própria (o botão Ano fica desabilitado).
- Metas da semana, sugestões de revisão, a prova do dia de simulado e o cronômetro.

## Perguntas abertas

1. ~~**Trocar com o domingo livre?**~~ Respondida pelo dono em 2026-12-22: pode trocar com qualquer dia, inclusive o dia livre (que não é necessariamente o domingo). Está em D2 e D4.
2. ~~**Na troca de dias, os assuntos vão junto?**~~ Resolvida com a decisão do dono de 2026-12-22 (a troca de dias também tem as três opções): trocam as matérias, e os assuntos seguem a fila. Está em D4.
3. ~~**Efeito em blocos ou em dias?**~~ Respondida pelo dono em 2026-12-22: os dois, como na tela. A matéria que perde tempo mostra a data e quanto atrasa em dias ou semanas ("Química é adiada 1 semana", "termina 3 nov"); a que ganha mostra quantos blocos ganha ("Física adianta 1 bloco"). O núcleo devolve as duas medidas. Está em D7.
4. ~~**A folga conta como tempo livre da semana?**~~ Respondida pelo dono em 2026-12-22: conta, a folga gasta o tempo livre daquela semana. Está em D3.
5. ~~**"Daqui pra frente" deve parar numa fase com grade própria?**~~ Respondida pelo dono em 2026-12-22: não para, vale até o fim do plano (ex.: trocar toda a grade da terça com a da quarta até o fim do planejamento). Está em D2.

Related: [Plano 3](2026-12-20-fatia-2-o-dia-se-reorganiza.md) · [Kit](2026-12-14-kit-claude-code.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Motor](../sistema/motor.md) · [Handoff](../design/HANDOFF.md) · [Fatia 2, decisões](../decisoes/2026-12-21-fatia-2-o-dia-se-reorganiza.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md)
