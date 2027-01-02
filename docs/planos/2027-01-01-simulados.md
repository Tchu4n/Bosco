---
title: "Plano 14: Simulados, parte 1"
date: 2027-01-01
tags: [plano, simulados, hoje]
status: aprovado pelo dono em 2027-01-01, em construção
---

# Plano 14: Simulados, parte 1

> **Para quem executa:** use superpowers:subagent-driven-development, uma tarefa por agente e um revisor novo por tarefa. As caixas (`- [ ]`) marcam o andamento. **Ninguém faz commit, push nem branch:** são do dono. A revisão usa o diff da árvore.

**Meta:** registrar uma prova, ou uma área dela, em menos de um minuto, e ver numa tabela e num gráfico se cada área está melhorando.

**Arquitetura:** o plano no núcleo ganha as categorias de simulado e os registros, gravados por operações com inversa. As linhas da tabela, a "2ª vez", o resultado das listas e a evolução não são gravados: um módulo novo, `simulados.rs`, os calcula. O app lê isso junto com o Hoje e as Pendências, e a página só desenha. O motor não lê nada disso.

**Tecnologias:** as de hoje. Nenhuma dependência nova: o gráfico é SVG.

**Spec:** [Simulados](../specs/2027-01-01-simulados-design.md), aprovada em 2027-01-01, inclusive o banco na versão 11.

## Decisões

- **D1. Um registro é uma vez que a pessoa sentou.** Guarda categoria, prova, data, tempo e um acerto por área feita, com o total de questões daquela vez. A área 0 é a prova inteira, na categoria sem áreas.
- **D2. A área tem número próprio na categoria,** e o registro aponta para ele: mudar o nome ou a ordem não mexe no que já foi anotado. A área nova recebe o maior número mais um.
- **D3. "Já tem resultado" conta também o registro apagado.** Senão, trazê-lo de volta apontaria para uma área que saiu.
- **D4. Apagar é marcar,** na categoria e no registro, como no lembrete. Apagar a categoria não mexe nos registros dela: eles só somem junto. O nome da apagada fica livre.
- **D5. Ordem dos registros:** data e, no empate, número. A data da linha é a do último registro dela; no empate entre linhas, fica em cima a que tem esse registro com número maior. As linhas seguem as três regras da spec. O nome é comparado sem diferenciar maiúsculas; os espaços a mais saem ao gravar.
- **D6. Porcentagem sempre para baixo:** 59 de 99 é 59%. Assim o número nunca contradiz "Rápida, abaixo de 60%". O resultado das listas compara números inteiros, sem usar a porcentagem.
- **D7. O número seguinte da lista** pula os que já existem: refeita a Lista 3 depois da 5, o nome sugerido é "Lista 6". Os zeros à esquerda ficam ("Lista 05" → "Lista 06").
- **D8. A evolução** ignora a linha sem acertos, que seria uma coluna vazia, e usa as 12 últimas que sobram.
- **D9. A data** vai de 1º de janeiro de 2000 até hoje. Menos que isso é erro de digitação.
- **D10. "Já tem Linguagens e Humanas"** fala da primeira linha da prova que tem acertos e a que ainda falta área; sem nenhuma, da última com acertos. Prova só marcada como feita não mostra a frase.
- **D11. O aviso da "2ª vez" vem do núcleo,** com o nome, a data e as áreas que estão na janela, para dizer o mesmo que a tabela vai mostrar.
- **D12. Quem grava** passa pela fila que já existe (`gravarLembrete`, em `usarHoje`): é ela que cuida do aviso com Desfazer, do clique duplo e da gravação da IA. As janelas ficam na página, porque só ela as abre. Abrir uma fecha o aviso, e ele espera enquanto ela está aberta, como em `PendenciasContexto.tsx`: senão o Desfazer agiria por baixo dela.
- **D13. No Histórico,** o lote que só mexe em simulado entra em `fora_da_fila`. A linha segue as regras dos lembretes, e mais duas: o registro não volta se a categoria dele foi apagada, ou se a área que ele teria de volta saiu.
- **D14. Textos novos.** Avisos: "Simulado registrado", "Simulado salvo" (ao editar), "Apagado: X", "Categoria salva", "Categoria apagada: X", "Categorias do ENEM criadas". Histórico: os da spec, mais "Editou a categoria de simulado X" e "Apagou a categoria de simulado X". Recusas: "Este simulado mudou depois", "Esta categoria mudou depois", "Esta categoria está em uso", "A categoria deste simulado foi apagada", "A área de antes saiu da categoria". Na janela da categoria: "Já tem resultado, mesmo que apagado." (a área) e "Já tem registro, mesmo que apagado." (o formato).
- **D15. Com muitas áreas,** a tabela rola para o lado dentro do cartão, e a coluna Prova fica parada.
- **D16. No alto da página,** a pílula "Semana 2 de 34", como em Pendências. As outras duas do desenho saem.
- **D17. As telas do desenho** ficam como origem, com as diferenças marcadas (≠) em `mapa-telas.md`. Elas não viram imagem de referência: o que foi aprovado já é outra tela.

| Tarefa | Implementa | Revisa |
|---|---|---|
| 0 notas | Sonnet 5.6 | Antigravity |
| 1 modelo, banco e Histórico · 2 contas e comandos | Opus 5.6 | Antigravity; sem resposta em duas tentativas, ou sem cota, Opus 5.6 |
| 3 página · 4 janelas · 5 gráfico · 6 Hoje | Sonnet 5.6 | Antigravity; idem |
| 7 revisão final | — | Opus 5.6 e Antigravity |

Ordem: 0 e 1 juntas; 2; 3; 4 e 5 juntas, cada uma na sua cópia, e o Claude Code junta as duas; 6, que usa a janela da 4; 7.

## Restrições globais

- As do `CLAUDE.md`: regra de negócio só em `bosco-nucleo`; `app/src/bindings.ts` gerado; sem `unwrap`/`expect` fora de testes; sem `unsafe`; `#[allow]` só com motivo; datas em `jiff::civil`; escrita só por operação com inversa, em transação `IMMEDIATE`; cor só por variável do tema; teste primeiro.
- Pronto = `scripts/portoes.sh` com código 0 **e** o critério da tarefa.
- Limites da spec: categoria até 40 letras; prova até 60; área até 24; até 10 áreas; 1 a 1.000 questões; acertos de 0 ao total; 1 a 1.440 minutos.
- `motor.rs` só muda para dizer que o bloco é de Simulado (tarefa 2). `fila.rs`, `ontem.rs`, `datas.rs`, `lembretes.rs` e `revisao.rs` não leem simulados.
- A tela não soma acertos, não calcula porcentagem nem decide linha.
- Explicação só no "?" e na palavra marcada. Tudo o que se clica se move como os outros botões.
- Nome de prova e de categoria não entra no registro de erros ([Diagnóstico](../sistema/diagnostico.md)).
- Nenhum exemplo, teste ou nota usa resultado da planilha da cliente: os números são inventados.
- Teste antigo só muda pelo que este plano diz: a versão do banco, o campo novo do bloco e "Simulados" deixar de ser item sem tela (`Casca.test.tsx`, `clicavel.spec.ts`). Nenhuma imagem de referência muda. Qualquer outro caso: parar e explicar.
- Pare e pergunte ao dono se a tarefa pedir outra mudança no banco, dependência nova ou mudar um ADR.

## Foco da revisão

1. **Mudar o nome, a data ou apagar o registro do meio** → as linhas se refazem, e nenhum registro some ou aparece em duas (tarefa 2).
2. **Área tirada da categoria e outra criada, com linhas antigas no Histórico** → nenhum resultado antigo cai na área nova (tarefa 1).
3. **"19" de "30", "05", campo apagado, "4,5", mais acertos que questões** → vale o que foi digitado ou o campo diz o que está errado; nunca vira outro número (tarefa 4).
4. **Categoria apagada ou registro mudado com a janela aberta,** pela IA ou pelo Desfazer → recusa dita na janela, sem perder o que foi digitado (tarefas 2 e 4).
5. **Uma área só, um ponto só, linhas no mesmo valor** → gráfico legível, com os nomes sem se sobrepor (tarefa 5).

---

### Tarefa 0: a fonte da verdade

**Arquivos:** `docs/sistema/{simulados-e-provas,modelo-de-dados,operacoes-desfazer-ia,dia-e-tarefas,revisao,glossario,INDEX}.md`, `docs/design/mapa-telas.md`, `docs/presets/enem-medicina.md`.

- [ ] `simulados-e-provas.md`: o que vale na parte 1 (categorias, registro, linhas, evolução, resultado das listas, limites, D5 a D9) e, separado e marcado como planejado, a parte 2: cronômetro, tela cheia, "Tempo por lista" e erros por assunto. Saem nível, nota com escala e dias de prova; uma linha diz que saíram por decisão do dono em 2027-01-01.
- [ ] `modelo-de-dados.md`: as quatro tabelas no lugar de CATEGORIA_SIMULADO, PARTE, SIMULADO e RESULTADO_PARTE, e a versão 11. `operacoes-desfazer-ia.md`: a tabela de frases e recusas (D13, D14).
- [ ] `glossario.md`: **Simulado** (o registro), **Categoria de simulado**, **Área**. `dia-e-tarefas.md`: o bloco de Simulado no Hoje. `mapa-telas.md`: a página, as duas janelas e o Hoje, com (≠). `enem-medicina.md`: as três categorias como a spec diz.
- [ ] Pronto: nenhuma nota descreve nível, escala ou dias de prova como regra atual; lint das notas sem erro.

### Tarefa 1: o modelo, o banco e o Histórico

**Arquivos:** `modelo.rs`, `operacoes.rs`, `banco.rs`, `tabelas.rs`, `historico.rs`, `modelos.rs`, `rascunho.rs`; testes em `tests/{tabelas,oplog,historico,importar,rascunho,modelos,concorrencia}.rs`; `tests/fixtures/banco_v10.db` e `banco_v10_passos.json`; `frases-do-historico.ts` e `HistoricoDeAlteracoes.tsx`, que deixam de compilar.

**Produz:**
- `CategoriaDeSimuladoId(u32)`, `SimuladoId(u32)`.
- `CategoriaDeSimulado { nome: String, formato: Formato, apagada: Option<Date> }`; `Formato::{Areas(Vec<Area>), Inteira { questoes: u16, meta: Option<u16> }}`, com a meta em minutos; `Area { id: u8, nome: String, cor: String, questoes: u16 }`, com `id` de 1 em diante.
- `Simulado { categoria: CategoriaDeSimuladoId, prova: String, data: Date, minutos: Option<u16>, acertos: Vec<Acerto>, apagado: Option<Date> }`; `Acerto { area: u8, certas: u16, questoes: u16 }`, em ordem de `area` (D1).
- `Plano.categorias_de_simulado: BTreeMap<CategoriaDeSimuladoId, CategoriaDeSimulado>` e `Plano.simulados: BTreeMap<SimuladoId, Simulado>`, com `#[serde(default)]`.
- `Operacao::{CriarCategoriaDeSimulado(id, c), DefinirCategoriaDeSimulado(id, c), RemoverCategoriaDeSimulado(id), CriarSimulado(id, s), DefinirSimulado(id, s), RemoverSimulado(id)}`. As duas de remover são só a inversa de criar e a troca de plano.
- `Erro` e códigos: `CategoriaDeSimuladoMudou` (`categoria_de_simulado_mudou`; também a que não existe), `NomeDeCategoriaDeSimuladoInvalido`, `NomeDeCategoriaDeSimuladoRepetido`, `AreasInvalidas` (`areas_invalidas`: nome vazio, longo ou repetido, número repetido ou 0, nenhuma ou mais de 10), `AreaEmUso` (`area_em_uso`: sai uma área com resultado, ou troca de formato com registro), `QuestoesInvalidas`, `MetaInvalida`, `SimuladoMudou`, `ProvaInvalida`, `DataDoSimuladoInvalida`, `AcertosInvalidos`, `TempoInvalido`.
- `Acao::{RegistrouSimulado { prova }, EditouSimulado { prova }, ApagouSimulado { prova }, CriouCategoriaDeSimulado { nome }, EditouCategoriaDeSimulado { nome }, ApagouCategoriaDeSimulado { nome }, CriouCategoriasDoEnem}`; a última é o lote com mais de uma criação.
- `Impedimento::{SimuladoMudou, CategoriaDeSimuladoMudou, CategoriaDeSimuladoEmUso, CategoriaDeSimuladoSaiu, NomeDeCategoriaDeSimuladoRepetido, AreaSaiu}`.
- `modelos::categorias_de_simulado() -> Vec<CategoriaDeSimulado>`, as três da spec, com `materia/lin`, `materia/hum`, `materia/nat` e `materia/mat`.

- [ ] **Antes de mudar qualquer código,** gerar `banco_v10.db` com a versão 10, como o `banco_v9.db` foi feito, com respostas de revisão, intervalos, um dia de revisão e um lote desfeito.
- [ ] Testes, vistos falhar:
  - `banco_da_versao_10`: abre, sobe para 11, mesmo Hoje e mesmas `Pendencias`, sem categoria nem registro, e cada desfazer de `banco_v10_passos.json` igual;
  - gravar, fechar e abrir devolve igual: categoria com áreas fora da ordem dos números, categoria inteira com e sem meta, registro sem acertos, com uma área, com todas, com 0 certas e apagado;
  - `validar`: cada limite das restrições globais, no último valor aceito e no primeiro recusado, com o código certo; área que não é da categoria, área repetida no registro, área 0 em categoria com áreas e área 1 na inteira → `AcertosInvalidos`; 31 de 30 → `AcertosInvalidos`;
  - nome de categoria repetido, com outra caixa e espaços → recusa; igual ao de uma apagada, ou ao de uma categoria de lembrete → aceito;
  - tirar uma área com resultado, inclusive num registro apagado → `AreaEmUso`; sem resultado → aceito; trocar o formato com registro → `AreaEmUso`; mudar questões, nome, cor e ordem com registro → aceito, e os registros não mudam;
  - plano novo com o modelo ENEM → as três categorias; Do zero → nenhuma; com uma "ENEM" já existente, só as outras duas;
  - importar troca categorias e registros no mesmo lote; JSON sem os campos → nenhuma; desfazer e refazer a importação voltam tudo igual, também os apagados;
  - Histórico: cada `Acao` tem linha com o nome da época, e Desfazer, Refazer e o desfazer pela linha funcionam depois de reabrir o banco, também com "Ficou de ontem" por responder, e sem gravar dia respondido;
  - recusas pela linha: registro editado depois, mesmo que tenha voltado a ficar igual → `SimuladoMudou`; criar categoria que já tem registro, mesmo apagado → `CategoriaDeSimuladoEmUso`; desfazer a edição que criou uma área já usada → `CategoriaDeSimuladoEmUso`; apagar e criar outra com o mesmo nome, desfazer a exclusão → `NomeDeCategoriaDeSimuladoRepetido`; desfazer "Apagou X" com a categoria apagada → `CategoriaDeSimuladoSaiu`;
  - "Registrou" o 1, importar um plano que tem um simulado 1 igual, desfazer a linha antiga → recusa; o mesmo com a categoria; registro editado e a edição desfeita por um Desfazer → a linha "Registrou" volta a se desfazer;
  - `area_nova_nao_herda`: registro com a área 3, editado sem ela, área 3 tirada e outra área 3 criada; desfazer a edição pela linha → `AreaSaiu`;
  - desfazer pela linha um "Registrou" que não é o último deixa o registro apagado, sem liberar o número; o Desfazer comum tira de vez;
  - `inversa`, o sorteio do `oplog.rs`, com as seis operações.
- [ ] Migração 11: `categoria_de_simulado (id INTEGER PRIMARY KEY, nome TEXT NOT NULL, questoes INTEGER, meta INTEGER, apagada TEXT)`, com `questoes` nulo na de áreas; `area_de_simulado (categoria, area, ordem, nome, cor, questoes, PRIMARY KEY (categoria, area))`; `simulado (id INTEGER PRIMARY KEY, categoria, prova, data, minutos, apagado)`; `acerto_de_simulado (simulado, area, certas, questoes, PRIMARY KEY (simulado, area))`. Em `concorrencia.rs`, as versões passam de 11 e 10 para 12 e 11.
- [ ] `arrumada` tira as pontas, as quebras de linha e os espaços repetidos dos nomes de categoria, área e prova (D5), e põe os acertos em ordem de área.
- [ ] Conferir em `historico.rs` os `match` com `_ =>`, que não acusam a operação nova.
- [ ] Pronto: testes e portões passam.

### Tarefa 2: as contas e os comandos

**Arquivos:** `simulados.rs` (novo), `lib.rs`, `motor.rs` (`BlocoDoDia.simulado`); `app/src-tauri/src/lib.rs`, `app/src/bindings.ts` (gerado); testes em `tests/simulados.rs` (novo), `tests/hoje.rs` e `app/src-tauri/tests/comandos.rs`. Exemplos e testes do app que montam um bloco à mão ganham `simulado: false`.

**Consome:** tarefa 1.

**Produz:**
- `simulados::ler(&Plano) -> Simulados { categorias: Vec<CategoriaLida> }`, só as não apagadas, em ordem de número.
- `CategoriaLida { id, categoria: CategoriaDeSimulado, tem_registro: bool, areas_em_uso: Vec<u8>, linhas: Vec<LinhaDeSimulado>, provas: Vec<ProvaConhecida>, proximo_nome: String, evolucao: Vec<Serie> }`; `tem_registro` e `areas_em_uso` contam os apagados (D3).
- `LinhaDeSimulado { prova: String, vez: u32, data: Date, areas: Vec<Option<Placar>>, total: Option<Placar>, resultado: Option<ResultadoDaLista>, registros: Vec<RegistroLido> }`, a mais recente primeiro; `areas` na ordem da categoria, vazio na inteira; `registros` em ordem de data.
- `RegistroLido { id: SimuladoId, simulado: Simulado }`; `Placar { certas: u32, questoes: u32, por_cento: u8 }` (D6); `ResultadoDaLista::{DentroDoTempo, PassouDoTempo, Rapida}`.
- `ProvaConhecida { nome: String, ja_tem: Vec<String>, falta: bool }` (D10), com as que têm área faltando primeiro e, em cada grupo, a mais recente antes.
- `Serie { area: Option<u8>, pontos: Vec<Ponto> }`, `Ponto { posicao: u8, prova: String, vez: u32, placar: Placar }`; `posicao` de 0 a 11, a mesma para todas as séries. Vazio se nenhuma série tem dois pontos.
- `simulados::lugar(&Plano, id: Option<SimuladoId>, &DadosDoSimulado) -> u32`, a vez em que o registro cairia (D11); na edição, sem contar o próprio.
- `DadosDoSimulado { categoria, prova, data, minutos, acertos }`, o `Simulado` sem `apagado`.
- `simulados::{salvar(&Plano, mostrado: Option<RegistroLido>, DadosDoSimulado, hoje), apagar(&Plano, SimuladoId, hoje), salvar_categoria(&Plano, mostrada: Option<(CategoriaDeSimuladoId, CategoriaDeSimulado)>, CategoriaDeSimulado), apagar_categoria(&Plano, id, hoje), usar_do_enem(&Plano)}`, todos `-> Result<Vec<Operacao>, Erro>`. O que a janela mostrava já não é o gravado → `SimuladoMudou` ou `CategoriaDeSimuladoMudou`; nada muda → `LoteVazio`. Área com `id` 0 é nova e recebe o número (D2). `usar_do_enem` com alguma categoria não apagada → `CategoriaDeSimuladoMudou`.
- `BlocoDoDia.simulado: bool`: num dia de estudo, a grade do dia põe Simulado neste bloco.
- Comandos `simulados()`, `lugar_do_simulado(id, dados)`, `salvar_simulado(mostrado, dados, agora)`, `apagar_simulado(id, agora)`, `salvar_categoria_de_simulado(mostrada, categoria)`, que devolve o número, `apagar_categoria_de_simulado(id, agora)` e `usar_categorias_do_enem()`.

- [ ] Testes das linhas, vistos falhar, na categoria ENEM:
  - as três situações da tabela da spec; "ENEM 2011 Regular" e "  enem  2011 regular" → uma linha, com a grafia do primeiro;
  - Linguagens em 10 jan e em 20 jan, Humanas em 15 jan → a 1ª vez tem as de 10 e 15, a data dela é 15, e a 2ª vez, de 20, fica em cima;
  - com os três acima, outro de Linguagens em 5 jan → passa a ser a 1ª vez, e `lugar` diz 1; em 30 jan → `lugar` diz 3;
  - Linguagens e Humanas juntas, com Linguagens já feita → linha nova com as duas;
  - linha A com os registros 1 (10 jan) e 5 (30 jan), linha B com o 4 (30 jan) → A em cima;
  - registro sem acertos → linha só dele, total ausente, e o seguinte abre outra;
  - apagar, renomear e mudar a data do registro do meio refazem as linhas; Desfazer devolve a leitura idêntica;
  - 20 de 25 e 35 de 45 → total 55 de 70, 78%; a área não feita não entra; 59 de 99 → 59%;
  - o total de uma categoria que mudou de 45 para 40 questões continua 45 nos registros antigos.
- [ ] Testes de `provas`: só feita → `ja_tem` vazio; feita e depois Linguagens → "Linguagens", com `falta`; as quatro áreas → sem `falta`, depois das que têm; quatro na 1ª vez e só Linguagens na 2ª → "Linguagens".
- [ ] Testes das listas: com 20 questões e meta 40, 15 certas em 40 min → `DentroDoTempo`, em 41 → `PassouDoTempo`; 14 em 30 → nada; 12 em 24 → nada; 11 em 24 → `Rapida`, em 25 → nada; meta 30: 18 min → `Rapida`, 19 → nada; sem tempo, sem acertos ou sem meta → nada.
- [ ] Testes de `proximo_nome`: sem registro e com meta → "Lista 1"; depois de "Lista 5" → "Lista 6"; 3, 4, 5 e a 3 refeita → "Lista 6"; "Treino 09" → "Treino 10"; "Simulado final" e um número que não cabe em 32 bits → vazio; categoria sem meta ou com áreas → vazio.
- [ ] Testes da evolução: 15 linhas → as 12 últimas, da mais antiga à mais nova; a área que falta pula a posição; linha sem acertos não ocupa posição; um ponto em cada área → vazio; dois numa só → as séries com ponto; categoria inteira → uma série sem `area`.
- [ ] Testes de `salvar`: hoje → aceito, amanhã → `DataDoSimuladoInvalida`; 31/12/1999 → recusa, 01/01/2000 → aceito; antes do início do plano → aceito; registro mudado ou apagado com a janela aberta → `SimuladoMudou`; categoria apagada com a janela aberta → `CategoriaDeSimuladoMudou`; outra categoria na edição → `SimuladoMudou`; com "Ficou de ontem" por responder → aceito.
- [ ] Testes do Hoje: modelo ENEM num sábado → `simulado` nos dois blocos; sexta, folga, dia marcado como simulado, dia livre com tarefa presa e reta final → nenhum; sábado trocado com a sexta → na sexta.
- [ ] `nao_mexe_no_plano`, em sorteio, como o de `revisao.rs`: criar, editar, apagar e desfazer registros e categorias nunca muda `motor::encaixar`, `motor::hoje`, os dias dourados, o dia respondido, `ontem::ficou_de_ontem` nem `lembretes::ler`. No mesmo sorteio: cada registro não apagado de categoria viva está em exatamente uma linha; nenhuma linha tem a mesma área duas vezes; `lugar` antes de gravar é a `vez` depois.
- [ ] `simulado_de_ponta_a_ponta`, como o de lembrete: cada comando pelo Tauri, com o código de cada recusa. As recusas normais entram na lista de `registrar_codigo`, para não irem ao registro de erros.
- [ ] 500 registros numa categoria → `simulados::ler` em menos de 50 ms.
- [ ] Pronto: testes e portões passam; 5.000 histórias sorteadas sem erro, divididas em processos.

### Tarefa 3: a página Simulados

**Arquivos:** `app/src/telas/{Simulados.tsx,Simulados.module.css,simulados-do-banco.ts,simulados-exemplo.ts}` (novos), `telas/{Casca.tsx,escolher-tela.ts,navegacao.ts,hoje-do-banco.ts,frases-da-fila.ts}`, `main.tsx`, `exemplo-hoje.tsx` (a cena `simulados`), `dicas/textos.ts`; testes ao lado e `app/tests/simulados.spec.ts` (novo).

**Consome:** `Simulados` e os comandos da tarefa 2; `gravarLembrete`, `AvisoDaTela`, `usarLinhaFocada`, `Casca`.

**Produz:**
- `ItemDoMenu` com `'Simulados'`; `Tela` com `'simulados'`; `navegar('Simulados', { registrar: true })` abre a página já com a janela.
- `usarHoje().simulados?: Simulados`, lido em `reler` junto com as pendências: se falhar, não esconde o dia e fica o que foi lido antes.
- Em `Simulados.tsx`, os estados `janela: { qual?: 'registrar' | 'categoria'; vez: number; inicial? }`, que a tarefa 4 usa, e o lugar do gráfico, que a tarefa 5 preenche.
- `simulados-do-banco.ts`: `textoDoTempo(minutos)`, com a função `duracao` que já existe; `nomeDaLinha(prova, vez)`. A data usa `diaComMes`, de `frases-da-fila.ts`.

- [ ] Testes, vistos falhar:
  - o menu abre a página, com o foco no título; sem plano, o quadro leva a montar o plano; sem categoria, "Usar as do ENEM" e "Nova categoria", sem o botão de registrar; sem registro, "Nenhum simulado registrado" com o botão;
  - as pílulas das categorias trocam a tabela e dizem qual está ligada, também para o leitor de tela; se a escolhida some por Desfazer, abre a primeira;
  - com áreas: Prova, Data, uma coluna por área e Total, com "—" no que não foi feito; sem áreas: Prova, Data, Acertos, Acerto e Tempo, e Resultado só com meta; cada resultado com ícone e texto;
  - a linha abre e fecha com clique, Enter e Espaço, com `aria-expanded`; dentro, cada registro com data, áreas, tempo e o menu Editar e Apagar;
  - apagar mostra "Apagado: X" com Desfazer, e o foco vai para o registro seguinte, para a linha seguinte ou para o título;
  - Ctrl+Z, o Desfazer do menu e uma gravação da IA atualizam a tabela sem sair da página;
  - falha na leitura: o aviso aparece e a tabela de antes fica;
  - 10 áreas em 1280×720 → rola dentro do cartão, com a coluna Prova parada; prova com 60 letras → cortada com "…" e inteira na linha aberta.
- [ ] Dicas: o "?" da página (registrar, juntar áreas no mesmo nome, 2ª vez, o que o gráfico mostra, os três resultados) em até cinco itens de 120 letras. A palavra **simulado**, que hoje só fala do dia, mantém a primeira frase e ganha uma curta, até 160 letras.
- [ ] `Casca.test.tsx` e `clicavel.spec.ts`: "Simulados" sai da lista dos itens sem tela, e a página cheia, com uma linha aberta, a vazia e a sem categoria entram em "tudo que se clica se move".
- [ ] Pronto: testes e portões passam.

### Tarefa 4: as janelas

**Arquivos:** `app/src/telas/modais/{RegistrarSimulado,CategoriaDeSimulado}.tsx` e `tempo.ts` (novos), `telas/Simulados.tsx`; testes ao lado e em `app/tests/simulados.spec.ts`.

**Consome:** tarefas 2 e 3; `propsDaJanela`, `usarGravando`, `umaVez`, `ateOLimite`, `CampoData`, a escolha de cor da janela da matéria.

A data é só o campo: o calendário das outras janelas (`EscolherNoCalendario`) apaga os dias passados, que são os que interessam aqui.

**Produz:** `lerTempo(texto: string): number | null | undefined`, em minutos (`null` é vazio, `undefined` é inválido).

- [ ] Testes de `lerTempo`, vistos falhar: "5h12", "5:12", "5h", "5 h 12", "5h7" → 312, 312, 300, 312 e 307; "45 min", "45min" e "45" → 45; "" → `null`; "0", "24h01", "1441", "5h60", "4,5" e "abc" → `undefined`; "24h" → 1.440.
- [ ] Testes de Registrar, vistos falhar:
  - abre com a categoria da página, a data de hoje e o foco em Prova; registrar só com o nome e uma área grava e fecha; só com o nome também;
  - a categoria muda os campos de acertos e deixa nome, data e tempo; área em branco não vai no que se grava, e zero vai;
  - o total soma só o preenchido; o "de N" muda só naquele registro;
  - "19" de "30" continua 19 de 30 ao reabrir; "05" vale 5; "4,5", "3/5", "-3" e "abc", digitados ou colados, ficam como estão, com "Use só números inteiros." no campo, e Registrar não grava; 46 de 45 → "No máximo 45." no campo, e Registrar não grava; tempo ruim → "Use 5h12, 5:12 ou 45 min.";
  - as sugestões do nome vêm na ordem do núcleo e se escolhem só com o teclado; a escolhida mostra "Já tem Linguagens e Humanas.";
  - o aviso da 2ª vez aparece e some ao mudar nome, data ou áreas; resposta atrasada de uma consulta antiga não o troca;
  - na categoria com meta, o nome já vem com o seguinte, e mudar de categoria só troca o nome que a pessoa não tocou;
  - editar traz tudo, com a categoria parada, o "de N" gravado na área preenchida e o da categoria na que estava em branco; recusa `simulado_mudou` ou `categoria_de_simulado_mudou` aparece na janela, com o digitado no lugar;
  - registrar uma prova e abrir a janela de novo logo depois: o aviso com Desfazer da primeira não aparece por cima;
  - clique duplo em Registrar grava uma vez só; Esc fecha e devolve o foco a quem abriu.
- [ ] Testes de Categoria, vistos falhar:
  - nova: nome, a escolha "Com áreas" ou "Prova inteira", e em cada área nome, cor, questões e o botão de tirar; "+ Área" some com 10; sem áreas, questões e meta de tempo, com o mesmo `lerTempo`;
  - editar pelo ✎: área em uso sem o botão de tirar, e a escolha do formato desligada com registro, cada uma com o motivo de D14, também quando o único registro está apagado;
  - salvar a nova abre a tabela dela; nome repetido → a recusa no campo;
  - Apagar, dentro da janela, fecha, avisa "Categoria apagada: X" com Desfazer, e a página abre a primeira que sobrou;
  - "Usar as do ENEM" cria as três, com Desfazer.
- [ ] As duas janelas entram em "tudo que se clica se move" (`clicavel.spec.ts`).
- [ ] Só com o teclado e em 1280×720, com 10 áreas: a janela rola por dentro e os botões ficam à vista.
- [ ] Pronto: testes e portões passam.

### Tarefa 5: a evolução

**Arquivos:** `app/src/componentes/{GraficoDeAcertos.tsx,GraficoDeAcertos.module.css,rotulos-do-grafico.ts}` (novos), `telas/Simulados.tsx` (só o lugar do gráfico); testes ao lado e em `app/tests/evolucao.spec.ts` (novo).

**Consome:** `CategoriaLida.evolucao` e as cores das áreas.

**Produz:** `afastarRotulos(alturas: number[], minimo: number, limite: number): number[]`, na mesma ordem da entrada: nenhum par fica a menos de `minimo`, e nenhum sai de 0 a `limite`.

- [ ] Testes, vistos falhar:
  - `afastarRotulos`: quatro iguais, quatro em 0, quatro em `limite`, dez juntos e um só; já separados → sem mudança;
  - título "Acertos por área" ("Acertos" na inteira), eixo de 0 a 100%, uma linha por série na cor da área; a falta de uma prova não leva a linha a zero;
  - nome e último valor no fim de cada linha, sem se sobrepor, com 4 e com 10 áreas;
  - cada ponto recebe o foco e diz "ENEM 2011 Regular · Matemática: 20 de 25 (80%)", no mouse e no teclado, também na "2ª vez"; as setas andam na linha e entre linhas, e Tab entra e sai uma vez só;
  - sem série, o cartão não aparece; série de um ponto só → só o ponto.
- [ ] A cor nunca é o único sinal: o nome fica junto da linha, em texto na cor de texto do tema. Linhas de cores claras têm contorno que se vê sobre o cartão.
- [ ] Pronto: testes e portões passam.

### Tarefa 6: o Hoje

**Arquivos:** `app/src/componentes/Bloco.tsx`, `telas/{tipos.ts,hoje-do-banco.ts,Hoje.tsx,HojeDoBanco.tsx}`; testes ao lado e em `app/tests/hoje.spec.ts`.

**Consome:** `BlocoDoDia.simulado` e `navegar('Simulados', { registrar: true })`.

- [ ] Testes, vistos falhar:
  - o bloco com `simulado` mostra "Simulado" e o botão "Registrar simulado"; com tarefa arrastada para ele, mostra as duas coisas;
  - dia marcado como simulado e reta final: o botão junto da frase do dia, uma vez só; folga, dia livre e dia de revisão: sem botão;
  - o botão abre a página com a janela aberta; sem categoria, só a página, com o quadro; voltar ao Hoje e abrir Simulados pelo menu não reabre a janela;
  - dois blocos de Simulado no dia → um botão em cada, e o nome para o leitor de tela diz o bloco;
  - o bloco não conta como tarefa aberta: o dia dourado e o sino ficam iguais.
- [ ] O "?" do Hoje não muda: já tem os cinco itens, e o botão se explica sozinho.
- [ ] Pronto: testes e portões passam, e as quatro imagens do Hoje em `visual.spec.ts` não mudam.

### Tarefa 7: revisão final

- [ ] Revisão do plano inteiro por um revisor novo e pelo Antigravity, em pedidos pequenos, com o foco da revisão; cada achado conferido no código antes de corrigir.
- [ ] Todos os testes de tela, divididos, e `scripts/portoes.sh` em 0.
- [ ] No app compilado, com dados de teste e nunca os do dono: um plano do ENEM novo, a primeira prova só com nome e acertos, outra área noutro dia, uma refeita, três listas com os três resultados, uma prova de 2026, editar, apagar, desfazer, criar e apagar uma categoria, o botão do Hoje no sábado; fechar e abrir. Um banco da versão 10 migra com o mesmo Hoje e oferece "Usar as do ENEM".
- [ ] Cada critério de "Como saber que está pronto", da spec, com o lugar onde foi conferido.
- [ ] Obsidian em dia: situação em `INDEX.md`, arquitetura, mapa das telas, próximas fatias (a parte 2 passa a ser a seguinte) e uma nota em `docs/decisoes/` com o que mudou na construção. As cópias de trabalho são apagadas depois do commit.
- [ ] Separar para o commit e avisar o dono de que o app e o conector da IA precisam ser atualizados juntos.

Related: [Spec](../specs/2027-01-01-simulados-design.md) · [Simulados](../sistema/simulados-e-provas.md) · [Plano 13](2027-01-01-revisao.md) · [Planos](INDEX.md) · [Próximas fatias](../proximas-fatias.md)
