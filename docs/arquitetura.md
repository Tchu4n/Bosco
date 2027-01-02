---
title: Arquitetura
date: 2026-12-24
tags: [arquitetura, codigo]
aliases: [Mapa do código]
---

# Arquitetura

Como o código do Bosco é dividido, o que acontece num clique e onde mexer. As regras do que o app faz estão em [Sistema](sistema/INDEX.md); o porquê das escolhas, nos [ADRs](stack/adr/INDEX.md); para abrir e testar, veja [Como rodar](como-rodar.md).

## As partes

```mermaid
flowchart TB
    subgraph PC[Computador da pessoa]
        subgraph APP[App Bosco, um processo do Tauri]
            UI[Interface<br/>app/src<br/>React 19 e Mantine 9]
            PONTE[Ponte<br/>app/src-tauri<br/>comandos do Tauri]
            N1[Núcleo<br/>crates/bosco-nucleo]
            UI -->|comandos de bindings.ts| PONTE --> N1
        end
        subgraph CON[Conector da IA, outro processo]
            MCP[crates/bosco-mcp<br/>ferramentas MCP]
            N2[Núcleo<br/>a mesma crate]
            MCP --> N2
        end
        IA[IA da pessoa<br/>Claude, Antigravity] -->|MCP por stdio| MCP
        DB[(bosco.db<br/>SQLite em modo WAL)]
        LOG[Registro de erros<br/>crates/bosco-registro]
        N1 --> DB
        N2 --> DB
        PONTE -.-> LOG
        MCP -.-> LOG
    end
```

Não há servidor nem conta: tudo roda no computador da pessoa.

| Parte | O que faz | O que nunca faz |
|---|---|---|
| **Interface** (`app/src`) | desenha o que recebe, formata texto e data, chama comandos | calcular regra de negócio |
| **Ponte** (`app/src-tauri/src/lib.rs`) | converte, chama o núcleo, registra a falha e a devolve como texto ou código | decidir algo sobre o plano |
| **Núcleo** (`crates/bosco-nucleo`) | todas as regras, o motor, as operações e o banco | ler o relógio nas regras: o dia e a hora entram por parâmetro (só o carimbo de hora do Histórico lê) |
| **Conector** (`crates/bosco-mcp`) | expõe à IA algumas operações do núcleo | gravar fora das operações |
| **Registro** (`crates/bosco-registro`) | grava erros em arquivo, sem o conteúdo da pessoa ([Diagnóstico](sistema/diagnostico.md)) | enviar algo pela rede |

## O caminho de um clique

Exemplo: marcar uma tarefa como feita no Hoje.

```mermaid
sequenceDiagram
    actor P as Pessoa
    participant T as Tela Hoje<br/>hoje-do-banco.ts
    participant C as Ponte<br/>marcar_feita
    participant B as Núcleo<br/>banco.rs
    participant O as Núcleo<br/>operacoes.rs
    participant E as Núcleo<br/>motor.rs
    participant D as bosco.db
    P->>T: clica na caixa da tarefa
    T->>C: marcarFeita(tarefa, agora)
    C->>B: aplicar_montando
    B->>D: abre a transação IMMEDIATE e relê o plano
    B->>O: quais operações este clique gera?
    O-->>B: MarcarFeita, o dia completo se fechou, e os dias passados já respondidos
    B->>D: grava o lote com as inversas e o plano novo
    B-->>C: gravou
    C-->>T: pronto
    T->>C: hoje(agora)
    C->>B: relê o plano
    B-->>C: o plano
    C->>E: que dia é este?
    E-->>C: tudo encaixado de novo
    C-->>T: o dia já calculado
    T-->>P: tarefa riscada e aviso com Desfazer
```

Cinco ideias explicam o resto do código:

1. **O encaixe não é guardado.** O banco tem o plano (filas, grade, mudanças, o que foi feito). Em que dia cada assunto cai é recalculado pelo [motor](sistema/motor.md) a cada leitura. A exceção é a **tarefa presa**, que guarda o dia e o bloco (tabela `agendada`).
2. **Toda mudança é um lote de operações, cada uma com a sua inversa.** Desfazer aplica as inversas. O lote grava inteiro ou não grava ([Operações](sistema/operacoes-desfazer-ia.md)).
3. **O que vai ser gravado é decidido dentro da transação**, com o plano relido. A IA pode ter gravado um instante antes.
4. **A prévia e a gravação saem da mesma função** na Semana (`semana::lote`, chamada pela prévia em `alcances` e pela gravação em `mudar`), na fila (`fila::mudar`), na rotina (`rotina::mudar`), nos blocos (`horarios::mudar`) e nas datas (`datas::mudar`). No dia livre são duas entradas com o mesmo miolo (`Montagem::lote` e `com_efeito`): `dia_livre::ler`, a prévia, tira a escolha que não vale e segue; `dia_livre::mudar`, a gravação, recusa. O efeito mostrado é o que será gravado.
5. **O bloco tem uma linha fixa na grade e uma posição em cada dia.** Os blocos mudam com data: de um dia em diante, pode haver um a mais ou a menos. A grade guarda a **linha**; as tarefas e as telas usam a **posição no dia**. Quem converte é o `motor.rs` (`linha_em`, `posicao_em`), e uma posição lida em outro dia aponta para o bloco errado.

## A IA grava com o app aberto

```mermaid
sequenceDiagram
    participant IA as IA
    participant M as bosco-mcp
    participant D as bosco.db
    participant C as Ponte e núcleo<br/>do app
    participant T as Tela aberta
    IA->>M: criar_assuntos(matéria, nomes, blocos)
    M->>D: grava um lote com autor IaMcp
    loop a cada 500 ms
        T->>C: versao_dados?
        C->>D: PRAGMA data_version
    end
    C-->>T: mudou
    T->>C: relê a tela pelos mesmos comandos
```

- `versao_dados` é o `PRAGMA data_version` do SQLite: só muda quando **outra** conexão grava. Por isso a tela relê por conta própria depois das gravações dela.
- Os dois processos gravam no mesmo arquivo; quem chega depois olha a cada 5 ms, por até 5 s ([ADR-004](stack/adr/ADR-004-mcp-local.md)).
- As ferramentas de hoje são quatro: `listar_materias`, `listar_assuntos`, `criar_assuntos` e `desfazer_ultimo`.

## Mapa do núcleo

`crates/bosco-nucleo/src/`:

| Arquivo | O que tem | Regra |
|---|---|---|
| `modelo.rs` | os tipos do plano, com os nomes do glossário | [Modelo de dados](sistema/modelo-de-dados.md), [Glossário](sistema/glossario.md) |
| `motor.rs` | o encaixe, a previsão, o tempo livre e o Hoje | [Motor](sistema/motor.md) |
| `operacoes.rs` | cada operação, a inversa dela e os lotes prontos | [Operações](sistema/operacoes-desfazer-ia.md) |
| `banco.rs` | abrir, migrar, gravar lote, desfazer e refazer | [ADR-003](stack/adr/ADR-003-dados-sqlite-oplog.md) |
| `tabelas.rs` | plano em memória ⇄ tabelas do SQLite | [Modelo de dados](sistema/modelo-de-dados.md) |
| `semana.rs` | a tela Semana, a troca de célula e de dias, simulado, folga e dia de revisão | [Edição em níveis](sistema/edicao-em-niveis.md) |
| `ontem.rs` | a janela "Ficou de ontem" | [Dia e tarefas](sistema/dia-e-tarefas.md#fim-do-dia-com-tarefa-aberta) |
| `lembretes.rs` | Pendências: a vez, os cartões, o sino, as questões do Hoje e os lotes de salvar, marcar e apagar. O motor não lê lembretes | [Pendências e notificações](sistema/pendencias-notificacoes.md) |
| `revisao.rs` | o que revisar em cada bloco, as respostas, os intervalos e a conta de quando um assunto volta. O motor não lê revisões | [Revisão](sistema/revisao.md) |
| `simulados.rs` | as categorias, os registros, as linhas da tabela, o resultado das listas, a evolução e o nome sugerido. O motor não lê simulados | [Simulados](sistema/simulados-e-provas.md) |
| `mes.rs` | o calendário do botão "Mês" | [Dia e tarefas](sistema/dia-e-tarefas.md#dia-completo) |
| `configuracao.rs` | as pílulas do topo e o cartão "Cursos e filas" | [Mapa das telas](design/mapa-telas.md) |
| `dia_livre.rs` | o que cabe num dia livre, o lote de tarefas presas e o efeito | [Estudar num dia livre](sistema/dia-e-tarefas.md#estudar-num-dia-livre) |
| `fila.rs` | reordenar, criar, editar, apagar e importar assuntos | [Motor](sistema/motor.md#mexer-na-fila-com-o-dia-em-andamento) |
| `rotina.rs` | perfil, matérias (criar, editar, apagar), Grade semanal e "Quando termina" | [Motor](sistema/motor.md#mudar-a-grade-pela-configuração), [Edição em níveis](sistema/edicao-em-niveis.md#configuração--grade-semanal) |
| `horarios.rs` | os blocos, os dias de estudo e o tempo livre depois do Começar, com a data em que passam a valer | [Edição em níveis](sistema/edicao-em-niveis.md), [Motor](sistema/motor.md) |
| `datas.rs` | o nome, o início, a data limite e a reta final do plano | [Plano, fases e eventos](sistema/plano-fases-eventos.md#mudar-o-nome-as-datas-e-a-reta-final) |
| `historico.rs` | as linhas do Histórico e o desfazer de uma só | [Operações](sistema/operacoes-desfazer-ia.md#desfazer-uma-linha-do-histórico) |
| `rascunho.rs`, `modelos.rs` | o assistente inicial e os padrões do ENEM e do zero | [Assistente inicial](sistema/assistente-inicial.md) |
| `exemplo.rs` | o plano de exemplo dos testes | |

## Mapa da interface

`app/src/`:

| Onde | O que tem |
|---|---|
| `main.tsx` | monta o app e liga as telas |
| `bindings.ts` | os comandos e tipos, **gerados** do Rust a cada `cargo test` |
| `telas/escolher-tela.ts`, `telas/navegacao.ts` | qual tela aparece e o que o menu faz |
| `telas/*-do-banco.ts` | a loja de cada tela: chama os comandos, relê e formata. As janelas de `modais/` e o assistente (`gravador.ts`) chamam alguns comandos direto |
| `telas/HojeDoBanco.tsx`, `SemanaDoBanco.tsx` e parecidas | ligam a loja à tela |
| `telas/PendenciasContexto.tsx` | os lembretes para qualquer tela: a leitura, marcar e apagar, o painel do sino (`componentes/Sino.tsx`) e o lugar único dos avisos |
| `telas/linha-focada.ts` | o foco de uma lista de linhas (Pendências e as questões do Hoje): volta à linha quando o que estava focado sai da tela |
| `telas/Casca.tsx` | o menu lateral e a barra de cima, comuns às telas (o assistente não usa) |
| `telas/Hoje.tsx`, `Semana.tsx`, `Pendencias.tsx`, `Simulados.tsx`, `Configuracao.tsx`, `HojeVazio.tsx` | as telas |
| `telas/assistente/`, `telas/modais/` | o assistente inicial e as janelas |
| `telas/frases-*.ts` | os textos montados a partir do que o núcleo calculou (`frases.ts`, sem hífen, é a lista de citações do dia) |
| `componentes/` | peças reaproveitadas (bloco, tarefa, menus, botões, calendário). No Hoje, as questões do bloco de Revisão estão em `QuestoesDoBloco.tsx`, e os assuntos para revisar, em `RevisoesDoBloco.tsx`. `CartaoRevisao.tsx` é o cartão dos intervalos, na Configuração. `GraficoDeAcertos.tsx` é o gráfico de Simulados |
| `dicas/` | as explicações: `textos.ts` (todos os textos), `Palavra.tsx` (a palavra marcada e a pilha de caixas do Esc) e `AjudaDaTela.tsx` (o "?" da tela). [Desenho](specs/2026-12-27-dicas-design.md) |
| `tema/` | o tema, **gerado**: as cores vêm de `docs/design/tokens.dtcg.json`; raios e fontes, de `app/scripts/gerar-tema.ts` |
| `exemplo*.tsx` | páginas com dados falsos, só para os testes no navegador |

## Onde mexer

| Para | Comece em | E também |
|---|---|---|
| mudar uma regra | a nota em `docs/sistema/` | o arquivo do núcleo e o teste dele em `crates/bosco-nucleo/tests/` |
| criar uma mudança que a pessoa faz | `operacoes.rs`: a operação, a inversa, `validar` e `aplicar` | `historico.rs` (se dá para desfazer sozinha), `telas/frases-do-historico.ts` (a linha) e o teste sorteado de aplicar e desfazer. Operação nova no histórico sobe a versão do banco, para um conector antigo recusar em vez de desfazer errado ([No banco](sistema/modelo-de-dados.md#no-banco)) |
| criar um comando para a tela | `app/src-tauri/src/lib.rs` e a lista em `construtor()` | `cargo test` regenera `bindings.ts` |
| guardar um dado novo | uma migração **nova** em `banco.rs` | `modelo.rs`, `tabelas.rs`; nunca editar migração já entregue |
| mudar uma tela | [Handoff](design/HANDOFF.md) e a imagem em `docs/design/telas/` | a loja `*-do-banco.ts` e o teste em `app/tests/` |
| mudar uma cor | o gerador do design, fora do repositório | `pnpm tema` |
| mudar uma explicação, ou uma regra que ela conta | `app/src/dicas/textos.ts` | a tabela do [desenho das dicas](specs/2026-12-27-dicas-design.md); `textos.test.ts` confere tamanho e se toda palavra é alcançável |
| mudar uma medida | o `.module.css` da peça; raio e fonte, em `app/scripts/gerar-tema.ts` | o teste visual da tela |
| criar uma tela ou um item de menu | `telas/Casca.tsx`, `escolher-tela.ts` e `navegacao.ts` | a loja da tela |
| criar uma recusa ("não dá para fazer isso") | a variante em `Erro`, em `banco.rs` | a frase dela na tela |
| dar uma ferramenta nova à IA | `crates/bosco-mcp/src/main.rs` | a operação precisa existir no núcleo |

## Os testes

| Onde | O que prova |
|---|---|
| `crates/bosco-nucleo/tests/` | as regras; com planos sorteados, que nada some e que desfazer volta ao estado idêntico |
| `crates/bosco-mcp/tests/` | o conector como processo de verdade |
| `app/src-tauri/tests/` | os comandos; também gera `bindings.ts` e `telas/semente.json` |
| `app/src/**/*.test.ts(x)` | as lojas, as frases e os componentes, sem navegador |
| `app/tests/*.spec.ts` | a interface num navegador; `visual.spec.ts` e `historico.spec.ts` comparam com as imagens do design |
| `crates/bosco-registro/tests/`, `app/scripts/*.test.ts` | o registro de erros; o gerador do tema |
| `cargo bench -p bosco-nucleo` | o tempo do encaixe (à mão, não roda no CI) |

Related: [Índice](INDEX.md) · [Como rodar](como-rodar.md) · [Sistema](sistema/INDEX.md) · [ADRs](stack/adr/INDEX.md)
