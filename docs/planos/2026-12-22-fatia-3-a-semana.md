---
title: "Plano 4: fatia 3, a semana"
date: 2026-12-22
tags: [plano, nucleo, semana, edicao-em-niveis]
status: concluído
---

# Plano 4: fatia 3, a semana

> **Aprovado pelo dono em 2026-12-22, com as decisões D1 a D10 e as respostas às perguntas abertas como estão.** Concluído em 2026-12-24 (PR #4).
>
> **Para agentes:** use superpowers:subagent-driven-development, com o prompt-modelo e o prompt de revisor do [kit](2026-12-14-kit-claude-code.md). Passos com `- [ ]`. Roda numa branch própria, `plano-4-fatia-3`, criada pelo dono a partir do `main` (o Plano 3 entrou no `main` em 2026-12-23, PR #3).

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

## Decisões (aprovadas pelo dono em 2026-12-22)

- **D1. O que o banco guarda de novo (muda o modelo de dados; migração 5).**
  - **Uma lista de mudanças na grade**, em ordem de gravação, com dois tipos:
    - **mudança de célula** (início, fim, bloco, conteúdo): "neste bloco, nos dias da semana iguais ao do início, vale este conteúdo";
    - **troca de dias** (início, fim, dois dias da semana): "a terça recebe o que a quinta da mesma semana teria, e a quinta o que a terça teria". É guardada como regra, não como cópia das células: numa fase seguinte com grade própria, a terça recebe a quinta **da fase nova** (resposta B do dono).
  - **Os três alcances são o mesmo registro com fins diferentes:**
    - **Só esta semana** termina num dia: o próprio dia (célula) ou o mais tarde dos dois dias (troca);
    - **Até o fim da fase** termina no fim da fase, **e acompanha a fase se a data de fim dela mudar depois** (resposta do dono à Q3). O registro guarda qual fase segue, pela data de início dela, e também a data de fim que a fase tinha quando a mudança foi gravada. Se nenhuma fase começar mais naquela data (a fase foi removida, ou o início dela mudou), a mudança termina na data guardada. Quem remover ou mexer no início de uma fase (Planejamento, fatia 6) atualiza essa data no mesmo lote, para a do fim da fase naquele momento. A fase não tem um identificador próprio hoje; a data de início serve, porque as fases não se sobrepõem;
    - **Daqui pra frente** não tem fim: vale até a data limite e também na projeção depois dela, para a previsão não mudar de repente ali.
  - **Como o motor lê, semana a semana:** começa com a grade da fase de cada dia e aplica, na ordem em que foram gravadas, as mudanças que cobrem aquela semana.
    - A mudança de célula troca o conteúdo de um bloco. Se a grade da fase não tem a célula, ela passa a ter; a de um bloco que não existe mais é ignorada.
    - A troca troca os dois dias inteiros, com o que já estiver neles, inclusive o fato de ser dia de estudo. Ela só vale numa semana em que os dois dias estão dentro do período dela **e** os dois estão em fase de Conteúdo (ou na projeção, depois do plano). Fora disso, naquela semana, os dois dias ficam como estavam (por exemplo, na semana em que a reta final começa numa quarta).
    - **Vale a gravada por último.** Exemplo: "toda terça à tarde vira Física" e, depois, "terça e quinta trocam só esta semana". Nesta semana, a Física vai para a quinta.
    - Nada disso vale dentro de fase Só simulados ou Folga: a fase manda.
  - **Dia especial** (dia, tipo Simulado ou Folga): vale só naquela data, por cima de tudo. O dia normal não é gravado. O [modelo de dados](../sistema/modelo-de-dados.md) já previa o "Dia, com tipo".
  - **Operações novas, cada uma com a inversa:** `MudarGrade`, cuja inversa, `DesfazerMudancaNaGrade`, tira a última mudança igual; e `DefinirTipoDia`, cuja inversa volta o tipo que o dia tinha. O Desfazer do app é sempre do último lote, então as mudanças saem na ordem inversa da gravação, e a ordem que decide quem vale volta igual. O Histórico da fatia 4, se desfizer fora de ordem, precisa rever isso.
  - Quem renumerar blocos ou remover matéria (Configuração) reescreve `mudancas` e `dias_especiais` no mesmo lote.
  - *Por que não:* dividir a fase a cada "daqui pra frente" criaria fases que a pessoa não pediu, e mudar a grade da fase mudaria dias que já passaram. Copiar as células da troca para cada semana não daria a quarta da fase nova (B).
  - Um banco da versão 3 ou 4 abre e migra para a 5 sem perder nada. As operações antigas continuam legíveis.
- **D2. O que pode mudar, e desde quando (o passado não muda; muda uma regra).**
  - Dias que já passaram aparecem só com o que foi feito, sem nada clicável.
  - **Hoje:** só os blocos que ainda não começaram podem trocar de matéria. O bloco em andamento tem a Atual e o cronômetro.
  - **Marcar simulado ou folga:** de hoje em diante. "Hoje vai ser folga" é um pedido comum: o que já foi feito hoje continua feito.
  - **Trocar dois dias:** de amanhã em diante, entre quaisquer dois dias da mesma semana, inclusive um dia fora dos dias de estudo (decisão do dono: o dia livre não é necessariamente o domingo, e pode receber matérias, por exemplo para recuperar uma matéria atrasada). Os dois dias precisam estar numa fase de Conteúdo.
  - **"Até o fim da fase"** só aparece quando o dia (ou os dois dias da troca) está numa fase, e mostra a data de fim que a fase tem agora ("Vale até 27 jun"). **"Daqui pra frente"** atravessa as fases de Conteúdo seguintes até a data limite, aplicado por cima da grade de cada fase.
  - **Desfazer depois da meia-noite** é aceito. Como o Desfazer é sempre do último lote, o que foi feito depois da mudança é desfeito antes dela. O "Ficou de ontem" já respondido não reabre.
- **D3. Simulado e folga (completa uma regra do motor).**
  - Os dois tipos de dia não recebem assunto, e os assuntos voltam às filas, como o [motor](../sistema/motor.md) já diz. Esses dias nunca viram "próximo tempo livre": a pessoa acabou de dizer o que vai fazer neles.
  - As **tarefas presas abertas** daquele dia (do "Ficou de ontem" ou de um dia escolhido) são soltas no mesmo lote e voltam para a fila. A presa já feita fica. O efeito mostra isso, e o Desfazer as prende de novo.
  - **A folga gasta o tempo livre da semana; o simulado não** (decisões do dono). Contam os minutos dos blocos de matéria do dia de folga que não têm feita, pela duração de cada bloco. O motor deixa livres nos outros dias só os minutos que faltarem. Se a folga passa do tempo livre da semana, nenhum outro bloco fica livre, e o que sobra não passa para a semana seguinte.
  - **No Hoje e na Semana, o dia de folga ou de simulado mostra os blocos com feitas ou com tarefas presas**, como o dia livre com tarefa presa já faz. No Hoje, a folga diz "Hoje é folga: nada planejado. Aproveite para descansar." e o simulado "Hoje é dia de simulado.".
  - **Na Semana**, cada um tem a sua coluna (sem tela; o dono confere a olho):
    - simulado: só o cartão "Simulado". A prova e o horário ("ENEM 2009 · 08:00") são da fatia dos Simulados;
    - folga: a coluna tracejada do dia livre, com "Folga" e o ícone `calendar-x`;
    - dias da reta final: coluna tracejada com "Reta final · só simulados" e o ícone `exam`, sem nada clicável.
- **D4. Trocar dois dias: os assuntos vão junto (resposta A do dono).**
  - Soltar um dia sobre outro abre a mesma janela "Aplicar a troca" do D7, com "terça 12 ⇄ quinta 14" no topo e as três opções, "Só esta semana" marcada. É o mesmo caminho da troca de célula, porque a pessoa às vezes ajusta uma semana só e às vezes muda de ideia no meio do caminho.
  - **O que a pessoa vê:**
    - **na semana dos dois dias arrastados, em qualquer alcance:** os dois dias trocam de lugar inteiros, com os assuntos, como na tela "Semana — dois dias trocados". A terça recebe as matérias e os assuntos que a quinta teria (Geometria plana, Fermentação, Substâncias), e a quinta os da terça;
    - **nas semanas seguintes de um "Até o fim da fase" ou "Daqui pra frente":** as matérias da quinta (da grade em vigor naquela fase) vão para a terça, e vice-versa, mas os assuntos seguem a ordem do curso (Q1: recomendação da análise aprovada pelo dono em 2026-12-22). Deixar os assuntos irem junto em toda semana embaralharia a ordem do curso, por meses, para toda matéria que está nos dois dias ou entre eles.
  - **Como os assuntos vão junto:**
    - na semana dos dois dias arrastados (a semana do início da troca), o motor encaixa os dias na ordem "de origem": o dia trocado é encaixado na vez do dia de onde veio. A fila de cada matéria anda na mesma ordem de antes, e a terça recebe exatamente os assuntos da quinta. O tempo livre daquela semana segue a mesma ordem. Nas outras semanas, a ordem é a do calendário;
    - **o bloco para o qual uma feita foi planejada** sai do encaixe do começo do dia dela, isto é, do plano sem as feitas daquele dia. Assim o Hoje, o Mês e o "Ficou de ontem" concordam com a ordem de origem. Sem isso, marcar a tarefa no dia trocado faria aparecer outra tarefa no mesmo bloco. É a frase que [dia e tarefas](../sistema/dia-e-tarefas.md) já usa, então nenhuma regra muda.
  - *Por que não prender as tarefas* (uma tarefa presa por assunto): seriam dezenas de operações por troca, e tarefa presa não é arrastada entre blocos (D3 do Plano 3), o que faria a Atrasada parar nesses dias.
  - **Também vão junto, só nas duas datas mostradas:** as tarefas presas, para a outra data, no mesmo bloco e com a mesma duração; e o tipo do dia (simulado ou folga).
  - **Dia de estudo:** com um dia livre, troca também o fato de ser dia de estudo. O dia livre ganha os blocos e as matérias, e o outro fica livre. Uma função só, `dia_de_estudo`, diz isso para todo o núcleo: o dia de onde ele veio, depois das trocas que valem na semana dele, está nos dias de estudo.
  - **Textos das opções:** "Só esta semana — Terça 12 e quinta 14 trocam de lugar."; "Até o fim da fase "Base" — Toda terça troca com a quinta, até 27 jun."; "Daqui pra frente — Toda terça troca com a quinta, até 7 nov.". Cada uma vem com o seu efeito. Depois de aplicar, um toast diz "Terça e quinta trocaram de lugar", com Desfazer.
- **D5. Arrastar sem biblioteca nova.** O handoff deixou "biblioteca a escolher". Proposta:
  - com o mouse, o arrastar nativo do navegador (HTML5), pela alça ⠿ do dia. Pelo teclado e pelo leitor de tela, a alça é um botão "Trocar <terça, 12 de janeiro> com…", que abre um `Menu` do Mantine com os outros dias trocáveis;
  - no Windows, o WebView do Tauri engole o arrastar nativo enquanto `dragDropEnabled` está ligado. A janela passa a ter `dragDropEnabled: false`. Com isso, um arquivo solto na janela faria o WebView abrir o arquivo, então o documento recusa (`preventDefault` no `dragover` e no `drop`) todo arrasto que não sai de uma alça de dia. A importação da fatia 4 usa o seletor de arquivo, ou liga o seu próprio alvo;
  - **antes de o instalador ir para a cliente, o dono confere no Windows** o arrasto com o mouse, o arquivo solto na janela e o arrastar da janela pela barra;
  - **alternativa:** `@dnd-kit/core` (licença MIT), que já tem teclado e anúncios. Custa uma dependência que precisa do OK do dono e do tamanho medido no pull request. Só entra se a conferência no Windows mostrar que o nativo falha.
- **D6. O menu da célula nesta fatia.**
  - Segue o da tela "Configuração — grade, escolher célula": abre logo abaixo da célula, que ganha um anel. Traz as matérias como pílulas (a atual com o anel), **Revisão**, **Simulado** (só aquele bloco), **Livre** e as **atividades fixas que já existem** nas grades dos dias da semana mostrada. **"+ matéria"** e **"+ atividade fixa"** aparecem desabilitados, com a dica "Chega com a Configuração".
  - O bloco de Revisão mostra "Revisão livre", como na tela.
  - O bloco sem tarefa (tempo livre, matéria sem assunto ou sem célula) continua vazio, como na tela. Ele ganha um alvo clicável do tamanho do cartão, com o contorno tracejado só no hover e no foco.
  - **Escolher Livre num bloco de matéria gasta o tempo livre da semana, como a folga**, com a mesma conta do D3 (Q2: recomendação da análise aprovada pelo dono em 2026-12-22). É o caminho para "mover o tempo livre pela edição em níveis", que o [motor](../sistema/motor.md) promete. Num bloco de tempo livre, trocar a matéria não muda nada, e o efeito diz: "Esse bloco é tempo livre: continua sem assunto novo."
  - O rodapé do menu diz "Ao aplicar, você escolhe até quando vale."
- **D7. "Aplicar a troca".**
  - A janela abre assim que a pessoa escolhe no menu ou solta um dia sobre outro. A célula (ou os dois dias) fica com o contorno de 2,5 e o lápis enquanto a janela está aberta. Cancelar, Esc e o X não gravam nada. Uma troca por vez. Com a janela aberta, uma mudança vinda de fora (`versao_dados`) recalcula as opções.
  - **Duas medidas, por matéria** (resposta do dono: "os dois, como na tela"): `dias`, a diferença da data de término; e `blocos`, a diferença de partes encaixadas de hoje até o último dia que ainda recebe assunto antes do próximo evento. Uma matéria entra no efeito se qualquer uma das duas mudou.
  - **Texto do efeito:**
    - quem perde (`dias` > 0 ou `blocos` < 0) mostra o tempo: "Química é adiada 1 semana" (semanas quando os dias são múltiplo de 7, senão dias), ou "Química não termina antes da reta final" quando não termina;
    - quem ganha blocos mostra os blocos: "Física adianta 1 bloco". Quem só tem `dias` < 0 mostra "Física termina 2 dias antes";
    - fica em vermelho a matéria que **perde e** passa do próximo evento relevante: "Química termina 3 nov, depois da reta final.". Quem ganha ou não muda nunca fica vermelha. A opção continua disponível;
    - os textos dizem "reta final" ou "data limite", conforme o evento;
    - "Daqui pra frente", numa célula, começa com "Toda terça à tarde vira Física.";
    - o aviso Info da opção marcada traz no título o efeito de quem mais perde (primeiro quem não termina, depois o maior `dias` e, no empate, o menor `blocos`). No corpo vem "Ainda cabe: termina em 1º set, no limite da reta final." (quando sobra menos de uma semana) ou "Ainda cabe: termina em <dia>.", seguido de quem ganha.
  - O modal encosta à direita, como o handoff pede.
- **D8. Previsões na tela.** Na Semana, nesta fatia:
  - **As pílulas**, vindas do núcleo, com a semana começando na segunda e `S(x)` = a segunda da semana de `x`. **O evento das pílulas é o da semana mostrada, não o de hoje.**
    - Com reta final e `S(mostrada) < S(reta final)`: "Semana N de M", com N = `(S(mostrada) − S(início)) / 7 + 1` e M = `(S(reta final) − S(início)) / 7`; e "K semanas até a reta final", com K = `(S(reta final) − S(mostrada)) / 7`. No exemplo: 2 de 34, e 33.
    - Senão: M = `(S(limite) − S(início)) / 7 + 1`, e "K semanas até a data limite", com K = `(S(limite) − S(mostrada)) / 7`, nunca menos que 0.
    - "11 a 17 de janeiro" sai da segunda e do domingo.
  - **O efeito de cada opção** no "Aplicar a troca" (D7). Ele usa o evento de hoje.
  - **O cartão Info "Semana reorganizada"**, que mostra a última mudança feita na Semana e o efeito dela. Vale só enquanto o app está aberto.
    - Célula: "Terça à tarde virou Física só nesta semana: Química foi adiada 1 semana." ("Toda terça à tarde virou Física", "… até o fim da fase "Base"").
    - Troca: "Terça e quinta trocaram de lugar só nesta semana: …" ("Toda terça troca com a quinta", "… até o fim da fase "Base"").
    - Tipo: "Sábado virou folga na semana 2: …". Sem matéria afetada: "… Nenhuma matéria mudou de data.".
    - Qualquer desfazer (toast, Ctrl+Z, botão do menu ou mudança vinda de fora) tira o cartão, e o Refazer não o traz de volta. A semana é relida depois dos dois.
  - A notificação do sino, que o motor também cita, fica para a fatia dos lembretes (Plano 6). O cartão "Metas da semana" não aparece no app até as Metas existirem.
- **D9. Navegação.**
  - O item Calendário do menu abre a Semana de hoje (antes do início do plano, a primeira semana).
  - A barra traz Semana (marcada), Mês, Ano, as setas, Esta semana e o sino. **Mês** abre o calendário que já existe, e clicar num dia abre a semana dele (a promessa do D7 do Plano 3); o mesmo clique vale no Mês do Hoje. **Ano** fica desabilitado, com a dica "Em breve". As setas param no início e na data limite do plano.
  - Sem plano, a Semana mostra o estado vazio da tela, e "Montar grade" volta ao Hoje vazio, que tem o caminho para o assistente.
- **D10. Testes visuais.**
  - **Com teste visual, abaixo de 2%:** "Semana", com o menu do dia aberto no sábado; "Semana — editar, aplicar mudança"; "Semana — dois dias trocados", com o toast; e "Semana — vazio".
  - **Sem `mask`, como no Plano 3:** o `mask` do Playwright só pinta a captura, e a referência é o PNG do design. A página de exemplo desenha, como no PNG, a faixa das Metas da semana, o selo do sino, a linha "ENEM 2009 · 08:00" e o texto exato do cartão "Semana reorganizada". O app não desenha as Metas.
  - **O dono confere a olho:**
    - "Semana — dia cheio", porque depende da rolagem;
    - o dia de folga e os dias da reta final, que não têm tela;
    - o arrastar com o mouse e o menu da célula;
    - a Semana do app sem Metas, com e sem o cartão (a linha do cartão só existe quando ele existe);
    - a Semana em 1280 × 720 e em 4K com escala de 150%.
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

1. **Fronteira da fase:** "Até o fim da fase" para no fim da fase e acompanha a fase se ela mudar; "Daqui pra frente" entra na fase de Conteúdo seguinte por cima da grade dela (a terça recebe a quarta da fase nova), mas não na reta final; na semana em que um dos dois dias já é reta final, a troca não vale → testes nas tarefas 2 e 5.
2. **Semana com dias passados e hoje:** os dias passados mostram só as feitas, e o núcleo recusa mudá-los; hoje, o bloco que começou não muda; "hoje vira folga" com tarefas feitas mantém as feitas; desfazer depois da meia-noite → testes nas tarefas 2, 3 e 4.
3. **Desfazer e refazer:** as mudanças voltam ao estado idêntico, desfeitas uma de cada vez, em especial um "Daqui pra frente" com um "Só esta semana" e uma troca por cima. Um banco da versão 3 ou 4 migra e continua desfazendo → testes nas tarefas 1 e 4.
4. **O efeito mostrado é o aplicado:** a mesma troca dá o mesmo efeito no `alcances` e no `mudar_semana`. Quando um bloco começa entre abrir a janela e aplicar, o núcleo recusa e a janela diz por quê → testes nas tarefas 5 e 6.
5. **Dias mexidos:** a tarefa presa vai junto na troca e é solta na folga (só a aberta); a folga e o "Livre" gastam o tempo livre, e o simulado não; o dia livre trocado vira dia de estudo no Hoje, no encaixe e no "Ficou de ontem" → testes nas tarefas 2 e 4.
6. **Feita em dia trocado:** marcar a tarefa no dia que recebeu a troca não cria tarefa nova no bloco; o dia fica dourado; o "Ficou de ontem" não pergunta por ela → testes na tarefa 2.

---

### Tarefa 0: atualizar a fonte da verdade

Logo depois da aprovação, antes da tarefa 1: o `CLAUDE.md` manda parar quando `docs/sistema/` contradiz o plano, e cada tarefa tem um agente novo.

- [x] Aplicar D1 a D4, D6 e D7 em [modelo de dados](../sistema/modelo-de-dados.md), [edição em níveis](../sistema/edicao-em-niveis.md), [motor](../sistema/motor.md) e [dia e tarefas](../sistema/dia-e-tarefas.md):
  - a troca de dias passa a ter as três opções, com os assuntos indo junto na semana arrastada;
  - "Até o fim da fase" acompanha a fase;
  - a linha "uma mudança que vale para o resto do ano é feita criando uma fase" é reescrita: o "daqui pra frente" agora atravessa as fases;
  - "dias fora dos dias de estudo não recebem assunto" passa a valer depois das trocas;
  - a folga e o "Livre" gastam o tempo livre.
- [x] No [glossário](../sistema/glossario.md): **dia de folga** (um dia marcado na Semana; gasta o tempo livre), **fase Folga** (um trecho inteiro), **dia livre** (fora dos dias de estudo), **tempo livre** (minutos por semana sem assunto novo), **mudança de célula** e **dias trocados**.
- [x] Pronto: `scripts/portoes.sh` → 0, e nenhuma frase de `docs/sistema/` contradiz o plano (o revisor confere).

### Tarefa 1: o que o banco guarda de novo (migração 5)

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{modelo,operacoes,tabelas,banco}.rs`.
- Testar: `crates/bosco-nucleo/tests/{tabelas,oplog,modelo,importar}.rs`.
- Criar: `crates/bosco-nucleo/tests/fixtures/banco_v4.db`, gerada com o código de hoje, **antes** de mudar `VERSAO`, como foi feita a `banco_v3.db`, e gravada com checkpoint (sem `-wal` nem `-shm`).

**Interfaces:**
- Produz:
  - `enum TipoDia { Normal, Simulado, Folga }` e `struct DiaEspecial { dia: Date, tipo: TipoDia }`;
  - `enum Ate { Dia(Date), FimDaFase { inicio: Date, fim: Date }, Sempre }`. Em `FimDaFase`, `inicio` é o início da fase seguida, e `fim` é a data de fim dela quando a mudança foi gravada. A mudança vale até o `fim` atual da fase que começa em `inicio`; sem essa fase, até `fim` (D1). Expõe `pub fn ultimo_dia(&self, plano: &Plano) -> Option<Date>`;
  - `enum MudancaNaGrade { Celula { desde: Date, ate: Ate, bloco: u8, conteudo: Conteudo }, Troca { desde: Date, ate: Ate, a: Weekday, b: Weekday } }`, com os dias da semana em número ISO, como em `Celula`;
  - no `Plano`, os dois com `#[serde(default)]`: `mudancas: Vec<MudancaNaGrade>`, em ordem de gravação, e `dias_especiais: Vec<DiaEspecial>`, em ordem de dia;
  - as operações, cada uma com a inversa: `MudarGrade(MudancaNaGrade)` e `DesfazerMudancaNaGrade(MudancaNaGrade)`, que tira a última igual; e `DefinirTipoDia { dia: Date, tipo: TipoDia }`, em que `Normal` tira o dia da lista;
  - os erros `MudancaInexistente`, `DiaPassado(Date)`, `BlocoJaComecou(u8)` e `DiaNaoTrocavel(Date)`, com os códigos `mudanca_inexistente`, `dia_passado`, `bloco_ja_comecou` e `dia_nao_trocavel`, no mesmo lugar dos outros em `banco.rs`;
  - a migração 5, com as tabelas `mudanca_na_grade (ordem, especie, desde, ate_tipo, ate, fase_inicio, bloco, tipo, materia, texto, dia_a, dia_b)` (o conteúdo é guardado como na `celula`) e `dia_especial (dia, tipo)`. `VERSAO` passa a 5;
  - `tabelas::gravar` põe as duas tabelas novas na lista do `DELETE`;
  - `operacoes::importar` tira as mudanças e os dias especiais do estado antigo e grava os do plano importado.

- [x] **Passo 1: testes que falham:**
  - `banco_v4_migra`: a fixture da versão 4 abre, fica na versão 5, mantém o plano, as agendadas e o histórico, e o `desfazer` do último lote antigo funciona;
  - `banco_v3_migra` passa a esperar a versão 5, com `mudancas` e `dias_especiais` vazios, e o desfazer do último lote antigo continua funcionando;
  - `ida_e_volta_das_tabelas`: um plano com mudanças dos dois tipos (com os três `Ate`, de cada conteúdo) e dias especiais é gravado e lido igual, na mesma ordem;
  - `inversas_novas`: cada operação nova, aplicada e desfeita, volta ao estado idêntico; isso entra também na propriedade do `oplog`;
  - `desfazer_a_ultima_igual`: duas `MudarGrade` iguais e um `DesfazerMudancaNaGrade` deixam uma;
  - `validar`: `MudarGrade` recusa bloco que não existe (na `Celula`), matéria que não existe, `Ate::Dia` antes de `desde`, `FimDaFase` cujo `inicio` não é o de uma fase, `desde` fora do plano e `Troca` com `a == b`; `DefinirTipoDia` recusa dia fora do plano;
  - `importar_troca_tudo` (em `tests/importar.rs`): importar por cima de um plano com mudanças e dias especiais deixa só os do plano novo; desfazer devolve os antigos.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 2: o motor com mudanças, trocas e dias especiais

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{motor,ontem}.rs` (no `ontem.rs`, a troca de `dia_ativo` por `dia_de_estudo` e o `planejados` novo).
- Criar: `crates/bosco-nucleo/tests/fixtures/semana.json`, com o teste `fixture_semana`, que confere as datas abaixo.
- Testar: `crates/bosco-nucleo/tests/{motor_regras,hoje,ontem}.rs`.

**A fixture `semana.json`**, igual às telas. As outras tarefas do núcleo usam esta.
- Plano de 04/01/2027 (segunda) a 07/11/2027. Estuda de segunda a sábado; o domingo é livre. Tempo livre 0.
- Blocos: Manhã 06:00–10:50 (290 min), Tarde 14:00–16:30 (150), Noite 19:00–21:00 (120).
- Fases: "Base", de 04/01 a 27/06, Conteúdo, grade G1; "2º semestre", de 28/06 a 31/08, Conteúdo, grade G2; "Reta final", de 01/09 a 07/11, Só simulados.
- G1, na ordem Manhã · Tarde · Noite:
  - Seg: Matemática · Física · atividade fixa "Treinamento";
  - Ter: Matemática · Química · Biologia;
  - Qua: Matemática · Revisão · Física;
  - Qui: Matemática · Biologia · Humanas;
  - Sex: Matemática · Humanas · (sem célula);
  - Sáb: Matemática · Física · Livre.
- G2: igual à G1, menos a quarta, que é Biologia · Revisão · Humanas.
- Filas, todos os assuntos de 1 bloco: Química com 30 ("Química 1" a "Química 30"); Física, Matemática, Biologia e Humanas com 200 cada. Com "hoje" em 11/01, Química fica só nas terças à tarde, de 12/01 a 03/08.

**Interfaces:**
- Consome: as tarefas 0 e 1.
- Produz:
  - **`grade_do_dia`** passa a receber o `Plano` e devolver `Cow<'a, [Celula]>`. Ela monta a semana do dia: a grade da fase de cada dia, depois as `mudancas` que cobrem a semana (pelo `Ate::ultimo_dia`), na ordem gravada e com a condição de fase da troca (D1); num `DiaEspecial`, nada. Todos os usos (`encaixar`, `hoje`, `livres_da_semana`, `ocupadas`) passam por ela;
  - **`planejados`** passa a vir do encaixe do começo do dia: o encaixe do dia com o plano sem as feitas daquele dia. O `ontem::abertas` e o `mes` usam o mesmo (D4);
  - **`pub(crate) fn dia_de_estudo(plano: &Plano, dia: Date) -> bool`**: o dia de onde `dia` veio, depois das trocas que valem na semana dele, está nos `dias_ativos` (ou `dias_ativos` vazio). Substitui `dia_ativo` em `celulas_da_semana`, em `situacao_do_dia` e em `ontem::tempo_livre_da_semana`; o tempo livre do "Ficou de ontem" também pula os dias especiais;
  - **`celulas_da_semana`**:
    - ordena pelo dia de origem só na semana do `desde` de cada troca (D4, Q1) e, nas outras, por dia e bloco;
    - desconta do tempo livre da semana os minutos dos blocos de matéria sem feita de cada dia de Folga, e os dos blocos de matéria que uma mudança de célula trocou para Livre (D3, D6);
  - **`Situacao`** ganha `Folga` e `Simulado`. Num dia de Folga ou de Simulado, o `hoje` traz os blocos com feitas ou com presas;
  - **`pub fn proximo_evento(plano: &Plano, hoje: Date) -> (EventoRelevante, Date)`**, com `enum EventoRelevante { RetaFinal, DataLimite }`: o início da primeira fase Só simulados que ainda não começou em `hoje`; senão, a data limite.

- [x] **Passo 1: testes que falham** (na fixture, com hoje em 11/01):
  - **Mudança de célula:**
    - `so_esta_semana`: a terça 12/01 à tarde vira Física, com `Ate::Dia(12/01)`. Em 12/01 a tarde tem o próximo assunto de Física, e em 19/01 tem "Química 1". Química passa a terminar em 10/08;
    - `daqui_pra_frente_e_projecao`: a mesma mudança com `Ate::Sempre`. Nenhuma terça à tarde tem Química até a data limite, nem na projeção depois dela, e a reta final continua vazia;
    - `ate_o_fim_da_fase`: com `Ate::FimDaFase { inicio: 04/01, fim: 27/06 }`. A terça 29/06 à tarde volta a ter Química;
    - `fim_da_fase_acompanha`: a mesma mudança, num plano em que a Base vai até 11/07 (e o 2º semestre começa em 12/07). As terças 29/06 e 06/07 à tarde têm Física, e a 13/07 volta a ter Química. Este teste muda o `Plano` direto, porque mudar fase é da fatia do Planejamento;
    - `fase_que_sumiu`: a mesma mudança, num plano sem fase que começa em 04/01 (a Base passou a começar em 05/01). A mudança vale até 27/06, a data guardada. A operação do Planejamento que atualiza essa data é testada naquela fatia; o modelo já a suporta;
    - `celula_sem_grade_e_bloco_que_sumiu`: uma mudança na sexta à noite (sem célula na G1) para Física põe Física ali. Uma mudança no bloco 5 é ignorada;
  - **Troca de dias:**
    - `troca_so_esta_semana`: `Troca { desde: 12/01, ate: Dia(14/01), a: Ter, b: Qui }`. Em 12/01 ficam Matemática · Biologia · Humanas, com os assuntos que 14/01 teria sem a troca, e 14/01 fica com os de 12/01. As semanas seguintes ficam iguais a sem a troca;
    - `troca_daqui_pra_frente_na_fase_nova`: `Troca { desde: 12/01, ate: Sempre, a: Ter, b: Qua }`. A terça 19/01 tem Matemática · Revisão · Física (a quarta da Base). A terça 29/06 tem Biologia · Revisão · Humanas (a quarta da G2), e a quarta 30/06 tem Matemática · Química · Biologia;
    - `troca_daqui_pra_frente_ordem_do_curso`: `Troca { desde: 12/01, ate: Sempre, a: Ter, b: Qui }`. Na semana de 18/01, as Matemáticas de terça, quarta e quinta seguem a ordem da fila;
    - `troca_na_semana_da_reta_final`: `Troca { desde: 12/01, ate: Sempre, a: Ter, b: Qua }`. A terça 31/08 tem Matemática · Química · Biologia, e a quarta 01/09 é reta final, sem nada;
    - `troca_com_dia_livre`: `Troca { desde: 13/01, ate: Dia(17/01), a: Qua, b: Dom }`. `dia_de_estudo(13/01) = false` e `dia_de_estudo(17/01) = true`. O `hoje` de 13/01 tem `situacao = DiaLivre`, e o de 17/01 tem as tarefas de Matemática e Física da quarta (a Revisão não tem tarefa). Com uma tarefa aberta em 12/01, o "Ficou de ontem" às 08:00 de 13/01 dá `tempo_livre = (13/01, 0)`;
    - `feita_no_dia_trocado`: a troca terça 12/01 ↔ quinta 14/01, só esta semana, gravada em 11/01; hoje 12/01. Depois de marcar a Matemática da manhã, o bloco da Manhã tem uma tarefa só, e ela é feita. Com as três feitas, `tudo_feito()` é verdadeiro, e o `ficou_de_ontem` em 13/01 é `None`;
    - `a_ultima_vale`: "toda terça à tarde vira Física" e depois `Troca` terça ↔ quinta só esta semana. A quinta 14/01 à tarde tem Física, e a terça 12/01 à tarde tem Biologia;
  - **Dias especiais e tempo livre:**
    - `folga_sem_assunto`: 16/01 como Folga. Nenhuma tarefa nova nesse dia, e a fila anda para o próximo bloco da matéria. O `hoje` em 16/01 tem `situacao = Folga`, e a agendada desse dia continua lá e aparece no bloco dela (soltar é da tarefa 4);
    - `presa_em_dia_especial_aparece`: com uma presa em 16/01 e 16/01 como Simulado, o `hoje` de 16/01 traz o bloco com a presa;
    - `folga_gasta_o_tempo_livre`, na semana de 11/01, com tempo livre de 600 min:
      - sem folga, os livres são Sex manhã, Sex tarde, Sáb manhã e Sáb tarde;
      - com folga no sábado (440 min de matéria), só Sex manhã e Sex tarde;
      - com folga no sábado decidida às 14:05 de 16/01, com a manhã de sábado feita (contam só os 150 min da tarde), Qui noite, Sex manhã e Sex tarde;
      - com simulado no sábado, Qui tarde, Qui noite, Sex manhã e Sex tarde;
      - com tempo livre de 240 min e folga no sábado, nenhum;
    - `livre_gasta_o_tempo_livre`: com tempo livre de 600 min e o sábado de manhã trocado para Livre só esta semana, os livres são Sex manhã, Sex tarde e Sáb tarde;
    - `folga_hoje_com_feitas`: hoje às 14:05, com a tarefa da manhã feita e o dia como Folga. O `hoje` tem `situacao = Folga` e só o bloco da Manhã, com a feita;
    - `especial_nao_e_tempo_livre`: um dia de Folga e um de Simulado nunca são o `tempo_livre` do "Ficou de ontem";
  - **`proximo_evento`:** em 11/01, `(RetaFinal, 01/09)`; em 15/09, `(DataLimite, 07/11)`; num plano sem reta final, `(DataLimite, limite)`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam, e todos os testes que já existem em `hoje.rs`, `ontem.rs`, `dia_completo.rs` e `mes.rs` passam sem mudar o que esperam. `cargo bench --bench encaixe`, no plano ENEM Medicina com 50 mudanças na grade, dá média abaixo de 50 ms; o número vai no pull request, com e sem o `planejados` novo. Se passar de 50 ms por causa dele, o `planejados` passa a percorrer a semana na mesma ordem do encaixe, numa passada só.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 3: a Semana no núcleo (leitura)

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/semana.rs`.
- Testar: `crates/bosco-nucleo/tests/semana.rs`.

**Interfaces:**
- Consome: a tarefa 2.
- Produz `pub fn semana(plano: &Plano, dia: Date, agora: DateTime) -> Semana`, em que `dia` é qualquer dia da semana:
  - `struct Semana { segunda: Date, numero: u32, total: u32, evento: EventoRelevante, semanas_ate_evento: u32, anterior: bool, seguinte: bool, blocos: Vec<String>, materias: Vec<MateriaDaSemana>, atividades_fixas: Vec<String>, dias: Vec<DiaDaSemana> }`. Os números seguem as fórmulas do D8, pelo ramo da semana mostrada, e `evento` diz qual ramo valeu. `atividades_fixas` vem das grades dos sete dias, já com as mudanças, sem repetir;
  - `struct MateriaDaSemana { id: MateriaId, nome: String, cor: String, icone: String }`;
  - `struct DiaDaSemana { dia: Date, tipo: TipoDia, de_estudo: bool, reta_final: bool, passado: bool, hoje: bool, trocavel: bool, muda_tipo: bool, fase: Option<FaseDoDia>, celulas: Vec<CelulaDaSemana> }`, com `de_estudo` vindo de `dia_de_estudo`;
  - `struct FaseDoDia { nome: String, inicio: Date, fim: Date }`;
  - `struct CelulaDaSemana { bloco: u8, conteudo: Conteudo, editavel: bool, tarefas: Vec<TarefaDaSemana> }`. O bloco sem célula vem com `Conteudo::Livre`;
  - `struct TarefaDaSemana { tarefa: Tarefa, nome: String, materia: String, materia_cor: String, materia_icone: String, feita: bool, presa: bool }`.

- [x] **Passo 1: testes que falham** (na fixture):
  - `pilulas`, com hoje em 11/01:
    - mostrada 11/01: `RetaFinal`, 2 de 34, 33; o domingo vem com `de_estudo = false`;
    - mostrada 23/08: `RetaFinal`, 34 de 34, 1;
    - mostrada 30/08: `DataLimite`, 35 de 44, 9;
    - mostrada 13/09: `DataLimite`, 37 de 44, 7, com os dias em `reta_final = true`;
  - `celulas_do_dia`: a terça traz um `CelulaDaSemana` por bloco, com "Química 1" na tarde. A Revisão de quarta vem sem tarefa, e a sexta à noite vem com `Livre`. Com tempo livre de 600 min, a Sex manhã vem vazia;
  - `passado_so_feitas`: na quarta, a segunda e a terça trazem só as feitas, com `editavel = false` e `trocavel = false`;
  - `hoje_bloco_comecado`: às 14:05, os blocos de hoje até a Tarde vêm com `editavel = false` e a Noite com `true`. Hoje vem com `muda_tipo = true` e `trocavel = false`;
  - `trocavel`: todos os dias de amanhã em diante numa fase de Conteúdo, inclusive o domingo livre; os dias da reta final não;
  - `presa_aparece`: uma agendada do "Ficou de ontem" vem na célula dela, com `presa = true`, também num dia de Folga;
  - `limites`: a semana do início não tem `anterior`, e a da data limite não tem `seguinte`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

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
  - **`pub fn operacoes(plano: &Plano, mudanca: &MudancaNaSemana, agora: DateTime) -> Result<Vec<Operacao>, Erro>`**. O alcance vira `Ate::Dia`, `Ate::FimDaFase { inicio, fim }` (da fase do dia, ou da fase dos dois dias) ou `Ate::Sempre`:
    - **célula:** um `MudarGrade(Celula)` com `desde = dia`, e `Ate::Dia(dia)` no "só esta semana";
    - **dias:** um `MudarGrade(Troca)` com `desde` = o mais cedo dos dois, `a` e `b` = os dias da semana deles, e `Ate::Dia` do mais tarde no "só esta semana". `FimDaFase` só se os dois estão na mesma fase. Mais `Desagendar` + `Agendar` para cada tarefa presa das duas datas, que vai para a outra data no mesmo bloco, com os mesmos `minutos`. Mais `DefinirTipoDia` nas duas datas, se os tipos diferem;
    - **tipo do dia:** um `DefinirTipoDia`, mais um `Desagendar` por tarefa presa **aberta** do dia (D3);
    - **recusas:** `DiaPassado`, `BlocoJaComecou` ou `DiaNaoTrocavel` (D2). Com `AteOFimDaFase` sem fase em comum, `DiaNaoTrocavel`.

- [x] **Passo 1: testes que falham** (na fixture):
  - `forma_das_operacoes`: terça 12/01 ↔ quinta 14/01, daqui pra frente, dá exatamente `[MudarGrade(Troca { desde: 12/01, ate: Sempre, a: Ter, b: Qui })]`. A célula de terça à tarde, até o fim da fase, dá `[MudarGrade(Celula { desde: 12/01, ate: FimDaFase { inicio: 04/01, fim: 27/06 }, bloco: 1, conteudo: Materia(Física) })]`;
  - `passado_recusado`, na quarta 13/01: mudar a segunda 11/01 dá `DiaPassado`; o bloco de hoje que já começou dá `BlocoJaComecou`; trocar com um dia da reta final dá `DiaNaoTrocavel`; trocar hoje dá `DiaNaoTrocavel`;
  - `folga_solta_presa`: um dia com uma agendada aberta e uma já feita vira Folga. O lote tem o `Desagendar` só da aberta; desfeito, a agendada volta;
  - `folga_hoje_mantem_feitas`: hoje às 14:05, com a tarefa da manhã feita, o dia vira Folga. A feita continua, e as tarefas da tarde e da noite voltam às filas;
  - `troca_leva_presa_e_tipo`: terça ↔ sábado, daqui pra frente, com uma presa na terça 12/01 e o sábado 16/01 como Simulado. A presa vai para 16/01, no mesmo bloco; 12/01 fica Simulado e 16/01 fica Normal; uma presa na terça 19/01 não muda;
  - `desfazer_um_de_cada_vez`: "daqui pra frente" numa célula, depois uma troca só esta semana, depois "só esta semana" na mesma célula. Desfazer cada um volta ao estado anterior idêntico, e refazer reaplica os três;
  - `desfazer_depois_da_meia_noite`: em 13/01, aplicar a troca quinta 14/01 ↔ sexta 15/01 só esta semana; com `dia_resolvido = 14/01`, desfazer em 15/01. As feitas ficam iguais, e o `ficou_de_ontem` continua `None`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 5: o efeito e os alcances

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{semana,ontem,motor}.rs`.
- Testar: `crates/bosco-nucleo/tests/semana.rs`. O `crates/bosco-nucleo/tests/ontem.rs` continua passando sem mudar o que ele espera.

**Interfaces:**
- Consome: a tarefa 4.
- Produz:
  - `pub(crate) fn ultimo_dia_com_assunto(plano: &Plano, hoje: Date) -> Date`: a véspera da reta final que ainda não começou, ou a data limite. As duas medidas usam ela;
  - **`Efeito`** ganha:
    - `blocos: i32`: partes encaixadas de hoje até `ultimo_dia_com_assunto`, depois menos antes;
    - `passa_do_evento: bool`: `termina` vazio, ou depois de `ultimo_dia_com_assunto`;
    - `apertada: bool`: termina até `ultimo_dia_com_assunto`, mas com menos de 7 dias de sobra;
  - **`pub fn comparar_previsoes(antes: &Plano, depois: &Plano, hoje: Date, materias: &BTreeSet<MateriaId>) -> Vec<Efeito>`**, um por matéria do conjunto, mesmo as que não mudaram. O `ontem::efeito` passa as matérias das escolhas e continua devolvendo `Efeitos { efeitos, tempo_livre }`, inclusive o "Matemática não atrasa". A Semana passa todas e guarda só as que mudaram em `dias` ou em `blocos`;
  - **`pub fn efeito(plano: &Plano, mudanca: &MudancaNaSemana, agora: DateTime) -> Result<Vec<Efeito>, Erro>`**, que aplica `operacoes` numa cópia;
  - **`pub fn alcances(plano: &Plano, troca: &Troca, agora: DateTime) -> Result<Vec<OpcaoDeAlcance>, Erro>`**, com `struct OpcaoDeAlcance { alcance: Alcance, ate: Date, fase: Option<String>, efeitos: Vec<Efeito> }`. `ate` é só para o texto: o dia, o fim que a fase tem agora ou a data limite. Sem fase em comum, não traz `AteOFimDaFase`.

- [x] **Passo 1: testes que falham** (na fixture, com hoje em 11/01):
  - `adiada_uma_semana`: terça 12/01 à tarde, de Química para Física, só esta semana. Química com `dias = 7`, `blocos = 0`, `termina = 10/08` e `passa_do_evento = false`; Física com `blocos = 1`;
  - `passa_do_evento`, na mesma célula: daqui pra frente, Química com `termina = None`, `blocos = −30` e `passa_do_evento = true`; até o fim da fase, Química com `termina = 21/03/2028`, `blocos = −20` e `passa_do_evento = true`;
  - `apertada`: com 33 assuntos de Química, só esta semana. Química vai de 24/08 a 31/08, com `apertada = true` e `passa_do_evento = false`;
  - `corte_sem_reta_final`: num plano sem reta final, uma parte encaixada no próprio dia da data limite conta em `blocos` e não dá `passa_do_evento`;
  - `tres_alcances`:
    - `alcances` da célula traz as três opções. A de fase vem com `fase = "Base"` e `ate = 27/06`, e a de "daqui pra frente" com `ate = 07/11`. Com a Base indo até 11/07, a de fase vem com `ate = 11/07`;
    - uma troca de sexta 25/06 com segunda 28/06 não é na mesma semana: `DiaNaoTrocavel`;
    - numa cópia da fixture com a Base terminando na quarta 23/06, a troca terça 22/06 ↔ quinta 24/06 traz só duas opções;
  - `efeito_igual_ao_aplicado`: para seis mudanças (a célula nos três alcances, folga, simulado e terça ↔ quinta só esta semana), o `encaixar` depois de aplicar `operacoes` dá, para cada matéria do efeito, exatamente o `termina` mostrado. As matérias fora do efeito têm a previsão igual à de antes;
  - `ontem_traz_quem_nao_muda`: na fixture, uma tarefa de Química aberta em 12/01 e respondida em 13/01. Com `TempoLivre` (o domingo 17/01), o efeito ainda traz Química, com `dias = 0`; com `FilaAnda`, com `dias = 7`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 6: comandos do app

**Arquivos:**
- Modificar:
  - `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado) e `app/src-tauri/tests/comandos.rs`;
  - os literais de `Efeito`, que ganham os campos novos, em `app/src/exemplo.tsx`, `app/src/exemplo-hoje.tsx` e `app/src/telas/modais/FicouDeOntem.test.tsx`;
  - as frases do Hoje para as situações novas, em `app/src/telas/hoje-do-banco.ts` (`FRASES`) e no teste dele.

**Interfaces:**
- Consome: as tarefas 2 a 5.
- Produz, com o erro registrado no log como os outros:
  - **leitura:** `semana(dia: Date, agora: DateTime) -> Semana` e `alcances(troca: Troca, agora: DateTime) -> Vec<OpcaoDeAlcance>`;
  - **gravação:** `mudar_semana(mudanca: MudancaNaSemana, agora: DateTime) -> Vec<Efeito>`. Monta o lote dentro de `Banco::aplicar_montando`, com o plano lido na mesma transação, e devolve o efeito calculado com esse plano e essas operações, para o cartão "Semana reorganizada";
  - `FRASES` ganha `Folga: 'Hoje é folga: nada planejado. Aproveite para descansar.'` e `Simulado: 'Hoje é dia de simulado.'`.

- [x] **Passo 1: testes que falham:**
  - (em `tests/comandos.rs`, pelo IPC de teste):
    - `troca_de_celula_de_ponta_a_ponta`: `alcances` e depois `mudar_semana` com a opção marcada. A `semana` mostra Física na terça à tarde, e o `hoje` de terça também; `desfazer` volta Química;
    - `folga_pelo_comando`: `mudar_semana(TipoDoDia Folga)`. A `semana` traz o dia com `tipo = Folga`, e o `mes` não traz pontos nesse dia;
    - `troca_de_dias_pelo_comando`: `Troca::Dias` só esta semana. A `semana` traz a terça com os assuntos da quinta; `desfazer` volta;
    - `bloco_que_comeca`: `alcances` às 13:59 e `mudar_semana` às 14:00 no bloco da tarde dão o código `bloco_ja_comecou`;
  - (Vitest) cada frase nova de `FRASES` aparece no Hoje com a situação dela.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar; o teste `gera_bindings_ts` regenera `bindings.ts`.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 7: a tela Semana (leitura)

**Arquivos:**
- Criar: `app/src/telas/Semana.tsx`, `Semana.module.css`, `semana-do-banco.ts`, `semana-exemplo.ts` e `app/src/componentes/DiaDaSemana.tsx`, com testes.
- Modificar: `app/src/telas/Casca.tsx`; as páginas de exemplo, com as cenas `semana` e `semana-vazio`; `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `semana`, `versao_dados`.
- Produz:
  - `Casca` ganha `acoes?: ReactNode`, que substitui os atalhos do Hoje quando vem, e `larga?: boolean`, que estica a coluna (handoff: a Semana estica, o Hoje fica em 920);
  - `semana-do-banco.ts` traz `fraseDaRecusa(codigo)`, como em `ficou-de-ontem.ts`: `dia_passado` → "Esse dia já passou: o passado não muda."; `bloco_ja_comecou` → "Esse bloco já começou: escolha um bloco que ainda não começou."; `dia_nao_trocavel` → "Esse dia não pode ser trocado.".

- [x] **Passo 1: testes que falham** (Vitest):
  - a barra traz as pílulas "Semana 2 de 34", "11 a 17 de janeiro" e "33 semanas até a reta final", e os botões Semana (marcado), Mês, Ano (desabilitado, "Em breve"), as setas e Esta semana;
  - as setas chamam `semana` da semana vizinha e ficam desabilitadas fora do plano; Esta semana volta para a de hoje; andando por todas as semanas da fixture, N nunca passa de M;
  - cada dia é uma região com nome ("Terça, 12 de janeiro"), e hoje tem o destaque amarelo. O dia livre mostra "Livre" tracejado, o de Simulado o cartão "Simulado", o de Folga "Folga", e o da reta final "Reta final · só simulados";
  - cada tarefa é um cartão com a pílula da matéria, o nome do assunto e o ícone do bloco. A Revisão mostra "Revisão livre", tracejada;
  - os dias passados não têm nada clicável;
  - o cartão "Semana reorganizada" não aparece sem mudança nesta sessão, e o app não desenha as Metas da semana;
  - o desfazer do menu e uma mudança vinda de fora (`versao_dados`) tiram o cartão e releem a semana;
  - sem plano, aparece o vazio "Sem grade semanal", e "Montar grade" volta ao Hoje vazio;
  - `fraseDaRecusa` devolve as três frases acima.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar seguindo "Semana" e "Semana — dia cheio": as colunas esticam na largura, e o dia cheio rola na página. As cenas da página de exemplo desenham as Metas, o selo do sino e o texto do cartão como no PNG, sem `mask`. Teste visual "Semana — vazio", abaixo de 2%.
- [x] **Passo 4:** passam; os testes visuais do Hoje continuam abaixo de 2%.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 8: a navegação entre Hoje e Calendário

**Arquivos:**
- Modificar: `app/src/main.tsx`, `app/src/telas/Casca.tsx`, `app/src/componentes/CalendarioDoMes.tsx` e `app/src/telas/escolher-tela.ts`, com os testes.

**Interfaces:**
- Consome: a tarefa 7.
- Produz: `Casca` ganha `ativo: 'Hoje' | 'Calendário'` e `aoNavegar(item)`; `CalendarioDoMes` ganha `aoEscolherDia(dia: string)`. A tela aberta fica num estado do `App`, sem biblioteca de rotas.

- [x] **Passo 1: testes que falham** (Vitest):
  - clicar em Calendário marca o item e mostra a Semana; clicar em Hoje volta;
  - no Mês (do Hoje e da Semana), clicar num dia abre a Semana desse dia (D9), e o foco vai para o título "Semana N";
  - os outros itens do menu continuam sem fazer nada.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam; os testes visuais existentes continuam abaixo de 2%.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 9: trocar a matéria de um bloco ("Aplicar a troca")

**Arquivos:**
- Criar: `app/src/componentes/MenuDaCelula.tsx` e `app/src/telas/modais/AplicarTroca.tsx`, com testes. A janela serve à célula e aos dias.
- Modificar: `app/src/telas/Semana.tsx`, `app/src/componentes/DiaDaSemana.tsx`, as páginas de exemplo (cena `semana-editar`, com o texto do PNG) e `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `alcances`, `mudar_semana`, `versao_dados`.

- [x] **Passo 1: testes que falham** (Vitest):
  - **o menu:** clicar num cartão editável (ou no alvo do bloco vazio) abre o menu da célula com "Terça · Tarde", as matérias como pílulas (a atual marcada pelo anel), Revisão, Simulado, Livre e as atividades fixas que existem. "+ matéria" e "+ atividade fixa" vêm desabilitados, com "Chega com a Configuração";
  - **a janela:** escolher Física abre "Aplicar a troca", com Química › Física e "terça 12 · tarde". O cartão fica com o contorno grosso e o lápis;
  - **as opções** vêm de `alcances`: "Só esta semana", marcada; "Daqui pra frente", com "Toda terça à tarde vira Física."; "Até o fim da fase "Base"", com "Vale até 27 jun." (a data que vem em `ate`);
  - **o vermelho:** Química que perde e tem `passa_do_evento` fica vermelha, e a opção continua escolhível; "Física adianta 1 bloco" com `passa_do_evento` não fica vermelha;
  - **o aviso Info**, com o efeito de exemplo Química `{ dias: 7, blocos: 0, termina: '2027-09-01', apertada: true }` e Física `{ dias: -2, blocos: 1 }`: o título "Química é adiada 1 semana" e o corpo "Ainda cabe: termina em 1º set, no limite da reta final. Física adianta 1 bloco.". Com Química sem término e Biologia com `dias: 14`, o título é o de Química;
  - **os textos do efeito:** 7 dias → "1 semana", 2 dias → "2 dias"; `blocos` positivo → "adianta N bloco(s)"; só `dias` negativo → "termina 2 dias antes"; `termina` vazio → "não termina antes da reta final", e "antes da data limite" num plano sem reta final; bloco de tempo livre → "Esse bloco é tempo livre: continua sem assunto novo.";
  - "Os dias que já passaram não mudam. Dá para desfazer depois." aparece embaixo;
  - **os botões:** Aplicar chama `mudar_semana` uma vez, com o alcance marcado. Cancelar, Esc e o X não gravam nada e tiram o lápis. Se `mudar_semana` falha (o bloco começou), a janela mostra a frase de `fraseDaRecusa` e fica aberta;
  - com a janela aberta, uma mudança em `versao_dados` chama `alcances` de novo;
  - **o cartão "Semana reorganizada"** depois de aplicar: "Terça à tarde virou Física só nesta semana: Química foi adiada 1 semana; Física adianta 1 bloco."; Desfazer o tira.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar como em D6 e D7: o menu como `Popover` logo abaixo da célula, e a janela como `Modal` encostado à direita. Teste visual "Semana — editar, aplicar mudança", abaixo de 2%, sem `mask`.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 10: simulado, folga e troca de dias

**Arquivos:**
- Criar: `app/src/componentes/MenuDoDia.tsx`, com teste.
- Modificar:
  - `app/src/telas/Semana.tsx` e `app/src/componentes/DiaDaSemana.tsx`;
  - `app/src/main.tsx` (a recusa de arrasto do D5) e `app/src-tauri/tauri.conf.json` (`dragDropEnabled: false`);
  - as páginas de exemplo (cenas `semana`, com o menu do dia aberto, e `semana-trocados`) e `app/tests/{visual,semana}.spec.ts`.

**Interfaces:**
- Consome: `mudar_semana`, `alcances`, `semana`, `desfazer` e a janela da tarefa 9.

- [x] **Passo 1: testes que falham:**
  - (Vitest) **o menu do dia:** clicar no nome do dia abre um `Popover` com "Sábado, 16 de janeiro", Dia normal, Simulado e Folga (o atual com o check) e "O Bosco reorganiza as matérias sozinho.". Escolher chama `mudar_semana` com `TipoDoDia`, sem janela. Esc fecha, e o foco volta;
  - (Vitest) depois de gravar, o cartão mostra "Sábado virou simulado na semana 2: Química foi adiada 1 semana.", e um toast traz Desfazer;
  - (Vitest) **a troca pelo teclado:** a alça do dia trocável é um botão "Trocar terça, 12 de janeiro com…". Enter abre o menu com os outros dias trocáveis. Escolher quinta abre "Aplicar a troca", com "terça 12 ⇄ quinta 14" e as três opções do D4. Aplicar chama `mudar_semana` com `Troca::Dias` e o alcance marcado, e o toast diz "Terça e quinta trocaram de lugar", com Desfazer, e é anunciado;
  - (Vitest) hoje e os dias passados não têm alça, e o dia livre tem. Os dias passados não abrem o menu do dia;
  - (Vitest) um `drop` de arquivo (`dataTransfer.types` com `Files`) no documento fica com `defaultPrevented = true`;
  - (Playwright, `semana.spec.ts`) arrastar a alça de terça sobre quinta com o mouse (`dragTo`) abre "Aplicar a troca" para os dois dias. Na cena `semana` em 1280 × 720, `scrollWidth <= innerWidth`, e nenhum cartão sai da sua coluna.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar como em D3, D4 e D5. Testes visuais "Semana" e "Semana — dois dias trocados", abaixo de 2%, sem `mask` (D10).
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 11: fechar a fatia

- [x] Revisão final da branch inteira (subagent-driven-development, `references/final-review.md`), com `ponytail:ponytail-review` e `security-review`.
- [x] O CI verde no Ubuntu e no Windows, e o instalador gerado.
- [x] Conferir que `docs/sistema/` (atualizado na tarefa 0) bate com o que foi entregue.
- [ ] (Em 2026-12-24 o Claude Code testou no app compilado, no Linux: troca de matéria, folga, simulado, arrasto, desfazer, reta final e 4K a 150%; o dia cheio, só no navegador de teste. O dono fez o merge.) O dono confere a olho, no Linux, contra as imagens: "Semana — dia cheio"; o dia de folga e os dias da reta final; o arrastar com o mouse; o menu da célula e o alvo do bloco vazio; a Semana sem Metas, com e sem o cartão; e a Semana em 1280 × 720 e em 4K com escala de 150%.
- [ ] (Adiado pelo Natal, decisão do dono em 2026-12-24; continua obrigatório antes de o instalador ir para a cliente.) **No Windows, antes da cliente** (D5): o arrasto de dia com o mouse, um arquivo solto do Explorador (nada acontece) e o arrastar da janela pela barra. O resultado vai no pull request.
- [ ] Na máquina da cliente:
  - instalar por cima; o banco dela migra da versão 3 (ou 4) para a 5, e o app abre;
  - trocar o `bosco-mcp.exe` da Área de Trabalho pelo do pacote novo, porque o antigo recusa o banco da versão 5;
  - **célula:** trocar a matéria de um bloco de amanhã "só esta semana", ver o efeito, aplicar, conferir no Hoje do dia e desfazer;
  - **folga:** marcar um dia como folga; os assuntos dele vão para os dias seguintes; desfazer;
  - **troca:** arrastar um dia sobre outro com o mouse, aplicar "só esta semana" e conferir que os assuntos foram junto; repetir pelo teclado com "daqui pra frente"; desfazer;
  - **arquivo:** arrastar um arquivo do Explorador para a janela. Nada acontece.
- [x] Escrever a nota da decisão em `docs/decisoes/`. Ela registra o aviso sobre a ordem do Desfazer e quem reescreve `mudancas` e `dias_especiais` quando blocos ou matérias mudam. Registra também que o Planejamento atualiza a data guardada do "Até o fim da fase" quando remove uma fase ou muda o início dela (D1). Trocar a tabela de fatias do [índice](../INDEX.md).

## Fora desta fatia

- Ferramentas do `bosco-mcp` para mudar a semana: a IA continua só com as de hoje.
- "Mês e ano" como tela própria (o botão Ano fica desabilitado).
- Metas da semana, sugestões de revisão, a prova do dia de simulado e o cronômetro.
- Editar fases (Planejamento): a operação que estica, remove ou muda o início de uma fase, e o teste de que ela atualiza as mudanças "Até o fim da fase".

## Perguntas abertas

1. ~~**Trocar com o domingo livre?**~~ Respondida pelo dono em 2026-12-22: pode trocar com qualquer dia, inclusive o dia livre, que não é necessariamente o domingo. Está em D2 e D4.
2. ~~**Na troca de dias, os assuntos vão junto?**~~ Respondida pelo dono em 2026-12-22: vão junto, como na tela "Semana — dois dias trocados". A troca também tem as três opções. Está em D4.
3. ~~**Efeito em blocos ou em dias?**~~ Respondida pelo dono em 2026-12-22: os dois, como na tela. Quem perde mostra o tempo ("Química é adiada 1 semana"), e quem ganha mostra os blocos ("Física adianta 1 bloco"). Está em D7.
4. ~~**A folga conta como tempo livre da semana?**~~ Respondida pelo dono em 2026-12-22: conta. O dia de simulado não conta. Está em D3.
5. ~~**"Daqui pra frente" deve parar numa fase com grade própria?**~~ Respondida pelo dono em 2026-12-22: não para, vale até o fim do plano.
6. ~~**Trocar a terça com a quarta "daqui pra frente", com uma fase seguinte de grade própria: a terça recebe o quê?**~~ Respondida pelo dono em 2026-12-22: a quarta da fase nova. Por isso a troca é guardada como regra (D1).
7. ~~**Q1. Numa troca "Até o fim da fase" ou "Daqui pra frente", os assuntos vão junto em toda semana?**~~ Recomendação da análise aprovada pelo dono em 2026-12-22: só na semana dos dois dias arrastados. Nas seguintes, as matérias trocam e cada fila segue a ordem do curso. Está em D4.
8. ~~**Q2. Como a pessoa move o tempo livre na Semana?**~~ Recomendação da análise aprovada pelo dono em 2026-12-22: escolher "Livre" num bloco de matéria gasta o tempo livre da semana, como a folga, e o motor solta menos blocos no fim da semana. Está em D6.
9. ~~**Q3. Uma mudança "Até o fim da fase" acompanha a fase se a data de fim mudar depois?**~~ Respondida pelo dono em 2026-12-22: acompanha a fase. Se a fase for removida, vale a data de fim que ela tinha (D1).

Related: [Plano 3](2026-12-20-fatia-2-o-dia-se-reorganiza.md) · [Kit](2026-12-14-kit-claude-code.md) · [Edição em níveis](../sistema/edicao-em-niveis.md) · [Motor](../sistema/motor.md) · [Glossário](../sistema/glossario.md) · [Handoff](../design/HANDOFF.md) · [Fatia 2, decisões](../decisoes/2026-12-21-fatia-2-o-dia-se-reorganiza.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md)
