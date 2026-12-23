---
title: "Plano 3: fatia 2, o dia se reorganiza"
date: 2026-12-20
tags: [plano, nucleo, hoje, reorganizacao]
status: concluído
---

# Plano 3: fatia 2, o dia se reorganiza

> **Para agentes:** use superpowers:subagent-driven-development, com o prompt-modelo e o prompt de revisor do [kit](2026-12-14-kit-claude-code.md). Passos com `- [ ]`. **Aprovado pelo dono em 2026-12-21, com as decisões D1 a D8 como estão.** Roda numa branch própria, criada pelo dono.

**Meta:** o Hoje acompanha o dia de verdade. A tarefa que não coube na manhã passa para a tarde, com aviso e Desfazer. A tarefa atual mostra o tempo andando. O que ficou aberto ontem é resolvido numa janela, que mostra o efeito antes de aplicar. O dia todo feito vira dourado no calendário do Mês. E a janela perde a faixa preta do Windows.

**Arquitetura:** o motor continua puro: o arrasto e o cronômetro são calculados a partir do relógio, sem gravar nada (D3, D5). Só gravam as escolhas da pessoa: tarefa marcada para um dia e bloco (`agendada`), dia dourado (`dia_completo`) e até que dia o "Ficou de ontem" já foi respondido (`dia_resolvido`). Tudo isso entra na migração 4, sempre por operação com inversa (D2). A interface só desenha e chama comandos.

**Ferramentas:** as do Plano 2. Nenhuma dependência nova: a barra de título usa a API de janela do `@tauri-apps/api`, que já está instalada, e o toast usa o `Aviso` que já existe.

**Spec:** [dia e tarefas](../sistema/dia-e-tarefas.md), [motor](../sistema/motor.md), [modelo de dados](../sistema/modelo-de-dados.md), [operações](../sistema/operacoes-desfazer-ia.md), [handoff](../design/HANDOFF.md) e [mapa das telas](../design/mapa-telas.md). Telas em `docs/design/telas/`: "Hoje — 14_05, manhã não terminou", "Hoje — ficou de ontem", "Hoje — ficou de ontem, dia escolhido", "Hoje — ficou de ontem, várias tarefas", "Hoje — dia completo", "Hoje — calendário aberto". A barra de título não tem tela (D8).

## As fatias do núcleo

A fatia 2 do Plano 2 foi dividida em duas (D1). As fatias seguintes andam uma casa.

| Fatia | Plano | O que entrega |
|---|---|---|
| 1. Do Hoje vazio ao dia | Plano 2 (concluído) | tabelas do modelo, assistente, assuntos colados ou digitados, Hoje com feita, desfazer e refazer |
| **2. O dia se reorganiza** | este | barra de título do app, Atrasada e arrasto entre blocos, cronômetro da Atual, "Ficou de ontem", dia completo e o calendário do Mês |
| 3. A semana | Plano 4 | Semana com edição em níveis, troca de dias, dia de simulado ou folga, previsões na tela |
| 4. Configuração e filas | Plano 5 | Configuração (perfil e plano, blocos, grade, matérias, filas, histórico), importar planilha e PDF, reordenar fila, eventos |
| 5. Lembretes | Plano 6 | Pendências, notificações e sino, aniversário |
| 6 em diante | depois | Planejamento (fases e metas), revisão, simulados, desempenho, assistente de IA, Mais detalhes |

## Decisões (aprovadas pelo dono em 2026-12-21)

As que mudam o modelo de dados ou uma regra de `docs/sistema/` são do dono, pela regra do `CLAUDE.md`.

- **D1. A fatia 2 vira duas.** A Semana precisa de uma biblioteca de arrastar com teclado (dependência nova, com motivo) e de um jeito de guardar a troca de uma semana só. Isso é um plano inteiro. Separada, a parte do Hoje chega antes à cliente, e o retorno dela ajuda a desenhar a Semana.
- **D2. Três coisas novas no banco (muda o modelo de dados).** Elas entram na migração 4:
  - **`agendada` (assunto, parte, dia, bloco):** uma parte de assunto presa a um dia e bloco. O motor a põe ali e ela sai do fluxo da fila: o próximo assunto da matéria sobe. Serve ao "No próximo tempo livre", ao "Num dia que eu escolher" e ao Desfazer do arrasto (D3);
  - **`dia_completo` (dia):** os dias dourados;
  - **`plano.dia_resolvido` (data, opcional):** o último dia cujas tarefas abertas já foram respondidas no "Ficou de ontem".
  - Um banco da versão 3 abre e migra sem perder nada. As operações antigas continuam legíveis.
- **D3. O arrasto é calculado, não gravado (muda uma regra).** Ao desenhar o Hoje, a tarefa aberta de um bloco que já acabou aparece no próximo bloco do mesmo dia, como Atrasada. Se o bloco que acabou é o último do dia, ela fica onde está e vai para o "Ficou de ontem" no dia seguinte.
  - O toast sai uma vez por tarefa: "<Bloco> não terminou · <Assunto> foi para <Próximo bloco>". Os nomes saem como a pessoa os escreveu ("Manhã não terminou · Cálculo mental foi para Tarde"), porque os blocos podem ter qualquer nome. A tela desenhada diz "para a tarde".
  - O **Desfazer** do toast prende a tarefa no bloco de onde ela saiu: grava uma `agendada` com esse bloco. Ela não é mais arrastada, e o Ctrl+Z desfaz isso como qualquer passo. Como nada foi gravado no arrasto, não há outra coisa para desfazer.
  - A linha de baixo da Atrasada diz "Atrasada de <Bloco> · <duração>". O rodapé do bloco soma as Atrasadas e fica vermelho quando passa do tempo do bloco: "4h50 de 4h00 — 50 min a mais", como na tela (a regra dizia "passou 50 min").
- **D4. Como funciona o "Ficou de ontem".**
  - **Quando abre:** ao abrir o app, e também quando a data muda com o app aberto, se algum dia entre `dia_resolvido` e ontem deixou tarefa aberta. Sem `dia_resolvido`, vale só ontem, e só se ontem não for antes do início do plano.
  - **O que conta como aberta:** o que o motor punha naquele dia, mais as agendadas para ele, menos o que foi feito.
  - **O efeito de cada opção** compara com o plano em que a tarefa tivesse sido feita. "No próximo tempo livre" e "Num dia que eu escolher" mostram "não muda"; "A fila anda" mostra quantos dias a matéria atrasa.
  - **"No próximo tempo livre":** o primeiro bloco liberado pelo tempo livre, de hoje em diante e ainda não terminado. Se vier antes um dia fora dos dias de estudo, vale o primeiro bloco desse dia. Se não houver nenhum até a data limite, a opção aparece com aviso e continua possível (avisa, não bloqueia). Nesse caso, a opção que já vem marcada é "A fila anda".
  - **"Num dia que eu escolher":** o campo de data com máscara (D7 do Plano 2) e o bloco. Vale de hoje até a data limite. Se o bloco já tem tarefa, aparece um aviso vermelho, mas a escolha continua possível.
  - **Fechar no X** é igual a "A fila anda" para todas. Toda resposta grava `dia_resolvido = ontem` no mesmo lote, e o Desfazer traz a janela de volta.
  - **"Não perguntar de novo" não aparece nesta fatia.** A tela diz que a escolha "muda em Configuração", e a Configuração só chega na fatia 4. Sem ela, a pessoa não teria como voltar atrás.
- **D5. A pílula da Atual conta desde o começo do bloco.** O relógio grande do Hoje continua mostrando a hora, como já faz. O que conta o tempo é só a pílula pequena da tarefa Atual, como na tela: a tarde começa às 14:00 e, às 14:05, ela diz "ATUAL · 0:05 de 2h30" (confirmado pelo dono em 2026-12-21).
  - A **Atual** é a primeira tarefa aberta do bloco de agora que não é Atrasada.
  - Passado o tempo da tarefa, ele continua contando ("2:40 de 2h30").
  - Não tem botão de começar nem de parar; esse cronômetro é o dos Simulados.
  - Com `prefers-reduced-motion`, o selo fica parado e só o número muda.
- **D6. Dia completo.**
  - Quando uma marcação de feita fecha todas as tarefas do dia, contando as Atrasadas e as agendadas, o mesmo lote grava o dia como dourado. Desmarcar no mesmo dia tira o dourado; o Desfazer também.
  - A janela "Dia completo!" abre uma vez, na marcação.
  - A frase vem de uma lista curta de frases de domínio público, escolhida pelo dia, que o dono pode trocar. A citação da tela Hoje usa a mesma lista.
  - Um dia sem tarefa nenhuma (domingo livre) nunca fica dourado.
- **D7. O calendário do Mês entra nesta fatia.** Sem ele, o dourado não aparece em lugar nenhum. O botão Mês abre o calendário da tela "Hoje — calendário aberto": os dourados, o hoje com contorno e um ponto por matéria do dia. Nos dias que passaram, os pontos vêm das feitas; nos que vêm, do motor. As setas andam entre os meses do plano. Clicar num dia não faz nada por enquanto; na fatia 3, abre a Semana.
- **D8. Barra de título sem faixa nova (não tem tela).** A cliente pediu para tirar a faixa preta do Windows sem perder espaço, e o design não tem essa barra. Proposta:
  - a janela fica sem a moldura do sistema (`decorations: false`);
  - ela é arrastada pela parte vazia da barra de pílulas e do topo do menu lateral, e o clique duplo maximiza;
  - minimizar, maximizar e fechar viram três botões redondos, no estilo adesivo, no fim da barra de pílulas, depois do sino. O sino continua no mesmo lugar em todas as telas;
  - na versão de teste, a das páginas de exemplo, os três botões não aparecem, porque as telas foram desenhadas sem eles. O teste visual segue comparando o conteúdo;
  - o dono e a cliente conferem a olho.

## Restrições globais

- Todas as do [Plano 1](2026-12-14-fundacao-e-spikes.md#restrições-globais), do [Plano 2](2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md#restrições-globais) e do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; tipos TS gerados; sem `unwrap`/`expect` fora de testes; datas em `jiff::civil`; escrita só por operação com inversa, em `BEGIN IMMEDIATE`; cor só por variável do tema; teste primeiro; pronto = `scripts/portoes.sh` com código 0.
- **Uma matéria por bloco continua** (decisão de 2026-12-20). Nada aqui muda isso: a Atrasada é uma tarefa a mais no bloco, mas nenhuma regra nova mistura matérias.
- **O passado não muda:** o feito fica com a data e o bloco em que foi marcado. Uma Atrasada marcada na tarde fica feita na tarde.
- **Textos:** os das telas, em português do Brasil, com os nomes de bloco e de matéria como a pessoa os escreveu.
  - Rodapé que passou do tempo: "<planejado> de <tempo do bloco> — <excesso> a mais", com o excesso em "50 min" abaixo de uma hora e em "1h10" a partir dela. Fora disso, o rodapé fica como já é.
  - Cronômetro: "<decorrido> de <duração>" ("0:05 de 2h30").
  - Janela do dia completo: "Dia completo!", "Parabéns, <nome>. Você fez tudo o que estava planejado para hoje.", "<Dia da semana>, <dia> de <mês> ficou dourado no calendário." e o botão Fechar.
- **Avisa, não bloqueia:** bloco estourado, dia escolhido cheio, nenhum tempo livre até a data limite.
- **Toda ação nova se desfaz e se refaz:** aplicar o "Ficou de ontem", o Desfazer do toast e o dia completo. Desfazer volta ao estado idêntico.

## Foco da revisão

1. **A data muda com o app aberto** (passa da meia-noite, ou o relógio é mudado): o Hoje passa para o dia novo e o "Ficou de ontem" abre, sem precisar fechar o app → teste na tarefa 7.
2. **Vários dias sem abrir** (um fim de semana, uma semana): a janela lista as tarefas de todos esses dias, cada uma com seu destino, e soma o efeito; 40 tarefas não travam a tela → testes nas tarefas 4 e 7.
3. **Desfazer cada ação nova** volta ao estado idêntico, e o Refazer reaplica → testes nas tarefas 2, 4 e 5.
4. **Bordas do arrasto:** tarefa aberta no último bloco do dia, bloco seguinte de outra matéria, Atrasada marcada como feita e um bloco que começa com a janela aberta → testes nas tarefas 3 e 6.
5. **Banco da versão 3** com operações do Plano 2: abre, migra e continua desfazendo → teste na tarefa 2.

---

### Tarefa 1: barra de título do app

**Arquivos:**
- Modificar: `app/src-tauri/tauri.conf.json` (`decorations: false`), `app/src-tauri/capabilities/default.json`, `app/src/telas/Casca.tsx`.
- Criar: `app/src/componentes/BotoesDaJanela.tsx`, com teste.

**Interfaces:**
- Produz: `BotoesDaJanela()`, que chama `getCurrentWindow().minimize()`, `.toggleMaximize()` e `.close()` de `@tauri-apps/api/window`.
- Permissões novas, com o motivo no pull request: `core:window:allow-minimize`, `allow-toggle-maximize`, `allow-close`, `allow-start-dragging`, `allow-is-maximized`.

- [x] **Passo 1: testes que falham** (Vitest, com a API de janela simulada):
  - os três botões têm os rótulos "Minimizar", "Maximizar" ("Restaurar" quando a janela está maximizada) e "Fechar", e cada um chama a função certa;
  - a barra de pílulas e o topo do menu lateral têm `data-tauri-drag-region`, e os botões e pílulas dentro deles não têm;
  - no modo `teste` (`import.meta.env.MODE === 'teste'`), os botões não aparecem.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar como em D8, com os botões no estilo do `BotaoAdesivo` e foco visível. Vale para todas as telas que usam a `Casca`; as que não a usam (o assistente) ganham a mesma barra.
- [x] **Passo 4:** passam; os testes visuais existentes continuam abaixo de 2%.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 2: o que o banco guarda de novo (migração 4)

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{modelo,operacoes,tabelas,banco}.rs`.
- Testar: `crates/bosco-nucleo/tests/{tabelas,oplog,modelo}.rs`, com uma fixture nova: um banco da versão 3.

**Interfaces:**
- Produz:
  - `struct Agendada { assunto: AssuntoId, parte: u8, dia: Date, bloco: u8 }`;
  - no `Plano`: `agendadas: Vec<Agendada>`, `dias_completos: Vec<Date>` e `dia_resolvido: Option<Date>`, todos com `#[serde(default)]`;
  - as operações `Agendar(Agendada)`, `Desagendar(Agendada)`, `MarcarDiaCompleto(Date)`, `DesmarcarDiaCompleto(Date)` e `DefinirDiaResolvido(Option<Date>)`, cada uma com a inversa;
  - a migração 4, com as tabelas `agendada` e `dia_completo` e a coluna `plano.dia_resolvido`; `VERSAO` passa a 4.

- [x] **Passo 1: testes que falham:**
  - `banco_v3_migra`: a fixture da versão 3 abre, fica na versão 4, mantém o plano e o histórico, e o `desfazer` do último lote antigo funciona;
  - `ida_e_volta_das_tabelas`: um plano com agendadas, dias completos e `dia_resolvido` é gravado e lido igual;
  - `inversas_novas`: cada operação nova, aplicada e depois desfeita, volta ao estado idêntico; isso entra também na propriedade do `oplog`;
  - `validar`: `Agendar` recusa assunto que não existe, parte maior que os blocos do assunto, bloco que não existe e dia fora do plano.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 3: o motor com agendadas, Atrasada e cronômetro

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/motor.rs`.
- Testar: `crates/bosco-nucleo/tests/{hoje,motor_regras}.rs`.

**Interfaces:**
- Consome: a tarefa 2.
- Produz:
  - `encaixar` põe cada agendada no seu dia e bloco e a tira do fluxo da fila;
  - `EstadoTarefa` ganha `Atrasada`. `TarefaDeHoje` ganha `origem: Option<String>` (o bloco de onde a Atrasada veio) e `minutos: u16`;
  - `BlocoDoDia` ganha `cronometro_desde: Option<Time>` (o começo do bloco, quando ele tem uma Atual), `minutos_planejados: u16` e `minutos_feitos: u16`;
  - `Hoje` ganha `arrastadas: Vec<Arrasto>`, com `struct Arrasto { tarefa: Tarefa, nome: String, de: String, para: String }`, para o toast.

- [x] **Passo 1: testes que falham:**
  - `agendada_sai_da_fila`: um assunto agendado para sábado à tarde aparece lá, e o próximo assunto da matéria sobe para o lugar dele;
  - `atrasada_vai_para_o_proximo_bloco`: segunda às 14:05 com a tarefa da manhã aberta → ela é a 1ª da Tarde, `Atrasada`, com `origem = "Manhã"`; a tarefa da Tarde é a `Atual`, com `cronometro_desde = 14:00`;
  - `ultimo_bloco_nao_arrasta`: às 22:00, a tarefa aberta da Noite fica na Noite;
  - `presa_nao_arrasta`: uma agendada no próprio bloco da manhã (o Desfazer do toast) fica na Manhã depois das 10:50;
  - `atrasada_feita_fica_na_tarde`: marcada na Tarde, ela aparece `Feita` na Tarde e sai da conta da Manhã;
  - `rodape_estoura`: Manhã de 4h50 arrastada para uma Tarde de 4h00 → `minutos_planejados` = 290 + 240 e `minutos` da Atrasada = 290;
  - `cronometro_so_com_atual`: entre blocos e em bloco todo feito → `cronometro_desde = None`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar; a duração de uma tarefa é a do bloco para o qual ela foi planejada.
- [x] **Passo 4:** passam; o teste de 0,10 ms por encaixe do Plano 1 continua abaixo de 50 ms.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 4: o "Ficou de ontem" no núcleo

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/ontem.rs`.
- Testar: `crates/bosco-nucleo/tests/ontem.rs`.

**Interfaces:**
- Consome: as tarefas 2 e 3.
- Produz:
  - `ficou_de_ontem(plano: &Plano, hoje: Date) -> Option<FicouDeOntem>`;
  - `struct FicouDeOntem { dia: Date, tarefas: Vec<Aberta>, tempo_livre: Option<(Date, u8)> }`. O `dia` é o último dia com tarefa aberta, para o texto "Segunda terminou com 1 tarefa aberta". `tempo_livre` é o lugar do "No próximo tempo livre";
  - `struct Aberta { tarefa: Tarefa, nome: String, materia: String, materia_cor: String, minutos: u16, padrao: Destino }`;
  - `enum Destino { TempoLivre, Dia { dia: Date, bloco: u8 }, FilaAnda }`;
  - `efeito(plano: &Plano, escolhas: &[(Tarefa, Destino)], hoje: Date) -> Vec<Efeito>`, com `struct Efeito { materia: MateriaId, nome: String, dias: i32, termina: Option<Date> }`. Compara com o plano em que as tarefas tivessem sido feitas (D4). O mesmo cálculo serve depois à Semana;
  - `bloco_cheio(plano: &Plano, dia: Date, bloco: u8) -> bool`, para o aviso vermelho do dia escolhido;
  - `resolver(plano: &Plano, escolhas: &[(Tarefa, Destino)], hoje: Date) -> Result<Vec<Operacao>, Erro>`: um `Agendar` por tarefa que não é `FilaAnda`, mais `DefinirDiaResolvido(Some(ontem))`.

- [x] **Passo 1: testes que falham:**
  - `tudo_feito_nao_abre`: ontem sem tarefa aberta → `None`;
  - `uma_aberta`: a tarefa de segunda aberta, na terça → 1 `Aberta`; `tempo_livre` = o 1º bloco liberado pelo tempo livre da semana, e `padrao = TempoLivre`;
  - `sem_tempo_livre`: tempo livre 0 e todos os dias de estudo até a data limite → `tempo_livre = None` e `padrao = FilaAnda`;
  - `efeitos`: `FilaAnda` → `dias = 1` na matéria da tarefa; `TempoLivre` e `Dia` → `dias = 0`;
  - `varios_dias`: `dia_resolvido` na sexta e hoje na segunda seguinte → as tarefas abertas de sábado (domingo é livre) e nenhuma de sexta;
  - `sete_dias_quarenta_tarefas`: uma semana sem abrir → todas as abertas, em ordem de dia e bloco, num lote só ao resolver;
  - `dia_escolhido_cheio`: `bloco_cheio` é `true` num bloco que já tem tarefa e `false` num bloco liberado;
  - `fechar_no_x_e_desfazer`: `resolver` com tudo `FilaAnda` → só `DefinirDiaResolvido`; aplicado e desfeito, `ficou_de_ontem` volta igual;
  - `dia_fora_do_plano`: `Dia` antes de hoje ou depois da data limite → `Erro`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 5: dia completo e o mês no núcleo

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/mes.rs`.
- Modificar: `crates/bosco-nucleo/src/{operacoes,motor}.rs`.
- Testar: `crates/bosco-nucleo/tests/{dia_completo,mes}.rs`.

**Interfaces:**
- Consome: as tarefas 2 e 3.
- Produz:
  - `marcar_feita(plano: &Plano, tarefa: Tarefa, agora: DateTime) -> Vec<Operacao>`, que acrescenta `MarcarDiaCompleto` quando a marcação fecha o dia;
  - `desmarcar_feita(plano: &Plano, tarefa: Tarefa, agora: DateTime) -> Vec<Operacao>`, que acrescenta `DesmarcarDiaCompleto` quando o dia era dourado;
  - `Hoje` ganha `dia_completo: bool`;
  - `mes(plano: &Plano, ano: i16, mes: i8, hoje: Date) -> Mes`, com `struct Mes { dias: Vec<DiaDoMes>, anterior: bool, seguinte: bool }` e `struct DiaDoMes { dia: Date, dourado: bool, hoje: bool, cores: Vec<String> }`. `cores` são as cores das matérias do dia: das feitas, no passado; do motor, de hoje em diante. `anterior` e `seguinte` dizem se o mês vizinho ainda está dentro do plano.

- [x] **Passo 1: testes que falham:**
  - `ultima_feita_doura`: marcar a última tarefa do dia → o lote tem `MarcarDiaCompleto(hoje)`, e `Hoje.dia_completo = true`;
  - `atrasada_conta`: com uma Atrasada aberta, marcar as tarefas do bloco não doura; marcar também a Atrasada doura;
  - `desmarcar_tira` e `desfazer_tira`: os dois tiram o dourado;
  - `domingo_nunca_doura`: um dia sem tarefa não fica dourado;
  - `mes_de_janeiro`: o mês do exemplo traz os dourados gravados, o hoje marcado e as cores das matérias de cada dia; o mês do início não tem `anterior`.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 6: comandos do app

**Arquivos:**
- Modificar: `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado), `app/src-tauri/tests/comandos.rs`.

**Interfaces:**
- Consome: as tarefas 3, 4 e 5.
- Produz, com o erro registrado no log como os outros:
  - Leitura: `hoje` (com os campos novos); `ficou_de_ontem(hoje: Date) -> Option<FicouDeOntem>`; `efeito(escolhas: Vec<(Tarefa, Destino)>, hoje: Date) -> Vec<Efeito>`; `bloco_cheio(dia: Date, bloco: u8) -> bool`; `mes(ano: i16, mes: i8, hoje: Date) -> Mes`.
  - Gravação: `resolver_ficou_de_ontem(escolhas: Vec<(Tarefa, Destino)>, hoje: Date)`; `prender_no_bloco(t: Tarefa)`, o Desfazer do toast, que grava uma `Agendar` no bloco de origem; `marcar_feita(t, agora)` e `desmarcar_feita(t, agora)` passam a usar os construtores da tarefa 5.

- [x] **Passo 1: testes que falham** em `tests/comandos.rs`, pelo IPC de teste:
  - `ontem_de_ponta_a_ponta`: uma tarefa aberta ontem → `ficou_de_ontem` traz 1; `resolver_ficou_de_ontem` com `TempoLivre` → `hoje` no dia do tempo livre mostra a tarefa; `desfazer` → `ficou_de_ontem` volta;
  - `prender_e_desfazer`: `prender_no_bloco` → a tarefa fica na Manhã; `desfazer` → ela volta a aparecer como Atrasada;
  - `dourado_pelo_comando`: `marcar_feita` na última tarefa → `mes` traz o dia dourado;
  - `bloco_que_comeca`: `hoje` às 13:59 e às 14:00 → a Atual muda de bloco.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar; o teste `gera_bindings_ts` regenera `bindings.ts`.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 7: o Hoje que se reorganiza

**Arquivos:**
- Modificar: `app/src/telas/{Hoje.tsx,hoje-do-banco.ts,tipos.ts,hoje-exemplo.ts}`, `app/src/componentes/{Bloco,Tarefa}.tsx`.
- Criar: `app/src/telas/frases.ts` e `app/src/telas/modais/DiaCompleto.tsx`, com testes.

**Interfaces:**
- Consome: `hoje`, `prender_no_bloco`, `marcar_feita`, `desmarcar_feita`, `versao_dados`.

- [x] **Passo 1: testes que falham** (Vitest):
  - a Atrasada tem contorno laranja, o selo do bonequinho correndo e a linha "Atrasada de Manhã · 4h50";
  - para cada item de `arrastadas`, sai um toast "Manhã não terminou · Cálculo mental foi para Tarde", uma vez só; o Desfazer dele chama `prender_no_bloco`;
  - o cronômetro mostra "0:05 de 2h30" às 14:05 e "0:06 de 2h30" um minuto depois, com o relógio simulado;
  - o rodapé fica vermelho, com o ícone de aviso, quando `minutos_planejados` passa do tempo do bloco: "4h50 de 4h00 — 50 min a mais";
  - a marcação que devolve `dia_completo = true` abre a janela "Dia completo!", com o nome, a frase do dia e "Segunda, 11 de janeiro ficou dourado no calendário."; Fechar e Esc fecham, e o foco volta;
  - a data mudar com o app aberto relê o Hoje do dia novo;
  - `frases.ts` devolve a mesma frase o dia todo e outra no dia seguinte.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
  - Teste visual "Hoje — 14_05, manhã não terminou", abaixo de 2%, com dados de exemplo novos em `hoje-exemplo.ts`. A faixa de Revisão sugerida e o selo do sino, que são de outras fatias, ficam mascarados no Playwright (`mask`).
  - O "Hoje" que já é testado continua abaixo de 2%.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 8: a janela "Ficou de ontem"

**Arquivos:**
- Criar: `app/src/telas/modais/FicouDeOntem.tsx`, com testes.
- Modificar: `app/src/telas/Hoje.tsx` (abre a janela).

**Interfaces:**
- Consome: `ficou_de_ontem`, `efeito`, `bloco_cheio`, `resolver_ficou_de_ontem`.

- [x] **Passo 1: testes que falham** (Vitest):
  - **Uma tarefa:** o título "Ficou de ontem", com o ícone `person-simple-run`; "Segunda terminou com 1 tarefa aberta. Para onde ela vai?"; o cartão da tarefa e as 3 opções, cada uma com o seu efeito. A opção marcada é a `padrao`, e o aviso Info mostra o efeito dela. Aplicar chama `resolver_ficou_de_ontem` uma vez;
  - **Num dia que eu escolher:** aparecem a data e o bloco; com `bloco_cheio = true`, um aviso vermelho, e Aplicar continua habilitado;
  - **Sem tempo livre:** a 1ª opção mostra o aviso e continua possível;
  - **Várias tarefas:** cada uma tem o seu destino (Tempo livre · Escolher dia · Fila anda), e "Para todas" aplica um destino a todas; o aviso mostra o efeito somado; 40 tarefas rolam por dentro da janela;
  - o X e o Esc chamam `resolver_ficou_de_ontem` com tudo `FilaAnda`;
  - a data mudar com o app aberto abre a janela, se `ficou_de_ontem` trouxer tarefa;
  - a caixa "Não perguntar de novo" não aparece (D4).
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar como `Modal` do Mantine, seguindo as três telas "Hoje — ficou de ontem". Teste visual "Hoje — ficou de ontem", abaixo de 2%, com a caixa "Não perguntar de novo" mascarada.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 9: o calendário do Mês

**Arquivos:**
- Criar: `app/src/componentes/CalendarioDoMes.tsx`, com teste.
- Modificar: `app/src/telas/Casca.tsx` (o botão Mês abre o calendário).

**Interfaces:**
- Consome: `mes`.

- [x] **Passo 1: testes que falham** (Vitest):
  - o botão Mês abre um `Popover` com "Janeiro 2027", as letras S T Q Q S S D e os dias do mês na semana certa;
  - o dia dourado usa a variável de dourado do tema, o hoje tem contorno, e cada dia tem um ponto por cor de matéria;
  - as setas chamam `mes` do mês vizinho e ficam desabilitadas fora do plano;
  - Esc fecha, e o foco volta para o botão Mês;
  - cada dia tem um nome acessível ("11 de janeiro, dourado"), e a cor nunca é a única pista.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar seguindo "Hoje — calendário aberto". Sem teste visual: o dono confere a olho.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 10: fechar a fatia

- [x] Revisão final da branch inteira (subagent-driven-development, `references/final-review.md`), com `ponytail:ponytail-review` e `security-review`.
- [x] O CI verde no Ubuntu e no Windows, e o instalador gerado (run 50991361389, commit 349b1c0, 2026-12-22: 70 testes visuais passando). Refazer depois dos últimos ajustes (saudação, limpeza).
- [x] O dono confere a olho a barra de título, o calendário e as telas sem teste visual (2026-12-22, pelas fotos das páginas de exemplo; a cliente testou tudo no Windows).
- [x] Na máquina da cliente (2026-12-22, guiado pelo Antigravity dela; tudo passou menos o aviso do tempo livre com várias tarefas, que diz "Nenhuma matéria atrasa" quando o tempo livre não dá — em correção; sugestões dela: calendário no "Escolher dia" e contador de atraso por matéria):
  - instalar por cima; o banco dela migra para a versão 4, e o app abre;
  - trocar o `bosco-mcp.exe` da Área de Trabalho pelo do pacote novo, porque o antigo recusa o banco da versão 4;
  - **barra:** arrastar a janela pela barra, minimizar, maximizar e restaurar, fechar, e redimensionar pelas bordas;
  - **arrasto:** deixar uma tarefa da manhã aberta e adiantar o relógio para a tarde. Ela aparece Atrasada, com o toast; Desfazer a prende na manhã;
  - **Ficou de ontem:** deixar uma tarefa aberta e adiantar o relógio para o dia seguinte. A janela abre; testar as três opções e o Desfazer;
  - **dia completo:** marcar tudo do dia; a janela abre, e o dia fica dourado no Mês.
- [x] Atualizar `docs/sistema/` com o que esta fatia decidiu: D2 em [modelo de dados](../sistema/modelo-de-dados.md); D3, D4, D5 e D6 em [dia e tarefas](../sistema/dia-e-tarefas.md); as agendadas no [motor](../sistema/motor.md). Escrever a nota da decisão em `docs/decisoes/` e trocar a tabela de fatias do [índice](../INDEX.md).

Related: [Plano 2](2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md) · [Workflow](../workflow.md) · [Sistema](../sistema/INDEX.md) · [Handoff](../design/HANDOFF.md) · [Um bloco, uma matéria](../decisoes/2026-12-20-um-bloco-uma-materia.md)
