---
title: Handoff do design para o código
date: 2026-12-14
tags: [design, v2, handoff, stack]
---

# Handoff do design para o código

> [!NOTE]
> **Situação em 2026-12-26:** o desenho cobre o app inteiro, mas só existem no código o assistente inicial, o Hoje, o Calendário (Semana e o botão Mês) e, na Configuração, Perfil, "Plano", "Blocos e dias", "Grade semanal", "Matérias e cores", "Cursos e filas" e "Histórico de alterações". O resto é o que vai ser construído: ver [Próximas fatias](../proximas-fatias.md).

Para quem constrói. Stack: [Tauri 2 + núcleo em Rust + React 19 + Mantine 9](../decisoes/2026-12-14-stack.md). Este documento junta o que já está decidido e completa o que faltava para programar sem adivinhar.

## Onde está cada coisa

| O quê | Onde | Use para |
|---|---|---|
| **Imagens das 84 telas** (1440 × 900) | [telas/](telas) | referência visual de cada tela; o nome do arquivo é o nome do frame. Em 2026-12-27, 22 delas foram exportadas de novo, de uma cópia do `.figcraft` sem as [frases soltas](../specs/2026-12-27-dicas-design.md); o arquivo-fonte ainda as tem. Em 2027-01-01, a tarefa do Hoje ganhou o botão de anotar questão errada no arquivo-fonte; nas 16 imagens do Hoje com tarefas, só a faixa do botão foi trocada. Para exportar de novo, a máquina precisa da Nunito itálica: sem ela, o lema do menu e a frase do Hoje saem sem itálico (aconteceu nas 22 de 2026-12-27) Em 2027-01-01, 12 do Hoje e a "Configuração — revisão" foram trocadas pelas da fatia [Revisão](mapa-telas.md#revisão-no-hoje), também no arquivo e no gerador |
| Folha de componentes (7 seções) | [componentes/](componentes) | estados e variantes de cada peça |
| Regras de cada tela | [mapa-telas.md](mapa-telas.md) | comportamento, textos, limites, casos especiais |
| Design system | [DESIGN.md](DESIGN.md) | regras de cor, régua, componentes, foco, animação, "Para o código" |
| Tokens | [tokens.dtcg.json](tokens.dtcg.json) e [tokens.css](tokens.css) | **única fonte de cor**; gerados por `~/Documents/Figma/Bosco/gerador/gen_tokens.py` |
| Tokens semânticos propostos | [auditoria/tokens-proposta.json](auditoria/tokens-proposta.json) | nomes para o código (`color.status.*`, `radius.*`, `type.size.*`) |
| Regras do sistema | [sistema/](../sistema/INDEX.md) | motor, operações, dia e tarefas, metas, revisão, simulados |
| Checklists de funções | `~/Documents/Figma/Bosco/conferencia/checklists/` (fora do repositório) | o que cada tela precisa ter |
| Arquivo-fonte | `~/Documents/Figma/Bosco/Bosco v2.figcraft` | medidas exatas: `figcraft-cli convert` gera um JSON com tudo |

## Layout

- **Janela:** desenhada em 1440 × 900. Precisa funcionar de **1280 × 720 a 4K**, geralmente 16:9. No 4K, o Tauri segue a escala do Windows (DPI); nada é desenhado em px de tela.
- **Menu lateral:** 232 de largura; recolhido, 72 (só ícones de 48). O desfazer e o refazer ficam no rodapé dele. É o `AppShell.Navbar` do Mantine.
- **Área de conteúdo:** margem de 32 nas laterais. Barra superior de 50 de altura, com as pílulas de contexto à esquerda e as ações e o sino à direita (o sino fica sempre no mesmo lugar).
- **Hoje:** coluna central de no máximo 920, centralizada; os popups (Mês, Metas da semana, notificações) se alinham à borda direita dela.
- **Altura menor (720p):** nada é cortado. As colunas marcadas como "Rolável" no FigCraft rolam por dentro, e o resto da página rola na janela. A barra de rolagem só aparece quando precisa (decisão).
- **Largura maior (proposta minha, não desenhada):** o Hoje continua com a coluna de 920; Semana, Planejamento, Simulados e Desempenho esticam as colunas, como no FigCraft (`sizingH: fill`).
- **Assistentes:** tela cheia, sem menu. Perguntas à esquerda (860) e prévia ou painel à direita (o resto).

## Componentes → Mantine

Regra do [ADR-006](../stack/adr/ADR-006-mantine.md): usar o componente do Mantine sempre que existir, com o visual vindo do tema gerado dos tokens ([ADR-005](../stack/adr/ADR-005-tokens-mantine.md)).

| FigCraft | Mantine | Observação |
|---|---|---|
| Botão adesivo (Tipo × Estado) | `Button`, variante própria `adesivo` | sombra sólida, os 5 estados e a animação de tecla do [DESIGN.md](DESIGN.md) |
| Botão de ícone, Selo clicável | `ActionIcon` (radius `xl`) | selo não clicável → `ThemeIcon` |
| Item de menu | `NavLink` | recolhido: só o ícone, com tooltip do nome |
| Campo | `TextInput`, `Select`, `Autocomplete` | rótulo em cima; erro embaixo, em vermelho |
| Campo de data | próprio (`CampoData`), sobre `TextInput` | a data é digitada, com máscara, e cada parte (dia, mês, ano) se edita sozinha; formato `ddd, DD / MM / YYYY` em pt-BR; aniversário só `DD / MM` |
| Caixa de marcar | `Checkbox` | a linha inteira clicável (alvo de 24) |
| Opção de rádio | `Radio.Card` | estado Alerta: efeito em vermelho, mas a opção continua escolhível |
| Opção de menu | `Menu.Item` | |
| Aviso (Alerta, Info) | `Alert` | Alerta em `alerta/*`, Info em `info/*` |
| Toast desfazer | próprio (`componentes/Aviso.tsx`), com o botão Desfazer ou outro (o **Ver** do sino) | |
| Chip, Pílula de grade | `Badge` | |
| Pílula de matéria | `Badge` com cor por propriedade | a cor é um nome de token do tema (`materia/…`); cor livre, com o texto escolhido sozinho (AA), é planejada |
| Botão de nível | `Chip` (em `Chip.Group`) | semáforo + barras: nunca só cor |
| Sugestão de revisão | linha com `CirculoDeConcluir`, "Rever de novo" e ✕ | como a questão errada; ✕ com alvo de 24 |
| Amostra de cor, Círculo de cores | `ColorSwatch`, `ColorPicker` | 12 pastéis; qualquer cor é planejada (vai com os Temas) |
| Modais | `Modal` | Esc fecha; "Ficou de ontem" com X = a fila anda |
| Popups do topo do Hoje | `Popover` | |
| "?" da tela, palavra marcada | próprios (`app/src/dicas/`), sobre `Popover` controlado | fora do FigCraft: as imagens de referência não têm nem o "?" nem o sublinhado ([desenho](../specs/2026-12-27-dicas-design.md)). `HoverCard` não serve: não deixa prender com clique |
| Tabelas de simulados | `Table` | |
| Gráficos | planejado: `@mantine/charts` (`LineChart`, `BarChart`), ainda não instalado | **todo gráfico tem eixo X, eixo Y e grade**; dado geral usa `grafico/serie*` |
| Bloco, Tarefa, Etiqueta, Pendência, Dia, Mês do ano, Pílula de fase, Simulado do dia, Relógio | **componentes próprios** | compostos de `Paper`, `Checkbox`, `Badge` e `Text`; a Tarefa recebe a matéria como propriedade |
| Arrastar (dia sobre dia, reordenar fila) | **fora do Mantine** | o arrastar do navegador (`app/src/arrasto.ts`), sem biblioteca; o menu de cada item faz o mesmo pelo teclado |
| Cronômetro em tela cheia | API de janela do Tauri (`setFullscreen`) | Esc sai; o tempo continua contando |

## Estados que valem para todo o app

| Situação | Como fica |
|---|---|
| Hover, pressionado, foco, desabilitado | componentes do [DESIGN.md](DESIGN.md); foco = anel navy tracejado de 2,5, 3 px por fora |
| Carregando | o app é local: sem tela de carregamento. Se uma operação demorar (importar PDF), o botão mostra `loading` e a tela continua usável (proposta minha) |
| Vazio | telas "… — vazio" de Hoje, Semana, Pendências, Simulados e Desempenho |
| Erro ao gravar | nada é perdido (transação do [ADR-003](../stack/adr/ADR-003-dados-sqlite-oplog.md)); aviso "Não deu para gravar. Tente de novo.", sem botão |
| Mudança feita pela IA | aparece sozinha na tela, sem recarregar, e entra no Histórico como "IA via MCP" |
| Avisa, não bloqueia | tudo que "estoura" (meta, bloco cheio, matéria que passa do evento) mostra o aviso e deixa seguir |

## Conteúdo

- Limites: nome de matéria **24**, nome de meta **40**, com contador no campo.
- Texto da pessoa (matéria, categoria, assunto) é cortado com "…" pela largura, e o nome inteiro aparece no hover.
- Nada de siglas fixas do ENEM nas telas; "ENEM" sempre em maiúsculas.
- Idioma: só português do Brasil. Datas e números no formato brasileiro, horário local do computador.

## Movimento

Tudo está em [DESIGN.md → Para o código](DESIGN.md): o botão de tecla (hover 120 ms, pressionar 80 ms, soltar 160 ms com quique), a marca que desliza nos painéis de seleção, o conteúdo que desliza ao passar páginas, o cronômetro e o sino que pulsa. Com `prefers-reduced-motion`, nada se desloca.

## Acessibilidade

- **Ordem do foco:** menu lateral → barra superior (da esquerda para a direita) → conteúdo, de cima para baixo e da esquerda para a direita. Nos modais, o foco fica preso dentro e volta para quem abriu.
- **Teclado:** Tab e Shift+Tab; Enter e Espaço ativam; Esc fecha modal, popup e tela cheia, e fecha uma explicação por vez antes da janela; Ctrl+Z desfaz e Ctrl+Shift+Z refaz ([auditoria](auditoria/AUDITORIA.md), A-18).
- **Leitor de tela:**
  - cada Bloco é uma região com título ("Manhã, agora");
  - a Tarefa é uma caixa de marcar com o nome do assunto e a matéria;
  - o sino diz por extenso o que é para hoje ([Pendências](../sistema/pendencias-notificacoes.md#o-sino));
  - o toast é anunciado com `aria-live="polite"`.
- **Nunca só cor:** estado de tarefa, nível e diagnóstico sempre têm ícone ou texto junto.
- Contraste AA em todos os pares do sistema (`gen_tokens.py` confere); alvos de no mínimo 24 × 24.

## Casos extremos a testar

- Dia cheio (7 tarefas num bloco), nome de matéria com 24 caracteres, plano com menos de 4 semanas, plano começando no meio do ano.
- Meta estourada com atraso de 12 semanas (a barra não passa do trilho).
- Atraso por vários dias seguidos ("Ficou de ontem" com muitas tarefas).
- A IA criando 44 assuntos com o app aberto, e desfazendo tudo de uma vez.
- Janela de 1280 × 720 e de 4K com escala de 150%.

Related: [Design v2](DESIGN.md) · [Mapa](mapa-telas.md) · [Stack](../stack/INDEX.md)
