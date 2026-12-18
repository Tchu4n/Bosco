---
title: Auditoria final do design v2
date: 2026-12-14
tags: [design, v2, auditoria, acessibilidade]
---

# Auditoria final do design v2

> [!NOTE]
> **Aplicada em 2026-12-14** (P0 e P1), com as escolhas do dono: X de fechar continua rosa (T-2 = manter), foco de teclado é o anel **navy tracejado** (proposta C; o lilás tinha 1,4:1 contra o fundo e saiu). A-08 descartado (cor da matéria é da pessoa); A-23 sem ação (app de 720p a 4K). Ficam para depois: P2 (A-16, A-18, A-21).

Somente leitura: nada no FigCraft nem no gerador foi alterado. Fonte: `~/Documents/ArtCraft/Agents/FigCraft/Bosco v2.figcraft`, página "04 Desktop", lida por `figcraft-cli convert` (não é Figma; os ids abaixo são ids de camada do FigCraft). Medidas por script (medir_auditoria.py): contraste WCAG calculado com a opacidade acumulada, tamanhos de texto, alvos clicáveis, contornos e raios. Plataforma: **só computador**, todos os frames têm 1440 × 900 (decisão do dono em 2026-12-14: o celular saiu do plano).

**Fora da análise: cores escolhidas pela pessoa** (decisão do dono, 2026-12-14). Colisões entre estas cores e as cores do sistema não são problema do design. O design só garante que nenhum estado dependa só de cor e que o texto sobre essas cores seja escolhido automaticamente (claro ou escuro, AA).

| Cor | Onde a pessoa escolhe | Onde aparece |
|---|---|---|
| Cor da matéria (`materia/*` do modelo, `paleta/*` ou qualquer cor do círculo) | Nova matéria e Matérias e cores | pílula de matéria, tarefa ATUAL (fundo), ícone da matéria, célula da grade, mini-semana do assistente, barra de meta e linha de gráfico daquela matéria |
| Cor de cada parte da prova (sugestão: as cores das áreas) | Nova categoria de simulado | colunas da tabela e linhas do gráfico de Simulados |
| Tema inteiro (futuro) | Temas, "em breve" | todas as cores; quando existir, o editor precisa conferir o contraste |

Ficam na análise todas as cores do sistema: texto, fundos, lilás de seleção, amarelo de agora, vermelho, azul, verde de feito, âmbar de atraso, selos e botões.

**Fase 0 — Entradas.** 83 telas encontradas, todas listadas no [mapa](../mapa-telas.md). Além das citadas no pedido: Mês e ano, Planejamento (metas e fases), Pendências, Simulados (4 categorias e registros), Desempenho, Configuração (9 telas), o assistente inicial (16 telas), o assistente de IA (11 telas) e os estados vazios. A prancha de componentes está na página "02 Componentes": 19 conjuntos de variantes e 116 componentes soltos (ícones incluídos).

## 1. Resumo executivo

A identidade (contorno navy, pílulas, cor por matéria, amarelo "agora", tom acolhedor) está consistente e 100% ligada a tokens: zero cores soltas (`rebarba.py`). Os problemas reais são de **acessibilidade e semântica**, não de estilo. Primeiro, 205 textos ficam abaixo do contraste mínimo; quase todos estão na prévia esmaecida dos assistentes (opacidade 0,45, contraste 1,96:1). Segundo, 638 textos têm 10 ou 11 px. Terceiro, o design system não tem estados de foco, hover nem desabilitado. Quarto, a **Tarefa** e a **Pílula de matéria** só têm variantes para matérias fixas, embora as matérias sejam criadas pela pessoa. Quinto, o verde de Biologia e o verde de "concluída" são praticamente o mesmo (1,37:1). As correções são baratas: tokens e variantes, sem redesenho.

**Cinco principais riscos de usabilidade**
1. Sem estado de foco: quem usa teclado não sabe onde está (WCAG 2.4.7).
2. Prévia esmaecida ilegível nos assistentes (1,96:1), justamente onde a pessoa confere o que configurou.
3. "Passou 30 min" em vermelho num bloco que ainda não começou: pode ser lido como atraso.
4. Tarefa atual de Biologia em verde sólido, parecida com "concluída".
5. Botões sem estado desabilitado: em "Conectar", o Continuar parece liberado antes de a ligação existir.

## 2. Achados

| ID | Frame / node | Evidência | Tipo | Sev. | Impacto | Recomendação | Identidade | Esf. |
|---|---|---|---|---|---|---|---|---|
| A-01 | Prancha: Botão adesivo, Botão de ícone, Selo clicável, Opção de rádio | Conjunto Botão adesivo = Tipo {Aceitar, Cancelar, Ligado, Normal, Perigo}; nenhum conjunto tem Foco, Hover ou Desabilitado (só Campo tem Foco) | [Fato] | Crítico | Navegação por teclado invisível; não dá para mostrar ação indisponível | Variantes Foco (anel lilás 2,5 fora do contorno) e Desabilitado (opacidade 0,5, sem sombra) | Preserva | M |
| A-02 | Assistentes, prévia/painel (ex.: "Assistente — 2 Datas" 908776, "Assistente IA — 1 App ou terminal" 941132) | 205 textos abaixo do mínimo; 184 deles são a prévia com opacidade 0,45: `#B5B9C2`/`#99A0B0` sobre branco = 1,96 e 2,63 | [Fato] | Moderado | A pessoa não lê o que já configurou | Esmaecer só o fundo e o contorno, nunca o texto; texto em `texto/secundario` sem opacidade | Preserva | P |
| A-03 | "Semana — editar, aplicar mudança" 902653; "Assistente — 5 Assuntos" | `texto/secundario` #5B6478 sobre `ligado-claro` #E5DBFF = 4,495 (14 textos) | [Fato] | Menor | Leitura forçada no aviso lilás | `texto/secundario` → #4A5468 (passa em todos os fundos: 4,56 a 7,61) | Preserva | P |
| A-04 | "Planejamento — fases" 904149 (pílula selecionada); "Semana" 902138 (Simulado do dia) | `texto/secundario` sobre `ligado` #D0BFFF = 3,55 (7 textos) | [Fato] | Moderado | Datas da fase selecionada e o horário do simulado ficam fracos | Sobre `ligado`, usar `texto/primario` (8,33) | Preserva | P |
| A-05 | Todas as telas | 638 textos com menos de 12 px (576 com 11 px e 62 com 10 px): régua de meses, letras dos dias, número da notificação, rótulos de gráfico | [Fato] | Moderado | Cansa a leitura em sessões longas; 10 px fica no limite do legível | Mínimo de 12 px para texto informativo; 11 px só para eixo de gráfico e rótulo de mês | Preserva | M |
| A-06 | Prancha: Tarefa (16 variantes), Pílula de matéria | Variantes só para Mat, Fís, Quí, Bio (Tarefa) e para as matérias do modelo (Pílula); as matérias são criadas pela pessoa (24 caracteres, 12 cores + círculo) | [Fato] | Moderado | Uma matéria criada pela pessoa não tem tarefa nem pílula no design system; quem for construir copia variantes à mão | Trocar a variante "Matéria" por propriedades de cor, ícone e nome (já é como funciona nas telas do zero via override) | Preserva | M |
| A-07 | "Hoje" 956567, bloco Tarde | Às 06:12, o bloco Tarde (futuro) mostra "4h30 de 4h00 — passou 30 min" em vermelho | [Fato] | Moderado | Lido como atraso, não como excesso planejado (H2) | Futuro: "30 min a mais que o bloco", em âmbar (`atrasada/cor`); vermelho só quando o bloco já acabou | Preserva | P |
| A-08 | Tokens; Tarefa Estado=Atual, Matéria=Bio | `materia/bio` #26843A × `cumprida/selo` #2F9E44: mesmo matiz, contraste 1,37 entre os dois; a tarefa atual de Bio é verde sólido | [Fato] | Moderado | "Fazendo agora (Bio)" × "feita" se confundem (H4) | **Descartado pelo dono (2026-12-14):** a cor da matéria é escolhida pela pessoa, então colisões de cor não se resolvem no design. Regra que fica: nenhum estado depende só da cor ("feita" já tem check e texto riscado; "atual" tem o selo ATUAL) | — | — |
| A-09 | Tokens de vermelho | `alerta/cor` (aviso, erro, ponto de notificação), `selo/pendencia` = `semaforo/vermelho` = `botao/cancelar` (fechar, excluir, cancelar, sino, diagnóstico "Rápida") | [Fato] | Menor | Vermelho significa erro, fechar, excluir, cancelar e notificação ao mesmo tempo (H3) | Separar "fechar e dispensar" (neutro, branco) de "perigo" (vermelho) | Parcial | P |
| A-10 | "Hoje — revisão marcada" 951732 | O ⊗ de recusar a sugestão de revisão mede 18 × 18 | [Fato] | Moderado | Alvo abaixo de 24 × 24 (WCAG 2.5.8) | Área clicável de 24 (o ícone continua 10) | Preserva | P |
| A-11 | Assistentes, "Desempenho — gerar relatório", "Hoje — ficou de ontem" | Caixa de marcar com 22 × 22 (20 ocorrências) | [Fato] | Menor | Abaixo de 24, salvo se o rótulo também for clicável | Linha inteira clicável (caixa + rótulo) na construção | Preserva | P |
| A-12 | "Assistente IA — 5 Conectar" 941591 | Continuar em verde antes da ligação; não existe variante desabilitada | [Fato] | Moderado | A pessoa avança sem conectar | Continuar desabilitado até "Conectado" (depende do A-01) | Preserva | P |
| A-13 | "Semana" 902138, células | Nome da matéria com 12 px, cortado ("Matemá…", "Treinam…"); assunto em até 2 linhas | [Fato] | Menor | Nome cortado; o ícone colorido ainda identifica a matéria | Nome inteiro no hover (tooltip); corte com "…" mantido (decisão de 2026-12-11) | Preserva | P |
| A-14 | "Semana" 902138, Metas da semana | "Questões da semana 8/60" × "Questões de Mat 12/150": a parte (12) é maior que o todo (8), e a meta da parte (150) é maior que a do todo (60) | [Fato] | Menor | Dado de exemplo incoerente confunde quem avalia as telas (H5) | Ajustar os exemplos: "Questões da semana 20/60", "Questões de Mat 12/30" | Preserva | P |
| A-15 | "Semana" 902138 | Meta "Isolada de português 0/1", mas a grade da semana não tem nenhuma isolada de Português (sexta tem "Isolada ENCCEJA" e "Isolada de humanas") | [Fato] | Menor | Meta sem lugar na semana parece erro | Pôr "Isolada de português" na sexta ou trocar a meta do exemplo | Preserva | P |
| A-16 | Hoje (todas as variantes) | Barra superior com 6 pílulas: 3 de contexto, Calendário, Metas e sino | [Fato] | Menor | Disputa com o título [Hipótese] | Testar com a pessoa antes de mexer; ver H6 | — | — |
| A-17 | Hoje + menu lateral | "Calendário" no topo do Hoje abre o mini-calendário; "Calendário" no menu abre Semana, Mês e ano; "Metas" no topo × Planejamento → Metas no menu | [Fato] | Menor | Mesmo nome para dois destinos (H8) | Renomear o botão do topo para "Mês" e "Metas da semana" | Preserva | P |
| A-18 | Todas | Desfazer e refazer só no rodapé do menu lateral; toasts trazem "Desfazer" na hora | [Fato] | Menor | Longe do contexto, mas o toast cobre a ação recente [Inferência] | Manter; atalho Ctrl+Z na construção | Preserva | P |
| A-19 | Microcopy, todas | "Enem" aparece em 16 textos e "ENEM" em 47; "Treinamento Enem" × "Treinamento ENEM" | [Fato] | Menor | Inconsistência de marca | "ENEM" em todo lugar | Preserva | P |
| A-20 | "Hoje — vazio" 950725, "Pendências — vazio" | "Bem-vinda ao Bosco": o Bosco é para qualquer estudante | [Fato] | Menor | Exclui quem não se identifica no feminino | "Boas-vindas ao Bosco" | Preserva | P |
| A-21 | "Hoje" 956567, Relógio | "06:12" branco com contorno navy de 3 px sobre `fundo/app`: o preenchimento tem 1,19:1 e a leitura depende do contorno | [Fato] | Menor | Legível como título grande [Inferência] | Manter; conferir no código que o contorno é renderizado | Preserva | P |
| A-22 | Prancha + telas | 17 tamanhos de texto (10 a 46 px) e 10 raios efetivos (3 a 99) | [Fato] | Menor | Quem constrói não sabe qual usar | Escala fixa (seção 4) | Preserva | M |
| A-23 | Telas | Todos os frames têm 1440 × 900 | [Fato] | — | Sem ação (dono, 2026-12-14): app de computador (Electron, Tauri ou parecido), de 720p a 4K, geralmente 16:9. As colunas roláveis já cobrem a altura menor | — | — | — |
| A-24 | "Desempenho" (Ritmo, Questões por semana, Acerto por assunto); "Semana" e Hoje (meta "Questões da semana") | Dados gerais, que não são de uma matéria, pintados com `materia/mat` (linha "você") e `materia/bio` (barras, trilhos, meta geral) | [Fato] | Moderado | Se a pessoa mudar a cor de Matemática ou de Biologia, o gráfico geral muda junto e parece ser daquela matéria | Tokens próprios de gráfico (`grafico/serie`, `grafico/serie-2`), fora da paleta de matérias | Preserva | P |

**Estados extremos cobertos** [Fato]: Hoje (vazio, configuração pela metade, primeiro dia, dia cheio, dia completo, 14:05 com atraso arrastado, ficou de ontem com 1 e 3 tarefas), Semana (vazio, dia cheio, editar, dois dias trocados), nome de matéria com 24 caracteres (assistente do zero), metas estouradas, plano curto, erro ao conectar a IA. **Não cobertos:** atraso acumulado de vários dias seguidos, nome de assunto muito longo dentro da tarefa do Hoje, janela estreita (A-23).

**Fluxos principais** [Inferência]: "o que fazer agora" é claro (bloco amarelo, tarefa ATUAL com cronômetro). "Reorganizar o dia" é automático entre blocos, e no fim do dia pergunta (Ficou de ontem). "Marcar simulado ou folga" existe na Semana (clique no dia), mas só é explicado no subtítulo da Semana: a descoberta depende de ler o texto [Hipótese].

## 3. Veredito das hipóteses

| H | Veredito | Evidência |
|---|---|---|
| H1 | **Confirmada em parte** | O corte existe e é por decisão (A-13). A coluna cheia **não** estoura escondida: na "Semana — dia cheio" (931074), o dia cresce e a página rola, decisão do dono de 2026-12-11 [Fato]. |
| H2 | **Confirmada** | A-07 [Fato]; a leitura como atraso é [Hipótese] até testar com a pessoa. |
| H3 | **Confirmada em parte** | O vermelho acumula 5 significados (A-09) [Fato]. O ⊗ quer **mesmo** dizer "dispensar": recusar a sugestão sem perguntar é regra do sistema ([Revisão](../../sistema/revisao.md)) [Fato]. |
| H4 | **Confirmada, sem ação** | A-08: matiz igual, 1,37:1 entre os verdes [Fato]; botão Aceitar = `cumprida/borda` #8CE99A, o terceiro verde [Fato]. A cor da matéria é escolhida pela pessoa: o dono descartou o ajuste. |
| H5 | **Confirmada** | A-14 e A-15 [Fato]. |
| H6 | **Inconclusiva** | Os contornos variam: 1,5 (2.576 camadas), 2 (960), 1 (96), 2,5 (30), 3 (21) [Fato]. O destaque usa 2 contra 1,5, uma diferença pequena [Inferência]. Se o topo disputa com o título, só um teste mostra [Hipótese]. |
| H7 | **Confirmada** | A-05 (638 textos de 10 a 11 px), A-10 (⊗ 18 px), A-11 (caixa 22 px) [Fato]. O selo ATUAL tem 12 px Black, legível [Fato]. |
| H8 | **Confirmada** | A-17 e A-18 [Fato]. |

## 4. Inventário e proposta de tokens

| Grupo | Hoje (lido do arquivo) | Proposta |
|---|---|---|
| Cor | 74 tokens com nomes por uso (`alerta/cor`, `selo/pendencia`, `botao/aceitar` → alias), todos AA nos 38 pares conferidos | Camada semântica por cima, sem trocar valores: `color.status.*`, `color.action.*`, `color.subject.*`, `color.now.*`, `color.selected.*`, `color.focus` (ver o JSON) |
| Texto | Nunito; 17 tamanhos (10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 28, 30, 34, 36, 46) | 9 passos: 11 (eixo), 12, 13, 15, 17, 20, 24, 34, 46. Aproximações: 14 → 13 ou 15, 16 → 15 ou 17, 18 → 17, 22 → 20 ou 24, 28 e 30 → 34 ou 24, 36 → 34 |
| Contorno | 1, 1,5, 2, 2,5, 3 | `border.width.hairline` 1 · `default` 1,5 · `emphasis` 2 · `edited` 2,5 · `strong` 3 |
| Raio | 99 (pílula), 22 (card), 16 (aviso), 14, 12, 10, 7, 6, 4, 3 (menores que 3 são de ícone) | `radius.pill` 99 · `card` 22 · `panel` 16 · `control` 12 · `small` 4. 14, 10, 7, 6 e 3 viram o mais próximo |
| Espaço | Régua do `medir.py`: 4, 6, 8, 12, 30 | Manter, e nomear `space.xs` 4 · `sm` 6 · `md` 8 · `lg` 12 · `card-top` 30 |

**Regras semânticas propostas**
- **Vermelho** (`alerta/cor`): só perigo e erro (excluir, estoura, falhou). Fechar e dispensar ficam neutros (selo branco).
- **Rosa** (`selo/pendencia`): Cancelar e pendência. Nunca para "fechar".
- **Verde de status** (`cumprida/*`): só "feito". O botão Aceitar usa o verde claro, nunca o verde escuro de "feito".
- **Âmbar** (`atrasada/cor`): atrasado ou excesso planejado (A-07).
- **Azul** (`info/*`): informação importante.
- **Amarelo** (`agora/*`): só o tempo presente.
- **Lilás** (`ligado`): selecionado e ligado.
- **Cor da matéria**: escolhida pela pessoa; só identifica a matéria. Por isso nenhum estado (feita, atual, atrasada) pode depender só de cor: sempre há ícone, texto ou forma junto.
- **Texto secundário**: nunca sobre `ligado`, e nunca com opacidade.

## 5. Trade-offs identidade × usabilidade

| T | Problema | A (conservadora) | B (ousada) |
|---|---|---|---|
| T-1 | Bio × concluída (A-08) | Descartado: a cor da matéria é da pessoa. | — |
| T-2 | Vermelho para fechar (A-09) | X de fechar em selo branco; o rosa só em Cancelar. Preserva | Tirar o rosa e usar o vermelho de alerta só no contorno. Parcial: perde o "fofo" do rosa |
| T-3 | Topo do Hoje com 6 pílulas (H6) | Manter e testar com a pessoa. Preserva | Chips de contexto viram uma linha de texto sob o título. Parcial: perde as pílulas, um traço da identidade |

## 6. Backlog priorizado

**P0 — antes de fechar as telas**
- A-01: variantes Foco e Desabilitado (Botão adesivo, Botão de ícone, Selo clicável, Opção de rádio, Caixa).
- A-02: prévia esmaecida sem opacidade no texto.
- A-04 e A-03: texto secundário sobre lilás.
- A-07: excesso planejado em âmbar, com o texto "a mais".
- A-12: Continuar desabilitado em Conectar.
- A-24: gráficos gerais com tokens próprios, fora das cores de matéria.
- A-14, A-15, A-19, A-20: dados de exemplo e microcopy.
- Decidir T-2.

**P1 — antes do código**
- A-06: Tarefa e Pílula de matéria com propriedades de cor, ícone e nome.
- A-05 e A-22: escala de texto e de raio como tokens.
- A-10 e A-11: alvos de 24 px.
- A-13: tooltip do nome inteiro.
- A-17: renomear os botões do topo.
- Camada semântica de tokens ([tokens-proposta.json](tokens-proposta.json)).

**P2 — depois do lançamento**
- A-16 / T-3: teste do topo do Hoje com a pessoa.
- A-18: atalhos de teclado.
- A-21: conferência do relógio no código.
- Atraso acumulado de vários dias.

## 7. Lacunas e perguntas

2. **T-2:** o X de fechar sai do rosa?
4. **H6 e T-3:** dá para fazer um teste rápido com a cliente (5 minutos, "o que você faz primeiro nesta tela?") antes de mexer no topo?
5. **Foco:** o anel de foco pode ser lilás (`ligado`) com 2,5 px, fora do contorno navy?

Related: [Design v2](../DESIGN.md) · [Mapa](../mapa-telas.md) · [Tokens propostos](tokens-proposta.json)
