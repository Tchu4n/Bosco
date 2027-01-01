---
title: "Plano 12: Pendências, sino e questão errada"
date: 2026-12-27
tags: [plano, pendencias, notificacoes, revisao]
status: concluído em 2027-01-01 (PR #6), testado no Linux; ainda sem teste no Windows
---

# Plano 12: Pendências, sino e questão errada

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [ ]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** a pessoa anota uma questão errada ou um lembrete em segundos, e o Bosco traz de volta: a questão no bloco de Revisão da semana seguinte, o resto no sino, até ser feito.

**Arquitetura:** o plano no núcleo ganha categorias, lembretes e as vezes feitas, gravados por operações com inversa. Um módulo novo, `lembretes.rs`, faz todas as contas numa leitura só (`Pendencias`): os cartões, o número do sino e as questões do Hoje. O motor não lê nada disso. A tela lê `Pendencias` junto com o Hoje e a entrega à moldura, à página e ao bloco.

**Tecnologias:** as de hoje. Nenhuma dependência nova.

**Spec:** [Pendências, sino e questão errada](../specs/2026-12-27-pendencias-design.md), aprovada em 2026-12-27, inclusive as três tabelas novas.

## Decisões

- **D1. A vez é uma data.** No lembrete, é a data em que ele cai. Na questão, é o dia que a tela mostrava ao marcar. Uma vez só se marca uma vez.
- **D2. A vez de um lembrete não é gravada, é calculada.** Entre as datas da série:
  1. a última que já chegou, se não foi feita (é ela que "venceu");
  2. senão, a primeira seguinte que não foi feita.

  Uma conta direta acha a data; nada percorre dia por dia, porque o prazo vai até 2150. Todo mês usa o dia da primeira data, e num mês mais curto, o último dia dele.
- **D3. "Até quando vale" é um campo só, `ate`.** Com repetição, é o "Repetir até". Sem repetição, só pode ser o próprio prazo: é a chave "Depois do prazo, não vale mais".
- **D4. Feito hoje fica riscado, menos quando já há outra vez vencida ou de hoje.** Só acontece se a pessoa marcar, depois da meia-noite, a vez que a tela ainda mostrava: a nova não pode sumir por um dia.
- **D5. Quando a questão volta:** o que conta é o dia em que ela foi anotada ou, se já houve "Errei de novo", o dia do último clique. Ela volta da segunda-feira seguinte a esse dia em diante. A ordem da lista é esse dia, e não a segunda-feira; no empate, a ordem de criação.
- **D6. Bloco de Revisão** é célula de Revisão num dia que o Hoje trata como dia de estudo, já com trocas, folgas e mudanças do Calendário. Tarefa presa ali não muda isso.
- **D7. Um texto diferente do desenho.** Sem bloco de Revisão à frente, a janela diz "Fica em Pendências: não há bloco de Revisão daqui até o fim do plano." A frase do desenho culpava a grade, e na véspera da reta final isso seria falso.
- **D8. Tamanhos:** texto até 120 letras, "Link ou referência" até 200, categoria até 24. Quebra de linha colada vira espaço.
- **D9. O tipo não muda na edição.** Questão continua questão; quem errou o tipo apaga e cria outro.
- **D10. "Aula" não se repete.** O banco antigo ganha "Aula" ao migrar, mesmo que o plano dele tenha sido desfeito; por isso o Começar só cria as categorias cujo nome ainda não existe. Um plano importado sem categorias também ganha "Aula". Na migração, ela entra por código, depois de `copiar_estado_antigo`: antes disso, um banco das versões 1 e 2 ainda não tem plano nas tabelas.
- **D11. As respondidas hoje** no bloco são todas as marcadas naquele dia, também as marcadas na página Pendências.
- **D12. O aviso ao abrir** aparece uma vez por dia aberto, na tela em que a pessoa estiver, menos no assistente. Só sai depois da pergunta do "Ficou de ontem" daquele dia, e espera o que está desenhado na tela de agora: no Hoje, a janela "Ficou de ontem" e os avisos; nas outras, os avisos delas. O que só o Hoje mostra não o prende no Calendário.
- **D13. Sem prova separada.** A conta é nova, mas pequena e isolada do motor; o sorteio da tarefa 2 cumpre esse papel antes de haver tela.
- **D14. Quem faz** está na tabela. A revisão tenta primeiro o Antigravity, pela ponte; se ela recusar, um revisor do Claude Code.
- **D15. Editar compara com o que a janela mostrava.** Ela devolve o lembrete e a vez que leu. Se o lembrete gravado já é outro, `LembreteMudou`. Prazo e repetição iguais aos mostrados mantêm a série, mesmo que a meia-noite tenha passado ou a linha esteja riscada.
- **D16. Desfazer a criação pelo Histórico apaga o lembrete, sem liberar o número dele.** Se o número voltasse a ser usado, uma linha antiga do Histórico mexeria em outro lembrete. O Desfazer comum continua tirando de vez.
- **D17. O Desfazer de um aviso é sempre da última gravação.** Quem grava fecha os avisos das outras partes: marcar pelo sino fecha o da troca de dias, e trocar dias fecha o do lembrete. O aviso e o erro dos lembretes têm um lugar só, no `App`, por cima de qualquer tela.
- **D18. No painel do sino não há aviso com Desfazer.** O concluído ali fica riscado até o painel fechar, e o próprio círculo desmarca. O que já estava feito antes de abrir não aparece.
- **D19. A linha de detalhes** segue uma ordem só: a categoria ou "Questão"; o link ou referência; o prazo ("vence hoje", "até sex 8", "venceu sáb 9"); a repetição ou, sem ela, "aberta há 3 dias", contados da criação.
- **D20. A janela começa** com o Prazo de hoje, a primeira categoria e Não repete. "Volta na Revisão" só aparece ao criar. O filtro vale para todos os cartões, também Encerrados.
- **D21. Na página e no Hoje,** concluir avisa "Feita: Questão 12", e Errei de novo, "Volta na semana seguinte: Questão 12", com Desfazer.
- **D22. Para onde vai o foco:** se a linha some, para a seguinte ou, sem ela, para a anterior; sem nenhuma, para o título. Se fica riscada, continua nela. Ao fechar a janela aberta pelo painel, para o sino.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 documentos | Sonnet 5.6 | Antigravity |
| 1 modelo e banco · 2 contas · 3 Histórico | Opus 5.6 | Antigravity, nota 9 |
| 4 comandos, sino e aviso | Opus 5.6 | Antigravity |
| 5 janelas · 6 página · 7 Hoje | Sonnet 5.6 | Antigravity |
| 8 revisão final | — | Opus 5.6 e Antigravity |

Ordem: 0 e 1 juntas; depois 2 e 3 juntas, cada uma na sua cópia, com `bindings.ts` gerado de novo ao juntar; depois 4, 5, 6, 7 e 8, uma por vez.

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; escrita só por operação com inversa, em transação `IMMEDIATE`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- As 8 regras de "Regras que não podem quebrar" da spec.
- `motor.rs`, `fila.rs`, `ontem.rs` e `datas.rs` não leem lembretes. No motor só entram a marca de Revisão no bloco e o número da matéria na tarefa.
- A tela não faz conta de data: recebe do núcleo o cartão, o estado e a vez, e só escreve as frases.
- Quem muda um tipo que vai para a tela regenera `bindings.ts` e conserta o que deixou de compilar em `app/`, na mesma tarefa.
- Tudo o que se clica usa os botões que já se movem; nenhuma frase de explicação fica solta na tela.
- Nada do texto de lembrete ou categoria entra no registro de erros ([Diagnóstico](../sistema/diagnostico.md)).
- Pare e pergunte ao dono se a tarefa pedir outra mudança no banco, dependência nova ou mudar um ADR.

## Foco da revisão

1. **A meia-noite passa entre ler e clicar** → grava a vez da tela, e a nova vez aparece (tarefa 2).
2. **Dia 31 num mês curto, 29 de fevereiro, série que começou há anos** → a data certa, sem demora (tarefa 2).
3. **Matéria ou categoria usada por um lembrete, mesmo apagado,** e o Desfazer da criação dela pelo Histórico → recusa clara (tarefa 3).
4. **A linha some ao ser marcada ou apagada** → o foco do teclado segue D22, nunca se perde (tarefas 6 e 7).
5. **Linha antiga do Histórico** depois de criar, apagar e criar de novo um lembrete ou uma matéria → nunca mexe no lembrete errado, nem deixa um sem matéria (tarefa 3).
6. **Textos no limite** (120 letras, matéria de 24) em 1280×720, na tarefa atual e na linha da questão → cortados com "…", botões inteiros (tarefas 6 e 7).
7. **Duas janelas de uma vez:** "Ficou de ontem" aberta e o aviso de lembretes; Desfazer com a janela Novo lembrete aberta → o aviso espera, e o Desfazer não age (tarefas 4 e 5).

## Mapa dos arquivos

| Arquivo | Responsabilidade |
|---|---|
| `crates/bosco-nucleo/src/modelo.rs` | os tipos e os três campos novos do plano |
| `crates/bosco-nucleo/src/{banco,tabelas}.rs` | versão 9, migração, gravar e ler, erros novos |
| `crates/bosco-nucleo/src/{operacoes,rascunho}.rs` | operações, inversas, importar e Começar |
| `crates/bosco-nucleo/src/lembretes.rs` (novo) | a vez, os cartões, o sino, as questões do Hoje e os lotes de salvar, marcar e apagar |
| `crates/bosco-nucleo/src/{motor,semana}.rs` | `BlocoDoDia.revisao`, `TarefaDeHoje.materia_id`; a conta da semana reaproveitada |
| `crates/bosco-nucleo/src/historico.rs` | as ações e os impedimentos |
| `app/src-tauri/src/lib.rs` | sete comandos |
| `app/src/telas/pendencias-do-banco.ts` (novo) | frases e formatos |
| `app/src/telas/PendenciasContexto.tsx` (novo) | o que a moldura, a página e o Hoje dividem |
| `app/src/componentes/Sino.tsx` (novo), `Aviso.tsx` | o sino com o painel; o aviso com outro botão |
| `app/src/telas/modais/{NovoLembrete,Categorias}.tsx` (novos) | as janelas |
| `app/src/telas/Pendencias.tsx`, `app/src/componentes/LinhaDePendencia.tsx` (novos) | a página e a linha |
| `app/src/componentes/{Tarefa,Bloco}.tsx`, `QuestoesDoBloco.tsx` (novo) | o botão de anotar e as questões no Hoje |
| `app/src/dicas/textos.ts` | o "?" novo, os dois alterados e a palavra Revisão |

---

### Tarefa 0: a fonte da verdade

- [x] `docs/sistema/pendencias-notificacoes.md`: reescrever com os dois tipos, como o prazo funciona, os cartões, o sino e as 8 regras da spec, mais D2 a D6 e D12; marcar o que fica para depois (anexo, texto livre, avisos que não são tarefa).
- [x] `docs/sistema/revisao.md`: a questão errada no bloco de Revisão e o que continua para a fatia Revisão. `dia-e-tarefas.md`: as questões no Hoje e o botão de anotar.
- [x] `modelo-de-dados.md`: as três tabelas. `operacoes-desfazer-ia.md`: as linhas do Histórico e quando não se desfazem. `glossario.md`: Pendência, Lembrete, Questão para refazer, Vez.
- [x] `docs/presets/enem-medicina.md`: "Questão" sai das categorias. `docs/design/mapa-telas.md`: a página, as janelas e o painel. `docs/arquitetura.md`: `lembretes.rs`. `docs/sistema/INDEX.md`: "em construção".
- [x] Pronto: portões em 0; nenhuma frase de `docs/sistema/` contradiz a spec ou este plano.

### Tarefa 1: o modelo e o banco

**Arquivos:** `modelo.rs`, `modelos.rs`, `operacoes.rs`, `rascunho.rs`, `banco.rs`, `tabelas.rs`; em `historico.rs`, só o ramo que recusa as operações novas até a tarefa 3; em `app/src-tauri/src/lib.rs`, só a lista de recusas de `registrar_codigo`. Testar em `tests/{tabelas,oplog,importar,rascunho,concorrencia}.rs`.

**Produz:**
- `CategoriaId(u32)`, `LembreteId(u32)`; `Categoria { nome: String, icone: String }`.
- `Lembrete { texto: String, referencia: String, materia: Option<MateriaId>, criado: Date, tipo: TipoDeLembrete, apagado: Option<Date> }`.
- `TipoDeLembrete { Questao, Tarefa { categoria: CategoriaId, desde: Date, repete: Repeticao, ate: Option<Date> } }`; `Repeticao { Nao, TodoDia, TodaSemana, TodoMes }`.
- `LembreteFeito { lembrete: LembreteId, vez: Date, dia: Date, errou: bool }`.
- Em `Plano`, com `#[serde(default)]`: `categorias: BTreeMap<CategoriaId, Categoria>`, `lembretes: BTreeMap<LembreteId, Lembrete>`, `lembretes_feitos: BTreeSet<LembreteFeito>`, no máximo um por `(lembrete, vez)`.
- `Operacao::{CriarCategoria(id, c), DefinirCategoria(id, c), RemoverCategoria(id), CriarLembrete(id, l), DefinirLembrete(id, l), RemoverLembrete(id), MarcarLembrete(f), DesmarcarLembrete(f)}`. Apagar é `DefinirLembrete` com `apagado`. `Remover…` só existe como inversa de criar e na importação.
- `modelos::categorias(modelo: Modelo) -> Vec<Categoria>`: Aula; no ENEM, também Anki e Isolada. `modelos::ICONES_DE_CATEGORIA: [&str; 8]`: lápis, livro, setas, caneta, documento, estrela, sino e bandeira, com os nomes do Phosphor.
- Erros novos, entre as recusas que não vão para o registro: `LembreteMudou`, `LembreteSemMateria`, `TextoDeLembreteInvalido`, `ReferenciaLonga`, `NomeDeCategoriaInvalido`, `NomeDeCategoriaRepetido`, `PrazoInvalido`.

- [x] **Antes de mexer no código:** gerar `tests/fixtures/banco_v8.db` e `banco_v8_passos.json` com o código de hoje (cópia por `git archive HEAD`, sem branch), no formato dos da versão 7: plano de exemplo, com feitas, folga, troca, uma matéria apagada e um lote desfeito.
- [x] Testes, vistos falhar:
  - `banco_da_versao_8`: abre na 9 com o mesmo plano, o mesmo `motor::hoje` e só a categoria "Aula"; cada desfazer gravado em `banco_v8_passos.json` continua igual;
  - `banco_v8_sem_plano`, com o plano desfeito antes de migrar, em dois caminhos: refazer devolve o plano com uma só "Aula"; Começar de novo também;
  - `banco_v1_ganha_aula`: um banco da versão 1 com plano abre na 9 com "Aula"; um banco novo e vazio não a tem até o Começar;
  - `lembretes_vao_e_voltam`: um de cada tipo e repetição, apagado e não, com feitos, gravados e lidos iguais;
  - `inversa`: cada operação nova, aplicada e desfeita, devolve o plano idêntico, também depois de fechar e abrir o banco;
  - recusas: marcar a mesma vez duas vezes, lembrete, categoria ou matéria que não existe, texto vazio, com 121 letras ou referência com 201, categoria vazia, com 25 letras, repetida (sem diferenciar maiúsculas) ou "Questão", ícone fora dos oito, `ate` antes de `desde`, e `ate` diferente do prazo sem repetição;
  - `importar_troca_os_lembretes`: importar tira os lembretes, os feitos e as categorias e põe os do plano novo, num lote só; um desfazer devolve tudo; um JSON antigo ganha "Aula";
  - `comecar`: do zero cria Aula; no ENEM, Aula, Anki e Isolada.
- [x] Implementar. Na migração 9, `categoria_de_lembrete`, `lembrete` e `lembrete_feito` (chave `lembrete, vez`), e "Aula" como em D10. Em `importar`, os lembretes saem antes das matérias e entram depois delas.
- [x] Pronto: os testes passam. **Os testes antigos só podem mudar em duas coisas:** o número da versão e a categoria "Aula" somada ao plano esperado, por um ajudante único; os arquivos `passos.json` não são tocados. Já se sabe que mudam os de migração em `tabelas.rs`, `versao_subiu_no_meio`, `atividade_feita_vai_e_volta` e os de `importar.rs`. Conferir também `datas.rs` e o `stdio.rs` do conector. A lista vai no relatório, com o motivo de cada um.

### Tarefa 2: as contas

**Arquivos:** `lembretes.rs` (novo), `lib.rs`, `motor.rs`, `semana.rs`; testar em `tests/lembretes.rs` (novo) e `tests/hoje.rs`.

**Consome:** tarefa 1; `motor::{situacao_do_dia, grade_do_dia, blocos_em, segunda_de}` e `semana::pilulas`, que passam a `pub(crate)` se preciso.

**Produz:**
- `lembretes::ler(&Plano, DateTime) -> Pendencias`:
  - `tem_plano: bool`, `semana: Option<SemanaDoPlano { numero, total }>` (os mesmos números da Semana; `None` fora do plano);
  - `abertas: u32`, `para_hoje: u32` (as abertas do primeiro cartão);
  - `hoje`, `questoes`, `esta_semana`, `longo`, `encerrados: Vec<LinhaDePendencia>`;
  - `categorias: Vec<CategoriaDaLista { id, nome, icone, abertas: u32, feitas_hoje: bool }>`;
  - `sino: Sino { numero: u32, lembretes: u32, questoes: u32 }`;
  - `no_hoje: Option<QuestoesDoHoje { bloco: u8, abertas: Vec<LinhaDePendencia>, mais: u32, respondidas: Vec<LinhaDePendencia> }>`: `None` sem nenhuma aberta nem respondida.
- `lembretes::volta(&Plano, hoje: Date) -> Option<VoltaNaRevisao { dia: Date, bloco: String }>`: para onde vai uma questão anotada agora. Fica fora de `ler`, que roda a cada minuto: sem Revisão à frente, a busca vai até a data limite.
- `LinhaDePendencia { id, lembrete: Lembrete, materia: Option<MateriaDaSemana>, vez: Date, estado: EstadoDaLinha, aberta_ha: u32 }`; `EstadoDaLinha { Aberta, Venceu, Feita, ErrouDeNovo, Encerrada }`. `materia` traz o nome também da apagada. Na questão aberta, `vez` é o dia da leitura. Com duas vezes feitas no mesmo dia, a linha mostra a mais nova.
- `DadosDoLembrete { texto, referencia, materia: Option<MateriaId>, tipo: TipoDeLembrete }`; nele, `desde` é o Prazo que a janela mostra.
- `Mostrado { id: LembreteId, lembrete: Lembrete, vez: Date }` (D15) e `salvar(&Plano, Option<Mostrado>, DadosDoLembrete, hoje: Date)`, `apagar(&Plano, LembreteId, hoje: Date)`, `marcar(&Plano, LembreteId, vez: Date, errou: bool, hoje: Date)`, `desmarcar(&Plano, LembreteId, vez: Date, hoje: Date)` e `salvar_categoria(&Plano, Option<CategoriaId>, Categoria)`, todos `-> Result<Vec<Operacao>, Erro>`. Salvar sem mudar nada é `LoteVazio`. `marcar` aceita a vez aberta de hoje ou a de ontem; `desmarcar`, a feita hoje ou ontem.
- `BlocoDoDia.revisao: bool` (D6) e `TarefaDeHoje.materia_id: MateriaId`.

- [x] Testes da vez, vistos falhar (2027-01-04 é segunda):
  - toda segunda desde 4 jan, sem marcar: em 5 jan a vez é 4 jan, `Venceu`; em 11 jan é 11 jan, uma linha só; ignorada por três semanas, uma linha só;
  - feita na quarta, 6 jan: `Feita` no dia 6, no mesmo cartão; em 7 jan, a vez é 11 jan;
  - feita adiantada na sexta, 8 jan, com a de 4 jan já feita: a próxima é 18 jan;
  - todo dia 31 desde 31 jan 2027: 28 fev, 31 mar, 30 abr; desde 29 fev 2028: 29 mar; todo dia desde 2027 lido em 2150 responde na hora;
  - `toda sexta` até 31 ago 2027: em 31 ago ainda é "venceu sex 27"; em 1º set está em `encerrados`;
  - série toda feita: riscada no dia da última e em `encerrados` no dia seguinte;
  - sem repetição, feita: some no dia seguinte e não vai a `encerrados`; com "não vale mais", sem fazer: `encerrados` no dia seguinte ao prazo;
  - `meia_noite`: lista lida em 10 jan, com a vez de 4 jan, marcada em 11 jan às 00:01 → grava a vez 4 com dia 11, e a de 11 aparece aberta (D4). Marcar em 12 jan a vez 4 dá `LembreteMudou`.
- [x] Testes de salvar:
  - editar só o texto do lembrete de todo dia 31, em fevereiro, com o Prazo 28 fev na janela → a série continua no 31;
  - "toda sexta" com o Prazo mudado para o sábado 16 jan → a série vira todo sábado, e as feitas antigas ficam;
  - corrigir uma letra com a linha riscada (toda segunda, feita na quarta 6, Prazo 4 jan na janela) → aceito, mesma série;
  - janela aberta em 30 mar às 23:59 com a vez de 28 fev (todo dia 31) e salva em 31 mar às 00:01 → aceito, a série continua no 31;
  - lembrete mudado por fora com a janela aberta → `LembreteMudou`, e nada é sobrescrito;
  - prazo de ontem num lembrete novo → `PrazoInvalido`; o mesmo prazo vencido, sem mexer nele → aceito; 1º jan 2151 → `PrazoInvalido`;
  - tirar "não vale mais" de um encerrado sem mudar o prazo → volta como `Venceu`; editar um encerrado com data nova → volta;
  - questão sem matéria → `LembreteSemMateria`; matéria apagada → recusada, menos se já era a dele; trocar o tipo → `LembreteMudou`.
- [x] Testes da questão (Revisão na sexta à Noite; anotada na quarta, 6 jan):
  - `volta` diz 15 jan, Noite; em 8 jan `no_hoje` não a traz; em 15 jan traz, e também em 22 jan se ninguém marcar;
  - "Errei de novo" em 15 jan: `respondidas` no dia, ausente na semana, de volta em 22 jan atrás das que esperavam; anotada e errada de novo no mesmo dia, e errada outra vez na semana seguinte, sem recusa;
  - a ordem de D5: A anotada em 6 jan e errada de novo em 15 jan, B anotada em 13 jan → em 22 jan, B e depois A; lista lida no domingo 17 e "Errei de novo" clicado na segunda 18 às 00:01 → volta em 29 jan, e não em 22;
  - 12 abertas: 5 em `abertas`, `mais` 7; marcar uma traz a sexta e `respondidas` fica com 1; as desta semana não entram em `mais`;
  - dois blocos de Revisão no dia: antes do primeiro e durante, no primeiro; entre eles e depois, no segundo;
  - folga, simulado, dia livre, reta final, antes do início e depois da data limite: `no_hoje` é `None`;
  - `volta` é `None` numa grade sem Revisão e na última semana antes da reta final; com a data limite em 2150 e nenhuma Revisão à frente, responde em menos de 100 ms.
- [x] `apagar`: um lembrete já feito e uma questão errada, apagados, somem dos cartões, de Encerrados, do sino, de `no_hoje` e das contagens, e `lembretes_feitos` fica como estava.
- [x] Testes do sino: a questão conta 1 de sexta a domingo e 0 de segunda a quinta; com a sexta 15 em folga, conta na quinta 14; sem Revisão na grade, conta todo dia; na mesma semana em que foi anotada, 0; fora do plano, 0; 2 lembretes e 12 questões dão `numero` 3, com `questoes` 12.
- [x] `nao_mexe_no_plano`, em sorteio: criar, editar, marcar, errar, desmarcar e apagar, com dias passando, nunca mudam `motor::encaixar`, `motor::hoje`, os dias dourados, o dia respondido nem `ontem::ficou_de_ontem`, e não são recusados com o "Ficou de ontem" por responder.
- [x] Implementar.
- [x] Pronto: os testes passam; 5.000 histórias sorteadas sem erro, divididas em processos.

### Tarefa 3: o Histórico

**Arquivos:** `historico.rs`, `app/src/telas/frases-do-historico.ts`, `app/src/componentes/HistoricoDeAlteracoes.tsx`; testar em `tests/historico.rs` e `frases-do-historico.test.ts`.

**Consome:** tarefa 1.

**Produz:** `Acao::{CriouLembrete { texto, questao }, EditouLembrete { texto }, ApagouLembrete { texto }, ConcluiuLembrete { texto, questao, errou }, DesmarcouLembrete { texto }, CriouCategoria { nome }, EditouCategoria { nome }}`; `Impedimento::{LembreteMudou, CategoriaMudou, CategoriaEmUso}`.

- [x] Testes, vistos falhar:
  - as frases: "Criou o lembrete Lista", "Anotou a questão Questão 12", "Editou Lista", "Apagou Lista", "Concluiu Lista", "Refez Questão 12", "Errou de novo Questão 12", "Desmarcou Lista", "Criou a categoria Anki", "Editou a categoria Anki", com o nome da época;
  - a linha de concluir se desfaz com o lembrete editado ou apagado depois, e é recusada se a vez já foi desmarcada;
  - as de criar, editar e apagar só se desfazem com o lembrete como a linha o deixou; criar também é recusada se já há vez feita. O motivo diz "Este lembrete mudou depois";
  - a de editar categoria, se ela mudou depois, e a de criar, se há lembrete com ela, mesmo apagado: "Esta categoria está em uso";
  - criar matéria usada só por um lembrete, mesmo apagado: `MateriaEmUso`;
  - desfazer a linha de criar deixa o lembrete apagado (D16); o próximo criado tem outro número;
  - **matéria que saiu:** cria a matéria X e um lembrete com ela, muda o lembrete para outra, desfaz a criação de X, com e sem criar uma matéria nova depois → desfazer a edição do lembrete é recusado (`materia_saiu`);
  - **lembrete que saiu:** conclui, importa um plano com os mesmos números → a linha antiga de concluir é recusada;
  - **o dia respondido:** desfazer uma linha antiga só de lembrete ou categoria não grava `DefinirDiaResolvido` nem prende tarefa, mesmo com o "Ficou de ontem" por responder;
  - a linha "Criou o plano" continua sem se desfazer; as do Plano 11 para trás não mudam;
  - o sorteio de `tests/historico.rs` ganha `Passo::Lembrete`, com as mesmas conferências dos outros passos.
- [x] Implementar, com o ícone de cada linha. Em `desfazer`, o lote só de lembretes sai antes das proteções da fila; em `Volta::por`, a recusa dele tem motivo próprio, e não "tarefa mudou".
- [x] Pronto: os testes passam, também `nao_mexe_no_plano` com o desfazer pelo Histórico no sorteio; 5.000 histórias sorteadas sem erro, divididas em processos.

### Tarefa 4: os comandos, o sino e o aviso

**Arquivos:** `app/src-tauri/src/lib.rs`, `hoje-do-banco.ts`, `pendencias-do-banco.ts`, `PendenciasContexto.tsx`, `Sino.tsx`, `Aviso.tsx`, `Casca.tsx`, `main.tsx`, quem passa `naoLidas` e todas as páginas `exemplo-*.tsx` com `mockIPC`, que hoje devolvem `null` para um comando novo; testar em `app/src-tauri/tests/comandos.rs`, `pendencias-do-banco.test.ts`, `Casca.test.tsx` e `app/tests/pendencias.spec.ts` (novo, sobre `exemplo-hoje.html`). Foco, Esc, teclado e clique duplo se testam só no navegador: os `.test.tsx` daqui não têm tela, e não entra dependência para isso.

**Consome:** tarefas 1 a 3.

**Produz:**
- Comandos `pendencias(agora)`, `volta_na_revisao(agora)`, `salvar_lembrete(mostrado, dados, agora)`, `apagar_lembrete(id, agora)`, `marcar_lembrete(id, vez, errou, agora)`, `desmarcar_lembrete(id, vez, agora)` e `salvar_categoria(id, categoria) -> CategoriaId`.
- `usarHoje().pendencias`, lida na mesma releitura do Hoje.
- `PendenciasContexto`: a leitura, `marcar(linha, errou)`, `desmarcar(linha)`, `apagar(linha)`, `abrirLembrete(inicial?)`, `abrirPagina()` e o painel aberto. Depois de cada gravação, relê o Hoje e a Configuração aberta, sem tirar o cartão "Semana reorganizada" do Calendário. Sem provedor, a moldura mostra o sino quieto. A propriedade `naoLidas` sai das telas; os exemplos usam o provedor.
- `Aviso` aceita `acao?: { rotulo, Icone, aoClicar }` no lugar do Desfazer.
- `fraseDoSino({ lembretes, questoes })`.

- [x] Testes, vistos falhar:
  - comandos: `pendencias` não grava; `lembrete_mudou` chega como código e não vai para o registro; o registro nunca tem o texto do lembrete;
  - frases: "1 lembrete para hoje", "3 questões para hoje", "2 lembretes e 1 questão para hoje"; o sino lê "Notificações: 1 lembrete e 3 questões para hoje" ou "Notificações: nada para hoje";
  - painel: vencidos e de hoje com o círculo; "3 questões para refazer" leva à página; o concluído fica riscado até o painel fechar; "Nada para hoje"; sem plano, sem botões; lista longa rola; Esc fecha e devolve o foco ao sino; ao concluir pelo teclado, o foco fica na linha; em 1280×720 cabe na janela;
  - o sino pulsa só com número, e não com redução de movimento;
  - aviso: aparece ao abrir e quando o dia vira, uma vez por dia; espera como em D12; com o dia virando no Calendário e o "Ficou de ontem" pendente, aparece no Calendário; **Ver** abre o painel; some em 8 segundos; no assistente não aparece;
  - D17 nos dois sentidos: com o aviso da troca de dias na tela, marcar pelo sino o fecha; com o aviso de um lembrete, trocar dias, marcar uma tarefa ou salvar na Configuração o fecha;
  - marcar pelo sino com a Configuração aberta mostra a linha nova no Histórico na hora; com o Calendário aberto, o cartão "Semana reorganizada" continua;
  - regra 7: o sino manda a vez da linha, e não a data do relógio.
- [x] Implementar.
- [x] Pronto: os testes passam, e os testes visuais das telas não pioram.

### Tarefa 5: as janelas

**Arquivos:** `modais/NovoLembrete.tsx`, `modais/Categorias.tsx`, `pendencias-do-banco.ts`, `exemplo-modais.tsx`; testar em `pendencias-do-banco.test.ts` (frases e opções) e `app/tests/pendencias.spec.ts`. Desenhos: "Pendências — novo lembrete.png" e "— nova categoria.png".

**Consome:** tarefa 4; `CampoData`, `Chave`, `propsDaJanela`, `umaVez`.

- [x] Testes, vistos falhar:
  - os textos e a ordem dos campos da spec; abre em Lembrete pela página e pelo sino, em Refazer questão pelo Hoje, com a matéria preenchida; matéria já apagada abre vazia;
  - Repetir oferece "Toda sexta" e "Todo dia 8 do mês" pela data do Prazo, e muda junto com ela; com repetição, "Repetir até"; sem, a chave "Depois do prazo, não vale mais";
  - "Volta na Revisão: sex 15 jan, Noite." e a frase de D7;
  - Salvar apagado enquanto falta campo, com data inválida e enquanto grava; clique duplo grava uma vez; Enter no texto salva;
  - contador nos campos com limite; colar com quebra de linha vira espaço;
  - editar mostra o tipo sem deixar trocar e o Prazo da vez atual; se o lembrete mudou com a janela aberta: "Este lembrete mudou. Confira de novo." (D15); os valores iniciais de D20;
  - salvar avisa "Lembrete salvo" ou "Questão anotada", com Desfazer; com a janela aberta, o atalho de Desfazer não age;
  - Categorias: a lista, o lápis, Nova categoria com os oito ícones, contador de 24, nome repetido e "Questão" recusados com o motivo;
  - em 1280×720, os botões aparecem sem rolar a página; tudo pelo teclado.
- [x] Implementar.
- [x] Pronto: os testes passam; a imagem das duas janelas confere com o desenho, fora o que a spec mudou.

### Tarefa 6: a página

**Arquivos:** `telas/Pendencias.tsx`, `componentes/LinhaDePendencia.tsx`, `Casca.tsx`, `escolher-tela.ts`, `navegacao.ts`, `main.tsx`, `exemplo.tsx`, `dicas/textos.ts`; testar em `Pendencias.test.tsx`, `escolher-tela.test.ts`, `navegacao.test.ts`, `textos.test.ts`, `Casca.test.tsx` e `app/tests/{pendencias,clicavel}.spec.ts`. Desenhos: "Pendências.png" e "— vazio.png".

**Consome:** tarefas 4 e 5.

- [x] Testes, vistos falhar:
  - o menu lateral abre a página, com o foco no título, também sem plano; o Desfazer do menu e o do teclado agem nela;
  - dois testes de hoje dizem que Pendências não faz nada (`Casca.test.tsx` e `clicavel.spec.ts`): passam a dizer que abre a página, e o segundo visita também a página, o painel e as janelas;
  - pílulas "Semana 2 de 34", "9 pendências" (singular "1 pendência") e "2 para hoje"; fora do plano, sem a da semana;
  - os quatro cartões, na ordem, sem os vazios; Encerrados fechado, com a contagem;
  - os três exemplos de detalhes da spec, palavra por palavra; "aberta hoje", "aberta há 1 dia"; vencida com o triângulo; ano quando for outro;
  - filtros: Todas, Questão e as categorias com algo aberto ou feito hoje; a escolhida não some; muitas passam para a linha de baixo;
  - concluir, desmarcar, Errei de novo, Editar e Apagar (com o aviso e Desfazer); o foco de D22; a vez mandada é a da linha;
  - vazio e sem plano, com o botão de cada um; o "?" da página, com o texto da spec, e a palavra Revisão (itens até 120 letras, palavra até 160).
- [x] Implementar.
- [x] Pronto: os testes passam; a página confere com o desenho, fora o que a spec mudou; funciona em 1280×720 e só com o teclado.

### Tarefa 7: o Hoje

**Arquivos:** `Tarefa.tsx`, `Bloco.tsx`, `QuestoesDoBloco.tsx`, `hoje-do-banco.ts`, `HojeDoBanco.tsx`, `tipos.ts`, `exemplo-hoje.tsx`, `dicas/textos.ts`; testar em `Tarefa.test.tsx`, `Bloco.test.tsx`, `hoje-do-banco.test.ts`, `textos.test.ts` e `app/tests/hoje.spec.ts`.

**Consome:** tarefas 4 a 6; `Pendencias.no_hoje`, `BlocoDoDia.revisao`, `TarefaDeHoje.materia_id`.

- [x] Testes, vistos falhar:
  - o botão "Anotar questão errada em <assunto>" em cada tarefa, também na concluída, ao lado da caixa e nunca dentro dela; a atividade fixa não tem; clicar nele não marca a tarefa;
  - as etiquetas "Noite · Revisão" e "Noite · Revisão · agora";
  - 5 linhas, "mais 7 em Pendências" que leva à página, "3 respondidas hoje" fechada, que abre e deixa desmarcar;
  - clicar no texto da questão não marca; só o círculo e Errei de novo agem, com a vez da linha; o foco vai para a próxima questão, ou para "respondidas hoje" se era a última; o bloco inteiro funciona só com o teclado;
  - texto de 120 letras e matéria de 24, na tarefa atual, em 1280×720: o botão cabe, o nome do assunto continua legível, e o texto cortado aparece inteiro ao parar o mouse;
  - o "?" do Hoje troca o "Dia dourado" pelo item da questão, e o do Calendário ganha o "Dia dourado", os dois com até cinco itens.
- [x] Implementar. O exemplo do Hoje mostra o botão; se a comparação com `Hoje.png` passar de 2%, parar e mostrar ao dono, sem trocar a imagem de referência. Passou: três telas do Hoje ficaram entre 2,0% e 2,5% por causa do botão novo. Em 2027-01-01 o dono decidiu pôr o botão no desenho e manter o limite de 2%; com as três imagens novas, elas ficam entre 1,4% e 1,9%.
- [x] Pronto: os testes passam; nenhum teste antigo do Hoje muda o que esperava, fora o "?".

### Tarefa 8: revisão final

- [x] Revisão do plano inteiro por um revisor novo e pelo Antigravity (`revisar 9`), com o foco da revisão; cada achado conferido no código antes de corrigir. O Antigravity não concluiu: passou dos 8 minutos três vezes, também em pedidos menores. A revisão ficou com um revisor do Claude.
- [x] Todos os testes de tela e `scripts/portoes.sh` em 0.
- [x] No app compilado, com dados de teste e nunca os do dono: anotar pelo Hoje, passar a semana, refazer, errar de novo; lembrete que se repete, vence e encerra; sino, aviso ao abrir e Desfazer; fechar e abrir. Um banco da versão 8 migra com o mesmo Hoje.
- [x] Cada critério de "Como saber que está pronto", da spec, com o lugar onde foi conferido.
- [x] Obsidian em dia: `INDEX.md` (situação), arquitetura, mapa das telas, próximas fatias, uma nota em `docs/decisoes/` com o que mudou durante a construção. Apagar as cópias de trabalho.
- [x] Separar para o commit e dizer ao dono o que não foi conferido no Windows.

## Onde cada critério foi conferido

Os critérios são os de "Como saber que está pronto", da [spec](../specs/2026-12-27-pendencias-design.md). "App" é o app compilado, no Linux, com dados de teste.

| Critério | Onde |
|---|---|
| A questão volta da semana seguinte em diante | `lembretes.rs`: `questao_volta_da_semana_seguinte_em_diante`; App |
| "Errei de novo" volta na outra semana, atrás das que esperavam | `lembretes.rs`: `errei_de_novo_volta_na_semana_seguinte`; App |
| A sexta vira folga e o sino conta na quinta | `lembretes.rs`: `o_sino_e_as_questoes` |
| 5 questões, "mais 7" e as respondidas | `lembretes.rs`: `cinco_por_vez`; `hoje.spec.ts`; App |
| O botão de anotar cabe na tarefa atual em 1280×720 | `hoje.spec.ts` |
| A lista ignorada por três semanas ocupa uma linha | `lembretes.rs`: `toda_segunda_sem_marcar_e_uma_linha_so` |
| A isolada até 31 de agosto vai para Encerrados | `lembretes.rs`: `toda_sexta_ate_31_de_agosto`; App, com outra data |
| Os lembretes não mudam a previsão, os dourados nem o "Ficou de ontem" | `lembretes.rs`: `nao_mexe_no_plano`, `ficou_de_ontem_nao_atrapalha_nem_muda` |
| Tudo se desfaz, também depois de reabrir | `oplog.rs`: `inversa`; `historico.rs`: `lembrete_desfeito_pela_linha_depois_de_reabrir`; App |
| O banco da versão 8 abre com o mesmo Hoje | `tabelas.rs`: `banco_da_versao_8`; App |
| Só com o teclado e em 1280×720 | `pendencias.spec.ts` e `hoje.spec.ts`, no Chromium; App em 1280×720, com o mouse. Leitor de tela não conferido |

Related: [Spec](../specs/2026-12-27-pendencias-design.md) · [Pendências e notificações](../sistema/pendencias-notificacoes.md) · [Revisão](../sistema/revisao.md) · [Planos](INDEX.md) · [Próximas fatias](../proximas-fatias.md)
