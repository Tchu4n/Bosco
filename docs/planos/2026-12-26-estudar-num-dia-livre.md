---
title: "Plano 8: estudar num dia livre"
date: 2026-12-26
tags: [plano, calendario, semana, motor]
status: construído e testado no Linux em 2026-12-26; testado no Windows em 2026-12-27
---

# Plano 8: estudar num dia livre

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [ ]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** no Calendário, a pessoa abre um dia livre, escolhe o que estudar em cada bloco e vê, antes de gravar, quanto o plano adianta.

**Arquitetura:** um módulo novo no núcleo, `dia_livre.rs`, diz o que cabe no dia, monta o lote de tarefas presas e mede o efeito com a função que a fila já usa. O banco não muda. A tela ganha um item no menu do dia e uma janela, que só desenham o que o núcleo devolve.

**Tecnologias:** as de hoje. Nenhuma dependência nova.

**Spec:** [Estudar num dia livre](../specs/2026-12-26-estudar-num-dia-livre-design.md), aprovada em 2026-12-26.

## O que já foi provado

Numa cópia do núcleo, em 2026-12-26: 5.000 histórias sorteadas, com "Estudar neste dia" misturado com trocas, fila, grade, feitas, dias passando e o Desfazer pelo Histórico. Depois da leitura do plano por um revisor novo, a prova foi corrigida e passou por mais 3.500, com cerca de 3.900 usos e conferências mais duras. **0 erro**, com a previsão corrigida (D1). Em cada uso, o sorteio conferiu:

- nenhuma matéria termina mais tarde. Se a pessoa tirou uma tarefa do dia, a comparação é com o plano em que ela já voltou para a fila, e a data pode ser no máximo a do próprio dia;
- nenhuma outra tarefa vai para depois. Ficam fora desta conferência os dias de semanas com dois dias trocados, a exceção que a spec já prevê;
- o dia fica como a janela mostrou, e o efeito mostrado é o gravado;
- a tarefa tirada do bloco continua na lista, e devolvê-la não muda nada;
- uma escolha qualquer, mesmo não oferecida, nunca derruba a leitura, e o que sobra dela é o que a gravação aceita.

O caso do dono (hoje é o dia livre, 15:00) foi conferido à parte: a Manhã aparece acabada, as duas escolhas entram no Hoje, e Matemática e Física terminam antes. Os casos à mão da tarefa 2 também passaram. O código está em `.superpowers/sdd/2026-12-26-estudar-num-dia-livre/prova/` (fora do GitHub): é ponto de partida, não código pronto.

**Ainda não provado:** a tela e os comandos.

## Decisões

- **D1. A previsão passa a contar a tarefa marcada para depois do fim da fila.** Achado da prova: `motor::encaixar` troca a data da última tarefa marcada pela do último assunto da fila, mesmo que ela seja anterior. Se os dois últimos assuntos de Química vão para um domingo, o app diria que Química termina na terça anterior. Vale o dia mais tarde dos dois. **Só muda alguma coisa quando há uma tarefa marcada para depois do último assunto da matéria.** Nesse caso, a data certa aparece também em telas que já existem:
  - **janela "Ficou de ontem":** mandar a tarefa para o próximo tempo livre, depois do fim da matéria, hoje diz que nada muda; passa a dizer "termina 2 dias depois";
  - **Configuração → Grade semanal:** "No ritmo atual, termina em…" e a data de cada matéria. Uma tarefa que o "Ficou de ontem" pôs na reta final passa a deixar a matéria em vermelho;
  - **efeitos** na fila, na grade, nos blocos, nas datas e em "Aplicar a troca", no Calendário.
- **D2. O lote se distingue pela ordem.** `DefinirDiaResolvido` vem **logo antes** das operações do dia; nas outras mudanças da pessoa, as antigas inclusive, ela vem no fim. A linha desfeita pelo Histórico também a põe antes das presas, mas é reconhecida antes, por `DesfezLote`. Sem dia a responder, o lote leva o valor que já estava gravado. O Histórico lê essa ordem e diz "Planejou sábado 26". Sem mudança no banco.
- **D3. Bloco com mais de uma tarefa aparece travado,** com as duas. Só acontece quando o "Ficou de ontem" pôs mais de uma ali, e a janela tem um assunto por bloco.
- **D4. Sem busca, a lista mostra os 10 primeiros assuntos de cada matéria.** O plano de teste tem 200 por matéria, e a segunda matéria ficaria 200 linhas abaixo. A busca pelo nome procura em todos, e a janela avisa: "A lista mostra os 10 próximos de cada matéria. Para os outros, busque pelo nome."
- **D5. Escolha que deixou de valer com a janela aberta cai sozinha;** as outras ficam. Quem diz quais caíram é o núcleo, na leitura. A frase depende do motivo: se o bloco acabou, "A manhã já acabou."; se foi o assunto, "O plano mudou. Confira de novo.". Quando foi a própria pessoa que devolveu uma tarefa ao dia, e por isso outra escolha voltou a cair antes dele: "Leis de Newton saiu: agora está planejado para antes deste dia.". Se o dia não pode mais receber nada, a janela diz "Este dia não pode mais receber tarefas." (ou "Os blocos de hoje já acabaram.") e só resta fechar.
- **D6. Com o "Ficou de ontem" sem resposta,** a janela abre. Só a escolha que mexeria nele mostra "Primeiro responda o que ficou de ontem.", com o botão **Ir para o Hoje**, como nas outras janelas, e apaga o Aplicar. As escolhas continuam na tela, e trocar a que mexeria tira o aviso.
- **D7. O dourado não muda.** Hoje livre, dourado, que ganha uma tarefa por aqui continua dourado (decisão do dono de 2026-12-23), e tirar a última tarefa aberta não doura: ele só é gravado ao marcar uma tarefa.
- **D8. "Dia livre" também nos textos.** Tirar a folga de um dia livre diz "voltou a ser dia livre", no aviso e no Histórico. Para isso, `Acao::MudouDia` ganha `livre: bool`, lido do plano de agora.
- **D9. Quem faz** está na tabela. A revisão tenta primeiro o Antigravity, pela ponte; sem login ou sem cota, um revisor do Claude Code.
- **D10. Na lista, só a tarefa tirada volta para a fila;** as que ficam no dia continuam contando. A spec monta a lista como se todas tivessem voltado, mas isso ofereceria assuntos que hoje estão antes do dia, e a regra 2 dela proíbe adiá-los. A que saiu do dia continua sempre na lista, como a spec pede.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 documentos | Sonnet | Sonnet |
| 1 previsão · 2 núcleo e Histórico | Opus | Opus |
| 3 comandos e coluna · 4 menu e janela | Sonnet | Opus |
| 5 revisão final | — | Opus |

Ordem: 0 e 1 juntas; depois 2, 3, 4 e 5, uma por vez.

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; escrita só por operação com inversa, em transação `IMMEDIATE`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- As 10 regras de "Regras que não podem quebrar" da spec.
- `Agendada.bloco` e `Escolha.bloco` são **posição no dia**, nunca a linha da grade.
- O efeito mostrado e o lote gravado saem da mesma função. O que não muda nada devolve `Erro::LoteVazio`.
- Quem muda um tipo que vai para a tela regenera `app/src/bindings.ts` e conserta o que deixou de compilar em `app/`, na mesma tarefa.
- Textos em português do Brasil, com as palavras da spec.
- Pare e pergunte ao dono se a tarefa pedir mudança no banco, dependência nova ou mudar um ADR.

## Foco da revisão

1. **O bloco acaba, ou começa, com a janela aberta** → só aquela escolha cai, e nada é gravado sem a pessoa ver (tarefas 2 e 4).
2. **Assunto de várias partes** com uma antes e outra depois do dia, ou uma já feita → só entram as de depois, na ordem (tarefa 2).
3. **Parte já marcada para outro dia:** antes do dia, não é oferecida; depois, sai de lá no mesmo passo (tarefa 2).
4. **"Ficou de ontem" sem resposta** → recusa sem perder as outras escolhas (tarefas 2 e 4).
5. **Tarefa que já estava no dia,** tirada, mudada de bloco e devolvida → continua na lista, e devolver é não mudar nada (tarefas 2 e 4).
6. **Dia que ficou livre por uma troca de dias,** ou que tem folga ou simulado por cima → o primeiro abre, os outros não (tarefas 2 e 3).

## Mapa dos arquivos

| Arquivo | Responsabilidade |
|---|---|
| `crates/bosco-nucleo/src/motor.rs` | a previsão com a tarefa marcada (D1) |
| `crates/bosco-nucleo/src/dia_livre.rs` (novo) | o que cabe no dia, o lote e o efeito |
| `crates/bosco-nucleo/src/{banco,historico,semana}.rs` | o erro novo; as ações do Histórico; se o dia abre |
| `app/src-tauri/src/lib.rs` | dois comandos |
| `app/src/componentes/{MenuDoDia,DiaDaSemana}.tsx` | o item do menu; a coluna sem "Livre" |
| `app/src/telas/semana-do-banco.ts`, `Semana.tsx` | a janela aberta, o aviso e o foco |
| `app/src/telas/modais/EstudarNoDia.tsx`, `estudar-no-dia.ts` (novos) | a janela; as opções e as frases |

---

### Tarefa 0: a fonte da verdade

- [x] `docs/sistema/motor.md`, "Quando termina": D1. `dia-e-tarefas.md`: uma seção "Estudar num dia livre" com as 10 regras, D3, D5 e D7, e o efeito do "próximo tempo livre" com D1. `edicao-em-niveis.md`: o menu do dia livre. `operacoes-desfazer-ia.md`: a linha "Planejou sábado 26", D2 e D8.
- [x] `docs/sistema/INDEX.md` (situação "em construção"), `docs/design/mapa-telas.md` (o item e a janela, sem imagem no desenho) e `docs/arquitetura.md` (`dia_livre.rs`).
- [x] Pronto: portões em 0; nenhuma frase de `docs/sistema/` contradiz a spec ou este plano.

### Tarefa 1: a previsão com a tarefa marcada

**Arquivos:** `motor.rs`; testar em `tests/{motor_regras,ontem,rotina}.rs`.

- [x] Testes. O primeiro e o caso `TempoLivre` do terceiro, vistos falhar; o segundo e o caso `Dia` já passam e servem de controle:
  - `presa_depois_do_fim_da_fila` (`semana.json`, Química com os 4 primeiros assuntos, hoje 2027-01-04): com 3003 e 3004 presos no domingo 2027-01-17, `previsao` de Química é 2027-01-17, e não 2027-01-12;
  - `presa_antes_do_fim_da_fila`: com só o 3001 preso em 2027-01-05, continua 2027-01-26;
  - `efeitos`, em `ontem.rs`: com `Destino::TempoLivre`, `dias` é 2 e `termina` é `Some(SAB)`; com `Destino::Dia { dia: QUI, bloco: 0 }` continua 0 e `Some(QUI)`.
  - `grade_mostra_a_presa`, em `rotina.rs`: com 3003 e 3004 presos em 2027-01-17, `rotina::ler` diz que Química termina em 2027-01-17, e com uma presa na reta final, `passa` é verdadeiro.
- [x] Implementar no fim de `encaixar`: para cada matéria, o maior entre a data que já está em `previsao` e a de `fim_da_fila`.
- [x] Pronto: só o teste `efeitos` muda o que esperava; qualquer outro que mudar é motivo para parar e perguntar.

### Tarefa 2: o núcleo e o Histórico

**Arquivos:** `dia_livre.rs` (novo), `lib.rs`, `banco.rs`, `historico.rs`; `app/src/telas/frases-do-historico.ts` e `app/src/componentes/HistoricoDeAlteracoes.tsx`; testar em `tests/dia_livre.rs` (novo) e `tests/historico.rs`.

**Consome:** a previsão da tarefa 1; `fila::{efeitos, proteger, abertos, quando_terminam}`, `ontem::dias_sem_aberta`.

**Produz:**
- `Escolha { bloco: u8, assunto: Option<AssuntoId> }`: `None` esvazia o bloco; o bloco que não vem fica como está.
- `dia_livre::ler(&Plano, Date, &[Escolha], DateTime) -> Result<DiaLivre, Erro>` e `dia_livre::mudar(&Plano, Date, &[Escolha], DateTime) -> Result<(Vec<Operacao>, Vec<EfeitoNaFila>), Erro>`.
- `DiaLivre { dia, evento: EventoRelevante, blocos: Vec<BlocoDoDiaLivre>, materias: Vec<MateriaParaODia>, efeitos: Vec<EfeitoNaFila>, muda: bool, cairam: Vec<u8>, ontem_sem_resposta: bool }`. `ler` é tolerante: a escolha que não vale entra em `cairam` e sai da conta, e a que mexeria em ontem liga `ontem_sem_resposta`; `mudar` recusa as duas com erro. Os outros tipos: `BlocoDoDiaLivre { bloco: Bloco, estado: EstadoDoBloco, tarefas: Vec<ParteDoAssunto> }`; `EstadoDoBloco { Aberto, JaAcabou, Travado }`; `MateriaParaODia { materia, nome, termina: Option<Date>, atrasada: bool, assuntos: Vec<ParteDoAssunto> }`; `ParteDoAssunto { assunto, nome, materia, parte: u8, partes: u8, quando: Option<Date> }`.
- `pub(crate) fn conferir(&Plano, Date, hoje: Date) -> Result<(), Erro>`: de hoje até a data limite, em fase de Conteúdo, sem folga nem simulado, fora dos dias de estudo depois das trocas.
- `Erro::EscolhaNaoVale(u8)`, com o tipo `escolha_nao_vale`, entre as recusas; `Acao::PlanejouDia { dia: Date }`; `Acao::MudouDia` com `livre: bool` (D8).

- [x] Testes, vistos falhar (`semana.json`; o domingo é 2027-01-10; Manhã 06:00–10:50, Tarde 14:00–16:30, Noite 19:00–21:00):
  - `hoje_a_tarde`, às 15:00 com o sábado respondido: Manhã `JaAcabou`; Tarde e Noite `Aberto`; Matemática na Tarde e Física na Noite dão Matemática de 2027-11-19 para 2027-11-18 e Física de 2028-11-20 para 2028-11-18; a Tarde guarda 150 minutos; no `motor::hoje`, uma é `Atual` e a outra, `Pendente`;
  - `reabrir`: a Tarde, já começada, fica `Travado`; esvaziar a Noite devolve Física a 2028-11-20; esvaziar a Tarde dá `EscolhaNaoVale(1)`; sem escolha, `LoteVazio`;
  - `bloco_acabado_recusa`: escolher a Manhã dá `BlocoJaAcabou(0)`;
  - `so_dia_livre_abre`: segunda-feira, domingo com folga, domingo na reta final e domingo depois da data limite dão `DiaNaoTrocavel`; domingo passado, `DiaPassado`; a quinta que trocou com o domingo abre, e o domingo daquela semana, não;
  - `parte_dois_de_dois` (hoje 2027-01-11, 2003 com 2 blocos, dia 2027-01-17): a parte 1 está no sábado 16, e o domingo oferece a parte 2; com 2 blocos também em 2004, escolhido em dois blocos, ocupa as partes 1 e 2 e sai da lista;
  - `tira_e_devolve` (hoje 2027-01-11, Física 2001 presa na Manhã de 2027-01-17): esvaziar a Manhã a deixa na lista, mesmo com data de 11 de janeiro; escolhê-la na Noite a muda de bloco; devolvê-la à Manhã dá `muda: false`;
  - `devolver_derruba_so_a_outra`: com a Manhã vazia, 2004 passa a ser oferecida; escolhida na Noite, e com 2001 de volta à Manhã, `cairam` é `[2]` e a Manhã fica;
  - `o_nucleo_recusa_e_a_leitura_tolera`: o bloco que acabou, o assunto que sumiu e o segundo bloco de um assunto de uma parte só caem em `ler`; em `mudar`, dão `BlocoJaAcabou` ou `EscolhaNaoVale`;
  - `marcada_em_outro_dia`: parte presa antes do dia não é oferecida; presa num domingo seguinte, sai de lá no mesmo lote;
  - `quem_nao_termina_vem_primeiro`: Química, que termina a tempo, é a última; as outras vêm antes, na ordem das matérias;
  - `materia_apagada_nao_aparece`;
  - `ontem_sem_resposta`: com o sábado aberto em Matemática e Física, escolher uma das duas dá `OntemSemResposta` em `mudar` e `ontem_sem_resposta` em `ler`, com as escolhas mantidas; Química é aceita;
  - `duracao_da_nao_mexida`: a presa de 290 minutos que já estava na Tarde conserva os 290 quando só a Noite muda;
  - `bloco_com_duas_tarefas` (D3): `Travado`, com as duas em `tarefas`;
  - `desfazer_devolve_identico`: gravar e desfazer no banco dá o mesmo plano; pelo Histórico também;
  - em `historico.rs`, `planejou_o_dia`: o lote é `PlanejouDia` com e sem dia a responder, o do "Ficou de ontem" continua `RespondeuOntem`, e desfazer pelo Histórico uma linha que prende tarefas continua `Desfez`;
  - `dourado_fica` (D7);
  - o sorteio: `Passo::Estudar` em `tests/historico.rs`, com as cinco conferências de "O que já foi provado".
- [x] Implementar a partir da prova, em funções menores: ela não passou pelo clippy do projeto.
- [x] Tela: "Planejou sábado 26" e "Domingo 10 voltou a ser dia livre" em `fraseDaAcao`, com o ano quando for outro, e um ícone; teste em `frases-do-historico.test.ts`.
- [x] Pronto: os testes passam; 5.000 histórias sorteadas sem erro, divididas em processos.

### Tarefa 3: os comandos e a coluna

**Arquivos:** `semana.rs`, `app/src-tauri/src/lib.rs`, `DiaDaSemana.tsx`, `modais/aplicar-a-troca.ts`, `semana-exemplo.ts`; testar em `tests/semana.rs`, `app/src-tauri/tests/comandos.rs`, `Semana.test.tsx`, `aplicar-a-troca.test.ts`.

**Consome:** tarefa 2.

**Produz:**
- `DiaDaSemana.estudar: Estudar`, com `Estudar { Nao, Sim, JaAcabou }`; `JaAcabou` é hoje com todos os blocos terminados.
- Comandos `dia_livre(dia, escolhas, agora) -> DiaLivre`, que não grava, e `planejar_dia(dia, escolhas, agora) -> Vec<EfeitoNaFila>`, no padrão de `efeito_na_fila` e `mudar_fila`: a recusa ao ler não vai para o registro.

- [x] Testes, vistos falhar:
  - núcleo: `Sim` no domingo livre às 20:59, `JaAcabou` às 21:00, `Nao` na segunda, no domingo com folga e no domingo passado;
  - comandos: `dia_livre` não grava, e `planejar_dia` devolve o efeito que ele mostrou; `escolha_nao_vale` chega como código;
  - aviso da Semana: tirar a folga ou o simulado de um dia livre diz "voltou a ser dia livre" (`cartaoDoTipo`); num dia de estudo, continua "dia normal";
  - coluna: o dia livre com tarefa mostra os cartões e não mostra "Livre"; vazio, mostra.
- [x] Implementar.
- [x] Pronto: os testes passam, e os testes visuais da Semana não pioram.

### Tarefa 4: o menu e a janela

**Arquivos:** `modais/EstudarNoDia.tsx`, `modais/estudar-no-dia.ts` (novos), `MenuDoDia.tsx`, `DiaDaSemana.tsx`, `semana-do-banco.ts`, `Semana.tsx`, `exemplo.tsx`; testar em `MenuDoDia.test.tsx`, `estudar-no-dia.test.ts`, `EstudarNoDia.test.tsx`, `semana-do-banco.test.ts` e `app/tests/semana.spec.ts`.

**Consome:** `DiaDaSemana.estudar`, `commands.diaLivre`, `commands.planejarDia`, `frasesDaFila`, `propsDaJanela`, `umaVez`, `Recusa` (de `NaFila.tsx`, com "Ir para o Hoje").

**Produz:**
- `AcoesDaSemana.aoEstudar: (dia: string) => void`.
- Na loja: `EstadoDaSemana.estudando?: string`, com `abrirEstudar(dia)` e `fecharEstudar()`. Como na troca, o Desfazer não age com a janela aberta. O foco volta ao nome do dia, que ganha `data-celula="<dia>:tipo"`; o menu não puxa o foco de volta ao abrir a janela, como a alça já faz com `returnFocus`.
- `opcoesDoBloco(lido: DiaLivre, bloco: number, busca: string)`: grupos por matéria, com D4; o assunto que está no próprio bloco entra uma vez só, com o rótulo da parte dele: o `Select` não aceita valor repetido.
- `toastDoDia(dia: string, quantas: number): string`.

- [x] Testes, vistos falhar:
  - menu: no dia livre lê-se "Dia livre", Simulado, Folga e "Estudar neste dia…"; com `JaAcabou`, o item fica apagado, com "Os blocos de hoje já acabaram." visível; no dia de estudo, o menu é o de antes;
  - título "Estudar no sábado, 26 de dezembro" e "Estudar na segunda-feira, 28 de dezembro";
  - grupo atrasado "Física · termina 18 nov, depois da reta final", em vermelho, e "Física · não termina: faltam blocos na grade" sem data; o que termina a tempo só leva o nome;
  - opção com a data e "parte 2 de 2" só quando há mais de uma parte; 10 por matéria sem busca, todas com ela, e o aviso de D4 só quando algo ficou de fora;
  - `toastDoDia`: "3 tarefas no sábado 26", "1 tarefa no sábado 26", "Nenhuma tarefa no sábado 26", "2 tarefas na segunda 28";
  - o efeito só aparece quando algo mudou, com "Nenhuma matéria muda de data" se a mudança não move nenhuma data;
  - cada escolha relê com todas as escolhas; uma resposta atrasada não troca a mais nova;
  - Aplicar apagado sem mudança, com recusa e enquanto grava; o clique duplo grava uma vez;
  - sem nada a oferecer: "Todos os assuntos já estão planejados para antes deste dia.";
  - D5: cada motivo com a frase dele, e as outras escolhas continuam; D6: o botão leva ao Hoje, e as escolhas continuam na tela;
  - tirar uma tarefa do bloco e devolvê-la: ela está na lista, e o Aplicar volta a ficar apagado;
  - ao aplicar, a janela fecha e `reorganizada` recebe as frases do efeito e o toast;
  - no navegador: abrir pelo menu, escolher pelo teclado, aplicar, ver o foco no nome do dia.
- [x] Implementar. A lista é o `Select` do Mantine com grupos; se ele não deixar pintar só um grupo, o `Combobox`, também do Mantine. A cor nunca é o único sinal: a frase do atraso está sempre escrita.
- [x] Pronto: os testes passam; captura da janela no relatório, com 0, 1 e 3 escolhas e com nome de assunto comprido.

### Tarefa 5: revisão final

- [x] Revisão do conjunto por um revisor novo, com o Foco da revisão.
- [x] App compilado, com dados separados: o caso do dono (hoje livre, à tarde), um domingo futuro, reabrir e trocar, Desfazer pelo aviso, pelo Ctrl+Z e pelo Histórico, e o "Ficou de ontem" no dia seguinte. O banco volta idêntico ao desfazer.
- [x] `docs/` em dia: situação das regras, próximas fatias, este plano; apagar as cópias dos agentes.
- [x] Pronto: `scripts/portoes.sh` em 0. O teste no Windows fica com os outros, depois do Natal.

## Decidido na construção

- **Partes fora de ordem ficam onde estão** se a pessoa não mexe nos blocos do assunto (regra 5 de [Dia e tarefas](../sistema/dia-e-tarefas.md#estudar-num-dia-livre)).
- **A busca olha só a matéria e o nome.** Com o "parte 2 de 2" junto, digitar "arte" trazia quase tudo.
- **Frases que a spec não previa:** "Nenhum bloco deste dia pode mudar agora." e "Não deu para ler o dia. Tente de novo.", com o botão **Tentar de novo**.
- **A célula do dia livre sai `Livre` do núcleo,** e não da tela.
- **Sem recusa por mudança de fora no último meio segundo:** o que ainda vale é gravado, e o cartão mostra o efeito real.
- **Achados só no app compilado:** clicar num campo preenchido e digitar enfiava a busca no meio do nome; e a data não se lia na opção realçada. O primeiro conserto do clique passava no Chromium e falhava no app: o WebKitGTK põe o cursor depois do evento de clique, e por isso a seleção espera a vez dela.
- **Aprovado pelo dono em 2026-12-26:** a tarefa marcada num dia livre vale só para aquele dia, e continua lá se a pessoa depois ligar aquele dia da semana na Configuração ([Estudar num dia livre](../sistema/dia-e-tarefas.md#estudar-num-dia-livre)).
- A recusa do "Ficou de ontem" não apareceu no teste do app, porque nele a escolha não mexia nas tarefas de ontem. Ela é provada pelos testes do núcleo e do navegador.

Related: [Spec](../specs/2026-12-26-estudar-num-dia-livre-design.md) · [Planos](INDEX.md) · [Motor](../sistema/motor.md) · [Dia e tarefas](../sistema/dia-e-tarefas.md)
