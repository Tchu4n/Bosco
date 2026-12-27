---
title: "Plano 7: Configuração, parte B2 (plano, blocos e dias)"
date: 2026-12-25
tags: [plano, configuracao, blocos, datas, historico]
status: concluído em 2026-12-26 no Linux; testado no Windows em 2026-12-27
---

# Plano 7: Configuração, parte B2 (plano, blocos e dias)

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [x]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** depois do Começar, a pessoa muda o nome e as datas do plano, os blocos, os dias de estudo e o tempo livre, vendo antes o efeito, sem mudar nada do que já passou.

**Arquitetura:** o plano ganha uma lista de rotinas com data ("deste dia em diante, estes blocos, dias e tempo livre"). Cada bloco leva o número da linha dele na grade, que não muda; `montar_semana` traduz linha em posição, dia a dia. Dois módulos novos no núcleo, `horarios.rs` e `datas.rs`, montam os lotes e os efeitos. A tela só desenha.

**Tecnologias:** as de hoje. Nenhuma dependência nova.

**Spec:** [Configuração, parte B2](../specs/2026-12-25-configuracao-plano-e-blocos-design.md), aprovada em 2026-12-25.

## O que já foi provado

Numa cópia do núcleo, em 2026-12-25: 10.800 histórias sorteadas, com mudança de blocos ("Hoje" e "Amanhã"), grade, trocas da Semana, feitas, "Ficou de ontem" e dias passando, e no fim tudo desfeito. **0 erro**, e os 447 testes que já existiam passam. O código da prova está em `.superpowers/sdd/2026-12-25-configuracao-plano-e-blocos/prova/` (fora do GitHub): serve de ponto de partida, não de código pronto.

**Ainda não provado:** as datas (tarefa 4), o Desfazer pelo Histórico (tarefa 5) e a migração do banco (tarefa 2). Cada uma tem o seu teste.

## Decisões

- **D1. Os blocos do começo ficam onde estão.** `Plano.blocos`, `dias_ativos` e `tempo_livre_minutos_semana` continuam sendo os do começo do plano, e entra `Plano.rotinas`, vazia até a primeira mudança. Nela, os do começo são copiados para a primeira rotina. A primeira rotina vale também antes do `desde` dela. Assim o histórico antigo, o JSON importado e o assistente continuam iguais.
- **D2. A próxima linha é calculada,** sem contador guardado: 1 + a maior linha em uso nas rotinas, nas mudanças da grade e nas grades das fases. Um número só volta a ser usado se nada mais aponta para ele, então o bloco novo nasce vazio e o Desfazer devolve o estado idêntico, sem exceção. Passou de 255: `BlocoInexistente`.
- **D3. Banco na versão 8.** Tabelas novas `rotina`, `bloco_da_rotina` e `dia_da_rotina`; coluna `feita.minutos`; e `bloco` passa a se chamar `bloco_inicial`. A troca de nome é de propósito: um `bosco-mcp` da versão 7 ainda aberto falha antes de gravar, em vez de regravar o plano sem os minutos.
- **D4. A feita guarda os minutos.** `Plano.feitas` vira `Vec<Feita>`, com a tarefa e os minutos. 0, como na presa, quer dizer a duração do bloco dela naquele dia: é o que vale para as já gravadas, e está certo porque o dia passado conserva a rotina dele.
- **D5. "Hoje" também fica apagado se deixaria o dia sem nenhum bloco:** "Hoje ficaria sem nenhum bloco." Achado da prova; a spec não previa.
- **D6. Mudar só nomes** troca o nome em todas as rotinas, sem criar uma de hoje ou de amanhã e sem mexer em presas. Se ainda não há nenhuma, grava a do começo com o nome novo. No Histórico, dá para desfazer sempre que ninguém mudou os blocos depois.
- **D7. Com o plano ainda não começado,** a lista fica só com a rotina nova. Sem isso, adiantar o início depois traria de volta os blocos de antes.
- **D8. A tarefa Atrasada cujo bloco de destino sai** continua no Hoje, no próximo bloco que não acabou. Achado da prova: a proteção de `semana::manter_no_bloco` a esquecia.
- **D9. Importar um plano** grava `DefinirRotinas` com as rotinas do arquivo (nenhuma, no formato de hoje) antes do `DefinirPlano`. O Desfazer devolve as duas coisas.
- **D10. Testes visuais.** Automático, abaixo de 2%: só "Configuração — filas e histórico" e as telas do assistente, que já existem e não podem piorar. Os dois cartões novos: conferência a olho contra "Configuração — perfil e plano" e "… blocos, grade, matérias", com captura no relatório.
- **D11. Quem faz** (tabela no fim desta seção). Opus 5.6 onde um erro estraga o plano da pessoa, Sonnet 5.6 onde o padrão é conhecido. A revisão tenta primeiro o Antigravity, pela ponte; sem login ou sem cota, um revisor do Claude Code.

Da conferência com `docs/sistema/` e `docs/decisoes/`, em 2026-12-25:

- **D12. Os dias passados sem pendência ficam respondidos** no mesmo lote (`ontem::dias_sem_aberta(antes)`), nas mudanças de blocos e de datas, como na fila e na Semana. Sem isso, a mudança poderia inventar tarefa aberta em ontem. A prova já fazia isso nos blocos; faltava escrever, e vale também para as datas ([Dia e tarefas](../sistema/dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta)).
- **D13. O "Ficou de ontem" mostra os blocos do dia escolhido.** Hoje a janela tem uma lista só; com a rotina mudando amanhã, hoje e os outros dias têm blocos diferentes.
- **D14. Fase que sai deixa a data de fim que tinha** nas mudanças "Até o fim da fase" que a seguiam ([Edição em níveis](../sistema/edicao-em-niveis.md#os-três-alcances)). Por isso `DefinirDatas` leva o fim novo de cada mudança atingida, e não só um par de datas.
- **D15. Troca de dias e reta final na mesma semana:** vale a regra que já existe, a troca deixa de valer naquela semana. Os blocos de hoje já começados ficam como estão, e o efeito avisa antes. Um dia já passado da mesma semana pode mudar no planejado, nunca no feito, como já acontece com o tempo livre.
- **D16. Reta final é a última fase, se for Só simulados.** Uma fase Só simulados no meio (plano importado) é uma fase como as outras.
- **D17. Mudar blocos ou datas não põe nem tira o dourado** de um dia: ele só é gravado ao marcar uma tarefa.
- **D18. O nome que já passa de 40 letras continua valendo** (o assistente não limita); o limite só pega quando a pessoa muda o nome.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 documentos | Sonnet | Sonnet |
| 1 linha e rotina no motor · 2 banco · 3 horários · 4 datas · 5 histórico | Opus | Opus |
| 6 comandos e Calendário · 7 cartão Plano · 8 cartão Blocos e dias | Sonnet | Opus |
| 9 revisão final | — | Opus |

Ordem: 0 e 1 juntas; 2; 3 e 4 juntas, em cópias separadas; 5; 6; 7; 8; 9. As de tela vão uma por vez, porque mexem nos mesmos arquivos.

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; escrita só por operação com inversa, em transação `IMMEDIATE`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- As 11 regras de "Regras que não podem quebrar" da spec.
- `Celula.bloco` nas grades das fases e `MudancaNaGrade::Celula.bloco` são **linha**. `Tarefa`, `Agendada`, `AtividadeFeita` e tudo o que sai de `montar_semana` são **posição no dia**. Só `motor.rs` converte.
- Cada ação é um lote, montado dentro de `Banco::aplicar_montando`. O efeito mostrado e o lote gravado saem da mesma função. O que não muda nada devolve `Erro::LoteVazio`.
- Mudança que mexeria no "Ficou de ontem" sem resposta devolve `OntemSemResposta`, pela mesma conferência que `rotina.rs` já usa.
- Operação gravada antes desta fatia continua sendo lida, desfeita e refeita igual.
- Textos em português do Brasil, com as palavras da spec.
- Quem muda um tipo que vai para a tela regenera `app/src/bindings.ts` e conserta o que deixou de compilar em `app/`, na mesma tarefa.
- Pare e pergunte ao dono se a tarefa pedir outra tabela ou coluna além das de D3, dependência nova ou mudar um ADR.

## Foco da revisão

1. **Posição lida como linha, ou de outro dia,** num plano que já mudou de blocos: Semana, "Ficou de ontem", fila, Histórico → tarefas 1 e 5.
2. **"Hoje" com tarefa Atrasada, presa ou adiantada** no bloco que sai → tarefa 3.
3. **Mudar datas com troca "até o fim da fase", folga marcada ou presa** no trecho que sai, ou com dois dias trocados nesta semana → tarefa 4.
4. **Banco da versão 7 com histórico,** desfeito até o começo depois de migrar → tarefa 2.
5. **Hora digitada pela metade** ou dois blocos trocados de lugar ao salvar → tarefa 8.

## Mapa dos arquivos

| Arquivo | Responsabilidade |
|---|---|
| `crates/bosco-nucleo/src/modelo.rs` | `Linha`, `BlocoDaRotina`, `RotinaDoPlano`, `Feita` |
| `crates/bosco-nucleo/src/motor.rs` | que rotina vale no dia; linha ↔ posição |
| `crates/bosco-nucleo/src/{semana,rotina,fila,ontem,historico}.rs` | dizer de que dia falam; ações e motivos novos |
| `crates/bosco-nucleo/src/{operacoes,tabelas,banco}.rs` | `DefinirRotinas`, `DefinirDatas`, versão 8 |
| `crates/bosco-nucleo/src/horarios.rs` (novo) | blocos, dias e tempo livre: mudar, efeito, leitura |
| `crates/bosco-nucleo/src/datas.rs` (novo) | nome e datas do plano: mudar, efeito, leitura |
| `app/src-tauri/src/lib.rs` | comandos |
| `app/src/componentes/{CartaoPlano,CartaoBlocos}.tsx` (novos) | os dois cartões |
| `app/src/componentes/CamposDoDia.tsx` (novo) | os campos do passo "Dia", para o assistente e o cartão |
| `app/src/telas/frases-do-plano.ts` (novo) | textos dos dois efeitos |

---

### Tarefa 0: a fonte da verdade

- [x] `docs/sistema/modelo-de-dados.md`: D1 a D4 e a versão 8; trocar "Quem renumera blocos reescreve as mudanças…" por "A linha do bloco na grade nunca muda; a posição é traduzida dia a dia".
- [x] `motor.md`: a rotina do dia, o tempo livre pela segunda-feira, D15 e a exceção em "Mexer na fila com o dia em andamento": com "Hoje", a tarefa do bloco tirado pula para o próximo. `edicao-em-niveis.md`: a mesma exceção em "O que pode mudar, e desde quando", a linha no lugar do bloco e D14. `dia-e-tarefas.md`: a tabela "O bloco de hoje" da spec e D5. `plano-fases-eventos.md`: como a reta final acompanha a data limite, e a prova adiada durante ela.
- [x] `operacoes-desfazer-ia.md`: as três linhas e os quatro motivos do Histórico. `desempenho.md`: a feita passa a guardar os minutos. `glossario.md`: **Rotina** e **Linha**.
- [x] `docs/design/mapa-telas.md`: os cartões Plano e Blocos e dias, sem "Dias livres por semana", com o campo da reta final (≠).
- [x] Pronto: portões em 0; nenhuma frase de `docs/sistema/` contradiz a spec ou este plano.

### Tarefa 1: a linha e a rotina no motor

**Arquivos:** `modelo.rs`, `motor.rs`, `ontem.rs`, `semana.rs`, `rotina.rs`, `fila.rs`, `historico.rs`, `operacoes.rs`; testar em `tests/rotinas_com_data.rs` (novo).

**Produz:**
- `Linha(pub u8)`; `BlocoDaRotina { linha: Linha, bloco: Bloco, cortado: Option<u16> }`, em que `cortado` é a duração de antes do bloco cortado no meio; `RotinaDoPlano { desde: Date, blocos: Vec<BlocoDaRotina>, dias_ativos: Vec<Weekday>, tempo_livre_minutos_semana: u16 }`; `Plano.rotinas: Vec<RotinaDoPlano>` com `#[serde(default)]`; `MudancaNaGrade::Celula.bloco: Linha`.
- Em `motor`, para o núcleo: `rotina_em(&Plano, Date) -> Option<&RotinaDoPlano>`, `blocos_em(&Plano, Date) -> Cow<[Bloco]>`, `minutos_em(&Plano, Date, u8) -> u16`, `linha_em(&Plano, Date, u8) -> Option<Linha>`, `posicao_em(&Plano, Date, Linha) -> Option<u8>`, `mesma_linha(antes: &Plano, depois: &Plano, Date, u8) -> Option<u8>`. `blocos_do_plano` deixa de existir.
- `Operacao::DefinirRotinas(Vec<RotinaDoPlano>)`; a inversa é a lista de antes. Validar: `desde` em ordem e sem repetir, `conferir_blocos` em cada uma, linhas sem repetir na mesma rotina.

- [x] Testes, vistos falhar, sobre `semana.json` com uma segunda rotina gravada à mão:
  - `quarta_muda_quinta_vale`: rotina nova com `desde` na quinta: `blocos_em` de segunda a quarta são os antigos, e de quinta em diante, os novos;
  - `bloco_antes_da_manha`: com um bloco de linha 3 às 05:00, a Manhã passa à posição 1 e continua com a matéria que tinha em cada dia; a posição 0 é Livre e não é oferecida como próximo tempo livre (nasceu livre na grade);
  - `bloco_entre_manha_e_tarde`: o mesmo no meio do dia, conferindo `hoje`, `semana` e `rotina::ler`;
  - `linha_sem_bloco_e_ignorada`: sem a Noite, nenhuma tarefa na linha dela, e a troca gravada para ela continua em `mudancas`;
  - `tempo_livre_da_segunda`: a semana com duas rotinas usa o tempo livre da que vale na segunda;
  - `bloco_cortado_conserva_a_duracao`: `minutos_em` de um bloco com `cortado: Some(150)` é 150;
  - `atrasada_sem_destino` (D8): o destino da Atrasada sai, e ela aparece no próximo bloco do Hoje com a mesma duração.
- [x] Implementar a partir de `prova/nucleo.diff`. Sem rotinas gravadas, `montar_semana` não copia as células: na prova, a cópia levou `encaixar` de 0,16 para 0,37 ms.
- [x] Pronto: os testes novos e os antigos passam sem mudar o que os antigos esperam, fora escrever `Linha(…)`; `encaixar` sem rotinas não fica mais de 10% mais lento.

### Tarefa 2: o banco na versão 8

**Arquivos:** `modelo.rs`, `banco.rs`, `tabelas.rs`, `operacoes.rs` e quem lê `feitas`; testar em `tests/{tabelas,oplog,concorrencia,importar}.rs`. Criar `tests/fixtures/banco_v7.db` com o código de hoje **antes** de mudar `VERSAO`, com checkpoint e com feitas, presas, atividade feita, matéria apagada, trocas dos três alcances e histórico.

**Consome:** `RotinaDoPlano` e `DefinirRotinas` (tarefa 1).

**Produz:**
- `Feita { #[serde(flatten)] tarefa: Tarefa, #[serde(default)] minutos: u16 }`; `Plano.feitas: Vec<Feita>`; `Plano::esta_feita(&self, &Tarefa) -> bool`; `MarcarFeita(Feita)` e `DesmarcarFeita(Feita)`. Procurar uma feita compara só a tarefa; a inversa de desmarcar leva os minutos guardados.
- `operacoes::marcar_feita` guarda os minutos que o Hoje mostra na tarefa. `motor::minutos_da_feita(&Plano, &Feita) -> u16` resolve o 0 (D4).
- Migração 8:

```sql
ALTER TABLE bloco RENAME TO bloco_inicial;
ALTER TABLE feita ADD COLUMN minutos INTEGER NOT NULL DEFAULT 0;
CREATE TABLE rotina (ordem INTEGER PRIMARY KEY, desde TEXT NOT NULL, tempo_livre_minutos_semana INTEGER NOT NULL);
CREATE TABLE bloco_da_rotina (
    rotina INTEGER NOT NULL, posicao INTEGER NOT NULL, linha INTEGER NOT NULL,
    nome TEXT NOT NULL, inicio TEXT NOT NULL, fim TEXT NOT NULL, cortado INTEGER,
    PRIMARY KEY (rotina, posicao)
);
CREATE TABLE dia_da_rotina (rotina INTEGER NOT NULL, ordem INTEGER NOT NULL, dia_semana INTEGER NOT NULL, PRIMARY KEY (rotina, ordem));
```

- `gravar_lote_em`, `desfazer_lote` e `voltar` conferem `user_version` dentro da transação e devolvem `VersaoNova` se for maior que `VERSAO`.

- [x] Testes, vistos falhar:
  - `banco_da_versao_7`: abre com a mesma previsão por matéria, `rotinas` vazia e `minutos` 0; desfazer tudo e refazer tudo dá o mesmo estado;
  - `rotina_vai_e_volta`: gravar, reabrir e desfazer dão o estado idêntico, com `cortado`;
  - `feita_atrasada_guarda_os_minutos`: a da Manhã (290 min) feita à noite guarda 290; trocar os horários depois não muda o que `minutos_da_feita` devolve;
  - `desmarcar_operacao_antiga`: `{"MarcarFeita":{"dia":…,"bloco":0,"assunto":1001,"parte":1}}`, sem minutos, é lida, desfeita e refeita;
  - `versao_subiu_no_meio`: com o banco aberto, outra conexão põe `user_version = 9`; as três entradas devolvem `VersaoNova(9)` e nada muda;
  - `conector_da_versao_7`: as consultas que o código da 7 fazia antes de gravar (`SELECT … FROM bloco`) falham no banco 8;
  - `importar_com_rotinas` (D9): importar por cima de um plano com rotinas e desfazer devolve as rotinas.
- [x] Implementar.
- [x] Pronto: os testes passam; `bosco-mcp --importar` aceita o JSON de hoje.

### Tarefa 3: mudar blocos, dias e tempo livre

**Arquivos:** `horarios.rs` (novo), `lib.rs`, `banco.rs` (erros); testar em `tests/horarios.rs` (novo), com o sorteio em `tests/comum/`.

**Consome:** tarefas 1 e 2.

**Produz:**
- `ValeDesde { Hoje, Amanha }`; `BlocoPedido { linha: Option<Linha>, bloco: Bloco }`, em que `None` é bloco novo; `PedidoDeHorarios { blocos: Vec<BlocoPedido>, dias_ativos: Vec<Weekday>, tempo_livre_minutos_semana: u16, desde: ValeDesde }`.
- `horarios::mudar(&Plano, &PedidoDeHorarios, DateTime) -> Result<(Vec<Operacao>, EfeitoNosHorarios), Erro>`.
- `horarios::trocar(&Plano, Vec<RotinaDoPlano>, mexe: Date, DateTime) -> Result<Vec<Operacao>, Erro>`: a operação, as presas, feitas e atividades com a posição nova, e a proteção da fila e os dias respondidos (D12). A tarefa 5 também a usa.
- `horarios::ler(&Plano, DateTime) -> Option<Horarios>`, com `Horarios { blocos: Vec<BlocoPedido>, dias_ativos, tempo_livre_minutos_semana, terminou: Option<Date> }`: a última rotina.
- `EfeitoNosHorarios { desde: Option<Date>, pergunta: bool, hoje_nao_da: Option<HojeNaoDa>, efeitos: Vec<EfeitoNaFila>, termina_antes: Option<Date>, termina: Option<Date>, pulam: Vec<Pulo>, voltam: Vec<Voltam>, tempo_livre_desde: Option<Date>, sem_materia: Vec<String> }`; `desde: None` = só nomes. `Pulo { nome: String, de: String, para: Option<String> }`; `Voltam { bloco: String, quantas: u32 }`; `HojeNaoDa { ComFeito(String), SemBloco }`.
- Erros novos: `HojeNaoDa(HojeNaoDa)`, `PlanoTerminou(Date)`. Em `Erro::detalhe`, `HojeNaoDa` vai só com o tipo: o nome do bloco é da pessoa e não entra no registro ([Diagnóstico](../sistema/diagnostico.md)). No último dia do plano, também `PlanoTerminou`.

- [x] Testes, vistos falhar (`semana.json`; Manhã 06:00–10:50, Tarde 14:00–16:30, Noite 19:00–21:00):
  - um por linha da tabela "O bloco de hoje" da spec, com os horários conferidos;
  - `tirar_a_tarde_as_15h`: a aberta aparece na Noite como Atrasada, com 150 min; a Tarde fica 14:00–15:00; `pulam` diz de "Tarde" para "Noite"; Desfazer devolve tudo;
  - `tirar_a_tarde_sem_noite`: `para: None`, e no dia seguinte `ficou_de_ontem` a traz;
  - `noite_com_feito` e `hoje_sem_bloco`: `hoje_nao_da` preenchido com "Amanhã", e o pedido com "Hoje" recusado;
  - `mudar_duas_vezes_no_mesmo_dia`: a segunda parte da rotina de hoje já gravada, e a lista fica com uma rotina de hoje e uma de amanhã;
  - `criar_dar_materia_tirar_criar`: no mesmo dia, o bloco novo nasce Livre em todos os dias;
  - `so_o_nome` (D6): "Tarde" vira "Depois do almoço" também em `semana` de um dia passado; `desde: None`; as rotinas só mudam no nome;
  - `antes_de_comecar` (D7): mudar os blocos, adiantar o início em 3 dias: o primeiro dia já usa os novos;
  - `tempo_livre_da_proxima_segunda`: `tempo_livre_desde` é a segunda seguinte, e os livres desta semana não mudam;
  - `presa_acompanha_o_bloco`: presa à Tarde de sexta, criar um bloco antes da Manhã: ela continua na Tarde; tirar a Tarde: volta para a fila, e `voltam` diz "Tarde", 1;
  - `ontem_nao_ganha_tarefa` (D12): sem nada pendente, mudar os blocos grava ontem como respondido, e `ficou_de_ontem` continua vazio; com pendência que mudaria, `OntemSemResposta`;
  - `dourado_fica` (D17): num dia dourado, criar um bloco com "Hoje" não tira o dourado; tirar o único bloco com tarefa aberta não o põe;
  - `plano_1_sem_blocos`: num plano com `blocos` vazio, `ler` traz os três padrão, e tirar a Noite funciona;
  - `sorteado`: a prova, com pelo menos 2.000 histórias na suíte e 10.000 numa rodada só, anotada no relatório.
- [x] Implementar a partir de `prova/horarios.rs`, que **não** trata só nomes (D6), plano não começado (D7), pedido igual ao atual, plano sem blocos gravados (banco do Plano 1: a rotina do começo leva os blocos padrão) nem o efeito.
- [x] Pronto: os testes passam; o efeito é conferido no sorteio contra o plano depois de aplicado.

### Tarefa 4: mudar nome e datas

**Arquivos:** `datas.rs` (novo), `lib.rs`, `operacoes.rs`, `banco.rs` (erros), `configuracao.rs`; testar em `tests/datas.rs` (novo).

**Consome:** tarefa 2.

**Produz:**
- `Operacao::DefinirDatas { nome: String, inicio: Date, limite: Date, fases: Vec<Fase>, ate: Vec<(u32, Ate)> }`. `ate` leva a posição e o `Ate` novo de cada mudança da grade que segue uma fase cujo início mudou (o início novo) ou que sai (o fim que ela tinha, D14). A inversa leva os valores de antes, nas mesmas posições. Desfeita do meio pelo Histórico, `ate` é recalculado. Valida as fases como `DefinirPlano`, numa função comum.
- `MudancaNoPlano { Nome(String), Datas { inicio: Date, limite: Date, reta_final: Reta } }`; `Reta { Junto, Sem, Em(Date) }`: `Junto` = a mesma distância até a data limite.
- `datas::mudar(&Plano, &MudancaNoPlano, DateTime) -> Result<(Vec<Operacao>, EfeitoNoPlano), Erro>` e `datas::ler(&Plano, DateTime) -> Option<DadosDoPlano>`, com `DadosDoPlano { nome, inicio, limite, reta_final: Option<Date>, inicio_abre: bool, limite_abre: bool, reta_abre: bool }`.
- `EfeitoNoPlano { reta_antes: Option<Date>, reta: Option<Date>, ultimo_dia: Date, efeitos: Vec<EfeitoNaFila>, termina_antes: Option<Date>, termina: Option<Date>, fases_que_saem: Vec<String>, trocas_que_param: Vec<(Date, Date)>, soltas: u32, dias_que_saem: u32, so_reta_final: bool, semanas: Option<u32> }`; `semanas` só quando são menos de 4; `trocas_que_param` são as desta semana com um dos dias de hoje em diante e as da semana em que a reta final entra (D15).
- Erros novos, em `Erro::detalhe` só com o tipo: `NomeDoPlanoInvalido`, `PlanoJaComecou`, `SemTempoAntesDaRetaFinal`, `RetaFinalInvalida`; os que já existem para o resto.

**As fases novas,** nesta ordem:
1. Reta final (D16) que ainda não começou sai da lista; a que já começou fica.
2. Com `Em` ou `Sem` durante a reta final: ela termina hoje, e entra uma fase de Conteúdo de amanhã até a véspera da nova, com o nome da última de Conteúdo e `grade: None`.
3. Fase que começa depois do novo fim do conteúdo, ou acaba antes do novo início, sai. Se tinha grade e a seguinte não tem, a grade passa para a seguinte.
4. A primeira começa em `inicio`; a última antes da reta final acaba na véspera dela, ou na data limite.
5. Entra a reta final nova.

O lote: `Desagendar` as presas que ficam fora do plano ou dentro da reta final nova, `DefinirTipoDia` Normal nos dias especiais que saem, `DefinirDatas`, a proteção da fila e os dias respondidos (D12).

- [x] Testes, vistos falhar:
  - `adiar_leva_a_reta_junto`: limite de 7 para 21 nov 2027: a reta final vai de 1 para 15 set, e `ultimo_dia` é 14 set;
  - `sem_tempo_antes_da_reta`: `Junto` que cairia hoje, ou no início, é recusado; `Em` e `Sem` com o mesmo limite são aceitos;
  - `adiar_durante_a_reta`: `Junto` só estica, com `so_reta_final`; `Em` abre conteúdo de amanhã até a véspera, os assuntos voltam a entrar, e os dias de reta que passaram continuam de reta;
  - `fase_some_e_volta`: encurtar até sair "2º semestre" passa a grade dele adiante, e Desfazer devolve o estado idêntico; esticar de novo não a recria;
  - `avisa_quem_nao_cabe`: sem reta final, limite para antes do fim de Matemática: Matemática vem em vermelho, mesmo com a data dela igual;
  - `ate_o_fim_da_fase_segue`: troca "até o fim da fase" acompanha o novo fim e o novo início;
  - `fase_que_sai_deixa_o_fim` (D14): troca "até o fim da fase" gravada, fase esticada, depois tirada e o plano esticado de novo: a troca vale até o fim que a fase tinha ao sair;
  - `troca_e_reta_na_mesma_semana` (D15): hoje quarta, trocada com sexta; reta final a partir de amanhã: `trocas_que_param` traz as duas datas, o bloco de hoje já começado conserva a tarefa, e Desfazer devolve tudo;
  - `so_simulados_no_meio` (D16): a fase do meio não sai nem anda com a data limite;
  - `ontem_nao_ganha_tarefa` (D12), como na tarefa 3;
  - `presas_e_folgas_saem`: contadas no efeito e devolvidas pelo Desfazer;
  - `inicio_so_antes_de_comecar`, `limite_ate_o_dia_dela`, `nome_vazio`, `nome_com_41`; `nome_comprido_de_antes` (D18): num plano com nome de 50 letras, mudar a data limite funciona;
  - `sorteado`: datas misturadas com rotinas, grade, Semana e feitas; desfazer tudo volta ao idêntico; nenhum dia até hoje muda de fase, bloco ou matéria, fora o tempo livre da semana e o caso de D15; fases em ordem, sem buraco, a última no limite. Mesmo tamanho da tarefa 3.
- [x] Implementar. O efeito mede cada matéria pelo evento e pelo limite **novos** e lista quem mudou de data ou passou a não caber; `fila::efeitos` continua como está para quem já a usa.
- [x] Pronto: os testes passam.

### Tarefa 5: o Histórico

**Arquivos:** `historico.rs`, `app/src/telas/frases-do-historico.ts`; testar em `tests/historico.rs` e ao lado das frases.

**Consome:** `horarios::trocar`, `DefinirDatas`, `DefinirRotinas`.

**Produz:** `Acao::{MudouNomeDoPlano, MudouDatas, MudouBlocos}` ("Mudou o nome do plano", "Mudou as datas do plano", "Mudou os blocos e dias") e `Impedimento::{PlanoMudou, BlocosMudaram, JaValendo}` ("O plano mudou depois", "Os blocos mudaram depois", "Já começou a valer"); "Este dia já passou" é o `JaPassou` que existe.

- [x] Testes, vistos falhar:
  - cada frase e cada motivo da spec, um teste por linha das duas tabelas;
  - desfazer a mudança de blocos de ontem para amanhã, com uma troca da Semana feita depois: a troca fica, e a presa ganha a posição certa;
  - com uma rotina que mudou ontem, desfazer uma troca antiga da grade: os blocos de hoje ficam com a matéria certa;
  - desfazer uma linha antiga que prende, marca ou desmarca, num dia cuja rotina mudou depois: vai para a posição da mesma linha, ou é recusada com "Os blocos mudaram depois" se ela não existe mais no dia;
  - desfazer uma troca "até o fim da fase" depois de as datas mudarem o `Ate` dela (D14): recusada com "A grade mudou depois", sem mudar nada;
  - trazer de volta uma troca de grade cuja linha foi reusada por outro bloco: recusada com "Os blocos mudaram depois" (D2);
  - o sorteio das tarefas 3 e 4, escolhendo uma linha qualquer do Histórico para desfazer: ou recusa sem mudar nada, ou o plano continua válido e nenhuma feita muda.
- [x] Implementar.
- [x] Pronto: os testes passam; nenhum `match` de operação com `_ =>` escondendo as duas novas.

### Tarefa 6: comandos e o Calendário

**Arquivos:** `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado), `semana.rs`, `ontem.rs`, `app/src/telas/modais/FicouDeOntem.tsx`, `app/src/telas/{Semana.tsx,semana-do-banco.ts,configuracao-do-banco.ts}`, `app/src/componentes/DiaDaSemana.tsx`, `crates/bosco-mcp`.

**Produz:**
- Comandos `horarios(agora)`, `efeito_nos_horarios(pedido, agora)`, `mudar_horarios(pedido, agora)`, `dados_do_plano(agora)`, `efeito_no_plano(mudanca, agora)`, `mudar_plano(mudanca, agora)`. Erros por código, como em `mudar_rotina`.
- `DiaDaSemana.blocos: Vec<Bloco>` no lugar de `Semana.blocos`.
- `FicouDeOntem.blocos: Vec<BlocosDesde>`, com `BlocosDesde { desde: Date, nomes: Vec<String> }`, de hoje em diante (D13).
- A loja da Configuração lê e relê `horarios` e `dados_do_plano` junto com `rotina`.

- [x] Testes, vistos falhar:
  - na página Calendário, botão Semana, com a rotina mudada numa quarta: segunda a quarta mostram os blocos antigos, e quinta em diante, os novos;
  - trocar uma célula de quinta grava na linha do bloco que a tela mostra, e a frase da janela "Aplicar a troca" leva o nome dele;
  - na página Hoje, janela "Ficou de ontem", com a rotina mudando amanhã: "Num dia que eu escolher" mostra os blocos de hoje para hoje e os novos para depois; trocar de dia limpa o bloco que não existe nele; "No próximo tempo livre" diz o nome do bloco daquele dia;
  - o feito num bloco tirado continua no dia em que foi feito, com o nome e o horário;
  - `crates/bosco-mcp/tests/stdio.rs`: o conector lê e grava num plano com rotinas.
- [x] Implementar e regenerar os bindings.
- [x] Pronto: testes passam; `git diff --exit-code app/src/bindings.ts` limpo depois de regenerar de novo; os testes visuais da Semana continuam abaixo de 2%.

### Tarefa 7: o cartão Plano

**Arquivos:** `CartaoPlano.tsx` (novo), `frases-do-plano.ts` (novo), `Configuracao.tsx`; testes em `app/tests/configuracao.spec.ts` e ao lado das frases.

- [x] Testes, vistos falhar:
  - Configuração → Seções: "Plano" abre o grupo do Perfil e leva o foco ao cartão;
  - o nome grava ao sair do campo, com Enter e ao fechar a janela, como o Perfil; vazio mostra o erro e não grava;
  - escolher outra data não grava; aparecem "Data limite: 7 nov → 21 nov", a frase da reta final, "O plano recebe assuntos até…", **Cancelar** e **Mudar datas**; Cancelar volta ao de antes;
  - "Não sobra tempo antes da reta final" deixa **Mudar datas** apagado até a pessoa escolher outra data ou "Sem";
  - as frases "As semanas novas são de reta final. Para voltar a receber assuntos, mude a data dela.", "A fase 2º semestre sai do plano.", a das presas e a das folgas; o aviso de menos de 4 semanas; "A troca de qua 6 com sex 8 deixa de valer: a reta final entra nessa semana.";
  - a data de outro ano leva o ano ("7 nov 2027"), como nos outros avisos de previsão;
  - depois de gravar, o aviso "Datas do plano mudadas" traz **Desfazer**;
  - a IA grava ou o minuto vira: o efeito é pedido de novo, e a data escolhida fica;
  - campo fechado diz o motivo: "O plano já começou", "O plano terminou em 7 nov";
  - com "Ficou de ontem" pendente, "Primeiro responda o que ficou de ontem." e "Ir para o Hoje";
  - tudo pelo teclado; o leitor de tela ouve o efeito mudar.
- [x] Implementar, com `CampoData` do assistente e o desenho do efeito que a Grade semanal usa.
- [x] Pronto: testes do navegador passam; captura ao lado do PNG no relatório; "Configuração — filas e histórico" abaixo de 2%.

### Tarefa 8: o cartão Blocos e dias

**Arquivos:** `CamposDoDia.tsx` (novo, tirado de `assistente/Dia.tsx`), `CartaoBlocos.tsx` (novo), `frases-do-plano.ts`, `Configuracao.tsx`, `assistente/Dia.tsx`; testes em `app/tests/{configuracao,assistente}.spec.ts`.

- [x] Testes, vistos falhar:
  - Configuração → Seções: "Blocos e dias" abre o grupo da Grade, com o cartão em cima dela;
  - mudar algo mostra "Mudanças não salvas", o efeito, **Cancelar** e **Salvar**; sair da seção descarta;
  - "Vale a partir de: Hoje / Amanhã, sáb 26 dez" só aparece com bloco criado, tirado ou de horário mudado; começa em Amanhã; trocar a escolha troca o efeito;
  - "Hoje" apagado com "A Noite de hoje já tem tarefa feita." ou "Hoje ficaria sem nenhum bloco.";
  - as frases "Cálculo mental passa da Tarde para a Noite.", "2 tarefas marcadas para a Noite voltam para a fila.", "O tempo livre novo vale de seg 28 dez.", "Só o nome muda.", "Os dias que já passaram ficam como estão.";
  - salvar um bloco novo mostra "Bloco Tarde 2 criado, ainda sem matéria. Escolha na Grade semanal.", e a Grade embaixo ganha a linha dele;
  - trocar os horários de dois blocos e salvar funciona; sobrepostos, sem bloco e sem dia mostram os erros do assistente e apagam **Salvar**; a hora pela metade também;
  - depois de salvar, o aviso traz **Desfazer**, também o do bloco criado; sem bloco criado, diz "Blocos e dias salvos";
  - a IA grava ou o minuto vira: o efeito é pedido de novo, e o que foi digitado fica; se os próprios blocos mudaram (a IA ou o Desfazer do menu), o cartão mostra os gravados e diz "Os blocos mudaram. Confira de novo.";
  - a data de outro ano leva o ano;
  - no último dia do plano: "O plano terminou em 7 nov.";
  - o assistente continua igual, e os testes visuais dele, abaixo de 2%.
- [x] Implementar. O efeito é pedido 300 ms depois da última tecla, e a resposta de um pedido velho é descartada.
- [x] Pronto: testes do navegador passam; captura ao lado do PNG no relatório.

### Tarefa 9: revisão final e teste no app

- [x] Revisão da branch inteira por um agente que não escreveu nada, com o foco acima.
- [x] No app compilado, com uma cópia do plano: adiar a data limite, criar um bloco e dar matéria a ele, tirar com "Hoje" um bloco em andamento, tirar a Noite com tarefa feita nela, ver o feito no Calendário, e desfazer tudo até o banco ficar idêntico.
- [x] Todos os itens de "Como saber que está pronto" da spec, cada um com o teste ou a captura que o prova.
- [x] Obsidian em dia: nota de decisões, arquitetura, situação das regras em `docs/sistema/INDEX.md`, próximas fatias (banco na versão 8), índices.
- [x] Portões em 0. Avisar o dono: o app e o `bosco-mcp` são trocados juntos.

Related: [Spec](../specs/2026-12-25-configuracao-plano-e-blocos-design.md) · [Plano 6](2026-12-24-configuracao-rotina.md) · [Próximas fatias](../proximas-fatias.md) · [Workflow](../workflow.md)
