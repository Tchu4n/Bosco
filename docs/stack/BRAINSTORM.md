---
title: "Brainstorm: escolha da stack"
date: 2026-12-14
tags: [stack, arquitetura, decisao]
status: concluído (a decisão está em decisoes/2026-12-14-stack.md)
---

# Brainstorm: escolha da stack

Fase 3 do [workflow](../workflow.md). Somente exploração: nada instalado, nenhum projeto criado. Fontes lidas: [Sistema](../sistema/INDEX.md), [decisões](../decisoes/INDEX.md), specs dos assistentes, [DESIGN.md v2](../design/DESIGN.md), tokens (`tokens.dtcg.json`, `tokens.css`) e o arquivo do FigCraft (84 telas, 265 componentes, lido por `figcraft-cli`; não é Figma).

**Não consegui acessar:** o computador da cliente (sistema operacional, memória) e o perfil exato de quem vai programar. As premissas estão na seção 8.

## 1. Resumo executivo

O Bosco é um **app de computador, local, sem conta**, com uma IA externa ligada por **conector MCP local**. Quase todo o risco está em três peças: o **motor de reorganização** com previsão instantânea, a **camada única de operações com desfazer universal**, e o **processo MCP**, que mexe nos mesmos dados com o app aberto. A interface (Mantine, React) já está decidida e cabe em qualquer uma das opções.

> [!NOTE]
> **Revisado:** com as respostas do dono (computador de 4 GB e prioridade em código confiável sem auditoria), a recomendação passou a ser **Tauri 2 + núcleo em Rust**. Ver a seção 9.

**Recomendação original (confiança média):** **Electron + React + Mantine**, com o motor e as operações num **pacote TypeScript puro**, usado pelo app e pelo servidor MCP, e **SQLite** local com um registro de operações (op log). Ela vence porque uma só linguagem roda a interface, o motor e o MCP, e porque o Chromium embutido desenha a identidade igual em todo sistema.

**A segunda colocada está perto:** um servidor local em TypeScript que abre no navegador. Ela perde na sensação de app e na distribuição. **Tauri** seria a escolha se o app pesado ou o aprendizado de Rust pesarem mais que a velocidade até o primeiro uso.

**O que mudaria a recomendação:** um computador da cliente com pouca memória, um spike de MCP mostrando que dois processos no mesmo SQLite não funcionam bem, ou a decisão de priorizar Rust.

## 2. Requisitos (com citação)

### Funcionais
| ID | Requisito | Citação |
|---|---|---|
| RF-01 | Motor encaixa assuntos das filas nos blocos | "O motor encaixa o próximo assunto de cada fila nos blocos daquela matéria, dia após dia, até o próximo evento relevante." ([motor.md](../sistema/motor.md), Ideia) [Fato] |
| RF-02 | Previsão antes de salvar | "Antes de salvar um assunto, importar um cronograma ou aplicar uma edição, a tela mostra o efeito na previsão" (motor.md, Regras, 6) [Fato] |
| RF-03 | Passado imutável | "O passado não muda: o feito fica com a data em que foi feito." (motor.md, Regras, 2) [Fato] |
| RF-04 | Camada única de operações | "Toda mudança no plano, venha da tela ou da IA, passa por uma **camada única de operações**." ([operacoes-desfazer-ia.md](../sistema/operacoes-desfazer-ia.md)) [Fato] |
| RF-05 | Desfazer universal, lote = um passo | "Um **lote** (importação, pedido à IA) é desfeito de uma vez, como um passo só." (idem) [Fato] |
| RF-06 | Recálculo não é passo | "O recálculo não é um passo próprio do histórico: desfazer a ação desfaz o recálculo junto." (motor.md, 5) [Fato] |
| RF-07 | IA mexe só nos dados | "manipula os dados do app, nunca o código." (operacoes-desfazer-ia.md) [Fato] |
| RF-08 | Conector MCP local | "Ligação por **conector MCP local**: a IA, no computador, conversa com o Bosco no mesmo computador." ([spec IA](../specs/2026-12-14-assistente-ia-design.md), Restrições) [Fato] |
| RF-09 | Importar cronograma | "entrada por lista colada ou por arquivo (planilha, texto ou PDF)" ([mapa](../design/mapa-telas.md)) [Fato] |
| RF-10 | Cronômetro grava sozinho; tela cheia | "grava o tempo sozinho, comparando com a meta de tempo da categoria"; "um botão no cronômetro abre o tempo em tela cheia" ([simulados-e-provas.md](../sistema/simulados-e-provas.md)) [Fato] |
| RF-11 | Lembretes ao abrir | "Os lembretes aparecem ao abrir o app." ([pendencias-notificacoes.md](../sistema/pendencias-notificacoes.md)) [Fato] |
| RF-12 | Um plano ativo; modelos | "Um plano ativo por vez"; "\"Salvar como modelo\" guarda a estrutura … sem o progresso." ([plano-fases-eventos.md](../sistema/plano-fases-eventos.md)) [Fato] |
| RF-13 | Rascunho do assistente | "Fechar no meio guarda o rascunho; ao abrir o Bosco de novo, o assistente volta no passo em que parou" ([spec assistente](../specs/2026-12-13-assistente-configuracao-design.md)) [Fato] |

### Não funcionais
| ID | Requisito | Citação ou origem |
|---|---|---|
| RNF-01 | Só computador | "O Bosco é só para o computador." ([decisão 2026-12-14](../decisoes/2026-12-14-eventos-reta-final-tempo-livre.md)) [Fato] |
| RNF-02 | Local, sem conta | "Sem conta nem login: o Bosco funciona local." (spec assistente, Restrições) [Fato] |
| RNF-03 | Interface Mantine (React) | "Mantine é React para web. O app de desktop … precisa[m] rodar a mesma interface web" ([decisão Mantine](../decisoes/2026-12-08-mantine.md)) [Fato] |
| RNF-04 | Resoluções de 720p a 4K, 16:9 | dito pelo dono em 2026-12-14 ([auditoria](../design/auditoria/AUDITORIA.md), A-23) [Fato] |
| RNF-05 | Acessibilidade: foco, alvos de 24, contraste AA | [DESIGN.md](../design/DESIGN.md), regras da auditoria [Fato] |
| RNF-06 | Movimento reduzido | "com `prefers-reduced-motion`, nada se desloca" (DESIGN.md, Para o código) [Fato] |
| RNF-07 | Prazo do núcleo | "primeiro o núcleo (cronograma + reorganização + lembretes), pronto para o início do plano em jan/2027" ([workflow](../workflow.md)) [Fato]; ainda válido? → pergunta 3 |
| RNF-08 | Privacidade (LGPD) | Não há regra escrita. [Inferência] Dados ficam no computador e só saem pela IA que a própria pessoa liga; isso precisa estar claro no assistente de IA |
| RNF-09 | Fuso e horário | Não há regra escrita. [Hipótese] Horário local do computador, sem troca de fuso |

### Dados (resumo de [modelo-de-dados.md](../sistema/modelo-de-dados.md))
Plano, Fase, Evento, Matéria, Fila e Assunto, Grade e Bloco, Tarefa, Meta, Pendência, Categoria de simulado e Simulado, Operação (histórico). Volume de referência: o preset ENEM Medicina tem 8 matérias e cerca de 640 itens de fila ([preset](../presets/enem-medicina.md)) [Fato]. Esse volume é pequeno para qualquer banco [Inferência].

### Lacunas nas regras
- A [decisão Mantine](../decisoes/2026-12-08-mantine.md) pede cores em escalas de 10 tons, mas os tokens v2 são valores únicos. Falta a regra de geração das escalas (ADR-005).
- A decisão de desfazer ainda fala em histórico "entre computador e celular": isso é obsoleto (celular fora do plano).
- O que acontece se a IA e a pessoa editam o mesmo dado ao mesmo tempo? Não há regra (spike 3).
- Backup e exportação dos dados: não há regra (pergunta 4).

## 3. As partes difíceis

| # | Parte | Por que é difícil | O que a stack precisa ter |
|---|---|---|---|
| D1 | Motor e previsão | Encaixe em cascata por fila, fases com herança, tempo livre, eventos; a previsão roda a cada edição, antes de salvar | Lógica pura, determinística, muito testada, rodando **no mesmo código** para a interface e para o MCP |
| D2 | Operações e desfazer universal | Cada operação precisa de inversa; lotes viram um passo; o recálculo não entra; o histórico sobrevive a fechar o app | Banco com transação, op log persistente, e o núcleo como única porta de escrita |
| D3 | MCP local com o app aberto | A IA abre **outro processo** (stdio) que escreve nos mesmos dados; a interface precisa ver a mudança e o desfazer precisa valer | SDK MCP oficial, SQLite com acesso concorrente (WAL) ou o processo MCP falando com o app aberto |
| D4 | Fidelidade visual | Contorno navy grosso, sombras sólidas, Nunito, foco tracejado, animação de "tecla"; de 720p a 4K | Motor de render previsível e tokens → variáveis CSS → tema Mantine |
| D5 | Importar arquivos e distribuir | PDF e planilha precisam de bibliotecas de leitura; o app precisa de instalador, atualização e uma porta para o assistente de IA gravar o conector | Ecossistema JS (leitura de PDF e planilha) e um empacotador com atualização |

## 4. Critérios e pesos

| Critério | Peso | Por quê |
|---|---|---|
| C1 Um só código para motor, interface e MCP | 18 | D1 a D3: duplicar o motor em duas linguagens é a falha mais cara |
| C2 Curva para quem programa (base web, apoio do Claude Code) | 14 | uma pessoa só |
| C3 Fidelidade visual e render igual nos sistemas | 12 | D4, identidade forte |
| C4 Velocidade até o núcleo utilizável | 12 | RNF-07 |
| C5 MCP oficial e maduro na linguagem | 10 | D3 |
| C6 Dados locais robustos (SQLite, transação, backup) | 8 | D2 |
| C7 Distribuição: instalador, atualização, configurar o conector | 8 | D5, assistente de IA |
| C8 Testabilidade do núcleo | 7 | D1, D2 |
| C9 Peso do app (disco e memória) | 6 | computador da cliente desconhecido |
| C10 Alinhamento com o que se quer aprender (React, Java, Rust) | 5 | interesse declarado |

Os pesos foram fixados antes das notas. Sensibilidade calculada por script: com C1 = 9 e C9 = 15 (peso do app mais importante que o código único), **S3 passa à frente** (82,6 × S1 80,0 × S2 72,4). Então C1 e C9 decidem entre S1 e S3. O Tauri só vence se o peso de aprender Rust (C10) passar de cerca de 50, num total renormalizado.

## 5. Três stacks distintas

| Camada | S1 · Electron (Node + Chromium) | S2 · Tauri 2 com núcleo em Rust | S3 · Servidor local + navegador |
|---|---|---|---|
| Interface | React 19 + Mantine 9 no Chromium embutido | React 19 + Mantine 9 na webview do sistema | React 19 + Mantine 9 no navegador da pessoa |
| Tokens | DTCG → variáveis CSS → tema Mantine | igual | igual |
| Estado | TanStack Query sobre IPC | igual, sobre comandos Tauri | igual, sobre HTTP local |
| Núcleo (motor + operações) | pacote TS puro, no processo principal | crate Rust no backend | pacote TS puro, no servidor |
| Banco | SQLite (better-sqlite3 ou `node:sqlite`) | SQLite (rusqlite ou plugin sql) | SQLite (`bun:sqlite`) |
| Auth | nenhuma | nenhuma | nenhuma (porta só em localhost) |
| MCP | processo Node stdio com o SDK TS oficial, usando o mesmo pacote | binário Rust com rmcp, usando a mesma crate | o próprio servidor expõe MCP (HTTP local); shim stdio para quem exige |
| Lembretes | ao abrir; bandeja e notificação nativas opcionais | ao abrir; plugin de notificação e autostart | só com a aba aberta |
| Distribuição | electron-builder + atualização automática | bundler do Tauri + plugin de atualização | executável único (`bun build --compile`) que abre o navegador |
| Testes | Vitest (núcleo), Playwright (telas) | cargo test (núcleo), Vitest + Playwright | Vitest, Playwright |
| CI | GitHub Actions, matriz Windows e Linux | igual | igual |

### Debate

**S1 · Electron**
- **Tese:** uma linguagem do motor ao MCP, e render idêntico em todo sistema.
- **Premissa central:** o peso do Chromium (disco e memória) não incomoda no computador da cliente.
- **A favor:** SDK MCP TypeScript oficial, com v2 estável e a linha 1.x mantida [Fato]. Suporte às 3 últimas versões, uma nova a cada ~8 semanas [Fato]. better-sqlite3 mantido, com prebuilds para Electron 39+ [Fato]. Mantine 9 exige React 19 [Fato].
- **Onde falha:**
  - D3, se o MCP e o app escreverem ao mesmo tempo sem aviso: a interface fica velha. Mitigação: o MCP fala com o app aberto e só abre o banco direto com o app fechado (spike 3).
  - C9, num computador antigo com 4 GB [Hipótese].
  - Módulo nativo do SQLite quebrando a cada versão do Electron; `node:sqlite` evitaria isso, mas o status estável no Node embutido não foi confirmado.

**S2 · Tauri 2 com núcleo em Rust**
- **Tese:** app leve, núcleo rápido e seguro em Rust, e aprender Rust no caminho.
- **Premissa central:** vale escrever o motor em Rust, e a previsão a cada edição atravessa o IPC sem atraso.
- **A favor:** instaladores muito menores em comparações de terceiros (8,6 MB × 244 MB num caso) [Fato, fonte de terceiros]. Plugins oficiais de SQL, notificação e autostart [Fato]. rmcp é o SDK Rust oficial, linha 3.x [Fato, com versões conflitantes entre fontes].
- **Onde falha:**
  - D4: três webviews (WebKitGTK no Linux, WebView2 no Windows) que podem divergir em CSS e composição [Fato, qualitativo]. As sombras sólidas e o foco tracejado precisam ser testados em cada uma.
  - C2: Rust para quem está no 3º semestre, com o prazo de jan/2027 [Inferência].
  - Variante "núcleo em TS na webview": o MCP, em outro processo, não teria como rodar o motor sem embutir um runtime JS. O motor ficaria duplicado, e é a falha que C1 pune.

**S3 · Servidor local + navegador**
- **Tese:** o mais simples possível. Um processo TS com banco, núcleo e MCP, e a interface no navegador que a pessoa já usa.
- **Premissa central:** abrir no navegador é aceitável como "app".
- **A favor:** um processo só elimina D3, porque o MCP roda no mesmo lugar que escreve. `bun build --compile` gera um executável único, inclusive para Windows [Fato]. `bun:sqlite` funciona compilado [Fato].
- **Onde falha:**
  - "Aplicativo" que é aba do navegador: some entre as abas, sem ícone próprio de janela [Inferência].
  - Porta local ocupada ou bloqueada por antivírus [Hipótese].
  - Render varia com o navegador da pessoa: Firefox e Chrome diferem em detalhes de sombra e fonte [Hipótese].
  - O Claude pelo app (extensão `.mcpb`) usa stdio, e aí é preciso um shim [Inferência].

**Confronto**
- S1 e S3 concordam em C1 (tudo TS) e discordam em "um ou dois processos". A evidência que decide é o spike 3: se o MCP em processo separado conversar bem com o app aberto, S1 tem tudo de S3 e ainda é um app de verdade.
- S2 discorda de ambas em C1: o núcleo vira Rust, e a interface só vê o motor por IPC. A evidência que decide é o spike 1, medindo a previsão: se ela rodar em menos de 50 ms no Node, a vantagem de desempenho do Rust não muda nada para o usuário [Hipótese].
- A premissa de S1 (o peso não incomoda) contradiz a de S2 (o peso importa). Decide o computador da cliente (pergunta 1).

## 6. Matriz ponderada

Notas de 0 a 5; o total vai de 0 a 100 (soma de nota × peso ÷ 5).

| Critério (peso) | S1 Electron | S2 Tauri (Rust) | S3 Local + navegador |
|---|---|---|---|
| C1 (18) | 5: TS em tudo | 3: Rust no núcleo, TS na interface | 5: TS em tudo |
| C2 (14) | 4: web + Node | 2: Rust | 4: web + Node/Bun |
| C3 (12) | 5: um Chromium só | 3: três webviews | 4: depende do navegador |
| C4 (12) | 5: caminho mais conhecido | 2: núcleo em Rust do zero | 4: simples, mas sem shell pronto |
| C5 (10) | 5: SDK TS oficial | 4: rmcp oficial, versões confusas | 5: SDK TS, no mesmo processo |
| C6 (8) | 4: módulo nativo a reconstruir | 5: rusqlite | 5: `bun:sqlite` embutido |
| C7 (8) | 4: electron-builder + atualizador | 4: bundler + atualizador | 2: sem instalador nem atualização prontos |
| C8 (7) | 5: Vitest | 5: cargo test | 5: Vitest |
| C9 (6) | 1: Chromium junto | 5: webview do sistema | 4: executável único |
| C10 (5) | 3: React | 5: React + Rust | 3: React |
| **Total** | **87,2** | **68,8** | **84,4** |

**Pre-mortem: "em junho de 2027 o projeto travou". Por quê?**
1. O motor foi escrito antes de fechar as regras de borda (tempo livre × atraso × eventos) e cada correção quebrou outra. Prevenção: testes de regra primeiro (spike 1).
2. O desfazer foi feito como "snapshot do banco" e ficou lento ou corrompeu o histórico. Prevenção: op log com inversa (spike 2).
3. A IA escreveu com o app aberto e a interface ficou dessincronizada. Prevenção: spike 3.
4. Toda atualização do Electron quebrou o SQLite nativo. Prevenção: escolher o driver no spike 5.
5. A identidade foi refeita à mão em CSS e divergiu do FigCraft. Prevenção: tokens gerados do DTCG (ADR-005).
6. O escopo cresceu (simulados, gráficos, IA) antes do núcleo rodar em janeiro.

**Reversibilidade (custo de trocar depois)**
| Camada | Custo | Condição para ficar barato |
|---|---|---|
| Shell (Electron ↔ Tauri) | médio | o processo principal só faz ponte; nada de regra nele |
| Interface (React/Mantine) | alto | já decidido; não reabrir |
| Núcleo (motor + operações) | baixo, se for TS puro sem dependência do shell | pacote separado, testado por si |
| Banco (SQLite) | baixo a médio | acesso só pelo repositório do núcleo |
| MCP (SDK) | baixo | ferramentas MCP são uma camada fina sobre as operações |

## 7. Síntese

- **Recomendação:** **S1**, com três condições: o núcleo em pacote TS puro (ADR-002), o op log no SQLite (ADR-003) e o MCP como camada fina sobre as operações (ADR-004).
- **Confiança média.** Os spikes 1, 3 e 5 podem mudar o quadro.
- **O que mudaria a recomendação:**
  - computador da cliente fraco (C9 pesa mais): vai para **S3** (pela matriz) ou para **S2 em versão híbrida**, com o núcleo TS rodando num processo auxiliar, para não duplicar o motor;
  - o spike 3 falhar: **S3**, ou S1 com o MCP sempre passando pelo app;
  - prioridade alta para Rust: **S2**.
- **Contingência:** como o núcleo é TS puro, a troca S1 → S3 custa só o shell.

## 8. Premissas, lacunas e perguntas

**Premissas adotadas (corrija se estiverem erradas)**
- Quem programa: uma pessoa, estudante de ADS no 3º semestre, base web (The Odin Project), com apoio do Claude Code; quer aprender React, Next.js, Java e Rust.
- Infraestrutura: R$ 0 e nenhum servidor, porque o app é local.
- Desenvolvimento no Linux (o computador onde estou rodando é Linux) [Fato].
- A cliente usa Windows [Hipótese].

**Perguntas (só as que mudam a decisão)**
1. Qual o sistema e quanta memória tem o computador da cliente?
2. O que pesa mais: aprender Rust ou chegar mais rápido ao núcleo funcionando?
3. O núcleo ainda precisa estar pronto em janeiro de 2027?
4. Backup: basta um arquivo exportado, ou os dados devem ficar numa pasta sincronizada (Drive, OneDrive)?
5. Instalador assinado no Windows: assinatura custa dinheiro; sem ela, o Windows mostra um aviso na instalação. Aceitável?

Next.js ficou de fora: sem servidor web nem SEO, ele não resolve nada aqui [Inferência]. Java também ficou de fora: não verifiquei um SDK MCP Java oficial, e a JVM pesa no instalador. Não possuo dados suficientes no contexto para responder com precisão sobre o SDK Java.

## 9. Revisão com as respostas do dono (2026-12-14)

**Respostas**
- Computador da cliente: **Ryzen 3, 4 GB de memória, Windows** [Fato].
- O que pesa mais: a capacidade de o Claude Code gerar código limpo, eficiente e confiável, sem redundância, porque quem programa não tem como auditar o código [Fato].
- Prazo de janeiro de 2027: não importa mais. Backup: arquivo exportado basta. Instalador: sem assinatura [Fato].

**Pesos novos.** C2 vira "garantias automáticas de qualidade": quanto a linguagem e as ferramentas pegam erro sozinhas (tipos, compilador, lint, testes), já que ninguém audita. C9 (peso do app) sobe, por causa dos 4 GB. C4 (prazo) cai.

| Critério | Peso |
|---|---|
| C1 Um só código, sem lógica duplicada | 15 |
| C2 Garantias automáticas de qualidade | 20 |
| C3 Fidelidade no Windows da cliente | 10 |
| C4 Velocidade | 4 |
| C5 MCP | 8 |
| C6 Dados locais | 8 |
| C7 Distribuição (sem assinatura) | 5 |
| C8 Testabilidade | 8 |
| C9 Peso em 4 GB | 17 |
| C10 Aprendizado | 5 |

**Nova opção, S4 · Tauri + núcleo TS em processo local:** janela leve do Tauri e o núcleo TypeScript num executável auxiliar (`bun build --compile`), que é o dono dos dados e atende a tela e a IA.

| Critério | S1 Electron | S2 Tauri + Rust | S3 Local + navegador | S4 Tauri + TS em processo |
|---|---|---|---|---|
| C1 (15) | 5 | 4: a interface só desenha, o motor existe uma vez, em Rust | 5 | 5 |
| C2 (20) | 4: TS estrito pega muito, mas erro ainda escapa em tempo de execução | 5: o compilador e o clippy recusam código inseguro, nulo ou com caso esquecido [Inferência] | 4 | 4 |
| C3 (10) | 5 | 4: no Windows a webview é a WebView2, baseada no Chromium; no Linux de quem programa é a WebKitGTK, que difere | 4 | 4 |
| C4 (4) | 5 | 2 | 4 | 3 |
| C5 (8) | 5 | 4 | 5 | 5 |
| C6 (8) | 4 | 5 | 5 | 5 |
| C7 (5) | 4 | 4 | 2 | 3: um executável a mais, sem assinatura, pode chamar atenção do antivírus [Hipótese] |
| C8 (8) | 5 | 5 | 5 | 5 |
| C9 (17) | 1: Chromium inteiro numa máquina de 4 GB | 5 | 3 | 4 |
| C10 (5) | 3 | 5 | 3 | 3 |
| **Total** | **77,8** | **90,0** | **81,4** | **85,0** |

Sensibilidade: mesmo dando a Rust a mesma nota do TypeScript em C2, o S2 fica com 86,0 contra 85,0 do S4. A diferença entre os dois é pequena; o que separa S2 e S4 é o spike 1b.

**Recomendação revisada (confiança média): S2 · Tauri 2 + núcleo em Rust + React 19 + Mantine 9.**
- **Peso:** a janela usa a WebView2 que já vem no Windows, em vez de carregar um Chromium próprio [Fato: arquitetura]. O consumo exato em 4 GB precisa ser medido (spike 5).
- **Confiabilidade sem auditoria:** em Rust, o compilador funciona como o revisor que falta. Código com caso esquecido, nulo ou condição de corrida não compila [Inferência]. Com `clippy` no modo estrito e testes, o Claude Code recebe a correção na hora.
- **Sem lógica duplicada:** o motor e as operações existem uma vez, numa crate Rust, usada pelo app (comandos Tauri) e pelo conector da IA (binário com rmcp). A interface em TS só desenha e chama comandos.
- **Risco principal:** quem programa vê a WebKitGTK no Linux, e a cliente vê a WebView2 no Windows. A identidade precisa ser conferida numa máquina virtual Windows (spike 4).
- **Contingência:** S4, se o spike 1b mostrar que o Claude Code se sai pior em Rust do que em TS.

## Fontes
- [Electron: linha do tempo e suporte](https://electronjs.org/docs/latest/tutorial/electron-timelines) · [endoflife.date/electron](https://endoflife.date/electron)
- [Tauri 2.0 estável](https://v2.tauri.app/blog/tauri-20/) · [changelog do Tauri](https://v2.tauri.app/de/release/tauri/all-versions/) · [plugins do Tauri](https://v2.tauri.app/plugin/) · [tauri-plugin-sql](https://docs.rs/crate/tauri-plugin-sql/2.4.0)
- [Mantine 9.0](https://mantine.dev/changelog/9-0-0) · [Mantine 9.6](https://mantine.dev/changelog/9-6-0/)
- [SDK MCP TypeScript v2](https://ts.sdk.modelcontextprotocol.io/v2/) · [@modelcontextprotocol/sdk 1.32.2](https://app.unpkg.com/@modelcontextprotocol/sdk@1.32.2/files/README.md) · [rmcp 3.12.1](https://docs.rs/crate/rmcp/3.12.1)
- [node:sqlite (docs)](https://nodejs.org/download/release/v26.12.1/docs/api/sqlite.html) · [better-sqlite3 (Snyk)](https://security.snyk.io/package/npm/better-sqlite3)
- [Bun: executável único](https://bun.com/docs/bundler/executables)
- Comparações de terceiros: [Tauri vs Electron (gethopp)](https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4) · [issue de memória do Tauri](https://github.com/tauri-apps/tauri/issues/5889)

Related: [ADRs](adr/INDEX.md) · [Spikes](spikes.md) · [Índice](INDEX.md)
