---
title: "Spikes da stack"
date: 2026-12-14
tags: [stack, spikes]
status: concluído (todos passaram em 2026-12-18)
---

# Spikes da stack

Os testes curtos que provaram a stack antes de o app ser construído, com o critério de cada um e o que foi medido. É um registro: o código de hoje está na [Arquitetura](../arquitetura.md).

| # | Incerteza | O que fazer | Passa se | Falha se | Decide |
|---|---|---|---|---|---|
| 1 | O motor em Rust cumpre as regras | Motor de encaixe com as regras de [motor.md](../sistema/motor.md), rodando o plano ENEM Medicina (8 matérias, ~640 itens, 44 semanas); testes das 7 regras | reencaixe completo em **< 50 ms**, as 7 regras com teste verde, `clippy` estrito sem aviso | uma regra sem como testar | ADR-002 |
| 1b | O Claude Code gera código melhor em Rust ou em TS | O mesmo trecho (encaixe de uma fila numa semana) gerado em Rust e em TS, em **3 sessões novas por linguagem**, com os mesmos testes; compara a mediana | Rust com igual ou menos erro pego pelos testes e sem repetição de código | Rust pior nos dois | ADR-002 (S2 × S4) |
| 2 | Desfazer por op log é correto | Operações com inversa e lote no SQLite; importar 44 assuntos, fechar, reabrir, desfazer | o estado volta **idêntico** (hash das tabelas) após reiniciar; 1.000 operações sem erro | estado diferente após desfazer, ou o lote desfeito pela metade | ADR-003 |
| 3 | O MCP em outro processo convive com o app aberto | Binário `bosco-mcp` (rmcp) abrindo o banco direto (ADR-004 revisado), ligado ao agy e ao Claude Code, criando 10 assuntos com o app aberto; escritas IMMEDIATE | a interface mostra as mudanças em **< 1 s**, sem "database is locked", e o desfazer reverte o lote da IA | travamento, perda de escrita ou interface desatualizada | ADR-004; S1 × S3 |
| 4 | A identidade fica fiel no Tauri | Tela Hoje e o botão adesivo (5 estados e animação), buildados pelo Vite e abertos no Chromium do Playwright (a WebView2 do Windows 11 é do Edge, baseada no Chromium); Linux (WebKitGTK) só registrado | diferença visual contra o PNG do FigCraft **< 2% dos pixels** no Windows; animação sem queda de quadro; sem ajuste forçado no Mantine | sombra ou contorno diferentes, ou o Mantine exigindo muitos ajustes forçados | ADR-001, ADR-005, ADR-006 |
| 5 | Instalar e rodar numa máquina como a da cliente | Instalador sem assinatura no Windows 11 da cliente (4 GB); plano ENEM Medicina carregado, 10 min de uso, conector da IA ligado; soma de todos os processos (app, WebView2, `bosco-mcp`) | instala (passando pelo aviso do Windows), abre, grava, atualiza; app + conector usando **< 250 MB** de memória [limite proposto] | > 400 MB, ou travar a máquina | ADR-001 |

## Resultado do spike 1 (2026-12-14)
- **Tempo:** 0,14 ms por encaixe completo do plano ENEM Medicina (642 assuntos, 44 semanas, `cargo bench`, release, média de 100 voltas). Meta: < 50 ms.
- **Linhas:** `motor.rs` 165 + `modelo.rs` 71, sem linhas em branco e sem comentários (195 + 102 no total).
- **Regras:** 10 testes de regra e 1 teste de propriedade, todos verdes; `clippy` estrito sem aviso. Duas regras ficaram ambíguas e o dono já decidiu: tempo livre como total da semana, nos últimos blocos de matéria; e a grade repetida depois da última fase, com `termina: None`.
- **Datas:** o dono trocou o `chrono` pelo `jiff` em 2026-12-14 (RUSTSEC-2026-0543: o `chrono` está sem manutenção e não tem versão corrigida). Datas são `jiff::civil::Date`, e os portões estão verdes sem nenhum aviso ignorado.

## Resultado do spike 1b (2026-12-14)
3 sessões novas por linguagem (mesmo modelo, mesmo prompt, mesmos 10 testes de regra e mesmos tipos prontos; cada sessão escreveu só `encaixar`, numa pasta isolada, sem ver a outra versão nem o motor do repositório). Números conferidos pelo controlador rodando os testes e os linters de novo.

| Medida (mediana das 3) | Rust | TypeScript |
|---|---|---|
| Testes que falharam na 1ª versão | 0 (0, 0, 0) | 0 (0, 0, 0) |
| Rodadas até verde | 1 | 1 |
| Erros do compilador / `tsc` | 0 (1, 0, 0) | 0 (0, 0, 0) |
| Avisos do linter na 1ª passada (`clippy` pedantic × `eslint` strictTypeChecked) | 2 (2, 3, 1) | 0 (0, 0, 0) |
| Linhas de `encaixar` (sem brancas e comentários) | 204 (192, 204, 217) | 100 (100, 121, 90) |
| Blocos repetidos (`jscpd`, mín. 30 tokens) | 0 (0, 0, 1 de 7 linhas) | 0 (0, 0, 0) |

- **Erros pegos antes de rodar:** empate. Nenhuma das 6 versões teve teste falhando, então não houve erro de regra para o compilador pegar. Os avisos do `clippy` eram de estilo (pedantic), não bugs.
- **Repetição:** empate na mediana (0 × 0); uma sessão Rust repetiu um trecho de 7 linhas (2,9%).
- **Leitura honesta:** os 10 testes foram fáceis demais para separar as linguagens (todas passaram de primeira). Pelo critério (Rust igual ou melhor nos dois), o ADR-002 está **confirmado**: empate em erros e em repetição. O código Rust saiu com o dobro de linhas.

## Resultado do spike 2 (2026-12-15)
- **Testes:** 7 em `tests/oplog.rs`, todos verdes no Ubuntu (7 s em debug, quase tudo no `mil_operacoes` e no proptest): importar 44 assuntos, fechar, reabrir e desfazer volta ao estado **idêntico**; 1.000 lotes desfeitos voltam ao estado vazio; `MarcarFeita` deixa 1 lote no histórico; o banco abre e grava em `<tmp>/Conceição/bosco.db`; duas conexões no mesmo arquivo não perdem a escrita uma da outra; um banco do esquema 1 abre no esquema 2 com os dados e o histórico. Windows (CI, run 49578715536): verdes.
- **Propriedade:** `aplicar_e_desfazer_volta_igual` (256 casos) confere o estado depois de **cada** desfazer e de cada refazer, e que um lote inválido é recusado inteiro. Conferido por mutação: trocar a inserção em ordem por `push` faz o teste falhar (comparar só o estado inicial com o final não pegava).
- **Linhas:** `banco.rs` 186 + `operacoes.rs` 79, sem linhas em branco e sem comentários (239 + 102 no total).
- **Decisões:** o estado vai inteiro em JSON numa linha da tabela `estado`, relido do banco logo depois do `BEGIN IMMEDIATE` e gravado na mesma transação do lote; o estado em memória é só cache (atalho do spike; as tabelas do modelo vêm no Plano 2). O esquema 2 só acrescenta `operacao.desfeita`, que o refazer usa. A ordem da fila e das feitas é a do id e a da tarefa; é ela que devolve um item removido ao lugar certo ao desfazer, e por isso uma futura `MoverAssunto` vai exigir que `CriarAssunto` leve a posição. Entrou a variante `DesmarcarFeita`, a inversa de `MarcarFeita`. O `Plano` ganhou `Default` (o estado vazio). Dependência nova: `rusqlite` com `bundled`; `cargo deny` verde.
- **Comparação:** o "hash do estado" é a igualdade do `Plano` (`PartialEq`), sem crate de hash.

## Resultado do spike 3 (2026-12-15)
- **Testes:** 4 em `tests/concorrencia.rs` (mais o auxiliar `filho`), com **processos de verdade**: o binário de teste roda de novo a si mesmo como o "outro processo". Todos verdes no Ubuntu (~2 s). Dois processos gravando 200 lotes cada, ao mesmo tempo, deixam **400 lotes** e nenhum erro. Dois processos alternando 200 vezes `aplicar`, `desfazer` e `refazer` (cada um lê antes de gravar) também não deixam nenhum `SQLITE_BUSY` chegar a quem chamou, e no fim os lotes feitos batem com os assuntos. A gravação de B muda o `versao_dados` de A. Dois processos criando assuntos ao mesmo tempo nunca repetem id. Windows (CI, run 49578715536): verdes.
- **Conferido por mutação:** com as transações trocadas por `DEFERRED`, os testes falham com `database is locked`.
- **Conector:** `bosco-mcp` (rmcp 3.14, stdio) abre o banco direto. Uso: `bosco-mcp <caminho do banco>`. Ferramentas: `listar_materias`, `criar_assuntos(materia, nomes, blocos)` (um lote só, autor `IaMcp`) e `desfazer_ultimo`. O teste `tests/stdio.rs` sobe o binário e manda `initialize` e dois `tools/call` por stdio. Depois confere no banco que o lote existe, e que uma matéria inexistente volta como erro à IA (`isError`) sem gravar nada.
- **Núcleo:** a Matéria ganhou nome (`Plano.materias`, com `#[serde(default)]`; ícone e cor ficam para quando a tela precisar), mais as operações `CriarMateria` e `RemoverMateria` com inversa. O nome tem de 1 a 24 caracteres (contados em `char`) e não pode repetir. `Banco::criar_assuntos` acha a matéria pelo nome exato e tira os ids novos do estado relido dentro da mesma transação `IMMEDIATE`. Entraram também `Banco::versao_dados` (`PRAGMA data_version`, devolve `Result`) e `Banco::recarregar`.
- **Correção, rodada 1 (revisão):** o próximo id de assunto agora olha também as feitas. Antes, um assunto novo podia reusar o id de um apagado, herdar as feitas dele e nunca ser encaixado. `CriarAssunto` também recusa nome vazio e 0 blocos, e o lote inteiro é recusado; antes, um assunto de 0 blocos ficava na fila para sempre.
- **Achado do proptest:** a primeira versão recusava `RemoverMateria` quando a matéria tinha assuntos. Isso quebrava o desfazer quando o assunto tinha sido criado antes da matéria, e a regra saiu: os assuntos ficam, e o que fazer com eles é decisão da tela que remover.
- **Linhas:** `bosco-mcp/src/main.rs` 71, sem linhas em branco e sem comentários (88 no total).
- **Dependências novas** (só no `bosco-mcp`): `rmcp` sem as features padrão (`macros`, `server`, `transport-io`), porque a padrão traz o `chrono` (RUSTSEC-2026-0543); `tokio` (`macros`, `rt`), para o `#[tokio::main]` de uma thread; `serde`, para o derive dos parâmetros. O `schemars` vem reexportado pelo rmcp. O núcleo passou do `jiff` 0.2 para o 1, a versão que o rmcp usa, sem mudar código (decisão do controlador). `cargo deny` verde, sem aviso e sem nada ignorado.
- **Teste manual (2026-12-18, Linux, feito pelo controlador a pedido do dono):** com o app aberto, o Claude Code (`claude -p`, conector passado só para aquela sessão) criou os 10 assuntos de Física numa chamada; "Física 1" apareceu na Tarde **0,36 s** depois da gravação no banco (meta < 1 s; medido por captura da janela a cada ~0,1 s). O Desfazer do app tirou os 10. Agy: o dono autorizou `agy mcp add bosco` (ligado de vez, 2026-12-18), mas a cota do agy estava esgotada (volta em ~76 h); o teste pelo agy fica para depois. Achado: a IA não tem ferramenta para listar assuntos, então não consegue conferir se vai duplicar (para o Plano 2).
- **Teste manual (2026-12-18, Windows da cliente):** o agente do Antigravity, o mesmo motor do agy (o `agy` não está instalado no PC dela), ligou o `bosco-mcp` em `%USERPROFILE%\.gemini\config\mcp_config.json` e usou as 4 ferramentas. Ele criou Teste 1 a Teste 10 em Física (lote 2), listou e desfez duas vezes. O dono viu a tela mudar rápido, sem cronômetro, e usou o Refazer/Desfazer do app sobre os lotes da IA. Cada chamada ao conector levou 8 a 21 ms; abrir o conector levou 1,1 s (provavelmente o antivírus na primeira execução).
- **Decisão do dono (2026-12-15), depois do `database is locked` no Windows:** o busy handler do SQLite não faz fila; quem espera espera a rajada inteira do outro processo, e o `leitura_antes_da_escrita` (600 transações seguidas por processo) passava de 5 s no Windows. O critério fica (nenhum `SQLITE_BUSY` chega a quem chamou, nenhuma escrita se perde, as contagens batem); a carga do teste passa a imitar o uso: "pessoa" com 20 lotes (aplicar, desfazer, refazer) a 50–150 ms um do outro, e "IA" com 5 rajadas de 10 chamadas e 200 ms entre as rajadas, as duas largando juntas. `busy_timeout` (5 s) e `IMMEDIATE` não mudam, sem nova tentativa (a espera mudou em 2027-01-01: [olha a cada 5 ms](../decisoes/2027-01-01-espera-do-banco.md)). Cada processo filho imprime no stderr os lotes, a duração do laço e a maior chamada (espera no `BEGIN` mais a transação), também quando falha. Ubuntu, 5 rodadas: tudo verde, a maior chamada da pessoa ficou entre 2 e 10 ms. A ferramenta `criar_assuntos` pede à IA todos os nomes numa chamada só.
- **Números do Windows (CI, run 49578715536):** a transação mediana foi de cerca de 20 ms lá, contra 1,6 ms no Linux. No teste antigo `duas_conexoes_gravando` (200 + 200 lotes sem pausa), o 2º processo esperou 4,55 s numa só chamada, a 0,45 s do `busy_timeout`: inanição do busy handler. Por isso o teste também passou a gravar em rajadas de 10 com 200 ms de pausa (decisão do dono, 2026-12-15); no Ubuntu, 5 rodadas, a maior chamada ficou entre 10 e 57 ms.
- **Disco lento (2026-12-27):** o "database is locked" que ainda aparecia no CI do Windows vinha da espera pelo disco a cada gravação. Resolvido com `synchronous = NORMAL` ([decisão e prova](../decisoes/2026-12-27-gravar-sem-esperar-o-disco.md)).
- **Limite conhecido, com a espera antiga** (corrigida em 2027-01-01; hoje só vale para quem segure o banco por 5 s sem soltar)**:** um único processo que segure o banco por mais de 5 s seguidos (uma rajada longa de transações emendadas) fazia o outro receber `SQLITE_BUSY`. Com o computador muito sobrecarregado, uma rajada curta também chegava lá: em 2026-12-27, com 48 processos ocupando 16 núcleos, 150 gravações seguidas (0,3 s com a máquina livre) passaram de 5 s em 11 de 12 execuções do teste `desfazer_com_a_ia_gravando`. Se ele falhar com "database is locked", veja a carga da máquina antes de mexer no teste.
- **Caminho do banco (o que o `bosco-mcp` recebe):** `~/.local/share/dev.bosco.estudos/bosco.db` no Linux e `"$env:APPDATA\dev.bosco.estudos\bosco.db"` no Windows (PowerShell). É a pasta de dados do app (identificador `dev.bosco.estudos`) e vale a partir de 2026-12-15. Os passos estão no plano, tarefa 5.

## Resultado do spike 4 (2026-12-15)
- **Diferença visual:** **20.093 pixels de 1.296.000 (1,55%)**, contra o critério de < 2%.
  - Como foi medido: a tela Hoje buildada pelo Vite, aberta no Chromium do Playwright 1.66 (headless shell 160) em 1440 × 900, e comparada com `docs/design/telas/Hoje.png` (`toHaveScreenshot`, limiar padrão de 0,2 por pixel).
  - Onde: Ubuntu. No Windows (CI, run 49578715536) também passa abaixo de 2%; o log não imprime o número.
  - O que sobra é quase todo suavização de texto. Os 2 ícones coloridos (`calendario-cor`, `metas-cor`, exportados pelo dono) pesam no máximo uns 270 px (0,02%).
- **Dois achados de render do Chromium:**
  - **`border: 1.5px` vira 1 px** (o Chromium arredonda a borda para baixo). Todo contorno de 1,5 virou sombra interna (`box-shadow: inset 0 0 0 1.5px`), que sai igual ao FigCraft: 1 px cheio e 1 px de meio-tom. O `outline` do foco também cai de 2,5 para 2 px.
  - **Com hinting, o Chromium do Linux arredonda o avanço de cada letra** e a linha encolhe até 2%. O teste roda com `--font-render-hinting=none`, que posiciona o texto em subpixel como o FigCraft e como a WebView2 (DirectWrite). Só com isso a diferença caiu de 4,1% para 3,9%; o resto veio de ajuste de medida. Desde 2026-12-27 roda também com `--disable-lcd-text`: num dia em que o CI ligou o suavizado LCD, as franjas coloridas nas letras levaram uma tela igual de 24.925 a 26.688 pixels, acima do limite de 25.920.
- **Ajustes forçados no Mantine: 1** (nenhum `!important`, nenhum seletor `.mantine-*` ou `.m_*`).
  - O ajuste é o do Button desabilitado (correção, rodada 1). O Mantine troca o fundo, o texto e a borda por cinzas fora dos tokens (`--mantine-color-disabled*`).
  - O `.botao:disabled` do `BotaoAdesivo.module.css` devolve as variáveis do estado normal (`--button-bg`, `--button-color`, `--button-bd`). A opacidade de 50% e a sombra zerada vêm do `.adesivo`.
  - Todo o visual entrou pelas APIs do Mantine: as variáveis de cada componente pela prop `vars`, as partes internas por `classNames`, e o foco do DESIGN.md por `theme.focusClassName`.
  - O fundo e o texto do app saem do `cssVariablesResolver`, e a escala de 10 tons (`contorno`, o `primaryColor`) sai do `gerar-tema.ts`.
  - O único conflito foi o `:active` do `Button`, que desce 1 px. Ele é vencido pela especificidade normal do `.adesivo:not(:disabled, [data-disabled]):active`.
- **Botão adesivo:** os 5 estados foram conferidos no Chromium pelo estilo computado, por script fora do repositório. Desde a rodada 1, o estado desabilitado tem teste no CI (`app/tests/botao.spec.ts`): opacidade 0,5, sem sombra de adesivo, e fundo e texto iguais aos do normal.

  | Estado | Resultado |
  |---|---|
  | Padrão | sombra de 2 |
  | Hover | `translate(-1px, -1px)`, sombra de 3, 120 ms `ease-out` |
  | Pressionado | `translate(2px, 2px)`, sombra 0, 80 ms |
  | Soltar | 160 ms com `cubic-bezier(.34, 1.56, .64, 1)` |
  | Foco | anel tracejado, `outline-offset` de 3 |
  | Desabilitado | 50%, sem sombra e sem movimento |
  | `prefers-reduced-motion` | sem `transform` e sem transição |

  "Sem queda de quadro" não foi medido: a animação usa só `transform` e `box-shadow`.
- **Ponte:** o comando `hoje(data) -> Encaixe` só chama `motor::encaixar` sobre o estado do banco.
  - O teste `tests/hoje.rs` chama o comando pelo IPC de teste do Tauri (`tauri::test`), com um banco temporário. A resposta é igual ao `encaixar` do núcleo serializado.
  - `app/src/bindings.ts` é gerado pelo tauri-specta 2.0.0-rc.30 a cada `cargo test` (`tests/bindings.rs`). O CI falha com `git diff --exit-code app/src/bindings.ts`.
  - O núcleo ganhou a feature opcional `specta` (derive de `specta::Type` em `Encaixe`, `Aviso`, `Tarefa`, `MateriaId` e `AssuntoId`), mais `Serialize` em `Encaixe` e `Aviso`.
- **Tela ligada ao banco (2026-12-15, tarefa 5b):**
  - **Comandos:**
    - `hoje(data)` passou a devolver as tarefas do dia com nomes (`TarefaDoDia`, de `Banco::dia`, que relê o banco e chama `motor::dia`). O `Encaixe` só tinha ids.
    - Entraram `versao_dados`, em texto (o specta não exporta `i64`), e `desfazer`, que diz se havia o que desfazer.
  - **Atualização da tela:** a interface consulta `versao_dados` a cada 500 ms e relê o dia quando ele muda. É o único efeito da tela.
  - **Plano de exemplo:**
    - Com o banco vazio, o app grava o plano de exemplo de `bosco_nucleo::exemplo` num lote que dá para desfazer. Para isso entrou a operação `DefinirPlano`, com inversa: datas, fases e tempo livre. **Mudou em 2026-12-18 (decisão do dono):** o app instalado começa vazio; o plano de exemplo ficou só para os testes e o `exemplo.html`.
    - O teste visual abre `exemplo.html`, com os dados do FigCraft. Os nomes de matéria e assunto vêm de `app/src/telas/semente.json`, gerado do mesmo plano de exemplo.
- **Build:** `pnpm tauri build --no-bundle` compila no Linux (release, 2 min 40 s): `target/release/bosco-app`. O instalador fica para a tarefa 7.
- **Linhas** (sem linhas em branco e sem comentários): 1.092 no total.
  - Interface: 860 linhas, das 1.092. `Hoje.tsx` tem 144, `Hoje.module.css` 186, `Tarefa` 66 + 110 de CSS e `Bloco` 51 + 88 de CSS.
  - Ponte em Rust: 29 em `lib.rs`, mais 86 de teste.
- **Licenças (decisão do dono, 2026-12-15):** a MPL-2.0 é aceita só nos 5 crates que o Tauri traz.
  - Os crates: `cssparser`, `cssparser-macros`, `dtoa-short` e `selectors` (via `tauri-utils` → `kuchikiki`) e `option-ext` (via `dirs`).
  - Entram como exceção por crate em `[licenses] exceptions` do `deny.toml`, sem pôr a MPL-2.0 na lista geral.
  - O `cargo deny` está verde e sem nada ignorado, e o `chrono` continua fora (`cargo tree -i chrono --target all` vazio).
- **CSP (rodada 1):** a CSP do `tauri.conf.json` deixou de ser `null`.
  - É `default-src 'self'`, com `connect-src ipc: http://ipc.localhost` para o IPC do Tauri 2, `img-src 'self' data:`, `font-src 'self'` e `style-src 'self'`.
  - O `'unsafe-inline'` ficou só em `style-src-elem` e `style-src-attr`, porque o Mantine põe `<style>` e `style="--var"` em tempo de execução. Os scripts continuam só `'self'`.
  - O `vite preview` serve a mesma CSP, lida do `tauri.conf.json`, então o teste visual roda debaixo dela, sem nenhuma violação no console.
  - O app buildado abriu no Linux (WebKitGTK) com estilos, fonte e ícones. O IPC sob a CSP não foi exercitado, porque a tela ainda não chama o `hoje`.
- **Leitura honesta:** os dois critérios passaram no Linux: fidelidade (< 2%) e ajustes forçados (1, longe do limite de 10). Pelo critério, o ADR-006 (Mantine) se sustenta. Falta o número no Windows.

## Spike 5: instalar e rodar no Windows da cliente (2026-12-18)
- **Instalação:** o instalador sem assinatura do CI instalou, abriu, gravou e reabriu no Windows do dono e no da cliente. Não pediu WebView2. O aviso do Windows não apareceu, porque o arquivo não veio pelo navegador; o dono decidiu não testar por esse caminho.
- **Memória:** Windows 11 da cliente (4 GB), instalador do run 50339765283, plano ENEM Medicina importado (`bosco-mcp --importar`), conector ligado, ~10 min de uso.
  - **138 MB** de memória privada (`WorkingSetPrivate`, a coluna Memória do Gerenciador de Tarefas) em 8 processos: o app, os `msedgewebview2.exe` filhos dele e o `bosco-mcp`.
  - O conjunto de trabalho inteiro (`WorkingSet64`) deu 442 MB. Ele conta uma vez por processo as bibliotecas que a WebView2 compartilha, por isso não é a medida do critério.
- **Leitura honesta:** passou na meta de < 250 MB, com folga. O ADR-001 (Tauri) se sustenta. Foi uma medida só, num momento só, sem acompanhar o pico durante os 10 minutos.

## Respondido pelo dono (2026-12-14)
Computador da cliente: Ryzen 3, 4 GB, Windows. Prioridade: código confiável gerado pelo Claude Code, sem precisar auditar. Prazo de janeiro: não importa. Backup: arquivo exportado. Instalador: sem assinatura.

Related: [ADRs](adr/INDEX.md)
