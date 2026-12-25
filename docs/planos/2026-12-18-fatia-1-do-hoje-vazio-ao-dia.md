---
title: "Plano 2: fatia 1, do Hoje vazio ao dia de estudo"
date: 2026-12-18
tags: [plano, nucleo, assistente, hoje]
status: concluído
---

# Plano 2: fatia 1, do Hoje vazio ao dia de estudo

> **Para agentes:** use superpowers:subagent-driven-development, com o prompt-modelo e o prompt de revisor do [kit](2026-12-14-kit-claude-code.md). Passos com `- [ ]`. **Aprovado pelo dono em 2026-12-18, com as decisões D1 a D8 como estão.** Roda numa branch própria, criada pelo dono.

**Meta:** a cliente instala o Bosco, cai no Hoje vazio, monta o plano pelo assistente (modelo ENEM ou do zero), põe assuntos colando uma lista ou digitando, e usa o Hoje de verdade: marca feita, desfaz e refaz.

**Arquitetura:** o estado sai do JSON numa linha e vai para tabelas do modelo ([ADR-003](../stack/adr/ADR-003-dados-sqlite-oplog.md)); o histórico de operações continua igual. O núcleo ganha perfil, nome do plano, blocos com horário, dias de estudo, ícone e cor da matéria, tipo do assunto, os modelos ENEM e "do zero", o rascunho do assistente e o dia de hoje com estados. A interface só desenha e chama comandos.

**Ferramentas:** as do Plano 1. Nenhuma dependência nova prevista: o campo de data é feito com `TextInput` e máscara, sem `@mantine/dates` (decisão D7).

**Spec:** [assistente inicial](../sistema/assistente-inicial.md) e a [spec dele](../specs/2026-12-13-assistente-configuracao-design.md), [modelo de dados](../sistema/modelo-de-dados.md), [plano, fases e eventos](../sistema/plano-fases-eventos.md), [motor](../sistema/motor.md), [dia e tarefas](../sistema/dia-e-tarefas.md), [operações](../sistema/operacoes-desfazer-ia.md), [handoff](../design/HANDOFF.md). Telas em `docs/design/telas/`: "Hoje — vazio", "Hoje — vazio, configuração pela metade", "Assistente — 1 Perfil" até "Assistente — 5 Assuntos" (com as variantes), "Assistente — Resumo", "Hoje", "Hoje — primeiro dia", "Configuração — novo assunto", "Configuração — importar cronograma".

## As fatias do núcleo

A [ordem de valor](../proximas-fatias.md) é cronograma, reorganização, lembretes; depois simulados, gráficos e a IA. Cada fatia é um plano, termina com o instalador na mão da cliente e só começa depois do retorno dela sobre a anterior.

| Fatia | Plano | O que entrega |
|---|---|---|
| **1. Do Hoje vazio ao dia** | este | tabelas do modelo, assistente, assuntos colados ou digitados, Hoje com feita, desfazer e refazer |
| 2. Reorganização | Plano 3 | Atrasada e arrasto entre blocos, "Ficou de ontem", cronômetro da Atual, dia completo dourado, Semana com edição em níveis, troca de dias, dia de simulado ou folga, previsões na tela |
| 3. Configuração e filas | Plano 4 | Configuração (perfil e plano, blocos, grade, matérias, filas, histórico), importar planilha e PDF, reordenar fila, eventos |
| 4. Lembretes | Plano 5 | Pendências, notificações e sino, aniversário |
| 5 em diante | depois | Planejamento (fases e metas), revisão, simulados, desempenho, assistente de IA, Mais detalhes |

## Decisões (aprovadas pelo dono em 2026-12-18)

As que mudam o modelo de dados são do dono, pela regra do `CLAUDE.md`; todas foram aprovadas como estão escritas.

- **D1. Tabelas agora (muda o modelo de dados).** O ADR-003 manda o estado para tabelas no Plano 2. Proponho fazer isso agora, enquanto o banco da cliente só tem dados de teste: depois, a migração mexeria com dados de verdade. Atalho: cada lote regrava todas as tabelas do plano na mesma transação (cerca de 650 linhas no ENEM Medicina). A troca por uma escrita por operação só acontece se a medida passar de 50 ms. Um banco antigo, com o estado em JSON, é convertido para as tabelas pela migração.
- **D2. Tempo livre em minutos por semana (muda o modelo de dados).** A tela do passo 4 pede "4 h por semana", e o modelo do Plano 1 guarda blocos por semana. Proponho `tempo_livre_minutos_semana`. O motor libera os últimos blocos de matéria da semana até cobrir os minutos, arredondando para cima em blocos inteiros. "Por mês" e "por fase" ficam para a fatia 3; o campo "Por" mostra só "semana". Num banco antigo, o valor vira 0, porque são dados de teste.
- **D3. Cor da matéria guardada como referência ao token.** A cor sugerida fica gravada como o nome do token (`materia/mat`), e a interface a lê como `var(--materia-mat)`. Assim o tema continua sendo a única fonte de cor e não entra hex no app. Nesta fatia, a troca de cor oferece só as 7 cores de matéria do tema; a cor livre, com o cálculo do texto AA, entra na fatia 3.
- **D4. O rascunho do assistente fica fora do banco.** Ele é gravado em `rascunho.json`, ao lado do `bosco.db`, por escrita num arquivo temporário seguida de troca de nome, como a spec pede. Assim ele não entra no histórico, e a regra 5 continua valendo para o banco. Quando o plano é criado, no Começar, o arquivo é apagado. A marca `assistente_concluido_v1` não entra agora: "existe plano" já responde a pergunta.
- **D5. Datas padrão do modelo ENEM.**
  - **Data limite:** o primeiro domingo de novembro que caia pelo menos 4 semanas depois do início.
  - **Reta final Padrão:** começa na data limite menos 63 dias (9 semanas), como diz o [assistente inicial](../sistema/assistente-inicial.md). A prévia desenhada mostra "1 set" para uma prova em 7 de novembro (67 dias); se o dono preferir o dia 1 do mês, a regra muda aqui.
  - **Fases:** "1º semestre", do início até 30 de junho; "2º semestre", até a véspera da reta final; "Reta final", do tipo Só simulados. A fase sem dia nenhum não é criada.
  - **Do zero:** uma fase "Conteúdo" até a data limite, mais a reta final, se a pessoa escolher.
- **D6. O que fica de fora desta fatia, com o que a tela mostra no lugar.**
  - **Arrasto e Atrasada, "Ficou de ontem", cronômetro e dia completo:** vão para a fatia 2. Até lá, uma tarefa que não foi feita volta ao começo da fila quando o motor reencaixa do dia seguinte em diante, que é a regra antiga.
  - **"Usar minha IA" e "Configurar mais detalhes":** os botões não aparecem. O cartão de IA mostra só o texto, porque o conector já funciona.
  - **"Ajustar" no Resumo:** volta ao passo do assistente.
  - **Importar cronograma:** só lista colada, um assunto por linha. Planilha e PDF vão para a fatia 3.
  - **Ícones da matéria:** a troca oferece os ícones de matéria da [folha de componentes](../design/componentes/), seção 2.
- **D7. Campo de data sem dependência nova.** Proponho usar `TextInput` com a máscara `DD / MM / AAAA` e conferir a data no núcleo, em vez de acrescentar `@mantine/dates` com o calendário que abre. Se o dono quiser o calendário que abre, entra a dependência, com o motivo escrito no pull request.
- **D8. Teste visual só nas duas telas mais cheias.** "Hoje — vazio" e "Assistente — 3 Matérias", com menos de 2% de diferença, além do "Hoje" que já é testado. As outras telas o dono confere a olho.

## Restrições globais

- Todas as do [Plano 1](2026-12-14-fundacao-e-spikes.md#restrições-globais) e do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; tipos TS gerados; sem `unwrap`/`expect` fora de testes; datas em `jiff::civil`; escrita só por operação com inversa, em `BEGIN IMMEDIATE`; cor só por variável do tema; teste primeiro; pronto = `scripts/portoes.sh` com código 0.
- Limites ([modelo de dados](../sistema/modelo-de-dados.md) e [spec](../specs/2026-12-13-assistente-configuracao-design.md)): nome da pessoa até **40** caracteres; nome da matéria de **1 a 24**, sem repetir; nome do assunto com pelo menos 1 caractere; assunto com pelo menos 1 bloco.
- Padrões do modelo: blocos **Manhã 06:00–10:50, Tarde 14:00–18:00, Noite 19:00–21:00**; dias **seg a sáb**; tempo livre do ENEM **4 h por semana**; do zero, **0**.
- Matérias do modelo ENEM: **Matemática, Física, Química, Biologia, Linguagens e Humanas**, com as cores `materia/{mat,fis,qui,bio,lin,hum}` e os ícones da tela "Assistente — 3 Matérias".
- Assunto novo: tipos **Aula, Questões, Leitura, Projeto**, com Aula como padrão; 1 bloco por padrão.
- Textos das telas: os da spec e das imagens, em português do Brasil. Sem siglas fixas do ENEM, e "ENEM" sempre em maiúsculas.
- Avisa, não bloqueia: plano com menos de 4 semanas mostra aviso e segue. Só bloqueiam o que a spec diz que é obrigatório: datas válidas, pelo menos uma matéria, pelo menos um bloco e um dia, e horários sem sobreposição.
- Operações antigas continuam legíveis: campo novo com `#[serde(default)]`, para que o histórico e o `enem_medicina.json` de antes ainda abram.

## Foco da revisão

1. **Fechar o app no meio do assistente:** ao reabrir, ele volta no mesmo passo e com tudo preenchido; um `rascunho.json` corrompido, ou de versão antiga, não derruba o app, que volta ao Hoje vazio com aviso → teste na tarefa 4.
2. **Desfazer o Começar:** um Desfazer logo depois de criar o plano volta ao Hoje vazio, e o Refazer traz o plano de volta → teste na tarefa 4.
3. **Hoje fora dos dias de estudo ou fora do plano** (domingo livre, antes do início, depois da data limite): a tela mostra o dia sem tarefas e com uma frase, sem erro → teste na tarefa 5.
4. **Lista colada suja** (linhas vazias, espaços, 500 linhas, nome repetido): linhas vazias são ignoradas, os espaços das pontas são cortados, nome repetido entra, e tudo vai num lote só → teste na tarefa 3.
5. **Banco antigo do Plano 1** (estado em JSON, operações sem os campos novos): abre, converte e continua desfazendo → teste na tarefa 1.

---

### Tarefa 1: tabelas do modelo e migração do banco antigo

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/tabelas.rs` (ler e gravar o `Plano` nas tabelas).
- Modificar: `crates/bosco-nucleo/src/banco.rs` (migração 3, a nova: já havia 2 entregues; `ler` e `gravar` passam a usar `tabelas`).
- Testar: `crates/bosco-nucleo/tests/tabelas.rs`.

**Interfaces:**
- Consome: `Plano` e `Operacao` do Plano 1.
- Produz:
  - `tabelas::ler(tx: &Transaction) -> Result<Plano, Erro>`;
  - `tabelas::gravar(tx: &Transaction, plano: &Plano) -> Result<(), Erro>` (apaga e regrava; comentário `shortcut:` com o limite de 50 ms);
  - migração 3 (`user_version` 3): cria `plano`, `fase`, `celula`, `materia`, `assunto`, `feita` (e, na tarefa 2, `perfil`, `bloco`, `dia_ativo`), copia o JSON de `estado` para elas e apaga a tabela `estado`.

- [x] **Passo 1: testes que falham** em `tests/tabelas.rs`:
  - `gravar_e_ler_volta_igual`: o plano do `exemplo` e o do `enem_medicina.json`, gravados e lidos, voltam iguais (`assert_eq!`).
  - `banco_v1_migra`: um banco criado com o SQL da migração 1 e um estado JSON do exemplo abre com o código novo; `estado()` é igual ao de antes; `user_version` = 3; `desfazer()` do lote de antes continua funcionando.
  - `lote_enem_mede_o_tempo`: com o ENEM Medicina carregado, mede a mediana de 20 `MarcarFeita` e a escreve na saída do teste, sem reprovar (o disco do CI do Windows varia). O limite de 50 ms é conferido uma vez pelo implementador em `--release`, e o número vai para o relatório.
- [x] **Passo 2:** `cargo test -p bosco-nucleo --test tabelas` → falham (módulo não existe).
- [x] **Passo 3:** implementar. Chaves: `materia.id`, `assunto.id`; `assunto.ordem` guarda a posição na fila; `feita` com chave (dia, bloco, assunto, parte).
- [x] **Passo 4:** os testes passam, e os do Plano 1 (oplog, concorrência, importar, exemplo) continuam verdes.
- [x] **Passo 5:** `scripts/portoes.sh` → 0. O dono faz o commit.

### Tarefa 2: modelo ampliado e operações

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/{modelo.rs,operacoes.rs,tabelas.rs,motor.rs}`, `crates/bosco-mcp/src/main.rs` (só onde os campos novos aparecem).
- Testar: `crates/bosco-nucleo/tests/modelo.rs`.

**Interfaces:**
- Produz (todos com `serde` e `specta::Type`):
  - `struct Perfil { nome: String, aniversario: Option<Aniversario> }` e `struct Aniversario { dia: i8, mes: i8 }`;
  - `struct Bloco { nome: String, inicio: jiff::civil::Time, fim: jiff::civil::Time }`;
  - em `Plano`: `nome: String`, `perfil: Perfil`, `blocos: Vec<Bloco>`, `dias_ativos: Vec<Weekday>` (ISO no JSON) e `tempo_livre_minutos_semana: u16`, que substitui `tempo_livre_blocos_semana` (D2);
  - em `Materia`: `icone: String` (nome do ícone Phosphor) e `cor: String` (token `materia/xxx`, D3);
  - em `Assunto`: `tipo: TipoAssunto` (`Aula`, `Questoes`, `Leitura`, `Projeto`; padrão `Aula`);
  - `Operacao::DefinirPerfil(Perfil)` e os campos novos em `Operacao::DefinirPlano { nome, blocos, dias_ativos, tempo_livre_minutos_semana, .. }`, cada uma com a sua inversa e o seu `validar`.

- [x] **Passo 1: testes que falham** em `tests/modelo.rs`:
  - `perfil_nome_ate_40`: 40 caracteres passam; 41 dão `Erro::NomeLongo`.
  - `blocos_sem_sobreposicao`: Manhã 06:00–10:50 e Tarde 10:00–12:00 dão `Erro::BlocosSobrepostos`; sem blocos ou sem dias dá `Erro::SemBloco` ou `Erro::SemDia`.
  - `tempo_livre_libera_ultimos_blocos`: com 240 minutos por semana, os últimos blocos de matéria da semana, do fim para o começo, ficam sem assunto novo até somar pelo menos 240 minutos de duração; com 0, nenhum fica.
  - `operacao_antiga_ainda_le`: o JSON de um `DefinirPlano` e de um `CriarMateria` do Plano 1, sem os campos novos, desserializa com os padrões.
  - `inversas_voltam`: o teste de propriedade do Plano 1 passa a gerar também `DefinirPerfil` e o `DefinirPlano` novo.
- [x] **Passo 2:** os testes falham.
- [x] **Passo 3:** implementar.
  - O motor troca a conta de blocos pela de minutos, usando a duração de cada `Bloco`.
  - O `exemplo` ganha os blocos e os dias padrão.
  - Cada variante nova de `Erro` (`NomeLongo`, `BlocosSobrepostos`, `SemBloco`, `SemDia` e, na tarefa 4, `JaTemPlano`) ganha o seu braço em `tipo()` e `detalhe()`, sem conteúdo da pessoa, como no registro de erros.
- [x] **Passo 4:** passam; `tests/stdio.rs` e `ponta_a_ponta.rs` do `bosco-mcp` continuam verdes.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 3: modelos ENEM e do zero, grade automática e assuntos colados

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/modelos.rs`.
- Modificar: `crates/bosco-nucleo/src/operacoes.rs` (assuntos colados).
- Testar: `crates/bosco-nucleo/tests/modelos.rs`.

**Interfaces:**
- Produz:
  - `enum Modelo { Enem, DoZero }`;
  - `modelos::data_limite_enem(inicio: Date) -> Date` e `modelos::fases(modelo: Modelo, inicio: Date, limite: Date, reta_final: RetaFinal) -> Vec<Fase>`, com `enum RetaFinal { Sem, Padrao, Personalizada(Date) }`;
  - `modelos::materias_enem() -> Vec<Materia>`, `modelos::blocos_padrao() -> Vec<Bloco>` e `modelos::dias_padrao() -> Vec<Weekday>`;
  - `modelos::grade(modelo: Modelo, materias: &[Option<MateriaId>], blocos: usize, dias: &[Weekday]) -> Vec<Celula>` (no ENEM, uma posição por matéria de `materias_enem()`, `None` = desmarcada);
  - `operacoes::assuntos_colados(estado: &Estado, materia: MateriaId, texto: &str, tipo: TipoAssunto, blocos: u8) -> Result<Vec<Operacao>, Erro>`.

- [x] **Passo 1: testes que falham** em `tests/modelos.rs`:
  - `data_limite_enem`: início 2027-01-04 → 2027-11-07; início 2027-10-25 → 2028-11-05, porque o domingo de novembro de 2027 fica a menos de 4 semanas.
  - `fases_enem_padrao`: início 2027-01-04 e limite 2027-11-07 → "1º semestre" 2027-01-04..2027-06-30 (Conteúdo), "2º semestre" 2027-07-01..2027-09-04 (Conteúdo) e "Reta final" 2027-09-05..2027-11-07 (Só simulados).
  - `fases_enem_comeca_em_agosto`: sem "1º semestre".
  - `fases_do_zero_sem_reta_final`: uma fase Conteúdo do início até o limite.
  - `grade_enem_igual_a_tela`: a grade do ENEM é a da tela "Semana", conferida com a prévia de "Assistente — 4 Dia" (Matemática nas manhãs de seg a sex etc.); a tabela esperada é escrita no teste a partir das imagens.
  - `grade_do_zero_rodizio`: 3 matérias × 3 blocos × 6 dias → cada matéria tem pelo menos 1 bloco por semana; com 10 blocos ou mais na semana, exatamente 1 é `Revisao`.
  - `colar_lista_suja`: `"  Cinemática \n\n Dinâmica\nDinâmica\n"` → 3 `CriarAssunto` (Cinemática, Dinâmica, Dinâmica), na ordem, todos com o tipo e os blocos pedidos; uma lista só de linhas vazias dá `Erro::LoteVazio`; 500 linhas entram num lote só.
- [x] **Passo 2:** os testes falham.
- [x] **Passo 3:** implementar. A grade e as cores do ENEM saem das telas, e os ícones da tela "Assistente — 3 Matérias".
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 4: rascunho do assistente, prévia e Começar

**Arquivos:**
- Criar: `crates/bosco-nucleo/src/rascunho.rs`.
- Modificar: `crates/bosco-nucleo/src/banco.rs` (`criar_plano`).
- Testar: `crates/bosco-nucleo/tests/rascunho.rs`.

**Interfaces:**
- Consome: `modelos` (tarefa 3), `Perfil`, `Bloco` e `DefinirPlano` (tarefa 2).
- Produz:
  - `struct Rascunho { versao: u8, modelo: Modelo, passo: u8, perfil: Perfil, nome_plano: String, inicio: Date, limite: Option<Date>, reta_final: RetaFinal, materias: Vec<MateriaDoRascunho>, blocos: Vec<Bloco>, dias_ativos: Vec<Weekday>, tempo_livre_minutos_semana: u16 }`, com `MateriaDoRascunho { nome, icone, cor, marcada: bool, assuntos: Vec<String> }`; os assuntos ficam dentro da matéria, para que renomear a matéria no passo 3 não os perca;
  - `Rascunho::novo(modelo: Modelo, hoje: Date) -> Rascunho` (início na próxima segunda e os padrões de D5);
  - `Rascunho::conferir(&self, passo: u8) -> Conferencia`, com `struct Conferencia { erros: Vec<Erro>, avisos: Vec<AvisoRascunho> }` e `AvisoRascunho::PlanoCurto { semanas: u8 }`;
  - `Rascunho::previa(&self) -> Previa`, com `struct Previa { saudacao: String, fases: Vec<Fase>, materias: Vec<MateriaDoRascunho>, semana: Vec<Celula>, assuntos_por_materia: Vec<(String, u32)> }`;
  - `rascunho::ler(pasta: &Path) -> Result<Option<Rascunho>, Erro>` e `rascunho::gravar(pasta: &Path, r: &Rascunho) -> Result<(), Erro>`, por arquivo temporário e troca de nome; um arquivo ilegível vira `Ok(None)` e é registrado no log, sem conteúdo da pessoa;
  - `Banco::criar_plano(&mut self, r: &Rascunho) -> Result<u64, Erro>`: um lote só, com perfil, plano, matérias e assuntos; dá `Erro::JaTemPlano` se já houver plano. A conferência fica dentro da transação `IMMEDIATE`, como a do exemplo em `gravar_lote_em`, para a IA não importar um plano entre a conferência e a gravação.

- [x] **Passo 1: testes que falham** em `tests/rascunho.rs`:
  - `novo_enem_padroes`: `Rascunho::novo(Enem, 2026-12-30)` → início 2027-01-04, limite 2027-11-07, "ENEM 2027", 6 matérias marcadas, 3 blocos, seg a sáb, 240 minutos.
  - `conferir_datas`: limite antes do início → erro; plano de 3 semanas → só `PlanoCurto { semanas: 3 }`.
  - `conferir_materias`: nenhuma marcada → erro no passo 3; nome com 25 caracteres → `Erro::NomeDeMateriaInvalido`.
  - `gravar_ler_volta_igual` e `arquivo_corrompido_vira_none`: com `{` truncado e com `versao` 99.
  - `criar_plano_um_lote`: depois de `criar_plano`, `historico()` tem 1 lote; `desfazer()` volta ao plano vazio (o Hoje vazio); `refazer()` traz o plano de volta, igual.
  - `criar_plano_duas_vezes`: a segunda chamada dá `Erro::JaTemPlano`.
  - `criar_plano_com_a_ia_importando`: dois processos, um com `criar_plano` e outro com `importar`, ao mesmo tempo → um grava e o outro recebe `JaTemPlano` ou grava por cima pela regra do `importar`; nunca os dois lotes misturados.
- [x] **Passo 2:** os testes falham.
- [x] **Passo 3:** implementar. A prévia usa `modelos::grade` e `modelos::fases`; nada dela é calculado na interface.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 5: o dia de hoje, com blocos e estados

**Arquivos:**
- Modificar: `crates/bosco-nucleo/src/motor.rs` (substitui `motor::dia`).
- Testar: `crates/bosco-nucleo/tests/hoje.rs`.

**Interfaces:**
- Produz:
  - `motor::hoje(plano: &Plano, agora: jiff::civil::DateTime) -> Hoje`;
  - `struct Hoje { situacao: Situacao, blocos: Vec<BlocoDoDia> }`, com `enum Situacao { SemPlano, AntesDoInicio, DiaDeEstudo, DiaLivre, DepoisDoLimite }`; `SemPlano` quando `plano.fases` está vazio, que é exatamente o estado depois de desfazer o Começar;
  - `struct BlocoDoDia { nome: String, inicio: Time, fim: Time, agora: bool, tarefas: Vec<TarefaDoDia>, sem_assuntos: Vec<String> }`, em que `sem_assuntos` lista as matérias da grade desse bloco com a fila vazia;
  - `TarefaDoDia` ganha `estado: EstadoTarefa` (`Pendente`, `Atual`, `Feita`), `materia_cor: String`, `materia_icone: String` e `tipo: TipoAssunto`. Atual é a primeira tarefa não feita do bloco em que `agora` está.

- [x] **Passo 1: testes que falham** em `tests/hoje.rs`:
  - `sem_plano`: o plano padrão (vazio) → `SemPlano` e nenhum bloco.
  - `dia_de_estudo_com_atual`: exemplo, segunda às 07:00 → Manhã com `agora = true` e a 1ª tarefa `Atual`; às 12:00 (entre blocos) → nenhuma `Atual`.
  - `feita_fica_feita`: depois de `MarcarFeita`, a tarefa aparece como `Feita` no mesmo bloco.
  - `domingo_livre`, `antes_do_inicio` e `depois_do_limite`: cada um com a sua `Situacao` e sem tarefas.
  - `materia_sem_assuntos`: um plano do zero sem assuntos → `sem_assuntos` com as matérias do bloco.
- [x] **Passo 2:** os testes falham.
- [x] **Passo 3:** implementar; o `bosco-mcp` continua usando o que já usa.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 6: comandos do app

**Arquivos:**
- Modificar: `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado), `app/src-tauri/tests/comandos.rs`.

**Interfaces:**
- Consome: as tarefas 3, 4 e 5.
- Produz os comandos, todos com o erro registrado no log como os do Plano 1. Os que gravam não devolvem o número do lote, porque o specta não exporta `u64` sem perda; a tela relê o dia pelo `versao_dados`.
  - Leitura: `hoje(agora: DateTime) -> Hoje`; `rascunho() -> Option<Rascunho>`; `novo_rascunho(modelo: Modelo, hoje: Date) -> Rascunho`; `previa(r: Rascunho) -> Previa`.
  - Gravação: `salvar_rascunho(r: Rascunho) -> Conferencia`; `comecar(r: Rascunho)` (cria o plano e apaga o `rascunho.json`); `marcar_feita(t: Tarefa)`; `desmarcar_feita(t: Tarefa)`; `criar_assunto(materia: MateriaId, nome: String, tipo: TipoAssunto, blocos: u8)`; `colar_assuntos(materia: MateriaId, texto: String, tipo: TipoAssunto, blocos: u8)`.
  - `versao_dados`, `desfazer` e `refazer` ficam como estão.

- [x] **Passo 1: testes que falham** em `tests/comandos.rs`, pelo IPC de teste:
  - `fluxo_do_assistente`: `novo_rascunho` → `salvar_rascunho` → `comecar` → `hoje` traz `DiaDeEstudo`, e `rascunho` volta `null`.
  - `marcar_e_desmarcar`: `marcar_feita` → `Feita`; `desfazer` → `Pendente`.
  - `colar_assuntos_um_lote`: 10 linhas → 1 lote e 10 assuntos na fila.
  - `salvar_rascunho_devolve_erros`: um rascunho sem matéria marcada volta com erro e mesmo assim fica gravado (Voltar não apaga nada).
- [x] **Passo 2:** os testes falham.
- [x] **Passo 3:** implementar; o teste `gera_bindings_ts` regenera `bindings.ts`.
- [x] **Passo 4:** passam; o CI confere que `bindings.ts` está em dia.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 7: Hoje vazio e Continuar configuração

**Arquivos:**
- Criar: `app/src/telas/HojeVazio.tsx` (e o `.module.css` dele).
- Modificar: `app/src/main.tsx` (escolhe Hoje vazio, assistente ou Hoje), `app/src/telas/hoje-do-banco.ts` (passa a usar `hoje`), `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `hoje`, `rascunho`, `novo_rascunho` (tarefa 6).
- Produz: `HojeVazio({ temRascunho, aoEscolher(modelo), aoContinuar })`.

- [x] **Passo 1: testes que falham:**
  - Vitest `HojeVazio.test.tsx`: sem rascunho, mostra "Usar modelo ENEM" e "Criar do zero"; com rascunho, mostra "Continuar configuração" no lugar dos dois; os botões chamam o callback certo.
  - Teste visual: "Hoje — vazio" com menos de 2% de diferença (D8).
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar com os textos da tela ("Boas-vindas ao Bosco", "Seu dia ainda está em branco", a frase e a pílula "Plano ainda não criado").
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 8: o assistente, passos 1 a 5 e Resumo

**Arquivos:**
- Criar: `app/src/telas/assistente/` (`Assistente.tsx`, um componente por passo, `Previa.tsx`), com testes Vitest ao lado.
- Modificar: `app/tests/visual.spec.ts`.

**Interfaces:**
- Consome: `salvar_rascunho`, `previa`, `comecar`, `criar_assunto` e `colar_assuntos` (estes dois pelos modais da tarefa 10).
- Produz: `Assistente({ rascunho, aoSair, aoComecar })`.

- [x] **Passo 1: testes que falham:**
  - Vitest:
    - `Continuar` fica desabilitado enquanto `salvar_rascunho` devolve erro, e o erro aparece embaixo do campo;
    - `Voltar` mantém as respostas;
    - `Pular por enquanto` existe só nos passos 1, 4 e 5;
    - o aviso de plano curto aparece e não bloqueia;
    - `Sair` chama `aoSair` com o rascunho já gravado.
  - Teste visual: "Assistente — 3 Matérias" com menos de 2% (D8).
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar.
  - Cada mudança de campo chama `salvar_rascunho`, e a prévia é a resposta de `previa`, com o trecho do passo atual em destaque.
  - O indicador mostra "N de 5".
  - O passo 5 traz Digitar e Colar lista (modais da tarefa 10) e Depois. O cartão de IA mostra só o texto (D6).
  - O Resumo tem Começar e, em cada item, Ajustar, que volta ao passo do item.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 9: o Hoje de verdade

**Arquivos:**
- Modificar: `app/src/telas/{Hoje.tsx,hoje-do-banco.ts,tipos.ts}`, `app/src/componentes/{Bloco,Tarefa}.tsx`, `app/src/main.tsx` (atalhos).

**Interfaces:**
- Consome: `hoje`, `marcar_feita`, `desmarcar_feita`, `desfazer`, `refazer`, `versao_dados`.

- [x] **Passo 1: testes que falham** (Vitest):
  - `dadosDoDia` monta os blocos com o nome e o horário vindos do núcleo, e não mais com os 3 nomes fixos;
  - a caixa da tarefa chama `marcar_feita` ou `desmarcar_feita`;
  - depois de marcar, aparece um toast com "Desfazer", anunciado com `aria-live="polite"`;
  - Ctrl+Z chama `desfazer` e Ctrl+Shift+Z chama `refazer`;
  - um bloco com `sem_assuntos` mostra "<Matéria> · sem assuntos ainda" e "Adicionar assuntos", que abre os modais da tarefa 10;
  - as situações `DiaLivre`, `AntesDoInicio` e `DepoisDoLimite` mostram uma frase e nenhum bloco vazio.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar. A matéria pinta a tarefa por `var(--materia-xxx)`, vindo da referência ao token (D3). O teste visual do "Hoje" continua com menos de 2%.
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 10: Novo assunto e Colar lista

**Arquivos:**
- Criar: `app/src/telas/modais/{NovoAssunto,ColarLista}.tsx`, com testes.

**Interfaces:**
- Consome: `criar_assunto`, `colar_assuntos`.
- Produz: `NovoAssunto({ materias, materia, aoFechar })` e `ColarLista({ materia, aoFechar })`, usados pelo assistente (tarefa 8) e pelo Hoje (tarefa 9).

- [x] **Passo 1: testes que falham** (Vitest):
  - Novo assunto tem o seletor de matéria já preenchido com a matéria da linha, o tipo (Aula como padrão) e os blocos (1 como padrão); nome vazio desabilita Salvar.
  - Colar lista mostra "N assuntos" contando só as linhas não vazias; Salvar chama `colar_assuntos` uma vez só.
  - Esc fecha, e o foco volta para quem abriu.
- [x] **Passo 2:** falham.
- [x] **Passo 3:** implementar como `Modal` do Mantine, seguindo "Configuração — novo assunto" e "Configuração — importar cronograma" só na parte da lista colada (D6).
- [x] **Passo 4:** passam.
- [x] **Passo 5:** `scripts/portoes.sh` → 0.

### Tarefa 11: fechar a fatia

- [x] Revisão final da branch inteira (subagent-driven-development, `references/final-review.md`), com `ponytail:ponytail-review` e `security-review`.
- [x] O CI verde no Ubuntu e no Windows, e o instalador gerado (run 50635505798, 2026-12-20, artefato `instalador-bosco` de 6,5 MB).
- [x] O dono confere a olho as telas sem teste visual, no Linux, contra as imagens (feito em 2026-12-20; só notou as fontes pequenas, que são do WebKitGTK do Linux).
- [x] Na máquina da cliente (2026-12-20, com o relógio adiantado para segunda; tudo passou — instalação por cima, assistente ENEM, renomear matéria, colar lista, marcar feita, Ctrl+Z e reabrir; pedidos dela anotados para a próxima fatia):
  - instalar por cima da versão anterior; o banco de teste dela migra (tarefa 1), e o app tem que abrir;
  - trocar o `bosco-mcp.exe` da Área de Trabalho pelo do pacote novo, porque o Antigravity dela aponta para essa cópia, e a antiga recusa o banco da versão 2;
  - com o ok dela, apagar o banco de teste (`%APPDATA%\dev.bosco.estudos\bosco.db` e os arquivos `-wal` e `-shm`), para o app abrir no Hoje vazio;
  - criar um plano pelo modelo ENEM, colar uma lista, marcar feita, desfazer e refazer, fechar no meio do assistente e reabrir.
- [x] Atualizar `docs/sistema/` com o que esta fatia decidiu (D2 em [motor](../sistema/motor.md), D3 e D4 em [modelo de dados](../sistema/modelo-de-dados.md), D5 em [assistente inicial](../sistema/assistente-inicial.md)) e marcar o ADR-003 como "tabelas entregues".

Related: [Plano 1](2026-12-14-fundacao-e-spikes.md) · [Workflow](../workflow.md) · [Sistema](../sistema/INDEX.md) · [Handoff](../design/HANDOFF.md)
