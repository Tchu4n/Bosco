---
title: "Plano 5: Configuração, parte A (filas e histórico)"
date: 2026-12-24
tags: [plano, configuracao, filas, historico]
status: concluído no Linux; testado no Windows em 2026-12-27
---

# Plano 5: Configuração, parte A (filas e histórico)

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [ ]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** na Configuração, a pessoa reordena, cria, edita, apaga e importa assuntos de qualquer matéria, vendo antes o efeito na previsão, e desfaz uma mudança do Histórico sem perder as outras.

**Arquitetura:** a ordem passa a morar em operações com posição (`InserirAssunto`, `MoverAssunto`). Dois módulos novos no núcleo, `fila.rs` e `historico.rs`, montam os lotes e o que a tela lê; a tela só desenha. O efeito mostrado e o lote gravado saem da mesma função.

**Tecnologias:** as de hoje. Nenhuma dependência nova.

**Spec:** [Configuração, parte A](../specs/2026-12-24-configuracao-filas-design.md), aprovada pelo dono em 2026-12-24.

## Decisões

- **D1. Posição por vizinho, não por número.** As operações dizem "antes de qual assunto" (`antes_de`; `None` = no fim). Desfeita na ordem, volta ao lugar exato; desfeita sozinha pelo Histórico, continua fazendo sentido mesmo que a fila tenha crescido. `CriarAssunto` fica só para ler o histórico antigo: nada novo a grava.
- **D2. Banco na versão 6, sem tabela nova.** `assunto.ordem` já existe. A versão sobe para um `bosco-mcp` antigo recusar o banco em vez de desfazer errado.
- **D3. O bloco já feito hoje fica ocupado prendendo a feita.** Ao mexer na fila, a tarefa feita hoje que perderia o bloco para o qual foi planejada é presa nele (`Agendar`), no mesmo lote. **Provado em 2026-12-24** num teste descartável com 3.000 combinações de dia, hora, feitas e ordem: com a proteção, nenhuma tarefa some nem aparece num bloco começado e a data em que a matéria termina não muda; sem ela, falha em poucas tentativas. Não guarda nada novo no banco.
- **D4. Pendência de ontem sem resposta (só acontece se o dia virar com o app aberto).** Se a mudança trocaria as tarefas que o "Ficou de ontem" vai perguntar, o núcleo recusa com `ontem_sem_resposta` e a tela diz "Primeiro responda o que ficou de ontem.", com o botão que leva ao Hoje. Prender essas tarefas foi testado e descartado: muda a previsão.
- **D5. Bloco vazio pode receber.** A regra 2 da spec vale para o bloco de hoje que já começou **e tinha tarefa**. O que estava sem assunto recebe o assunto novo na hora, como o Hoje já faz. Também recebe o próximo da fila o bloco cuja tarefa a pessoa apagou, tirou ou mudou de matéria.
- **D6. Desfazer uma linha.** Se é a mais nova, é o Desfazer de sempre. Senão, grava um lote novo com as inversas dela, mais a marca `DesfezLote(n)`, que não muda o plano e serve para o Histórico dizer "Desfez: …". Dentro desse lote:
  - `DefinirDiaResolvido` não volta;
  - tarefa que voltaria presa a um dia passado volta para a fila (presa ali, nunca mais seria oferecida);
  - assunto apagado volta antes do vizinho de antes, ou no fim se ele não existe mais; se o número dele já foi reusado, volta com um número novo;
  - valem as proteções D3 e D4.
- **D7. O que o Histórico não desfaz**, com a frase do botão apagado:

| Caso | Frase |
|---|---|
| o assunto foi editado, movido, apagado ou trocado de matéria depois | "Este assunto mudou depois" |
| assunto criado que já tem parte feita | "Este assunto já tem parte feita" ou "3 destes assuntos já têm parte feita" |
| a tarefa foi marcada, desmarcada ou presa em outro lugar depois | "Esta tarefa mudou depois" |
| o tipo do dia mudou depois | "Este dia mudou depois" |
| a mudança na grade já não está lá | "A grade mudou depois" |
| dia, ou período inteiro da mudança, já passou | "Este dia já passou" |
| já desfeita por outra linha | "Já foi desfeita" |
| criou o plano e não é a mais nova | "Esta mudança criou o plano" |

- **D8. O lugar do curso ("Ferretto") na linha da fila mostra o tipo** ("Aula", "Questões"…): curso não existe nos dados. A página de exemplo escreve "Ferretto", como o PNG, para o teste visual.
- **D9. Testes visuais.** Automático, abaixo de 2%: "Configuração — filas e histórico". As janelas "novo assunto" e "importar cronograma" perdem campos nesta fatia (material, prazo, aba Arquivo): conferência a olho contra o PNG, com captura no relatório.
- **D10. Modelos dos agentes** (o dono pediu a escolha por tarefa, entre Opus 5.6 e Sonnet 5.6). Opus nas tarefas em que um erro estraga o plano da pessoa; Sonnet nas de padrão conhecido. O revisor é sempre outro agente.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 documentos · 5 Livre · 6 comandos · 11 animação | Sonnet | Sonnet |
| 1 operações · 2 mudar a fila · 4 histórico | Opus | Opus |
| 3 ler a fila · 7 tela · 9 janelas · 10 histórico na tela | Sonnet | Opus |
| 8 arrastar | Opus | Sonnet |
| revisão final da branch | — | Opus |

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; escrita só por operação com inversa, em transação `IMMEDIATE`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- O passado não muda: nenhuma operação daqui mexe numa feita, salvo o Desfazer de uma conclusão, pedido pela pessoa.
- O que não muda nada não é gravado (`Erro::LoteVazio`; a tela trata como nada a fazer).
- Cada ação é um lote. Desfazer devolve o estado idêntico, com a posição na fila.
- Operação gravada antes desta fatia continua sendo lida, desfeita e refeita com o mesmo resultado.
- Textos em português do Brasil, com as palavras da spec.
- Pare e pergunte ao dono se a tarefa pedir tabela ou coluna nova, dependência nova ou mudar um ADR.

## Foco da revisão

1. **Fila mexida com o dia em andamento:** tarefa feita hoje, Atrasada, marcada adiantada, dia trocado. Nada some nem aparece em bloco começado que tinha tarefa → tarefa 2.
2. **Número de assunto reusado:** apagar o último, criar outro e desfazer pelo Histórico não pode mexer no assunto errado → tarefa 4.
3. **IA gravando enquanto a tela está aberta:** a linha clicada deixou de ser a mais nova, ou o assunto arrastado sumiu. Decide-se dentro da transação, e a tela relê → tarefas 4, 8 e 10.
4. **Diminuir blocos ou apagar com parte presa:** nenhuma tarefa presa órfã, e a proteção não tenta prender parte que deixou de existir → tarefa 2.
5. **Lista colada com número no nome:** "3 leis de Newton", "1914 - Primeira Guerra", "1.1 Razões" e uma linha só com "1." → tarefa 3.

## Mapa dos arquivos

| Arquivo | Responsabilidade |
|---|---|
| `crates/bosco-nucleo/src/operacoes.rs` | operações novas e inversas |
| `crates/bosco-nucleo/src/fila.rs` (novo) | mudar e ler a fila, efeito, limpeza das linhas coladas |
| `crates/bosco-nucleo/src/historico.rs` (novo) | o que foi cada lote, se dá para desfazer sozinho e com quais operações |
| `crates/bosco-nucleo/src/banco.rs` | versão 6; ler lotes; `desfazer_lote` |
| `app/src-tauri/src/lib.rs` | comandos |
| `app/src/telas/Configuracao.tsx`, `Configuracao.module.css` (novos) | a tela e as seções |
| `app/src/telas/configuracao-do-banco.ts` (novo) | a loja: lê, grava, relê (como `semana-do-banco.ts`) |
| `app/src/componentes/FilaDaMateria.tsx`, `HistoricoDeAlteracoes.tsx` (novos) | os dois cartões |
| `app/src/telas/modais/{NovoAssunto,ColarLista}.tsx` | ganham lugar, efeito, edição e apagar |
| `app/src/telas/frases-da-fila.ts` (novo) | textos do efeito, da situação e do Histórico |

---

### Tarefa 0: a fonte da verdade

- [x] `docs/sistema/motor.md`: a ordem da fila é da pessoa; D3 e D5; o bloco de matéria trocado por Livre é próximo tempo livre.
- [x] `docs/sistema/dia-e-tarefas.md`: o próximo tempo livre inclui esse bloco; D4.
- [x] `docs/sistema/operacoes-desfazer-ia.md`: D6 e a tabela de D7.
- [x] `docs/sistema/modelo-de-dados.md`: posição por vizinho e versão 6.
- [x] `docs/design/mapa-telas.md`: título com seta, seções "Em breve", tipo no lugar do curso, sem material nem prazo, Histórico sem efeito.
- [x] Pronto: portões em 0; nenhuma frase de `docs/sistema/` contradiz a spec ou este plano.

### Tarefa 1: operações com posição

**Arquivos:** modificar `operacoes.rs`, `banco.rs`, `rascunho.rs`, `exemplo.rs`; testar em `tests/{oplog,tabelas,importar}.rs`; criar `tests/fixtures/banco_v5.db`, gerada com o código de hoje **antes** de mudar `VERSAO`, com checkpoint (sem `-wal` nem `-shm`) e com assuntos criados, feitas e uma mudança na grade no histórico.

**Produz**, em `Operacao`:
- `InserirAssunto { assunto: Assunto, antes_de: Option<AssuntoId> }`; inversa `RemoverAssunto`.
- `RemoverAssunto(id)`: a inversa passa a ser `InserirAssunto` com o vizinho seguinte de agora.
- `MoverAssunto { assunto: AssuntoId, antes_de: Option<AssuntoId> }`, dentro da mesma matéria; a inversa é o mesmo, com o vizinho de antes.
- `DefinirAssunto(Assunto)`: troca nome, blocos e tipo; recusa matéria diferente da atual. A inversa é o assunto de antes.
- `InserirMudancaNaGrade { mudanca: MudancaNaGrade, posicao: u32 }`: passa a ser a inversa de `DesfazerMudancaNaGrade`; a inversa dela é `DesfazerMudancaNaGrade`.
- `DesfezLote(u64)`: não muda o estado; a inversa é ela mesma.
- `antes_de` que não existe na fila da matéria é recusado por `aplicar` com `Erro::AssuntoInexistente`.
- `criar_assuntos`, `assuntos_colados`, `importar`, o rascunho e o exemplo passam a gravar `InserirAssunto` com `antes_de: None`.

- [x] **Passo 1, testes que falham:**
  - `mover_e_desfazer`: fila [A, B, C, D]; mover D antes de B dá [A, D, B, C]; desfazer dá [A, B, C, D]; mover A para o fim dá [B, C, D, A];
  - `remover_volta_ao_lugar`: numa fila fora da ordem de número, remover o do meio e desfazer dá a mesma fila;
  - `criar_entra_no_fim`: numa fila [3, 1, 2], `criar_assuntos` dá [3, 1, 2, 4];
  - `importar_mantem_a_ordem`: importar um plano com a fila [3, 1, 2] grava [3, 1, 2]; reabrir o banco lê igual; desfazer devolve o de antes;
  - `grade_volta_ao_meio`: mudanças [m1, m2, m3]; `DesfazerMudancaNaGrade(m2)` e a inversa dão [m1, m2, m3];
  - `definir_assunto`: troca nome, blocos e tipo, e desfaz; recusa nome vazio (`AssuntoSemNome`), 0 blocos (`AssuntoSemBlocos`) e outra matéria;
  - `banco_v5_migra`: a fixture abre, fica na versão 6, e desfazer **tudo** e refazer **tudo** dão os mesmos estados de hoje;
  - as operações novas entram no gerador de `aplicar_e_desfazer_volta_igual`.
- [x] **Passo 2:** `cargo test -p bosco-nucleo --test oplog --test tabelas --test importar` → falham.
- [x] **Passo 3:** implementar. Tirar os dois comentários `shortcut` que esta tarefa resolve.
- [x] **Passo 4:** passam; portões em 0.

### Tarefa 2: mudar a fila

**Arquivos:** criar `fila.rs`; modificar `motor.rs` (`planejados` e `presas` visíveis no crate), `ontem.rs` (`abertas` visível no crate), `semana.rs` (`manter_no_bloco` visível no crate), `banco.rs` (códigos dos erros); testar em `tests/fila.rs`.

**Consome:** as operações da tarefa 1. **Produz:**

```rust
pub enum Lugar { Comeco, Fim, DepoisDe(AssuntoId) }
pub struct DadosDoAssunto { pub nome: String, pub materia: MateriaId, pub tipo: TipoAssunto, pub blocos: u8 }
pub enum MudancaNaFila {
    Mover { assunto: AssuntoId, lugar: Lugar },
    Criar { dados: DadosDoAssunto, lugar: Lugar },
    Editar { assunto: AssuntoId, dados: DadosDoAssunto, lugar: Option<Lugar> }, // None: fica onde está
    Apagar { assunto: AssuntoId },
    Importar { materia: MateriaId, texto: String, blocos: u8, lugar: Lugar },
}
pub struct EfeitoNaFila {
    pub materia: MateriaId, pub nome: String,
    pub antes: Option<Date>, pub termina: Option<Date>,
    pub vazia: bool,               // nenhum assunto aberto
    pub evento: EventoRelevante,
    pub vermelho: bool,            // termina mais tarde do que antes e depois do evento
}
pub fn mudar(plano: &Plano, m: &MudancaNaFila, agora: DateTime) -> Result<(Vec<Operacao>, Vec<EfeitoNaFila>), Erro>;
pub(crate) fn proteger(antes: &Plano, depois: &mut Plano, agora: DateTime) -> Result<Vec<Operacao>, Erro>;
```

- `Comeco` = antes do primeiro aberto. `DepoisDe` só aceita um aberto da mesma matéria.
- Trocar de matéria = `RemoverAssunto` + `InserirAssunto` com o mesmo número; sem lugar escolhido, vai para o fim.
- `efeitos` traz a matéria cuja data mudou, a que ficou vazia e a mexida que não termina. Lista vazia = "Nenhuma matéria muda de data".
- `proteger`, nesta ordem: recusa `OntemSemResposta` se `ontem::abertas` muda; prende a feita de hoje que perdeu o bloco planejado; chama `manter_no_bloco`, que passa a ignorar parte que não existe mais ou trocou de matéria. `mudar` ainda acrescenta `ontem::dias_sem_aberta`.
- Erros novos e códigos: `AssuntoComParteFeita` (`assunto_com_parte_feita`), `BlocosAbaixoDoFeito(u8)` (`blocos_abaixo_do_feito`, com o mínimo aceito), `OntemSemResposta` (`ontem_sem_resposta`).

- [x] **Passo 1, testes que falham:**
  - `fila_e_dia_em_andamento` (proptest, sobre `semana.json`): sorteia dia, hora, feitas (inclusive adiantadas), blocos por assunto, uma troca de dias e uma presa; aplica um `Mover`. As abertas dos blocos que já começaram são as mesmas, `previsao` da matéria é a mesma, `feitas` é igual e desfazer dá o estado idêntico;
  - o mesmo sorteio com `Criar`, `Editar`, `Apagar` e `Importar`: nenhuma aberta some nem aparece em bloco começado que tinha tarefa, salvo a do próprio assunto mexido;
  - `bloco_feito_nao_ganha_tarefa`: matéria com um bloco hoje, de manhã, já feito; pôr outro assunto no começo às 10:00 deixa a manhã sem tarefa aberta;
  - `bloco_vazio_recebe` (D5): matéria sem assunto, bloco começado; o criado aparece nele;
  - `apagar_solta_as_presas`, `diminuir_blocos_solta_a_parte`, `trocar_materia_solta`: nenhuma agendada do que saiu; desfazer prende de novo;
  - `parte_feita_limita`: com a parte 2 de 3 feita, mover, apagar e trocar de matéria dão `AssuntoComParteFeita`; 1 bloco dá `BlocosAbaixoDoFeito(2)`; 2 blocos passa e o assunto fica concluído; nome e tipo passam;
  - `nada_muda`: mover para onde já está e editar sem mudar nada dão `LoteVazio`;
  - `ontem_sem_resposta`: dia não respondido com tarefa aberta; pôr outro na frente recusa; criar no fim passa;
  - `efeitos`: apagar um assunto termina antes e não é vermelho; apagar o último dá `vazia`; importar em fila vazia dá `antes: None`; trocar de matéria dá dois efeitos; passar da reta final por terminar mais tarde é vermelho.
- [x] **Passo 2:** `cargo test -p bosco-nucleo --test fila` → falham.
- [x] **Passo 3:** implementar.
- [x] **Passo 4:** passam; portões em 0. O proptest roda em menos de 20 s.

### Tarefa 3: ler a fila e limpar a lista colada

**Arquivos:** `fila.rs`, `operacoes.rs` (`linhas_da_lista`); testar em `tests/fila.rs` e `tests/rascunho.rs`.

**Produz:**

```rust
pub struct Configuracao { pub nome: String, pub inicio: Date, pub reta_final: Option<Date>, pub limite: Date,
    pub materias: Vec<MateriaDaFila>, pub materia: MateriaId, pub linhas: Vec<LinhaDaFila> }
pub struct MateriaDaFila { pub id: MateriaId, pub nome: String, pub icone: String, pub cor: String }
pub enum SituacaoNaFila { Concluido { dia: Date }, Marcado { dia: Date }, Agora { faltam: u8 }, EmParte { feitos: u8 }, Espera }
pub struct LinhaDaFila { pub assunto: AssuntoId, pub nome: String, pub tipo: TipoAssunto, pub blocos: u8,
    pub situacao: SituacaoNaFila, pub minimo_de_blocos: u8, pub solto: bool } // solto: sem parte feita, move e apaga
pub fn configuracao(plano: &Plano, materia: Option<MateriaId>, agora: DateTime) -> Option<Configuracao>; // None: sem plano
```

- Concluídos primeiro, pelo dia da última parte e, no empate, pela ordem da fila; depois os abertos, na ordem da fila.
- `Agora` = o primeiro aberto com parte nem feita nem presa. `Marcado` = todas as partes que faltam estão presas; o dia é o da primeira.
- `materia: None` ou inexistente: a da tarefa atual do Hoje; sem ela, a primeira.
- `linhas_da_lista` tira do começo, nesta ordem e uma vez cada: "Semana" + número de 1 a 3 algarismos + separador; depois número de 1 a 3 algarismos + separador. Separador: `.`, `)`, `-`, `–`, `—` ou `:`, com espaços antes opcionais; depois dele tem de vir espaço, menos no `)`. Se não sobra nada, a linha fica como estava. Maiúsculas não importam. Sem dependência de regex.

- [x] **Passo 1, testes que falham:**
  - `limpa_o_comeco`: `"Semana 1 — Termologia"`, `"1. Termologia"`, `"01) Termologia"`, `"1 - Termologia"`, `"Semana 12: 3. Termologia"` e `"01)Termologia"` → `"Termologia"`; ficam iguais `"3 leis de Newton"`, `"1914 - Primeira Guerra"`, `"1.1 Razões"`, `"2ª lei"`, `"Semana de Arte Moderna"` e `"1."`;
  - `ordem_e_situacao`: concluído no meio da fila aparece no topo; o preso inteiro é `Marcado` e o seguinte é `Agora`; `EmParte` com 1 de 3 feitos;
  - `materia_que_abre`: a da tarefa atual; sem tarefa, a primeira; `None` sem plano;
  - o rascunho do assistente usa os nomes limpos.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.

### Tarefa 4: o Histórico

**Arquivos:** criar `historico.rs`; modificar `banco.rs`; testar em `tests/historico.rs`.

**Produz:**

```rust
pub enum Acao {
    CriouPlano, CriouAssunto { nome: String, materia: String }, ImportouAssuntos { quantos: u32, materia: String },
    ReordenouFila { materia: String }, EditouAssunto { nome: String }, MudouDeMateria { nome: String, materia: String },
    ApagouAssunto { nome: String, materia: String }, Concluiu { nome: String }, Desmarcou { nome: String },
    MudouGrade { mudanca: MudancaNaGrade, materia: Option<String>, bloco: Option<String> },
    MudouDia { dia: Date, tipo: TipoDia }, RespondeuOntem, PrendeuTarefa { nome: String, dia: Date },
    Desfez(Box<Acao>), Outra,
}
pub enum Impedimento { AssuntoMudou, ParteFeita { quantos: u32, de: u32 }, TarefaMudou, DiaMudou, GradeMudou, JaPassou, JaDesfeita, CriouOPlano }
pub struct LinhaDoHistorico { pub lote: u64, pub autor: Autor, pub quando: String, pub acao: Acao, pub impedimento: Option<Impedimento> }
pub struct Historico { pub linhas: Vec<LinhaDoHistorico>, pub tem_mais: bool }
// em Banco:
pub fn linhas_do_historico(&mut self, quantas: u32, agora: DateTime) -> Result<Historico, Erro>;
pub fn desfazer_lote(&mut self, lote: u64, agora: DateTime) -> Result<u64, Erro>; // Erro::NaoDesfaz(Impedimento), código nao_desfaz
```

- `quando` é o instante gravado (UTC); a tela converte para a hora do computador.
- A ação sai das operações do lote, na ordem do enum: a primeira que casa vale. Proteções e `DefinirDiaResolvido` só contam quando não há mais nada. O nome do assunto vem da operação; em feitas e presas, do plano e, se ele saiu, das operações gravadas.
- `desfeito(n)` = existe um lote posterior não desfeito com `DesfezLote(n)` que não está, ele mesmo, `desfeito`.
- "Mudou depois" se decide pelo **estado** (o valor de agora é o que o lote deixou). A exceção é a posição e o número reusado: um lote posterior com `MoverAssunto`, `RemoverAssunto` ou `InserirAssunto` do mesmo número impede.
- `desfazer_lote` decide tudo dentro da transação, inclusive se o lote ainda é o mais novo. Desmarcar uma conclusão tira também o dia dourado daquele dia, se houver.

- [x] **Passo 1, testes que falham:**
  - `tira_so_aquela`: segunda, folga no sábado; depois três conclusões; desfazer a folga mantém as três e o sábado volta; a linha nova é `Desfez(MudouDia)`; Ctrl+Z devolve a folga;
  - `a_mais_nova_e_o_desfazer`: `desfazer_lote` da última não cria linha, e o Refazer a traz de volta;
  - `numero_reusado`: criar X, mover X, apagar X, criar Y (mesmo número): desfazer o mover dá `AssuntoMudou`; desfazer o apagar traz X com número novo e Y intacto;
  - `vizinho_saiu`: apagar B, apagar C (o seguinte) e desfazer o apagar de B põe B no fim;
  - `parte_feita`: importar 5, concluir 3, desfazer o importar dá `ParteFeita { quantos: 3, de: 5 }` e nada muda;
  - `desfaz_e_volta`: A = folga, B = normal; desfazer B; a linha A volta a poder ser desfeita, e B dá `JaDesfeita`;
  - `presa_no_passado`: desfazer um lote que soltou uma tarefa de ontem deixa a tarefa na fila;
  - `mudanca_vencida`: folga de um dia que passou dá `JaPassou`;
  - `criou_o_plano`: só a mais nova pode; depois dá `CriouOPlano`;
  - `um_de_cada` (tabela): o lote gravado por cada comando do app dá a ação esperada, com autor `IaMcp` no do conector;
  - `sorteio` (proptest): mudanças da fila, da Semana e feitas, depois desfazer uma linha qualquer: ou recusa sem mudar nada, ou as feitas das outras linhas ficam iguais, os blocos começados não ganham nem perdem tarefa (regra 2) e o Ctrl+Z volta ao estado idêntico;
  - `banco_v5.db` lista o histórico antigo sem erro.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.
- [x] **Passo 5:** com 642 assuntos e 2.000 lotes, `linhas_do_historico(50)` em versão otimizada leva menos de 200 ms; o número vai no relatório.

### Tarefa 5: "Livre" como próximo tempo livre

**Arquivos:** `motor.rs`, `ontem.rs`; testar em `tests/ontem.rs`.

**Produz:** `pub(crate) fn livres_escolhidos(plano: &Plano, segunda: Date) -> Vec<(Date, u8)>`: os blocos de matéria trocados por Livre (`DiaMontado::livres`) nos dias de estudo e sem tipo especial. `tempo_livre_da_semana` os soma aos outros.

- [x] **Passo 1, testes que falham:** quinta à tarde de Química trocada por Livre é o próximo tempo livre da quarta; a mesma num dia de folga ou simulado, não; o bloco que já acabou, não; Treino trocado por Livre e o Livre da grade, não; com 60 min presos num bloco de 150, a tarefa de 120 não vem marcada ali; numa troca de dias, o livre vai junto; a tarefa presa nele aparece no Hoje e na Semana.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.

### Tarefa 6: comandos

**Arquivos:** `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado).

**Produz:** `configuracao(materia: Option<MateriaId>, agora) -> Option<Configuracao>`; `efeito_na_fila(mudanca: MudancaNaFila, agora) -> Vec<EfeitoNaFila>` (não grava); `mudar_fila(mudanca, agora) -> Vec<EfeitoNaFila>`; `historico(quantas: u32, agora) -> Historico`; `desfazer_lote(lote, agora)`. Recusa volta como código, sem ir para o registro de erros; `lote` segue o mesmo cuidado de número grande de `versao_dados`.

- [x] **Passo 1:** teste no crate do app: `mudar_fila` grava o mesmo que `efeito_na_fila` mostrou; `bindings.ts` em dia.
- [x] **Passo 2:** implementar; portões em 0.

### Tarefa 7: a tela

**Arquivos:** criar `Configuracao.tsx`, `Configuracao.module.css`, `configuracao-do-banco.ts`, `FilaDaMateria.tsx`, `frases-da-fila.ts`; modificar `Casca.tsx` (`ItemDoMenu` ganha `'Configuração'`), `navegacao.ts`, `escolher-tela.ts`, `main.tsx`, `exemplo.tsx`; testes `.test.ts(x)` ao lado, `app/tests/{visual,configuracao}.spec.ts` e `copiar-referencia.ts`.

- Seções na ordem do mapa das telas. As que não existem usam `aria-disabled` e a nota "Em breve".
- A lista é um `<ol>`; a tela abre com a linha "atual" à vista, sem animar. Cada cartão rola por dentro.
- A loja relê quando `versao_dados` muda e depois de cada gravação; o Hoje também é relido, como em `navegacao.reorganizada`.
- Sem plano: o mesmo convite do Hoje vazio. Matéria sem assunto: "Química ainda não tem assuntos.", com os mesmos dois botões.

- [x] **Passo 1, testes que falham:**
  - frases da situação: "concluído 5 jan", "marcado para sáb 26", "atual · 1 bloco", "1 de 3 blocos feitos", "2 blocos"; com o ano quando não é o de hoje;
  - loja: trocar de matéria relê; resposta velha não vence a nova; erro aparece e a lista anterior fica;
  - navegador: abrir pelo menu, trocar a matéria pelo teclado, seção apagada não abre, clicar em Histórico foca o cartão; em 1280 × 720 nada transborda;
  - visual: `?cena=configuracao`, 11/01/2027, abaixo de 2%.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.

### Tarefa 8: reordenar

**Arquivos:** `FilaDaMateria.tsx`, `app/src/arrasto.ts`, `configuracao-do-banco.ts` e os testes.

- Arrasto nativo, com o tipo próprio `TIPO_DO_ASSUNTO = 'application/x-bosco-assunto'`, no padrão de `MenuDoDia.tsx`. Uma linha mostra onde vai cair. A menos de 40 px da borda, a lista rola.
- A alça é um botão que abre o menu: "Uma acima", "Uma abaixo", "Para o começo", "Para o fim". O foco volta à alça do mesmo assunto, na posição nova. Só linha com `solto` tem alça.
- Aviso "Fila de Química reordenada", com Desfazer.

- [x] **Passo 1, testes que falham:** arrastar a 5ª para antes da "atual" manda `Lugar::Comeco`, e para baixo da 3ª manda `DepoisDe(3ª)`; soltar no próprio lugar não grava; "Uma acima" na primeira aberta fica desabilitada; arquivo ou dia da Semana solto na lista não faz nada; assunto que sumiu relê a fila e avisa; `ontem_sem_resposta` mostra a frase e o botão de D4; tudo o que o mouse faz, o teclado faz (navegador).
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.

### Tarefa 9: as janelas

**Arquivos:** `NovoAssunto.tsx`, `ColarLista.tsx`, `formulario.ts`, `frases-da-fila.ts` e os testes. O uso no assistente (modo rascunho) e no Hoje continua funcionando.

- "Onde entra na fila": `Select` com busca, com "No fim", "No começo" e "Depois de <nome>" para cada aberto. Em Editar, abre no lugar atual.
- O efeito é pedido ao núcleo 200 ms depois da última mudança; resposta antiga não vale; enquanto calcula, guarda o espaço.
- Frases exatas da tabela da spec ("As frases do efeito").
- Editar: título "Editar assunto", botão "Salvar". O que a linha não permite fica desabilitado, com o porquê: "Já tem parte feita. Para encerrar, diminua os blocos."
- "Apagar assunto" pede confirmação na própria janela, com o efeito de apagar; o foco vai para "Cancelar".
- No Hoje, acrescentar assunto passa a usar `mudar_fila` com `Lugar::Fim`; `criar_assunto` e `colar_assuntos` saem dos comandos se ninguém mais os usa.

- [x] **Passo 1, testes que falham:** cada linha da tabela de frases, com ano e vermelho; efeito de uma digitação antiga ignorado; desabilitados conforme `solto` e `minimo_de_blocos`; apagar só depois de confirmar; a prévia da lista mostra o nome limpo; o assistente continua devolvendo as linhas sem gravar; Esc fecha e o foco volta à linha.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; capturas das duas janelas ao lado do PNG no relatório; portões em 0.

### Tarefa 10: o Histórico na tela

**Arquivos:** `HistoricoDeAlteracoes.tsx`, `frases-da-fila.ts`, `configuracao-do-banco.ts`, `exemplo.tsx` e os testes.

- Frases: "Reordenou a fila de Química", "Sábado 26 virou folga", "Concluiu Razão e proporção", "Importou 44 assuntos em Física", "Desfez: …"; para a grade, as mesmas da Semana ("Toda terça à tarde virou Física"). Embaixo, "você · sáb 9, 08:12" ou "IA via MCP · sex 8, 21:40", com o ano quando não é o de hoje.
- O botão impedido usa `aria-disabled` e mostra a frase de D7 como dica, no mouse e no foco.
- 50 linhas; "Mostrar mais" pede mais 50 e mantém o foco.

- [x] **Passo 1, testes que falham:** uma frase por `Acao` e por `Impedimento`; desfazer relê a fila, o Histórico e o Hoje; recusa por mudança vinda da IA relê e mostra o motivo; teclado; a cena visual da tarefa 7 com o Histórico, abaixo de 2%.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.

### Tarefa 11: o menu recolhe com animação

**Arquivos:** `Casca.tsx`, `Hoje.module.css`, `Aviso.module.css`, `app/tests/menu.spec.ts`.

- 200 ms, `ease-out`, em largura do menu, recuo do conteúdo e posição do aviso, juntos. Os nomes ficam na página e mudam de opacidade; recolhidos, saem do leitor de tela como hoje.
- Com `prefers-reduced-motion`, instantâneo. Ao abrir o app já recolhido, não anima.

- [x] **Passo 1, testes que falham:** no meio da animação a largura está entre 72 e 232 e o conteúdo começa onde o menu acaba; clicar de novo no meio inverte sem pular; com movimento reduzido, a largura final vem no primeiro quadro; os testes de hoje do menu continuam passando.
- [x] **Passo 2:** falham. **Passo 3:** implementar. **Passo 4:** passam; portões em 0.

### Tarefa 12: conferir no app e fechar

- [x] Revisão da branch inteira por um agente novo (Opus), com o foco acima; correções e nova conferência.
- [x] No app compilado, com uma **cópia** do plano ENEM Medicina: reordenar com mouse e teclado, criar no começo com o bloco da manhã feito, editar, diminuir blocos, apagar, importar 40 linhas numeradas, trocar de matéria, desfazer pelo Histórico uma mudança do meio, e "Ficou de ontem" num bloco Livre. Comparar o banco antes e depois de desfazer.
- [x] Um banco da versão 5 real (cópia) abre e desfaz; o `bosco-mcp` novo cria assunto com o app aberto, e a tela atualiza.
- [x] Química, a maior fila do plano (155 assuntos): abrir a tela leva menos de 300 ms e arrastar não engasga; 1280 × 720 e 4K em 150%.
- [x] `docs/INDEX.md`, `docs/planos/INDEX.md` e uma nota em `docs/decisoes/` com o que foi decidido no caminho.
- [ ] Mensagem de commit sugerida ao dono. **Windows:** arrastar na lista entra no teste que já está pendente antes de o instalador ir para a cliente; o `bosco-mcp.exe` precisa ser trocado junto (versão 6).

Related: [Spec](../specs/2026-12-24-configuracao-filas-design.md) · [Fatia 3, a Semana](2026-12-22-fatia-3-a-semana.md) · [Motor](../sistema/motor.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md)
