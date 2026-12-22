---
title: "Plano 4: fatia 3, a semana"
date: 2026-12-22
tags: [plano, nucleo, semana, edicao-em-niveis]
status: rascunho
---

# Plano 4: fatia 3, a semana

> **Rascunho, esperando o dono aprovar as decisões D1 a D10.** Nada daqui foi feito. As decisões que mudam o modelo de dados (D1) ou uma regra de `docs/sistema/` (D2, D3, D4) são do dono, pela regra do `CLAUDE.md`. As respostas do dono de 2026-12-22 já estão dentro delas.
>
> **Para agentes:** use superpowers:subagent-driven-development, com o prompt-modelo e o prompt de revisor do [kit](2026-12-14-kit-claude-code.md). Passos com `- [ ]`. Roda numa branch própria, criada pelo dono.

**Meta:** a pessoa abre o Calendário e vê a semana inteira: em cada dia, a tarefa de cada bloco. Ela troca a matéria de um bloco, ou troca dois dias de lugar arrastando um sobre o outro (ou pelo teclado), e escolhe até quando isso vale, vendo antes quanto cada matéria atrasa ou ganha. Ela marca um dia como simulado ou folga. Tudo se desfaz, e o passado não muda.

**Arquitetura:** o motor continua puro. A grade de cada dia passa a ser "a grade da fase, com as mudanças da pessoa por cima" (D1). Isso fica numa função só, `grade_do_dia`, que o Hoje, o encaixe, o tempo livre e o "Ficou de ontem" já usam. Assim, o que a Semana muda aparece no Hoje e no Mês sem código novo lá. Só gravam as escolhas da pessoa, em duas tabelas novas da migração 5, sempre por operação com inversa. O efeito antes de aplicar é calculado aplicando as mesmas operações numa cópia do plano, como o "Ficou de ontem" já faz.

**Ferramentas:** as do Plano 3. Nenhuma dependência nova, se D5 for aprovada: o arrasto usa o arrastar nativo do navegador, e o teclado usa o `Menu` do Mantine. Muda uma linha de configuração do Tauri (`dragDropEnabled: false`), com o motivo no pull request.

**Spec:** [edição em níveis](../sistema/edicao-em-niveis.md), [motor](../sistema/motor.md), [dia e tarefas](../sistema/dia-e-tarefas.md), [modelo de dados](../sistema/modelo-de-dados.md), [plano, fases e eventos](../sistema/plano-fases-eventos.md), [handoff](../design/HANDOFF.md) e [mapa das telas](../design/mapa-telas.md) (seções "Edição em níveis", "Célula da grade" e "Semana — dois dias trocados"). Telas em `docs/design/telas/`: "Semana", "Semana — dia cheio", "Semana — dois dias trocados", "Semana — editar, aplicar mudança" e "Semana — vazio". O menu da célula segue "Configuração — grade, escolher célula".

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

- **D1. O que o banco guarda de novo (muda o modelo de dados; migração 5).**
  - **Uma lista de mudanças na grade**, em ordem de gravação, com dois tipos:
    - **mudança de célula** (início, fim opcional, bloco, conteúdo): "neste bloco, nos dias da semana iguais ao do início, vale este conteúdo";
    - **troca de dias** (início, fim opcional, dois dias da semana): "a terça recebe o que a quinta da mesma semana teria, e a quinta recebe o que a terça teria". A troca é guardada como regra, não como cópia das células. Numa fase seguinte com grade própria, a terça recebe a quinta **da fase nova** (resposta B do dono).
  - **Os três alcances são o mesmo registro com fins diferentes:**
    - **Só esta semana:** termina no próprio dia (célula) ou no mais tarde dos dois dias (troca);
    - **Até o fim da fase:** termina no último dia da fase;
    - **Daqui pra frente:** sem fim. Vale até a data limite, e também na projeção depois dela, para a previsão não mudar de repente ali.
  - **Como o motor lê, semana a semana:** começa com a grade da fase de cada dia e aplica, na ordem em que foram gravadas, as mudanças que cobrem aquela semana.
    - A mudança de célula troca o conteúdo de um bloco. Se a grade da fase não tem aquela célula, ela passa a ter. Uma mudança de um bloco que não existe mais é ignorada.
    - A troca troca os dois dias inteiros, com o que já estiver neles, inclusive o fato de ser dia de estudo. Ela só vale numa semana em que os dois dias estão dentro do período dela.
    - **Vale a gravada por último.** Exemplo: "toda terça à tarde vira Física" e, depois, "terça e quinta trocam só esta semana". Nesta semana, a Física vai para a quinta.
    - Nada disso vale dentro de fase Só simulados ou Folga: a fase manda.
  - **Dia especial** (dia, tipo Simulado ou Folga): vale só naquela data, por cima de tudo. O dia normal não é gravado. O [modelo de dados](../sistema/modelo-de-dados.md) já previa o "Dia, com tipo".
  - **Operações novas, cada uma com a inversa:**
    - `MudarGrade`, cuja inversa, `DesfazerMudancaNaGrade`, tira a última mudança igual;
    - `DefinirTipoDia`, cuja inversa volta o tipo que o dia tinha.
    - O Desfazer do app é sempre do último lote. Por isso as mudanças saem na ordem inversa da gravação, e a ordem que decide quem vale volta igual.
    - O Histórico da fatia 4, se desfizer fora de ordem, precisa rever isso; a nota da decisão registra.
  - *Por que não:*
    - dividir a fase a cada "daqui pra frente" criaria fases que a pessoa não pediu, e mudar a grade da fase mudaria dias que já passaram;
    - copiar as células da troca para cada semana não daria a quarta da fase nova (B).
  - Um banco da versão 4 abre e migra sem perder nada. As operações antigas continuam legíveis.
- **D2. O que pode mudar, e desde quando (o passado não muda; muda uma regra).**
  - Dias que já passaram aparecem só com o que foi feito, sem nada clicável.
  - **Hoje:** só os blocos que ainda não começaram podem trocar de matéria. O bloco em andamento tem a Atual e o cronômetro.
  - **Marcar simulado ou folga:** de hoje em diante. "Hoje vai ser folga" é um pedido comum: o que já foi feito hoje continua feito.
  - **Trocar dois dias:** de amanhã em diante, entre quaisquer dois dias da mesma semana, inclusive um dia fora dos dias de estudo (decisão do dono: o dia livre não é necessariamente o domingo, e pode receber matérias, por exemplo para recuperar uma matéria atrasada). Os dois dias precisam estar numa fase de Conteúdo.
  - **"Até o fim da fase"** só aparece quando o dia (ou os dois dias da troca) está numa fase, e diz até quando vale ("Vale até 27 jun").
  - **"Daqui pra frente"** atravessa as fases de Conteúdo seguintes até a data limite, aplicado por cima da grade de cada fase.
  - **Desfazer depois da meia-noite** é aceito. As feitas não mudam; só o plano dos dias que passaram volta ao de antes. O "Ficou de ontem" já respondido não reabre, porque o `dia_resolvido` não muda.
- **D3. Simulado e folga (completa uma regra do motor).**
  - Os dois tipos de dia não recebem assunto, e os assuntos voltam às filas, como o [motor](../sistema/motor.md) já diz.
  - As **tarefas presas** daquele dia (do "Ficou de ontem" ou de um dia escolhido) são soltas no mesmo lote e voltam para a fila. O efeito mostra isso, e o Desfazer as prende de novo.
  - Esses dias nunca viram "próximo tempo livre": a pessoa acabou de dizer o que vai fazer neles.
  - **A folga gasta o tempo livre da semana; o simulado não** (decisões do dono, respostas C e anterior).
    - Contam os minutos dos blocos de matéria que a folga tirou, pela duração de cada bloco, como o tempo livre já conta.
    - O motor deixa livres nos outros dias só os minutos que faltarem.
    - Se a folga passa do tempo livre da semana, nenhum outro bloco fica livre. O que sobra não passa para a semana seguinte.
  - **"Hoje vira folga" com tarefas já feitas:** o Hoje mostra "Hoje é folga: nada planejado. Aproveite para descansar." e, embaixo, só os blocos com as feitas, riscadas. A Semana mostra a coluna da folga com as feitas em cima.
  - O dia de simulado diz, no Hoje, "Hoje é dia de simulado.".
  - **Na Semana:**
    - o dia de simulado mostra só o cartão "Simulado". A prova e o horário ("ENEM 2009 · 08:00") são da fatia dos Simulados;
    - a folga usa a coluna tracejada do dia livre, com "Folga" e o ícone `calendar-x`;
    - os dias da reta final mostram a coluna tracejada com "Reta final · só simulados" e o ícone `exam`, sem nada clicável.
    - Nenhum dos três tem tela; o dono confere a olho.
- **D4. Trocar dois dias: os assuntos vão junto (resposta A do dono).**
  - Soltar um dia sobre outro abre a mesma janela "Aplicar a troca" do D7, com "terça 12 ⇄ quinta 14" no topo e as três opções, "Só esta semana" marcada. É o mesmo caminho da troca de célula, porque a pessoa às vezes ajusta uma semana só e às vezes muda de ideia no meio do caminho.
  - **O que a pessoa vê:**
    - **Só esta semana:** os dois dias trocam de lugar inteiros, com os assuntos, como na tela "Semana — dois dias trocados". A terça recebe as matérias e os assuntos que a quinta teria (Geometria plana, Fermentação, Substâncias), e a quinta os da terça. As outras semanas não mudam;
    - **Até o fim da fase** e **Daqui pra frente:** toda semana, até o fim da fase ou até a data limite, a terça recebe a quinta daquela semana, com as matérias da grade em vigor naquela fase e os assuntos que a quinta teria.
  - **Como os assuntos vão junto:**
    - o motor encaixa os dias de cada semana na ordem "de origem": o dia trocado é encaixado na vez do dia de onde veio;
    - a fila de cada matéria anda na mesma ordem de antes, e a terça recebe exatamente os assuntos da quinta;
    - o tempo livre da semana segue a mesma ordem, então também vai junto com o dia.
  - *Por que não prender as tarefas* (uma tarefa presa por assunto, com os minutos daquela semana):
    - seriam dezenas de operações por troca;
    - tarefa presa não é arrastada entre blocos (D3 do Plano 3), e a Atrasada pararia de funcionar nesses dias;
    - no "daqui pra frente", os assuntos das semanas seguintes não iriam junto.
  - **Também vão junto, só nas duas datas mostradas e em qualquer alcance:**
    - as tarefas presas, para a outra data, no mesmo bloco e com a mesma duração;
    - o tipo do dia (simulado ou folga).
  - Com um dia livre, troca também o fato de ser dia de estudo: o dia livre ganha os blocos e as matérias, e o outro fica livre. Uma função só, `dia_de_estudo`, diz isso para todo o núcleo.
  - **Textos das opções:**
    - "Só esta semana — Terça 12 e quinta 14 trocam de lugar.";
    - "Até o fim da fase "Base" — Toda terça troca com a quinta, até 27 jun.";
    - "Daqui pra frente — Toda terça troca com a quinta, até 7 nov.".
    - Cada uma vem com o seu efeito.
  - Depois de aplicar, um toast diz "Terça e quinta trocaram de lugar", com Desfazer.
- **D5. Arrastar sem biblioteca nova.** O handoff deixou "biblioteca a escolher". Proposta:
  - com o mouse, o arrastar nativo do navegador (HTML5), pela alça ⠿ do dia;
  - pelo teclado e pelo leitor de tela, a alça é um botão "Trocar <terça, 12 de janeiro> com…", que abre um `Menu` do Mantine com os outros dias trocáveis;
  - no Windows, o WebView do Tauri engole o arrastar nativo enquanto `dragDropEnabled` está ligado. A janela passa a ter `dragDropEnabled: false`;
  - com isso, um arquivo solto na janela faria o WebView abrir o arquivo. O documento passa a recusar (`preventDefault` no `dragover` e no `drop`) todo arrasto que não sai de uma alça de dia. A importação da fatia 4 usa o seletor de arquivo, ou liga o seu próprio alvo;
  - **Alternativa:** `@dnd-kit/core` (licença MIT), que já tem teclado e anúncios. Custa uma dependência que precisa do OK do dono e do tamanho medido no pull request.
- **D6. O menu da célula nesta fatia.**
  - Segue o da tela "Configuração — grade, escolher célula": abre logo abaixo da célula, que ganha um anel.
  - Traz:
    - as matérias como pílulas, com a atual marcada pelo anel;
    - **Revisão**, **Simulado** (só aquele bloco) e **Livre**;
    - as **atividades fixas que já existem** nas grades dos dias da semana mostrada, pelo nome.
  - **"+ matéria"** e **"+ atividade fixa"** aparecem desabilitados, com a dica "Chega com a Configuração".
  - O bloco de Revisão mostra "Revisão livre", como na tela.
  - O bloco sem tarefa (tempo livre, matéria sem assunto ou sem célula) continua vazio, como na tela. Ele ganha um alvo clicável do tamanho do cartão, com o contorno tracejado só no hover e no foco.
  - O rodapé do menu diz "Ao aplicar, você escolhe até quando vale."
- **D7. "Aplicar a troca".**
  - A janela abre assim que a pessoa escolhe no menu, ou solta um dia sobre outro. A célula (ou os dois dias) fica com o contorno de 2,5 e o lápis enquanto a janela está aberta. Cancelar, Esc e o X não gravam nada. Uma troca por vez.
  - **Duas medidas, por matéria** (resposta do dono: "os dois, como na tela"). O núcleo devolve:
    - `dias`, a diferença da data de término;
    - `blocos`, a diferença de partes encaixadas de hoje até a véspera do próximo evento;
    - uma matéria entra no efeito se qualquer uma das duas mudou.
  - **Texto do efeito:**
    - quem perde (`dias` > 0 ou `blocos` < 0) mostra o tempo: "Química é adiada 1 semana" (semanas quando os dias são múltiplo de 7, senão dias), ou "Química não termina antes da reta final" quando não termina;
    - quem ganha blocos mostra os blocos: "Física adianta 1 bloco";
    - "Daqui pra frente", numa célula, começa com "Toda terça à tarde vira Física.";
    - quem passa do **próximo evento relevante** fica em vermelho: "Química termina 3 nov, depois da reta final.". A opção continua disponível;
    - o aviso Info da opção marcada traz no título o efeito de quem mais perde e, no corpo, "Ainda cabe: termina em 1º set, no limite da reta final." (quando sobra menos de uma semana) ou "Ainda cabe: termina em <dia>.", seguido de quem ganha.
  - O modal encosta à direita, como o handoff pede.
- **D8. Previsões na tela.** Na Semana, nesta fatia:
  - **As pílulas**, vindas do núcleo, com a semana começando na segunda, e `S(x)` = a segunda da semana de `x`:
    - **Antes da reta final:** "Semana N de M" = `(S(mostrada) − S(início)) / 7 + 1` de `(S(reta final) − S(início)) / 7`, e "K semanas até a reta final" = `(S(reta final) − S(mostrada)) / 7`, nunca menos que 0. No exemplo: 2 de 34, e 33;
    - **Na reta final, ou num plano sem ela:** M = `(S(limite) − S(início)) / 7 + 1`, e "K semanas até a data limite" = `(S(limite) − S(mostrada)) / 7`;
    - "11 a 17 de janeiro" sai da segunda e do domingo.
  - **O efeito de cada opção** no "Aplicar a troca" (D7).
  - **O cartão Info "Semana reorganizada"**, que mostra a última mudança feita na Semana e o efeito dela. Ele vale só enquanto o app está aberto:
    - célula: "Terça à tarde virou Física só nesta semana: Química foi adiada 1 semana." ("Toda terça à tarde virou Física", "… até 27 jun");
    - troca: "Terça e quinta trocaram de lugar só nesta semana: …" ("Toda terça troca com a quinta", "… até 27 jun");
    - tipo: "Sábado virou folga na semana 2: …";
    - sem matéria afetada: "… Nenhuma matéria mudou de data.";
    - o Desfazer (no toast ou Ctrl+Z) tira o cartão, e o Refazer não o traz de volta. A semana é relida depois dos dois.
  - A notificação do sino, que o motor também cita, fica para a fatia dos lembretes (Plano 6).
  - O cartão "Metas da semana" não aparece até as Metas existirem.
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
  - **Mascarado (`mask`)**, por ser de outra fatia: a faixa das Metas da semana, o selo do sino e a linha "ENEM 2009 · 08:00" do cartão Simulado.
  - **O dono confere a olho:**
    - "Semana — dia cheio", porque depende da rolagem;
    - o dia de folga e os dias da reta final, que não têm tela;
    - o arrastar com o mouse;
    - o menu da célula.
  - Localmente, os testes rodam com o script de testes visuais com o Brave, descrito em [docs/decisoes/2026-12-21-fatia-2-o-dia-se-reorganiza.md](../decisoes/2026-12-21-fatia-2-o-dia-se-reorganiza.md). Quando um falha no CI, as imagens da diferença ficam no artefato `diferencas-visuais-<sistema>`.

## Restrições globais

- Todas as do [Plano 1](2026-12-14-fundacao-e-spikes.md#restrições-globais), do [Plano 2](2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md#restrições-globais), do [Plano 3](2026-12-20-fatia-2-o-dia-se-reorganiza.md#restrições-globais) e do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; tipos TS gerados; sem `unwrap`/`expect` fora de testes; datas em `jiff::civil`; escrita só por operação com inversa, em `BEGIN IMMEDIATE`; cor só por variável do tema; teste primeiro; pronto = `scripts/portoes.sh` com código 0.
- **Uma matéria por bloco continua** ([decisão de 2026-12-20](../decisoes/2026-12-20-um-bloco-uma-materia.md)). A mudança de célula troca a matéria do bloco inteiro; nada aqui mistura matérias.
- **O arrasto entre blocos continua calculado** (D3 do Plano 3), e as tarefas presas continuam como estão, salvo D3 e D4.
- **O passado não muda:** nenhuma operação desta fatia mexe numa feita. O núcleo recusa mudança em dia que passou ou em bloco de hoje que já começou.
- **O efeito é a operação:** o efeito mostrado e o lote gravado saem da mesma função (`semana::operacoes`). A tela nunca calcula efeito.
- **Avisa, não bloqueia:** matéria que passa do próximo evento.
- **Textos** em português do Brasil, com os nomes de dia, bloco e matéria como a pessoa os escreveu.
- **Toda ação nova se desfaz e se refaz:** trocar célula e trocar dias (nos três alcances), simulado e folga. Desfazer volta ao estado idêntico.

## Foco da revisão

1. **Fronteira da fase:**
   - "Até o fim da fase" para no último dia da fase;
   - "Daqui pra frente" entra na fase de Conteúdo seguinte por cima da grade dela (a terça recebe a quarta da fase nova), mas não na reta final;
   - → testes nas tarefas 2 e 5.
2. **Semana com dias passados e hoje:**
   - os dias passados mostram só as feitas, e o núcleo recusa mudá-los;
   - hoje, o bloco que começou não muda;
   - "hoje vira folga" com tarefas feitas mantém as feitas;
   - desfazer depois da meia-noite;
   - → testes nas tarefas 2, 3 e 4.
3. **Desfazer e refazer:** as mudanças voltam ao estado idêntico, desfeitas uma de cada vez, em especial um "Daqui pra frente" com um "Só esta semana" e uma troca por cima. Um banco da versão 4 migra e continua desfazendo → testes nas tarefas 1 e 4.
4. **O efeito mostrado é o aplicado:** a mesma troca dá o mesmo efeito no `alcances` e no `mudar_semana`. Quando um bloco começa entre abrir a janela e aplicar, o núcleo recusa e a janela diz por quê → testes nas tarefas 5 e 6.
5. **Dias mexidos:**
   - a tarefa presa vai junto na troca e é solta na folga;
   - a folga gasta o tempo livre, e o simulado não;
   - o dia livre trocado vira dia de estudo no Hoje, no encaixe e no "Ficou de ontem";
   - → testes nas tarefas 2 e 4.

---

### Tarefa 1: o que o banco guarda de novo (migração 5)

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{modelo,operacoes,tabelas,banco}.rs`.
- Testar: `crates/bosco-nucleo/tests/{tabelas,oplog,modelo,importar}.rs`.
- Criar: `crates/bosco-nucleo/tests/fixtures/banco_v4.db`, gerada com o código de hoje, **antes** de mudar `VERSAO`, como foi feita a `banco_v3.db`.

**Interfaces:**
- Produz:
  - `enum TipoDia { Normal, Simulado, Folga }` e `struct DiaEspecial { dia: Date, tipo: TipoDia }`;
  - `enum MudancaNaGrade { Celula { desde: Date, ate: Option<Date>, bloco: u8, conteudo: Conteudo }, Troca { desde: Date, ate: Option<Date>, a: Weekday, b: Weekday } }`, com os dias da semana em número ISO, como em `Celula`;
  - no `Plano`, os dois com `#[serde(default)]`:
    - `mudancas: Vec<MudancaNaGrade>`, em ordem de gravação;
    - `dias_especiais: Vec<DiaEspecial>`, em ordem de dia;
  - as operações, cada uma com a inversa:
    - `MudarGrade(MudancaNaGrade)` e `DesfazerMudancaNaGrade(MudancaNaGrade)`, que tira a última igual;
    - `DefinirTipoDia { dia: Date, tipo: TipoDia }`, em que `Normal` tira o dia da lista;
  - os erros `MudancaInexistente`, `DiaPassado(Date)`, `BlocoJaComecou(u8)` e `DiaNaoTrocavel(Date)`, cada um com código (`mudanca_inexistente`, `dia_passado`, `bloco_ja_comecou`, `dia_nao_trocavel`) no mesmo lugar dos outros em `banco.rs`;
  - a migração 5, com duas tabelas, e `VERSAO` passa a 5:
    - `mudanca_na_grade (ordem, especie, desde, ate, bloco, tipo, materia, texto, dia_a, dia_b)`, com o conteúdo guardado como na `celula`;
    - `dia_especial (dia, tipo)`;
  - `tabelas::gravar` põe as duas tabelas novas na lista do `DELETE`;
  - `operacoes::importar` tira as mudanças e os dias especiais do estado antigo e grava os do plano importado.

- [ ] **Passo 1: testes que falham:**
  - `banco_v4_migra`: a fixture da versão 4 abre, fica na versão 5, mantém o plano, as agendadas e o histórico, e o `desfazer` do último lote antigo funciona;
  - `ida_e_volta_das_tabelas`: um plano com mudanças dos dois tipos (com e sem `ate`, de cada conteúdo) e dias especiais é gravado e lido igual, na mesma ordem;
  - `inversas_novas`: cada operação nova, aplicada e desfeita, volta ao estado idêntico; isso entra também na propriedade do `oplog`;
  - `desfazer_a_ultima_igual`: duas `MudarGrade` iguais e um `DesfazerMudancaNaGrade` deixam uma;
  - `validar`:
    - `MudarGrade` recusa bloco que não existe (na `Celula`), matéria que não existe, `ate` antes de `desde`, `desde` fora do plano e `Troca` com `a == b`;
    - `DefinirTipoDia` recusa dia fora do plano;
  - `importar_troca_tudo` (em `tests/importar.rs`): importar por cima de um plano com mudanças e dias especiais deixa só os do plano novo; desfazer devolve os antigos.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 2: o motor com mudanças, trocas e dias especiais

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{motor,ontem}.rs` (no `ontem.rs`, só a troca de `dia_ativo` por `dia_de_estudo`).
- Criar: `crates/bosco-nucleo/tests/fixtures/semana.json`, com o teste `fixture_semana`, que confere as datas abaixo.
- Testar: `crates/bosco-nucleo/tests/{motor_regras,hoje,ontem}.rs`.

**A fixture `semana.json`**, igual às telas. As outras tarefas do núcleo usam esta.
- Plano de 04/01/2027 (segunda) a 07/11/2027. Estuda de segunda a sábado; o domingo é livre. Tempo livre 0.
- Blocos: Manhã 06:00–10:50 (290 min), Tarde 14:00–16:30 (150), Noite 19:00–21:00 (120).
- Fases:
  - "Base", de 04/01 a 27/06, Conteúdo, grade G1;
  - "2º semestre", de 28/06 a 31/08, Conteúdo, grade G2;
  - "Reta final", de 01/09 a 07/11, Só simulados.
- G1, na ordem Manhã · Tarde · Noite:
  - Seg: Matemática · Física · atividade fixa "Treinamento";
  - Ter: Matemática · Química · Biologia;
  - Qua: Matemática · Revisão · Física;
  - Qui: Matemática · Biologia · Humanas;
  - Sex: Matemática · Humanas · (sem célula);
  - Sáb: Matemática · Física · Livre.
- G2: igual à G1, menos a quarta, que é Biologia · Revisão · Humanas.
- Filas, todos os assuntos de 1 bloco: Química com 30 ("Química 1" a "Química 30"), Física, Matemática, Biologia e Humanas com 200 cada.
- Com "hoje" em 11/01, Química fica só nas terças à tarde, de 12/01 a 03/08.

**Interfaces:**
- Consome: a tarefa 1.
- Produz:
  - **`grade_do_dia`** passa a receber o `Plano` e devolver `Cow<'a, [Celula]>`. Ela monta a semana do dia:
    - a grade da fase de cada dia;
    - as `mudancas` que cobrem a semana, na ordem gravada (D1);
    - nada num `DiaEspecial`.
    - Todos os usos (`encaixar`, `hoje`, `livres_da_semana`, `ocupadas`) passam por ela;
  - **`pub(crate) fn dia_de_estudo(plano: &Plano, dia: Date) -> bool`**: o dia da semana está nos `dias_ativos`, ou recebeu, por uma troca, um dia que está.
    - Substitui `dia_ativo` em `celulas_da_semana`, em `situacao_do_dia` e em `ontem::tempo_livre_da_semana`.
    - O tempo livre do "Ficou de ontem" também pula os dias especiais;
  - **`celulas_da_semana`**:
    - ordena as células pelo dia de origem (D4), depois pelo bloco;
    - desconta do tempo livre da semana os minutos dos blocos de matéria de cada dia de Folga (D3);
  - **`Situacao`** ganha `Folga` e `Simulado`. Num dia de Folga com feitas, o `hoje` traz só os blocos que têm feitas;
  - **`pub fn proximo_evento(plano: &Plano, hoje: Date) -> (EventoRelevante, Date)`**, com `enum EventoRelevante { RetaFinal, DataLimite }`:
    - o início da primeira fase Só simulados que ainda não começou em `hoje`;
    - senão, a data limite.

- [ ] **Passo 1: testes que falham** (na fixture, com hoje em 11/01):
  - **Mudança de célula:**
    - `so_esta_semana`: a terça 12/01 à tarde vira Física, com `ate = 12/01`. Em 12/01 a tarde tem o próximo assunto de Física, e em 19/01 tem "Química 1". Química passa a terminar em 10/08;
    - `daqui_pra_frente_e_projecao`: a mesma mudança sem `ate`. Nenhuma terça à tarde tem Química até a data limite, nem na projeção depois dela, e a reta final continua vazia;
    - `ate_o_fim_da_fase`: com `ate = 27/06`. A terça 29/06 à tarde volta a ter Química;
    - `celula_sem_grade_e_bloco_que_sumiu`: uma mudança na sexta à noite (sem célula na G1) para Física põe Física ali. Uma mudança no bloco 5 é ignorada;
  - **Troca de dias:**
    - `troca_so_esta_semana`: `Troca { desde: 12/01, ate: 14/01, a: Ter, b: Qui }`. Em 12/01 ficam Matemática · Biologia · Humanas, com os assuntos que 14/01 teria sem a troca, e 14/01 fica com os de 12/01. As semanas seguintes ficam iguais a sem a troca;
    - `troca_daqui_pra_frente_na_fase_nova`: `Troca { desde: 12/01, ate: None, a: Ter, b: Qua }`. A terça 19/01 tem Matemática · Revisão · Física (a quarta da Base). A terça 29/06 tem Biologia · Revisão · Humanas (a quarta da G2), e a quarta 30/06 tem Matemática · Química · Biologia;
    - `troca_com_dia_livre`: `Troca { desde: 13/01, ate: 17/01, a: Qua, b: Dom }`.
      - `dia_de_estudo(13/01) = false` e `dia_de_estudo(17/01) = true`;
      - o `hoje` de 13/01 tem `situacao = DiaLivre`, e o de 17/01 tem as tarefas de Matemática e Física da quarta (a Revisão não tem tarefa);
      - com uma tarefa aberta em 12/01, o "Ficou de ontem" às 08:00 de 13/01 dá `tempo_livre = (13/01, 0)`;
    - `a_ultima_vale`: "toda terça à tarde vira Física" e depois `Troca` terça ↔ quinta só esta semana. A quinta 14/01 à tarde tem Física, e a terça 12/01 à tarde tem Biologia;
  - **Dias especiais:**
    - `folga_sem_assunto`: 16/01 como Folga. Nenhuma tarefa nova nesse dia, e a fila anda para o próximo bloco da matéria. O `hoje` em 16/01 tem `situacao = Folga`, e a agendada desse dia continua lá (soltar é da tarefa 4);
    - `folga_gasta_o_tempo_livre`, na semana de 11/01, com tempo livre de 600 min:
      - sem folga, os livres são Sex manhã, Sex tarde, Sáb manhã e Sáb tarde;
      - com folga no sábado (440 min de matéria), só Sex manhã e Sex tarde;
      - com simulado no sábado, Qui tarde, Qui noite, Sex manhã e Sex tarde;
      - com tempo livre de 240 min e folga no sábado, nenhum;
    - `folga_hoje_com_feitas`: hoje às 14:05, com a tarefa da manhã feita e o dia como Folga. O `hoje` tem `situacao = Folga` e só o bloco da Manhã, com a feita;
    - `especial_nao_e_tempo_livre`: um dia de Folga e um de Simulado nunca são o `tempo_livre` do "Ficou de ontem";
  - **`proximo_evento`:**
    - em 11/01, `(RetaFinal, 01/09)`;
    - em 15/09, `(DataLimite, 07/11)`;
    - num plano sem reta final, `(DataLimite, limite)`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam. `cargo bench --bench encaixe`, no plano ENEM Medicina com 50 mudanças na grade, dá média abaixo de 50 ms; o número vai no pull request.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 3: a Semana no núcleo (leitura)

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/semana.rs`.
- Testar: `crates/bosco-nucleo/tests/semana.rs`.

**Interfaces:**
- Consome: a tarefa 2.
- Produz `pub fn semana(plano: &Plano, dia: Date, agora: DateTime) -> Semana`, em que `dia` é qualquer dia da semana:
  - `struct Semana { segunda: Date, numero: u32, total: u32, evento: EventoRelevante, semanas_ate_evento: u32, anterior: bool, seguinte: bool, blocos: Vec<String>, materias: Vec<MateriaDaSemana>, atividades_fixas: Vec<String>, dias: Vec<DiaDaSemana> }`:
    - os números seguem as fórmulas do D8, com `proximo_evento(plano, agora.date())`;
    - `atividades_fixas` vem das grades dos sete dias, já com as mudanças, sem repetir;
  - `struct MateriaDaSemana { id: MateriaId, nome: String, cor: String, icone: String }`;
  - `struct DiaDaSemana { dia: Date, tipo: TipoDia, de_estudo: bool, reta_final: bool, passado: bool, hoje: bool, trocavel: bool, muda_tipo: bool, fase: Option<FaseDoDia>, celulas: Vec<CelulaDaSemana> }`, com `de_estudo` vindo de `dia_de_estudo`;
  - `struct FaseDoDia { nome: String, fim: Date }`;
  - `struct CelulaDaSemana { bloco: u8, conteudo: Conteudo, editavel: bool, tarefas: Vec<TarefaDaSemana> }`. O bloco sem célula vem com `Conteudo::Livre`;
  - `struct TarefaDaSemana { tarefa: Tarefa, nome: String, materia: String, materia_cor: String, materia_icone: String, feita: bool, presa: bool }`.

- [ ] **Passo 1: testes que falham** (na fixture):
  - `semana_de_janeiro`: em 11/01, `numero = 2`, `total = 34`, `semanas_ate_evento = 33` e `evento = RetaFinal`. Vêm 7 dias, de segunda a domingo, e o domingo com `de_estudo = false`;
  - `na_reta_final`: em 15/09, `evento = DataLimite`, `total = 44` e `semanas_ate_evento = 7`. Os dias vêm com `reta_final = true`;
  - `celulas_do_dia`: a terça traz um `CelulaDaSemana` por bloco, com "Química 1" na tarde. A Revisão de quarta vem sem tarefa, e a sexta à noite vem com `Livre`. Com tempo livre de 600 min, a Sex manhã vem vazia;
  - `passado_so_feitas`: na quarta, a segunda e a terça trazem só as feitas, com `editavel = false` e `trocavel = false`;
  - `hoje_bloco_comecado`: às 14:05, os blocos de hoje até a Tarde vêm com `editavel = false` e a Noite com `true`. Hoje vem com `muda_tipo = true` e `trocavel = false`;
  - `trocavel`: todos os dias de amanhã em diante numa fase de Conteúdo, inclusive o domingo livre; os dias da reta final não;
  - `presa_aparece`: uma agendada do "Ficou de ontem" vem na célula dela, com `presa = true`;
  - `limites`: a semana do início não tem `anterior`, e a da data limite não tem `seguinte`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 4: as operações da Semana e as recusas

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/semana.rs`.
- Testar: `crates/bosco-nucleo/tests/semana.rs`.

**Interfaces:**
- Consome: as tarefas 2 e 3.
- Produz:
  - `enum Alcance { SoEstaSemana, DaquiPraFrente, AteOFimDaFase }`;
  - `enum Troca { Celula { dia: Date, bloco: u8, conteudo: Conteudo }, Dias { a: Date, b: Date } }`;
  - `enum MudancaNaSemana { Troca { troca: Troca, alcance: Alcance }, TipoDoDia { dia: Date, tipo: TipoDia } }`;
  - **`pub fn operacoes(plano: &Plano, mudanca: &MudancaNaSemana, agora: DateTime) -> Result<Vec<Operacao>, Erro>`**:
    - **Célula:** um `MudarGrade(Celula)` com `desde = dia` e `ate` = o dia, o fim da fase ou nenhum;
    - **Dias:** um `MudarGrade(Troca)` com:
      - `desde` = o mais cedo dos dois, e `a`, `b` = os dias da semana deles;
      - `ate` = o mais tarde dos dois, o fim da fase (só se os dois estão na mesma fase) ou nenhum;
      - mais `Desagendar` + `Agendar` para cada tarefa presa das duas datas, que vai para a outra data no mesmo bloco, com os mesmos `minutos`;
      - mais `DefinirTipoDia` nas duas datas, se os tipos diferem;
    - **Tipo do dia:** um `DefinirTipoDia`, mais um `Desagendar` por tarefa presa do dia (D3);
    - **Recusas:** `DiaPassado`, `BlocoJaComecou` ou `DiaNaoTrocavel` (D2). Com `AteOFimDaFase` sem fase em comum, `DiaNaoTrocavel`.

- [ ] **Passo 1: testes que falham** (na fixture):
  - `forma_das_operacoes`: terça 12/01 ↔ quinta 14/01, daqui pra frente, dá exatamente `[MudarGrade(Troca { desde: 12/01, ate: None, a: Ter, b: Qui })]`. A célula de terça à tarde, até o fim da fase, dá `[MudarGrade(Celula { desde: 12/01, ate: Some(27/06), bloco: 1, conteudo: Materia(Física) })]`;
  - `passado_recusado`, na quarta 13/01:
    - mudar a segunda 11/01 dá `DiaPassado`;
    - o bloco de hoje que já começou dá `BlocoJaComecou`;
    - trocar com um dia da reta final dá `DiaNaoTrocavel`;
    - trocar hoje dá `DiaNaoTrocavel`;
  - `folga_solta_presa`: um dia com uma agendada vira Folga. O lote tem o `Desagendar`; desfeito, a agendada volta;
  - `folga_hoje_mantem_feitas`: hoje às 14:05, com a tarefa da manhã feita, o dia vira Folga. A feita continua, e as tarefas da tarde e da noite voltam às filas;
  - `troca_leva_presa_e_tipo`: terça ↔ sábado, daqui pra frente, com uma presa na terça 12/01 e o sábado 16/01 como Simulado:
    - a presa vai para 16/01, no mesmo bloco;
    - 12/01 fica Simulado e 16/01 fica Normal;
    - uma presa na terça 19/01 não muda;
  - `desfazer_um_de_cada_vez`: "daqui pra frente" numa célula, depois uma troca só esta semana, depois "só esta semana" na mesma célula. Desfazer cada um volta ao estado anterior idêntico, e refazer reaplica os três;
  - `desfazer_depois_da_meia_noite`: em 13/01, aplicar a troca quinta 14/01 ↔ sexta 15/01 só esta semana; com `dia_resolvido = 14/01`, desfazer em 15/01. As feitas ficam iguais, e o `ficou_de_ontem` continua `None`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 5: o efeito e os alcances

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{semana,ontem,motor}.rs`.
- Testar: `crates/bosco-nucleo/tests/semana.rs`. O `crates/bosco-nucleo/tests/ontem.rs` continua passando sem mudar o que ele espera.

**Interfaces:**
- Consome: a tarefa 4.
- Produz:
  - **`Efeito`** ganha:
    - `blocos: i32`: partes encaixadas de hoje até a véspera do próximo evento, depois menos antes;
    - `passa_do_evento: bool`: `termina` vazio, ou depois do último dia que ainda recebe assunto antes do evento (a véspera da reta final, ou a data limite);
    - `apertada: bool`: termina antes do evento, mas com menos de 7 dias de sobra;
  - **`pub fn comparar_previsoes(antes: &Plano, depois: &Plano, hoje: Date, materias: &BTreeSet<MateriaId>) -> Vec<Efeito>`**, um por matéria do conjunto, mesmo as que não mudaram:
    - o `ontem::efeito` passa as matérias das escolhas e continua devolvendo `Efeitos { efeitos, tempo_livre }`, inclusive o "Matemática não atrasa";
    - a Semana passa todas e guarda só as que mudaram em `dias` ou em `blocos`;
  - **`pub fn efeito(plano: &Plano, mudanca: &MudancaNaSemana, agora: DateTime) -> Result<Vec<Efeito>, Erro>`**, que aplica `operacoes` numa cópia;
  - **`pub fn alcances(plano: &Plano, troca: &Troca, agora: DateTime) -> Result<Vec<OpcaoDeAlcance>, Erro>`**, com `struct OpcaoDeAlcance { alcance: Alcance, ate: Date, fase: Option<String>, efeitos: Vec<Efeito> }`:
    - `ate` é só para o texto: o dia, o fim da fase ou a data limite;
    - sem fase em comum, não traz `AteOFimDaFase`.

- [ ] **Passo 1: testes que falham** (na fixture, com hoje em 11/01):
  - `adiada_uma_semana`: terça 12/01 à tarde, de Química para Física, só esta semana:
    - Química com `dias = 7`, `blocos = 0`, `termina = 10/08` e `passa_do_evento = false`;
    - Física com `blocos = 1`;
  - `passa_do_evento`, na mesma célula:
    - daqui pra frente: Química com `termina = None`, `blocos = −30` e `passa_do_evento = true`;
    - até o fim da fase: Química com `termina = 21/03/2028`, `blocos = −20` e `passa_do_evento = true`;
  - `apertada`: com 33 assuntos de Química, só esta semana. Química vai de 24/08 a 31/08, com `apertada = true` e `passa_do_evento = false`;
  - `tres_alcances`:
    - `alcances` da célula traz as três opções. A de fase vem com `fase = "Base"` e `ate = 27/06`, e a de "daqui pra frente" com `ate = 07/11`;
    - uma troca de sexta 25/06 com segunda 28/06 não é na mesma semana: `DiaNaoTrocavel`;
    - numa cópia da fixture com a Base terminando na quarta 23/06, a troca terça 22/06 ↔ quinta 24/06 traz só duas opções;
  - `efeito_igual_ao_aplicado`: para seis mudanças (a célula nos três alcances, folga, simulado e terça ↔ quinta só esta semana):
    - o `encaixar` depois de aplicar `operacoes` dá, para cada matéria do efeito, exatamente o `termina` mostrado;
    - as matérias fora do efeito têm a previsão igual à de antes;
  - `ontem_traz_quem_nao_muda`: na fixture, uma tarefa de Química aberta em 12/01 e respondida em 13/01. Com `TempoLivre` (o domingo 17/01), o efeito ainda traz Química, com `dias = 0`; com `FilaAnda`, com `dias = 7`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 6: comandos do app

**Arquivos:**
- Modificar:
  - `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado) e `app/src-tauri/tests/comandos.rs`;
  - os literais de `Efeito`, que ganham os campos novos, em `app/src/exemplo.tsx`, `app/src/exemplo-hoje.tsx` e `app/src/telas/modais/FicouDeOntem.test.tsx`;
  - as frases do Hoje para as situações novas, em `app/src/telas/hoje-do-banco.ts` (`FRASES`) e no teste dele.

**Interfaces:**
- Consome: as tarefas 2 a 5.
- Produz, com o erro registrado no log como os outros:
  - **Leitura:** `semana(dia: Date, agora: DateTime) -> Semana` e `alcances(troca: Troca, agora: DateTime) -> Vec<OpcaoDeAlcance>`;
  - **Gravação:** `mudar_semana(mudanca: MudancaNaSemana, agora: DateTime) -> Vec<Efeito>`.
    - Monta o lote dentro de `Banco::aplicar_montando`, com o plano lido na mesma transação;
    - devolve o efeito calculado com esse plano e essas operações, para o cartão "Semana reorganizada";
  - `FRASES` ganha `Folga: 'Hoje é folga: nada planejado. Aproveite para descansar.'` e `Simulado: 'Hoje é dia de simulado.'`.

- [ ] **Passo 1: testes que falham:**
  - (em `tests/comandos.rs`, pelo IPC de teste):
    - `troca_de_celula_de_ponta_a_ponta`: `alcances` e depois `mudar_semana` com a opção marcada. A `semana` mostra Física na terça à tarde, e o `hoje` de terça também; `desfazer` volta Química;
    - `folga_pelo_comando`: `mudar_semana(TipoDoDia Folga)`. A `semana` traz o dia com `tipo = Folga`, e o `mes` não traz pontos nesse dia;
    - `troca_de_dias_pelo_comando`: `Troca::Dias` só esta semana. A `semana` traz a terça com os assuntos da quinta; `desfazer` volta;
    - `bloco_que_comeca`: `alcances` às 13:59 e `mudar_semana` às 14:00 no bloco da tarde dão o código `bloco_ja_comecou`;
  - (Vitest) cada frase nova de `FRASES` aparece no Hoje com a situação dela.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar; o teste `gera_bindings_ts` regenera `bindings.ts`.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 7: a tela Semana (leitura)

**Arquivos:**
- Criar: `app/src/telas/Semana.tsx`, `Semana.module.css`, `semana-do-banco.ts`, `semana-exemplo.ts` e `app/src/componentes/DiaDaSemana.tsx`, com testes.
- Modificar: `app/src/telas/Casca.tsx`; as páginas de exemplo, com as cenas `semana` e `semana-vazio`; `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `semana`, `versao_dados`.
- Produz:
  - `Casca` ganha `acoes?: ReactNode`, que substitui os atalhos do Hoje quando vem, e `larga?: boolean`, que estica a coluna (handoff: a Semana estica, o Hoje fica em 920);
  - `semana-do-banco.ts` traz `fraseDaRecusa(codigo)`, como em `ficou-de-ontem.ts`:
    - `dia_passado` → "Esse dia já passou: o passado não muda.";
    - `bloco_ja_comecou` → "Esse bloco já começou: escolha um bloco que ainda não começou.";
    - `dia_nao_trocavel` → "Esse dia não pode ser trocado.".

- [ ] **Passo 1: testes que falham** (Vitest):
  - a barra traz as pílulas "Semana 2 de 34", "11 a 17 de janeiro" e "33 semanas até a reta final", e os botões Semana (marcado), Mês, Ano (desabilitado, "Em breve"), as setas e Esta semana;
  - as setas chamam `semana` da semana vizinha e ficam desabilitadas fora do plano; Esta semana volta para a de hoje;
  - cada dia é uma região com nome ("Terça, 12 de janeiro"), e hoje tem o destaque amarelo. O dia livre mostra "Livre" tracejado, o de Simulado o cartão "Simulado", o de Folga "Folga", e o da reta final "Reta final · só simulados";
  - cada tarefa é um cartão com a pílula da matéria, o nome do assunto e o ícone do bloco. A Revisão mostra "Revisão livre", tracejada;
  - os dias passados não têm nada clicável;
  - o cartão "Semana reorganizada" não aparece sem mudança nesta sessão;
  - sem plano, aparece o vazio "Sem grade semanal", e "Montar grade" volta ao Hoje vazio;
  - uma mudança feita pela IA relê a semana (`versao_dados`);
  - `fraseDaRecusa` devolve as três frases acima.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar seguindo "Semana" e "Semana — dia cheio": as colunas esticam na largura, e o dia cheio rola na página. Teste visual "Semana — vazio", abaixo de 2%.
- [ ] **Passo 4:** passam; os testes visuais do Hoje continuam abaixo de 2%.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 8: a navegação entre Hoje e Calendário

**Arquivos:**
- Modificar: `app/src/main.tsx`, `app/src/telas/Casca.tsx`, `app/src/componentes/CalendarioDoMes.tsx` e `app/src/telas/escolher-tela.ts`, com os testes.

**Interfaces:**
- Consome: a tarefa 7.
- Produz:
  - `Casca` ganha `ativo: 'Hoje' | 'Calendário'` e `aoNavegar(item)`;
  - `CalendarioDoMes` ganha `aoEscolherDia(dia: string)`;
  - a tela aberta fica num estado do `App`, sem biblioteca de rotas.

- [ ] **Passo 1: testes que falham** (Vitest):
  - clicar em Calendário marca o item e mostra a Semana; clicar em Hoje volta;
  - no Mês (do Hoje e da Semana), clicar num dia abre a Semana desse dia (D9), e o foco vai para o título "Semana N";
  - os outros itens do menu continuam sem fazer nada.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar.
- [ ] **Passo 4:** passam; os testes visuais existentes continuam abaixo de 2%.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 9: trocar a matéria de um bloco ("Aplicar a troca")

**Arquivos:**
- Criar: `app/src/componentes/MenuDaCelula.tsx` e `app/src/telas/modais/AplicarTroca.tsx`, com testes. A janela serve à célula e aos dias.
- Modificar: `app/src/telas/Semana.tsx`, `app/src/componentes/DiaDaSemana.tsx`, as páginas de exemplo (cena `semana-editar`) e `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `alcances`, `mudar_semana`.

- [ ] **Passo 1: testes que falham** (Vitest):
  - **O menu:** clicar num cartão editável (ou no alvo do bloco vazio) abre o menu da célula com:
    - "Terça · Tarde" e as matérias como pílulas, com a atual marcada pelo anel;
    - Revisão, Simulado, Livre e as atividades fixas que existem;
    - "+ matéria" e "+ atividade fixa" desabilitados, com "Chega com a Configuração";
  - **A janela:** escolher Física abre "Aplicar a troca", com Química › Física e "terça 12 · tarde". O cartão fica com o contorno grosso e o lápis;
  - **As opções** vêm de `alcances`:
    - "Só esta semana", marcada;
    - "Daqui pra frente", com "Toda terça à tarde vira Física.";
    - "Até o fim da fase "Base"", com "Vale até 27 jun.";
    - o efeito fica vermelho quando `passa_do_evento`, e a opção continua escolhível;
  - **O aviso Info**, com o efeito de exemplo Química `{ dias: 7, blocos: 0, termina: '2027-09-01', apertada: true }` e Física `{ dias: -2, blocos: 1 }`: o título "Química é adiada 1 semana" e o corpo "Ainda cabe: termina em 1º set, no limite da reta final. Física adianta 1 bloco.";
  - **Os textos do efeito:**
    - 7 dias → "1 semana", 2 dias → "2 dias";
    - `blocos` positivo → "adianta N bloco(s)";
    - `termina` vazio → "não termina antes da reta final";
  - "Os dias que já passaram não mudam. Dá para desfazer depois." aparece embaixo;
  - **Os botões:**
    - Aplicar chama `mudar_semana` uma vez, com o alcance marcado;
    - Cancelar, Esc e o X não gravam nada e tiram o lápis;
    - se `mudar_semana` falha (o bloco começou), a janela mostra a frase de `fraseDaRecusa` e fica aberta;
  - **O cartão "Semana reorganizada"** depois de aplicar: "Terça à tarde virou Física só nesta semana: Química foi adiada 1 semana; Física adianta 1 bloco."; Desfazer o tira.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar como em D6 e D7: o menu como `Popover` logo abaixo da célula, e a janela como `Modal` encostado à direita. Teste visual "Semana — editar, aplicar mudança", abaixo de 2%.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 10: simulado, folga e troca de dias

**Arquivos:**
- Criar: `app/src/componentes/MenuDoDia.tsx`, com teste.
- Modificar:
  - `app/src/telas/Semana.tsx` e `app/src/componentes/DiaDaSemana.tsx`;
  - `app/src/main.tsx` (a recusa de arrasto do D5) e `app/src-tauri/tauri.conf.json` (`dragDropEnabled: false`);
  - as páginas de exemplo (cenas `semana`, com o menu do dia aberto, e `semana-trocados`) e `app/tests/{visual,semana}.spec.ts`.

**Interfaces:**
- Consome: `mudar_semana`, `alcances`, `semana`, `desfazer` e a janela da tarefa 9.

- [ ] **Passo 1: testes que falham:**
  - (Vitest) **O menu do dia:**
    - clicar no nome do dia abre um `Popover` com "Sábado, 16 de janeiro", Dia normal, Simulado e Folga (o atual com o check) e "O Bosco reorganiza as matérias sozinho.";
    - escolher chama `mudar_semana` com `TipoDoDia`, sem janela;
    - Esc fecha, e o foco volta;
  - (Vitest) depois de gravar, o cartão mostra "Sábado virou simulado na semana 2: Química foi adiada 1 semana.", e um toast traz Desfazer;
  - (Vitest) **A troca pelo teclado:**
    - a alça do dia trocável é um botão "Trocar terça, 12 de janeiro com…";
    - Enter abre o menu com os outros dias trocáveis;
    - escolher quinta abre "Aplicar a troca", com "terça 12 ⇄ quinta 14" e as três opções do D4;
    - Aplicar chama `mudar_semana` com `Troca::Dias` e o alcance marcado. O toast diz "Terça e quinta trocaram de lugar", com Desfazer, e é anunciado;
  - (Vitest) hoje e os dias passados não têm alça, e o dia livre tem. Os dias passados não abrem o menu do dia;
  - (Vitest) um `drop` de arquivo (`dataTransfer.types` com `Files`) no documento fica com `defaultPrevented = true`;
  - (Playwright, `semana.spec.ts`) arrastar a alça de terça sobre quinta com o mouse (`dragTo`) abre "Aplicar a troca" para os dois dias.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3:** implementar como em D3, D4 e D5. Testes visuais "Semana" e "Semana — dois dias trocados", abaixo de 2%, com as máscaras do D10.
- [ ] **Passo 4:** passam.
- [ ] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 11: fechar a fatia

- [ ] Revisão final da branch inteira (subagent-driven-development, `references/final-review.md`), com `ponytail:ponytail-review` e `security-review`.
- [ ] O CI verde no Ubuntu e no Windows, e o instalador gerado.
- [ ] O dono confere a olho, no Linux, contra as imagens:
  - "Semana — dia cheio";
  - o dia de folga e os dias da reta final;
  - o arrastar com o mouse;
  - o menu da célula e o alvo do bloco vazio.
- [ ] Na máquina da cliente:
  - instalar por cima; o banco dela migra para a versão 5, e o app abre;
  - trocar o `bosco-mcp.exe` da Área de Trabalho pelo do pacote novo, porque o antigo recusa o banco da versão 5;
  - **célula:** trocar a matéria de um bloco de amanhã "só esta semana", ver o efeito, aplicar, conferir no Hoje do dia e desfazer;
  - **folga:** marcar um dia como folga; os assuntos dele vão para os dias seguintes; desfazer;
  - **troca:** arrastar um dia sobre outro com o mouse, aplicar "só esta semana" e conferir que os assuntos foram junto; repetir pelo teclado com "daqui pra frente"; desfazer;
  - **arquivo:** arrastar um arquivo do Explorador para a janela. Nada acontece.
- [ ] Atualizar `docs/sistema/` com o que esta fatia decidiu:
  - D1 em [modelo de dados](../sistema/modelo-de-dados.md);
  - D2, D4, D6 e D7 em [edição em níveis](../sistema/edicao-em-niveis.md). A troca de dias passa a ter as três opções, e a linha "uma mudança que vale para o resto do ano é feita criando uma fase" é reescrita: o "daqui pra frente" agora atravessa as fases;
  - D3 e D4 no [motor](../sistema/motor.md) e em [dia e tarefas](../sistema/dia-e-tarefas.md);
  - D5 no [handoff](../design/HANDOFF.md), na linha "Arrastar";
  - no [glossário](../sistema/glossario.md): **dia de folga** (um dia marcado na Semana; gasta o tempo livre), **fase Folga** (um trecho inteiro), **dia livre** (fora dos dias de estudo), **tempo livre** (minutos por semana sem assunto novo), **mudança de célula** e **dias trocados**.
- [ ] Escrever a nota da decisão em `docs/decisoes/`, com o aviso sobre a ordem do Desfazer (D1), e trocar a tabela de fatias do [índice](../INDEX.md).

## Fora desta fatia

- Ferramentas do `bosco-mcp` para mudar a semana: a IA continua só com as de hoje.
- "Mês e ano" como tela própria (o botão Ano fica desabilitado).
- Metas da semana, sugestões de revisão, a prova do dia de simulado e o cronômetro.

## Perguntas abertas

1. ~~**Trocar com o domingo livre?**~~ Respondida pelo dono em 2026-12-22: pode trocar com qualquer dia, inclusive o dia livre, que não é necessariamente o domingo. Está em D2 e D4.
2. ~~**Na troca de dias, os assuntos vão junto?**~~ Respondida pelo dono em 2026-12-22: vão junto, como na tela "Semana — dois dias trocados". A troca também tem as três opções. Está em D4.
3. ~~**Efeito em blocos ou em dias?**~~ Respondida pelo dono em 2026-12-22: os dois, como na tela. Quem perde mostra o tempo ("Química é adiada 1 semana"), e quem ganha mostra os blocos ("Física adianta 1 bloco"). Está em D7.
4. ~~**A folga conta como tempo livre da semana?**~~ Respondida pelo dono em 2026-12-22: conta. O dia de simulado não conta (resposta seguinte do dono). Está em D3.
5. ~~**"Daqui pra frente" deve parar numa fase com grade própria?**~~ Respondida pelo dono em 2026-12-22: não para, vale até o fim do plano.
6. ~~**Trocar a terça com a quarta "daqui pra frente", com uma fase seguinte de grade própria: a terça recebe o quê?**~~ Respondida pelo dono em 2026-12-22: a quarta da fase nova. Por isso a troca é guardada como regra (D1).

Related: [Plano 3](2026-12-20-fatia-2-o-dia-se-reorganiza.md) · [Kit](2026-12-14-kit-claude-code.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Motor](../sistema/motor.md) · [Glossário](../sistema/glossario.md) · [Handoff](../design/HANDOFF.md) · [Fatia 2, decisões](../decisoes/2026-12-21-fatia-2-o-dia-se-reorganiza.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md)
