---
title: "Spikes da stack"
date: 2026-12-14
tags: [stack, spikes]
status: proposta
---

# Spikes da stack

Código descartável, só depois da aprovação do dono. Cada spike tem de 1 a 2 dias e um critério objetivo.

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
- **Testes:** 7 em `tests/oplog.rs`, todos verdes no Ubuntu (7 s em debug, quase tudo no `mil_operacoes` e no proptest): importar 44 assuntos, fechar, reabrir e desfazer volta ao estado **idêntico**; 1.000 lotes desfeitos voltam ao estado vazio; `MarcarFeita` deixa 1 lote no histórico; o banco abre e grava em `<tmp>/Conceição/bosco.db`; duas conexões no mesmo arquivo não perdem a escrita uma da outra; um banco do esquema 1 abre no esquema 2 com os dados e o histórico. Windows (CI): aguarda push do dono.
- **Propriedade:** `aplicar_e_desfazer_volta_igual` (256 casos) confere o estado depois de **cada** desfazer e de cada refazer, e que um lote inválido é recusado inteiro. Conferido por mutação: trocar a inserção em ordem por `push` faz o teste falhar (comparar só o estado inicial com o final não pegava).
- **Linhas:** `banco.rs` 186 + `operacoes.rs` 79, sem linhas em branco e sem comentários (239 + 102 no total).
- **Decisões:** o estado vai inteiro em JSON numa linha da tabela `estado`, relido do banco logo depois do `BEGIN IMMEDIATE` e gravado na mesma transação do lote; o estado em memória é só cache (atalho do spike; as tabelas do modelo vêm no Plano 2). O esquema 2 só acrescenta `operacao.desfeita`, que o refazer usa. A ordem da fila e das feitas é a do id e a da tarefa; é ela que devolve um item removido ao lugar certo ao desfazer, e por isso uma futura `MoverAssunto` vai exigir que `CriarAssunto` leve a posição. Entrou a variante `DesmarcarFeita`, a inversa de `MarcarFeita`. O `Plano` ganhou `Default` (o estado vazio). Dependência nova: `rusqlite` com `bundled`; `cargo deny` verde.
- **Comparação:** o "hash do estado" é a igualdade do `Plano` (`PartialEq`), sem crate de hash.

## Respondido pelo dono (2026-12-14)
Computador da cliente: Ryzen 3, 4 GB, Windows. Prioridade: código confiável gerado pelo Claude Code, sem precisar auditar. Prazo de janeiro: não importa. Backup: arquivo exportado. Instalador: sem assinatura.

Related: [Brainstorm](BRAINSTORM.md) · [ADRs](adr/INDEX.md)
