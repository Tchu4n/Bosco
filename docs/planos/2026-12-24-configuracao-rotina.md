---
title: "Plano 6: Configuração, parte B1 (perfil, matérias e grade)"
date: 2026-12-24
tags: [plano, configuracao, materias, grade, perfil]
status: construído e testado no Linux em 2026-12-25; testado no Windows em 2026-12-27
---

# Plano 6: Configuração, parte B1 (perfil, matérias e grade)

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [ ]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** depois do Começar, a pessoa muda o perfil, cria, edita e apaga matérias sem perder o que já fez, troca o que cada bloco recebe toda semana, vendo antes o efeito e o dia em que o plano termina, e marca no Hoje a atividade fixa que fez.

**Arquitetura:** um módulo novo no núcleo, `rotina.rs`, monta os lotes, o efeito e o que a tela lê. A mudança da grade é uma troca sem fim (`MudancaNaGrade::Celula` com `Ate::Sempre`) posta no lugar certo da lista. A matéria apagada ganha uma data e é o motor que a trata; nada é removido. A tela só desenha.

**Tecnologias:** as de hoje. Nenhuma dependência nova.

**Spec:** [Configuração, parte B1](../specs/2026-12-24-configuracao-rotina-design.md), com as duas mudanças que o dono pediu em 2026-12-24.

## Decisões

- **D1. A matéria apagada tem data.** `Materia.apagada: Option<Date>`. De `apagada` em diante, `montar_semana` entrega as células dela como Livre (depois das mudanças e trocas, sem contar no tempo livre gasto) e `encaixar` ignora a fila dela. Antes da data, o conteúdo dos blocos e o que foi feito não mudam; o tempo livre dos dias que já passaram **na mesma semana** pode mudar de lugar (o limite que a spec aceita), e se isso mudasse as perguntas do "Ficou de ontem" a exclusão é recusada até a pessoa responder. Filas, feitas e assuntos ficam no banco. **Provado** com 4.500 planos sorteados numa cópia do núcleo.
- **D2. Banco na versão 7:** `ALTER TABLE materia ADD COLUMN apagada TEXT` e `CREATE TABLE atividade_feita (dia TEXT NOT NULL, bloco INTEGER NOT NULL, nome TEXT NOT NULL, minutos INTEGER NOT NULL, PRIMARY KEY (dia, bloco))`. As duas aprovadas pelo dono em 2026-12-24; nenhuma outra mudança no modelo de dados.
- **D3. Apagar com "Ficou de ontem" pendente é recusado** (`OntemSemResposta`) se alguma tarefa da pergunta é da matéria. A prova achou o defeito: sem isso, a janela perguntaria sobre uma matéria que não existe mais.
- **D4. Onde entra a mudança da grade.** Posição: logo depois da última mudança `Sempre` que mexe na célula (a de célula no mesmo dia da semana e bloco, ou a troca que envolve o dia); sem nenhuma, 0. Início: o primeiro dia da semana pedido, de `max(hoje, início do plano)` em diante, em fase de Conteúdo e até a data limite, em que:
  - o conteúdo de nenhum bloco de hoje já começado muda;
  - nenhum bloco de hoje já começado, e que tinha tarefa, ganha outra.

  Se a semana não serve, tenta a seguinte. Sem semana até a data limite, `LoteVazio`. **Provado** com 4.500 planos sorteados, uma célula por vez; várias no mesmo lote e o Desfazer pelo Histórico ainda não foram provados.
  - **Quando já há uma mudança sem fim que começa mais adiante na mesma célula** (ajuste de 24/12, achado na revisão da tarefa 2): a mudança entra logo depois da última sem fim que já vale no início dela, e outra igual entra logo depois de cada **célula** sem fim que começa mais tarde, valendo a partir do início daquela. Uma **troca de dias** sem fim conta sempre como já valendo, mesmo que comece depois: é o caso raro que a spec aceita. Sem isso, uma troca "Só esta semana" anterior a um "Daqui pra frente" futuro sumiria sem aviso, contra a regra 4 da spec. Por isso uma célula pode gerar mais de uma `InserirMudancaNaGrade` no lote.
- **D5. A tabela** é a grade de uma semana depois da data limite e do último início de mudança, com só as mudanças `Sempre`. Mostra a grade da última fase de Conteúdo; hoje nenhuma tela cria outra.
- **D6. "Quando termina"** usa `encaixar().previsao` e `ultimo_dia_com_assunto`. O plano termina na maior data entre as matérias com assunto aberto.
- **D7. Nome de matéria:** sem espaços nas pontas e sem repetir entre as não apagadas, ignorando maiúsculas. Vale para criar e editar.
- **D8. Histórico.** A mudança de grade feita aqui se distingue da feita no Calendário porque grava `InserirMudancaNaGrade`, e não `MudarGrade`. Motivos novos do botão apagado:

| Caso | Frase |
|---|---|
| a matéria foi editada ou apagada depois | "Esta matéria mudou depois" |
| criou uma matéria que já tem assunto ou bloco | "Esta matéria já está em uso" |
| a linha é de assunto ou tarefa de matéria apagada | "A matéria foi apagada" |
| trazer de volta uma matéria cujo nome já é de outra | "Já existe outra matéria com este nome" |
| o perfil mudou depois | "O perfil mudou depois" |
| a mesma mudança de grade foi feita de novo depois | "A grade mudou depois" |

- **D9. Testes visuais.** O layout muda em relação ao desenho (um grupo de cartões por vez). Automático, abaixo de 2%: só "Configuração — filas e histórico", que já existe e não pode piorar. Os cartões novos e as janelas: conferência a olho contra os PNGs, com captura no relatório.
- **D10. Quem faz (tabela abaixo).** Opus 5.6 onde um erro estraga o plano da pessoa, Sonnet 5.6 onde o padrão é conhecido. A revisão tenta primeiro o Antigravity, pela ponte; com a cota abaixo de 30%, um revisor do Claude Code.
- **D11. A atividade fixa feita** guarda o dia, o bloco, o nome e a duração do bloco naquele dia, porque a B2 muda os horários e o Desempenho precisa das horas. Só se marca a de hoje. Sem marcar, ela não vira Atrasada, não entra no "Ficou de ontem", não é a Atual e não impede o dia dourado; marcada, também não doura um dia sem tarefa.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 documentos · 5 comandos | Sonnet | Sonnet |
| 1 matéria no núcleo · 2 rotina · 4 histórico | Opus | Opus |
| 10 atividade fixa no Hoje | Sonnet | Opus |
| 3 o que a tela lê · 6 perfil e matérias · 7 grade · 8 atividade fixa | Sonnet | Opus |
| 9 revisão final | — | Opus |

Ordem: 0 e 1 juntas; depois 2; depois 3 e 4 juntas, em cópias separadas; 5; 10; 6; 7; 8; 9. As de tela vão uma por vez, porque mexem nos mesmos arquivos.

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; escrita só por operação com inversa, em transação `IMMEDIATE`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- Nenhuma operação daqui remove ou muda uma feita.
- Cada ação é um lote, montado dentro de `Banco::aplicar_montando`. Desfazer devolve o estado idêntico.
- O efeito mostrado e o lote gravado saem da mesma função.
- O que não muda nada devolve `Erro::LoteVazio`, e a tela trata como nada a fazer.
- Operação gravada antes desta fatia continua sendo lida, desfeita e refeita igual.
- Textos em português do Brasil, com as palavras da spec.
- Quem muda um tipo que vai para a tela regenera `app/src/bindings.ts` e conserta o que deixou de compilar em `app/`, na mesma tarefa.
- Pare e pergunte ao dono se a tarefa pedir outra tabela ou coluna, dependência nova ou mudar um ADR.

## Foco da revisão

1. **Matéria apagada vazando:** lista, menu do Calendário, conector da IA, aviso, efeito, "Ficou de ontem" → tarefas 1 e 2.
2. **Mudar a grade com o dia em andamento,** com hoje trocado com outro dia ou tempo livre no fim da semana → tarefa 2.
3. **Última semana antes da reta final e plano que ainda não começou** → tarefa 2.
4. **Criar matéria com o nome de uma apagada e depois desfazer a exclusão pelo Histórico** → tarefa 4.
5. **IA criando assunto na matéria enquanto a janela "Apagar" está aberta:** o lote é montado na hora de gravar, e a tela relê → tarefas 5 e 6.

## Mapa dos arquivos

| Arquivo | Responsabilidade |
|---|---|
| `crates/bosco-nucleo/src/modelo.rs`, `tabelas.rs`, `banco.rs` | `Materia.apagada`, `AtividadeFeita`, versão 7 |
| `crates/bosco-nucleo/src/operacoes.rs` | `DefinirMateria`, `MarcarAtividade`; nome (D7) |
| `crates/bosco-nucleo/src/motor.rs` | matéria apagada (D1); a atividade no Hoje (D11) |
| `crates/bosco-nucleo/src/rotina.rs` (novo) | mudar, efeito e leitura |
| `crates/bosco-nucleo/src/historico.rs` | ações e motivos novos |
| `app/src-tauri/src/lib.rs` | comandos |
| `app/src/telas/Configuracao.tsx`, `configuracao-do-banco.ts` | grupos de cartões e a loja |
| `app/src/componentes/{CartaoPerfil,CartaoMaterias,CartaoGrade}.tsx` (novos) | os três cartões |
| `app/src/telas/modais/{JanelaDaMateria,AtividadeFixa}.tsx` (novos) | as janelas; a primeira substitui `assistente/EditarMateria.tsx` |
| `app/src/componentes/materia.ts` | os 48 ícones e as 19 cores |
| `app/src/telas/frases-da-rotina.ts` (novo) | textos do efeito, de "Quando termina" e da exclusão |

---

### Tarefa 0: a fonte da verdade

- [x] `docs/sistema/desempenho.md` (novo, "planejado"): as duas tabelas de "O que o Desempenho vai precisar" da spec (Desempenho e as outras telas), com o aviso de que a B2 precisa guardar a duração da feita. Ligar em `docs/sistema/INDEX.md`.
- [x] `motor.md`: D1, D4 e D6. `modelo-de-dados.md`: `apagada`, a atividade feita, versão 7, e trocar a frase "Quem renumera blocos ou remove matéria reescreve as mudanças" para falar só de blocos.
- [x] `edicao-em-niveis.md`: a porta "Configuração → Grade semanal" é uma troca sem fim que respeita as que têm fim. `operacoes-desfazer-ia.md`: D8.
- [x] `dia-e-tarefas.md` e `glossario.md`: D11 (a atividade fixa no Hoje).
- [x] `docs/design/mapa-telas.md`: grupos de cartões, "Quando termina", sem duração, sem "Vale em", sem círculo de cores, confirmação no menu.
- [x] Pronto: portões em 0; nenhuma frase de `docs/sistema/` contradiz a spec ou este plano.

### Tarefa 1: a matéria no núcleo

**Arquivos:** `modelo.rs`, `tabelas.rs`, `banco.rs`, `operacoes.rs`, `motor.rs`, `configuracao.rs`, `semana.rs`, `fila.rs`; testar em `tests/{oplog,tabelas,motor_regras,configuracao}.rs`. Criar `tests/fixtures/banco_v6.db` com o código de hoje **antes** de mudar `VERSAO`, com checkpoint e com matérias, feitas, trocas dos três alcances e histórico.

**Produz:**
- `Materia { nome, icone, cor, apagada: Option<Date> }`, com `#[serde(default)]`.
- `Plano::materias_ativas(&self) -> impl Iterator<Item = (MateriaId, &Materia)>`.
- `Operacao::DefinirMateria(MateriaId, Materia)`; a inversa é a matéria de antes; `MateriaInexistente` se não há.
- `AtividadeFeita { dia: Date, bloco: u8, nome: String, minutos: u16 }`, com `Ord`, e `Plano.atividades_feitas: BTreeSet<AtividadeFeita>` com `#[serde(default)]`.
- `Operacao::MarcarAtividade(AtividadeFeita)` e `DesmarcarAtividade(AtividadeFeita)`, uma a inversa da outra. Marcar um dia e bloco já marcados dá `Erro::AtividadeJaFeita`; desmarcar o que não está, `Erro::AtividadeNaoFeita`. Quem monta o plano de novo (assistente) trata `atividades_feitas` como trata `feitas`.

**Quem passa a usar só as ativas:** a lista e a matéria inicial de `configuracao`, o menu de `semana`, `semana::mudaram`, `fila::efeitos`, a matéria de destino em `fila::com_dados`, `operacoes::id_da_materia`, a conferência de nome, `motor::avisos` e `listar_materias` do `bosco-mcp`. **Quem continua vendo todas:** `hoje`, `mes`, os dias passados de `semana` e o Histórico, porque mostram o que foi feito.

- [x] Testes, vistos falhar:
  - `apagada_vale_da_data_em_diante`: na fixture `semana.json`, Física apagada na quarta; `grade_por_baixo` da segunda ainda tem Física, a da segunda seguinte tem Livre no lugar;
  - `apagada_nao_gasta_tempo_livre`: com tempo livre de 4 h, `livres_da_semana` da semana seguinte soma as mesmas 4 h ou mais, sem descontar os blocos de Física;
  - `apagada_sai_da_previsao`: sem `previsao` futura, sem `PassaDoLimite` e sem `AssuntoAdiado` dela; as feitas continuam em `Encaixe.tarefas`;
  - `nome_repetido`: "  física " é recusado com Física ativa e aceito com Física apagada; editar Física para "FÍSICA" é aceito;
  - `banco_da_versao_6`: abre, `apagada` vazia em todas, e desfazer e refazer tudo dá o mesmo estado;
  - `atividade_feita_vai_e_volta`: marcar, gravar, reabrir e desfazer dão o estado idêntico; marcar duas vezes no mesmo bloco é recusado;
  - `sorteado_apagar`: a prova de D1, com o gerador `Sorteio` de `tests/fila.rs` movido para `tests/comum/mod.rs`.
- [x] Implementar. No fim de `montar_semana`, trocar por Livre as células cuja matéria tem `apagada <= datas[i]`; no começo de `encaixar`, pular a fila com `apagada <= hoje`.
- [x] Pronto: os testes passam e o conector antigo recusa o banco 7 (`VersaoNova`).

### Tarefa 2: mudar a rotina

**Arquivos:** criar `rotina.rs` e `tests/rotina.rs`; `lib.rs`.

**Consome:** tarefa 1; `fila::proteger`, `ontem::dias_sem_aberta`, `ontem::ficou_de_ontem`.

**Produz:**
- `enum MudancaNaRotina { Perfil(Perfil), CriarMateria { nome, icone, cor }, EditarMateria { id, nome, icone, cor }, ApagarMateria { id }, Grade { celulas: Vec<LugarNaGrade>, conteudo: Conteudo } }`, com `LugarNaGrade { dia: Weekday, bloco: u8 }`.
- `mudar(plano: &Plano, mudanca: &MudancaNaRotina, agora: DateTime) -> Result<(Vec<Operacao>, EfeitoNaRotina), Erro>`.
- `EfeitoNaRotina { desde: Option<Date>, efeitos: Vec<EfeitoNaFila>, continuam: Vec<TrocaQueContinua>, termina_antes: Option<Date>, termina: Option<Date>, saem: Option<OQueSai> }`; `TrocaQueContinua { conteudo, materia: Option<String>, ate: Ate, desde: Date }`; `OQueSai { assuntos: u32, blocos: u32, feitas: u32 }`.
- `tabela(plano: &Plano) -> Vec<(Weekday, u8, Conteudo)>` (D5).

**Regras do lote:**
- **Apagar:** `DefinirMateria` com `apagada = hoje`; `Desagendar` das partes abertas dela; depois `proteger`. `manter_no_bloco` passa a ignorar tarefa de matéria apagada em `depois`. Recusa com `Erro::UltimaMateria` (novo) se é a única ativa, e com `OntemSemResposta` (D3).
- **Grade:** D4 para cada célula, na ordem recebida, sobre o plano já com as anteriores; as que não mudam nada são puladas; `proteger` uma vez no fim. Conteúdo com matéria apagada ou inexistente é recusado. Atividade fixa: nome de 1 a 24 caracteres, sem espaços nas pontas.
- **Todas,** menos Perfil: `dias_sem_aberta` no fim.
- `OQueSai.assuntos` conta os que têm parte aberta; `blocos`, as células da matéria em `tabela`; `feitas`, as tarefas feitas dela.

- [x] Testes, vistos falhar:
  - `apagar_guarda_o_feito`: Física com 2 feitas; depois de apagar, `feitas` é igual, `mes` mostra a cor nos dias delas e `hoje` a mostra feita com o nome;
  - `apagar_a_ultima` e `apagar_com_ontem_pendente`: recusas;
  - `grade_na_quinta_as_10h`: mudar quinta de manhã vale a partir da quinta seguinte; quarta às 10h, da quinta desta semana;
  - `grade_com_hoje_trocado`: com terça e quinta trocadas só nesta semana e hoje terça às 10h, mudar quinta de manhã vale a partir da quinta da semana seguinte;
  - `grade_vence_a_sem_fim_e_respeita_a_com_fim`: com "Daqui pra frente" Química e, na semana 3, "Só esta semana" Biologia, escolher Física mostra Física em `tabela` e na semana 2, e Biologia na semana 3; `continuam` traz a da semana 3;
  - `plano_que_nao_comecou`: início numa quarta, mudar terça começa na primeira terça depois do início;
  - `ultima_semana_antes_da_reta_final`: quinta às 10h da última semana, mudar quinta de manhã devolve `LoteVazio`;
  - `atividade_em_tres_dias`: um lote, três inserções, e desfazer volta ao idêntico;
  - `sorteado_grade`: a prova de D4, com uma a três células;
  - `efeito_e_o_gravado`: `termina` e `efeitos` conferem com `encaixar` do plano gravado.
- [x] Implementar `rotina.rs`.
- [x] Pronto: os testes passam, com 700 casos em cada sorteado, e os das filas e da Semana continuam iguais.

### Tarefa 3: o que a tela lê

**Arquivos:** `rotina.rs`; testar em `tests/rotina.rs`.

**Produz:** `ler(plano: &Plano, agora: DateTime) -> Option<Rotina>`, com
- `Rotina { perfil: Perfil, blocos: Vec<String>, celulas: Vec<CelulaDaRotina>, materias: Vec<MateriaDaRotina>, atividades: Vec<String>, fim: FimDoPlano, nada_abre: bool }`;
- `CelulaDaRotina { dia: Weekday, bloco: u8, conteudo: Conteudo, de_estudo: bool, abre: bool }`: 7 dias × blocos; `abre` se há data para a mudança (D4) e o dia é de estudo depois das trocas sem fim;
- `MateriaDaRotina { id, nome, icone, cor, blocos_por_semana: u32, sem_assuntos: bool, termina: Option<Date>, passa: bool, pode_apagar: bool }`;
- `FimDoPlano { evento: EventoRelevante, ultimo_dia: Date, termina: Option<Date>, dias: i32, passam: Vec<String>, nao_terminam: Vec<String> }`; `dias` é `termina - ultimo_dia`: negativo é antes, positivo é depois;
- `atividades`: as da tabela e as de mudanças que ainda valem de hoje em diante, sem repetir.

- [x] Testes, vistos falhar:
  - `termina_antes_e_depois`: a mesma fixture com 5 e com 200 assuntos de Química: `dias` negativo e `passam` vazio; `dias` positivo e `passam == ["Química"]`;
  - `sem_bloco_nao_termina`: matéria com assuntos e sem célula vai para `nao_terminam` e não entra em `termina`;
  - `fila_vazia_nao_conta`: `sem_assuntos` verdadeiro e `termina` vazio;
  - `sem_reta_final_vale_a_data_limite`;
  - `domingo_trocado_sem_fim`: as células do domingo abrem e as da terça não;
  - `na_reta_final`: nenhuma célula abre e `nada_abre` é verdadeiro;
  - `atividade_some_quando_sai_de_tudo`.
- [x] Implementar `ler`, com um `encaixar` só.
- [x] Pronto: os testes passam.

### Tarefa 4: o Histórico

**Arquivos:** `historico.rs`, `app/src/bindings.ts` (gerado), `app/src/telas/frases-do-historico.ts` e o teste ao lado; testar em `tests/historico.rs`. As frases das linhas novas são as da tabela "Histórico" da spec, e as dos motivos, as de D8.

**Produz**, em `Acao`: `MudouPerfil`, `CriouMateria { nome }`, `EditouMateria { nome }`, `ApagouMateria { nome }`, `MudouRotina { dia: Weekday, bloco: String, conteudo: Conteudo, materia: Option<String> }`, `PosNaGrade { conteudo: Conteudo, materia: Option<String>, dias: u32 }`. Em `Impedimento`: `MateriaMudou`, `MateriaEmUso`, `MateriaApagada`, `NomeDeMateriaRepetido`, `PerfilMudou` (frases em D8).

- [x] Testes, vistos falhar, um por linha da tabela D8, e mais:
  - `desfaz_a_exclusao_antiga`: apagar Física, concluir uma tarefa de Química, desfazer a linha da exclusão; Física volta com fila, presas e blocos, e a conclusão fica;
  - `desfaz_a_criacao_sem_uso`: a matéria sai; com um assunto, `MateriaEmUso`;
  - `desfaz_a_grade_do_meio`: três mudanças em células diferentes, desfazer a segunda mantém as outras duas;
  - `mudanca_igual_depois`: Física, Química, Física na mesma célula: a primeira linha dá `GradeMudou`;
  - o teste sorteado do Histórico passa a sortear também as mudanças da rotina.
- [x] Implementar. `CriouOPlano` continua valendo para as linhas com `DefinirPlano`.
- [x] Pronto: os testes passam e o histórico das versões 5 e 6 lê igual.

### Tarefa 5: comandos

**Arquivos:** `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado), `crates/bosco-mcp`.

**Produz:** `rotina(agora) -> Option<Rotina>`; `efeito_na_rotina(mudanca, agora) -> EfeitoNaRotina`; `mudar_rotina(mudanca, agora) -> Option<MateriaId>`, que devolve o número da matéria criada. Erros por código, como em `mudar_fila`.

- [x] Teste, visto falhar: o conector não lista matéria apagada nem aceita criar assunto nela (`crates/bosco-mcp/tests/stdio.rs`).
- [x] Implementar e regenerar os bindings.
- [x] Pronto: `git diff --exit-code app/src/bindings.ts` limpo depois de regenerar de novo.

### Tarefa 6: Perfil e Matérias na tela

**Arquivos:** `Configuracao.tsx`, `configuracao-do-banco.ts`, `CartaoPerfil.tsx`, `CartaoMaterias.tsx`, `JanelaDaMateria.tsx`, `materia.ts`, `frases-da-rotina.ts`; o assistente passa a usar `JanelaDaMateria`; testes em `app/tests/configuracao.spec.ts` e ao lado das frases.

**Valores:**
- Cores: `materia/{mat,fis,qui,bio,lin,hum,nat}` e `paleta/{rosa,vermelho,laranja,amarelo,lima,verde,teal,ciano,azul,indigo,violeta,uva}`; o texto sobre `paleta/…` é `var(--texto-primario)`.
- Ícones, na ordem do desenho; os nomes gravados seguem o Phosphor em kebab-case, e os 7 de hoje não mudam:

| Campo | Ícones |
|---|---|
| Exatas | sigma, function, math-operations, calculator, ruler, percent |
| Natureza | atom, flask, dna, leaf, microscope, planet |
| Humanas | globe, scroll, bank, users-three, scales, map-trifold |
| Linguagens | book-open-text, pen-nib, translate, chat-text, quotes, book-open |
| Tecnologia | code, terminal-window, cpu, database, brackets-curly, lightbulb |
| Artes | palette, music-notes, paint-brush, camera, film-slate, compass |
| Saúde | heartbeat, first-aid, brain, pill, test-tube, plant |
| Negócios e direito | chart-pie, currency-dollar, briefcase, chart-line-up, gavel, graduation-cap |

A lista foi lida do PNG "Configuração — nova matéria": quem implementa confere cada um com a imagem ampliada e anota as trocas no relatório.

- [x] Testes, vistos falhar:
  - Perfil: sair do campo grava uma vez e mostra "Perfil salvo" com Desfazer; 31/2 mostra o erro e não grava; sair sem mudar não grava;
  - Seções: "Perfil", "Grade semanal" e "Matérias e cores" mostram o grupo delas e levam o foco ao cartão; a página abre em Cursos e filas;
  - criar "Redação" mostra "Redação criada. Escolha um bloco para ela na Grade semanal." e a pílula com "sem bloco na grade";
  - apagar mostra "12 assuntos saem da fila e 3 blocos por semana ficam livres. As 5 tarefas que você já fez continuam guardadas."; sem nada feito, a última frase não aparece; Cancelar não grava;
  - com "Ficou de ontem" pendente aparece "Primeiro responda o que ficou de ontem." e "Ir para o Hoje";
  - a busca "música" deixa só o ícone de notas; tudo pelo teclado; o foco volta à pílula ao fechar;
  - contraste AA do texto sobre as 19 cores.
- [x] Implementar, com as regras de animação do [DESIGN](../design/DESIGN.md).
- [x] Pronto: testes do navegador passam, e "Configuração — filas e histórico" segue abaixo de 2%.

### Tarefa 7: a Grade semanal na tela

**Arquivos:** `CartaoGrade.tsx`, `MenuDaCelula.tsx`, `frases-da-rotina.ts`; testes em `app/tests/configuracao.spec.ts`.

- [x] Testes, vistos falhar:
  - escolher Física em terça à tarde mostra a confirmação "Terça · Tarde: Química → Física", "Vale toda semana, a partir de ter 29 dez." e o efeito; nada é gravado até **Trocar**;
  - o aviso "Em ter 5 jan continua Biologia, como você trocou no Calendário.";
  - "Quando termina": as frases da spec para antes, depois (vermelho, com ícone), não termina e sem assuntos; e "O plano termina em 19 ago, em vez de 12 ago." na confirmação;
  - o "+" do menu abre "Nova matéria" e, ao criar, volta à confirmação da célula com ela;
  - célula de dia livre não abre e diz "Dia livre"; na reta final aparece "Não há mais dias de conteúdo: a grade não muda mais.";
  - setas, Enter e Esc funcionam como no menu do Calendário; o foco volta à célula.
- [x] Implementar. O menu do Calendário continua como está, fora os dois botões da tarefa 8.
- [x] Pronto: testes do navegador passam; captura ao lado do PNG no relatório.

### Tarefa 8: atividade fixa e as portas do Calendário

**Arquivos:** `AtividadeFixa.tsx`, `CartaoGrade.tsx`, `MenuDaCelula.tsx`, `Semana.tsx`, `navegacao.ts`.

- [x] Testes, vistos falhar:
  - criar "Treino" em seg, qua e sex à noite grava um lote; o Histórico diz "Pôs Treino na grade em 3 dias" e um Desfazer tira os três;
  - aberta pelo menu da célula, a janela vem com o dia e o bloco marcados; só dias de estudo aparecem;
  - no Calendário (Semana), "+" abre a Configuração com "Nova matéria", e "+ atividade fixa", com "Nova atividade fixa".
- [x] Implementar.
- [x] Pronto: testes do navegador passam; "Chega com a Configuração" não aparece mais em `app/src`.

### Tarefa 10: a atividade fixa no Hoje

**Arquivos:** `motor.rs`, `operacoes.rs`, `historico.rs`, `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado), `app/src/telas/{hoje-do-banco.ts,HojeDoBanco.tsx,tipos.ts,frases-do-historico.ts}`, `app/src/componentes/{Bloco,Tarefa}.tsx`; testar em `tests/{hoje,historico}.rs`, nos testes ao lado de cada arquivo e em `app/tests/`.

**Consome:** `AtividadeFeita`, `MarcarAtividade` e `DesmarcarAtividade` (tarefa 1).

**Produz:**
- `BlocoDoDia.atividade: Option<AtividadeDeHoje>`, com `AtividadeDeHoje { nome: String, minutos: u16, feita: bool }`. Vem da marcada naquele dia e bloco, se há; senão, da célula `AtividadeFixa` da grade do dia. Num dia de Folga, Simulado ou livre, só a marcada.
- `operacoes::marcar_atividade(plano: &Plano, dia: Date, bloco: u8, agora: DateTime) -> Result<Vec<Operacao>, Erro>` e `desmarcar_atividade`, igual. `dia` diferente de `agora.date()` dá `DiaPassado`; bloco sem atividade fixa, `AtividadeInexistente` (novo).
- Comandos `marcar_atividade(dia, bloco, agora)` e `desmarcar_atividade(dia, bloco, agora)`.
- `Acao::FezAtividade { nome }` ("Fez Treino") e `Acao::DesmarcouAtividade { nome }` ("Desmarcou Treino"); desfazer a linha depois de a marcação ter mudado de novo dá o motivo que a tarefa feita já usa.

- [x] Testes, vistos falhar:
  - `hoje_mostra_a_atividade`: segunda com Treino à noite: o bloco traz `atividade` com os minutos do bloco, `tarefas` e `sem_assuntos` vazios;
  - `atividade_nao_atrasa`: Treino de manhã sem marcar, às 15h: nada em `arrastadas`, continua na Manhã; no dia seguinte, `ficou_de_ontem` não a traz;
  - `atividade_e_o_dourado`: com tudo feito menos o Treino, o dia fica dourado; num dia só com Treino marcado, não fica;
  - `atividade_marcada_sobrevive`: marcar e depois trocar a célula por Física, ou marcar o dia como Folga: o Hoje ainda mostra Treino feito;
  - `atividade_de_ontem_e_recusada` e `bloco_sem_atividade_e_recusado`;
  - Histórico: "Fez Treino", desfeita com outra coisa feita depois, mantém a outra;
  - tela: a linha mostra "Treino", "Atividade fixa", a duração do bloco e o círculo; marcar mostra o aviso "Feita: Treino", com Desfazer como o das tarefas; funciona pelo teclado; o leitor de tela lê "Treino, atividade fixa".
- [x] Implementar. A linha usa o componente `Tarefa` sem a pílula de matéria, com o ícone de cronômetro que a Semana já usa.
- [x] Pronto: testes passam; os testes visuais do Hoje continuam abaixo de 2%.

### Tarefa 9: revisão final e teste no app

- [x] Revisão da branch inteira por um agente que não escreveu nada, com o foco acima.
- [x] No app compilado, com uma cópia do plano: criar uma matéria, dar um bloco a ela, trocar uma célula, pôr uma atividade fixa e marcá-la no Hoje, apagar uma matéria com tarefa feita, ver o feito no Calendário, e desfazer tudo pelo Histórico até o banco ficar idêntico.
- [x] Obsidian em dia: arquitetura, situação das regras em `docs/sistema/INDEX.md`, próximas fatias (B2 com o aviso da duração), índices.
- [x] Portões em 0. Avisar o dono: o app e o `bosco-mcp` são trocados juntos.

Related: [Spec](../specs/2026-12-24-configuracao-rotina-design.md) · [Plano 5](2026-12-24-configuracao-filas.md) · [Próximas fatias](../proximas-fatias.md) · [Workflow](../workflow.md)
