---
title: "Design system v2 (estilo fofo)"
date: 2026-12-10
tags: [design, design-system, v2]
---

# Design system v2: estilo fofo

Derivado do que está construído no arquivo `~/Documents/Figma/Bosco/Bosco v2.figcraft` (cópia de trabalho em `~/Documents/ArtCraft/Agents/FigCraft/Bosco v2.figcraft`). Tudo é gerado por script em `~/Documents/Figma/Bosco/gerador/`. A v1 e o diário da v2 ficam no histórico do design (`~/Documents/Figma/Bosco/historico/` e `conferencia/`).

| Página | Conteúdo | Script |
|---|---|---|
| 01 Tokens | — (a coleção **Tema** fica no arquivo) | `gen_tokens.py` |
| 02 Componentes | os componentes com variantes, em seções numeradas (Ícones · Matéria e selos · Botões e navegação · Tarefa · Tempo e calendário · Avisos e formulários); cada grupo tem nome e para que serve | `gen_ds.py` |
| 03 Conferência | a prancha, com uma instância de cada variante, as peças e os casos de estresse | `prancha.py` |
| 04 Desktop | as telas | `gen_telas.py` |

## Tokens (coleção "Tema", 76 cores)
Fonte única: `~/Documents/Figma/Bosco/gerador/gen_tokens.py`, que grava os tokens aqui em `docs/design/`. Nenhum outro script tem hex: `lint_tokens.py` confere o código e `rebarba.py` confere o arquivo. Saídas: [tokens.dtcg.json](tokens.dtcg.json) e [tokens.css](tokens.css).

Regras de cor ([auditoria](auditoria/AUDITORIA.md), 2026-12-14):
- **Cores da pessoa** (cor da matéria, cor das partes da prova e, no futuro, o tema) ficam fora de qualquer análise de colisão. O design garante só que nenhum estado depende de cor sozinha e que o texto sobre elas é escolhido automaticamente (AA).
- **Dado geral** (gráficos de ritmo, questões, acerto e a meta geral da semana) usa `grafico/serie` (navy) e `grafico/serie-2` (lilás), nunca a cor de uma matéria.
- `texto/secundario` é #4A5468 e passa 4,5 em todos os fundos, inclusive no lilás. Texto nunca esmaece com opacidade.
- Vermelho (`alerta/cor`) é perigo e erro. Âmbar (`atrasada/cor`) é atraso e excesso planejado ("30 min a mais"). Azul (`info/*`) é informação. O X de fechar continua no selo rosa (dono, 2026-12-14).

| Grupo | Tokens |
|---|---|
| Tinta | `texto/primario` `#1D2B4F` (com o apelido `contorno`), `texto/secundario` `#4A5468`, `texto/invertido` |
| Fundo | `fundo/app` `#E9EBEF`, `fundo/superficie` `#FFFFFF`, `sobreposicao` `#1D2B4F66` |
| Estado | `ligado` `#D0BFFF`, `ligado-claro` `#E5DBFF`, `agora/fundo-bloco` `#FBEEC4`, `agora/etiqueta` `#F2C230`, `cumprida/*`, `ouro` `#FCC419`, `calendario/dia` `#F1F3F5` |
| Painel | `painel/topo` `#DCD3FA` → `painel/base` `#CDE4F7` (gradiente ligado às variáveis) |
| Selos | `selo/manha`, `tarde`, `noite`, `pendencia`, `calendario`, `metas`, `seta`, `cronometro` |
| Matérias e áreas | `materia/{mat,fis,qui,bio,lin,hum,nat}` e o `-texto` de cada uma, iguais à v1 |
| Semáforo e botões | `semaforo/{verde,amarelo,vermelho}` (apelidos de `cumprida/borda`, `selo/manha`, `selo/pendencia`), `botao/aceitar` → verde, `botao/cancelar` → vermelho |
| Atrasada e notificação | `atrasada/cor` `#E8590C` (contorno), `atrasada/selo` → `selo/tarde`, `notificacao/ponto` → `alerta/cor` |
| Outros | `alerta/cor`, `alerta/fundo`, `borda/padrao`, `relogio/sombra` |

**Contraste:** 25 pares de texto conferidos no script, todos AA (≥ 4,5:1). As sombras e o gradiente também ficam ligados às variáveis, com `variable.bind` no fim da construção.

## Profundidade (sem rebarba)
- Todo contorno com sombra sólida é **`inside`**, e a sombra tem **`showBehind`**. `rebarba.py` confere isso no arquivo inteiro.
- **Só o que é clicável tem sombra** (revisão do dono 2026-12-10): botões, tarefas, item de menu ativo, campo em foco, "Desfazer" do toast e selos usados como botão (setas, fechar, lixeira, desfazer, recolher), com 1,5 px e sombra 2×2. Os selos clicáveis recebem a sombra pela instância (`selo(..., clicavel=True)`).
- O resto tem moldura simétrica, sem sombra: cards com 1 px, bloco de agora e popups com 2 px, e etiquetas, toast, modais e pílulas com 1,5 px.
- Raios: card 22, pílula e botão 99, aviso e campo 16.
- Conferência visual: quinas exportadas em escala 4, em folhas de contato.

## Régua
Escalas fixas (exceção: o tempo de 160 px do cronômetro em tela cheia), aplicadas na origem (`pecas.T`, `pecas.F` e `pecas.R`): **texto** 11 (eixo e mês), 12, 13, 15, 17, 20, 24, 34 e 46; **cantos** 4, 8, 12, 16, 22 e 99. Alvo clicável mínimo de 24 × 24.
Card com 30 de espaço em cima (a etiqueta sai da borda) e 16 nas laterais e embaixo. Espaços entre linhas: 8 nos blocos, 12 nos cards da lateral, 4 no calendário. 30 entre cards. O cabeçalho comum tem 114. `medir.py` aponta margem, espaço fora da régua, estouro e rolagem.

## Componentes (`gen_ds.py`)
| Componente | Variantes |
|---|---|
| Ícone | 107, Phosphor regular (`sparkle` marca a IA) (inclui 48 ícones de matéria em 8 campos do conhecimento), e 2 coloridos desenhados à mão para a barra do Hoje: `calendario-cor` (calendário com marquinhas das matérias) e `metas-cor` (três barras nas cores das matérias) |
| Selo | Cor (Manhã, Tarde, Noite, Pendência, Calendário, Metas, Seta, Branco, Ligado) × Tamanho (PP 16, P 22, M 26, G 28, XG 34). PP é o selo de período dentro da célula da grade (ícone 10, traço 1) |
| Pílula de matéria | Matéria (Mat, Fís, Quí, Bio, Lin, Hum, Nat) × Invertida. Quando a cor sobre o branco não passa AA (Fís e Lin), a invertida usa o texto escuro |
| Tarefa | Estado (Pendente, Atual, Feita, Atrasada) × Matéria. A Atual é pintada na matéria e traz a pílula ATUAL com o cronômetro. A Atrasada, que foi arrastada de outro bloco, tem contorno laranja e o bonequinho correndo num selo redondo de 22 px, como o cronômetro da Atual. Nos quatro estados, depois da matéria vem o botão redondo de anotar questão errada (marcador, 28 px), que nas janelas fica escondido |
| Etiqueta | Normal, Agora |
| Botão adesivo | Tipo: Ligado (selecionado), Normal, Aceitar (verde: criar, salvar, confirmar), Cancelar (vermelho, com X), Perigo; todos com selo de ícone. Estado: Padrão, **Hover** (sombra de 3), **Pressionado** (sem sombra, 2 px para baixo e para a direita), **Foco** (anel navy tracejado de 2,5, 3 px por fora) e **Desabilitado** (50%, sem sombra) |
| Foco de teclado | Regra para **toda** peça clicável, não é componente: o mesmo anel navy tracejado, no raio da peça. Exemplos na folha (selo, botão de ícone, caixa, item de menu) |
| Botão de nível | Não se usa: o nível dos simulados saiu em 2027-01-01. No desenho: Nível (Básico, Intermediário, Avançado) × Selecionado. Cor de semáforo e sinal de 1, 2 ou 3 barras; o selecionado tem contorno de 2,5 e um check |
| Item de menu | Ativo, Inativo |
| Chip, Sugestão de revisão, Relógio, Toast desfazer | — (a sugestão virou uma linha com círculo, "Rever de novo" e ✕, sem confirmação: [Revisão no Hoje](mapa-telas.md#revisão-no-hoje)) |
| Dia | Normal, Passado, Hoje, Ouro, Domingo, Simulado, Folga. As marcas de matéria se escondem por instância |
| Pendência | Normal, Com link, Vencida |
| Aviso | Alerta (vermelho) e Info (azul, `info/cor` sobre `info/fundo`, contorno 2): os dois se destacam na tela, porque só aparecem em coisa importante |
| Campo | Padrão, Foco, Erro |
| Campo de data | Todo campo que recebe uma data usa este componente: dia / mês (aniversário) ou dia / mês / ano (plano, eventos, prazos, registros), com ícone de calendário; abre um seletor e não aceita texto livre |
| Botão de ícone | Selecionado (Não, Sim). Escolher o ícone de uma matéria ou de um evento; o selecionado pode levar a cor escolhida |
| Amostra de cor | Selecionada (Não, Sim). Cor da paleta pastel por override |
| Círculo de cores | — (qualquer cor fora da paleta: centro branco até a borda saturada) |
| Opção de rádio | Selecionada, Normal, Alerta (o efeito passa de um limite: avisa, não bloqueia) |
| Opção de menu | Selecionada (Não, Sim); detalhe opcional. Menu do dia e menu da célula da grade |
| Pílula de fase | Estado (Normal, Selecionada, Folga) × Largura (Larga, Estreita: só o ícone, abaixo de 100 px) |
| Mês do ano | Atual (Não, Sim); a cor de fundo é a da fase |
| Pílula de grade | Treino (atividade fixa), Simulado, Revisão |
| Simulado do dia | — (ocupa a coluna do dia na Semana) |

**Regra (2026-12-12):** toda peça clicável, que leva a sombra adesiva, sai desta folha. O `lint_tokens.py` falha se `gen_telas.py` usar `adesivo()`, `sombra()` ou `dropShadow`, e o `rebarba.py` aponta sombra cortada pelo recorte de um pai. Ao todo são 243 componentes (a Caixa de marcar entrou com o assistente).

**Peças montadas por função** (`pecas.py` e `graficos.py`): Card, Bloco (com as listras de agora), Barra de meta, Barra de rolagem, Calendário, Painel, eixos de gráfico, colunas, linhas, Tabela, Trilho e Cronômetro. Viraram funções porque mudam de tamanho a cada uso. Também ficam como função, por enquanto: o anel de seleção (embrulha qualquer peça) e as linhas de lista (eventos, fila, ordem das revisões), porque o conteúdo muda muito de uma tela para outra.

## Telas (`gen_telas.py`)
Hoje são 84 telas (imagens em [telas/](telas)). Em 2026-12-13 eram 53: as 19 que correspondem às da v1, mais as variantes, as telas do planejamento configurável (2026-12-12) e as do assistente de configuração inicial (2026-12-13, em avaliação com a cliente). As 19 da v1 têm 100% das funções da v1 cobertas ou com uma decisão registrada no checklist. A lista com as imagens está no mapa de telas.
- **Rolagem:** colunas `Rolável/…` medidas depois de construídas; só as que passam da altura ganham a barra, com o polegar proporcional. Decisão do dono (2026-12-11): a rolagem aparece só quando o conteúdo passa da tela, sem "ver mais N". A barra é fina, de 6 px, sem contorno: trilho lilás-claro e polegar lilás.
- **Barra superior (todas as telas):**
  - `topo(título, subtítulo, pílulas, *ações)`, com a barra branca de 50 px. Pílulas à esquerda; ações da tela e sino à direita.
  - No Hoje, as ações são Calendário e Metas, que abrem em popup.
  - O cabeçalho embaixo tem altura livre. O sino fica quieto quando `n=0`.
  - **Pontas concêntricas:** o que fica na ponta da barra é centralizado na curva dela (raio 25), então a folga é igual em cima, embaixo e na ponta. O sino (28 px) fica a 11 px nos três lados e o anel de pulso a 7 px; as pílulas ficam a 12,5 px. O recuo do auto layout conta de dentro do contorno, por isso o 1,5 px do traço entra na conta (`PAD_SINO`, `PAD_CHIPS`). Conferido por medição.
- **Menu:** Semana e Mês e ano viraram "Calendário". A troca entre Semana, Mês e Ano fica no canto da tela.
- **Planejamento (2026-12-12):** item novo do menu, entre Calendário e Pendências, com a troca Metas | Fases. São 6 telas, mais "Semana — editar, aplicar mudança", as 3 novas da Configuração (perfil e plano, revisão, nova matéria) e "Hoje — aniversário". As regras de cada tela estão no [mapa da configuração](mapa-telas.md).
- **Hoje:**
  - Sem painel lateral. Uma barra superior (pílula branca de 50 px) traz as pílulas de contexto à esquerda e Calendário, Metas e o sino à direita.
  - Cada botão abre o seu card como popup, alinhado à borda direita do botão.
  - O sino substitui o "Vencem hoje" e abre o painel, com os botões Lembrete e Pendências. (≠) Os desenhos têm Não lidas/Todas e marcar como lida, que saíram: ver o [painel do sino](mapa-telas.md#painel-do-sino).
  - Barra, cabeçalho e blocos ficam numa coluna centralizada de 920 px.
  - A rolagem é a da janela: uma barra fina na borda direita da tela.
- **Cores de resultado:** os diagnósticos e o tempo por lista usam o semáforo (verde bom, amarelo na tolerância, vermelho ruim).
- **Gráficos:** sempre com eixo Y, eixo X e grade, contorno fino e sem gradiente.

## Para o código (não aparece no FigCraft)
- **Matéria é dado, não variante:** a Tarefa e a Pílula de matéria do arquivo têm variantes por matéria só como exemplo. No código, recebem a matéria como propriedade (nome, ícone, cor), porque as matérias são criadas pela pessoa (auditoria A-06).
- **Nome cortado com "…"** (matéria na célula da Semana, título de tarefa): o nome inteiro aparece no hover, como tooltip (auditoria A-13).
- **Dicas: o "?" da tela e a palavra marcada** (≠, fora do FigCraft). Pedido do dono em 2026-12-26; regras no [desenho](../specs/2026-12-27-dicas-design.md):
  - **"?"**: botão adesivo redondo de 28 px, ao lado do título e fora dele. Abre só com clique, Enter ou Espaço; o painel tem 340 px;
  - **palavra marcada**: sublinhado pontilhado, na cor do texto, sem mudar o tamanho nem o lugar da frase. Vai em título ou frase, nunca em botão, item de menu, rótulo de campo ou coisa que se arrasta. Até cinco por tela;
  - **caixa**: 280 px, superfície branca, contorno de 1 px; presa, 2 px. Com o mouse, abre em 500 ms e some 300 ms depois que ele sai. Clique, Enter ou Espaço prendem;
  - até três caixas abertas, contando o painel. O Esc fecha só a última;
  - **sem frase solta explicando a tela** (dono, 2026-12-27): a explicação mora no "?" e nas palavras. Na tela ficam aviso, erro, motivo de algo apagado, e número ou data calculados.
- **Botão de verdade (hover e pressionar)**, em **tudo que se clica**. O que não se clica fica parado. Pedidos do dono em 2026-12-14 (peças com a sombra de adesivo) e em 2026-12-27 (todas):
  - **hover:** sobe 1 px (`translate(-1px, -1px)`) e a sombra vai de 2 para 3 px, em 120 ms, `ease-out`;
  - **pressionado:** desce 2 px (`translate(2px, 2px)`) e a sombra vai a 0, em 80 ms, `ease-out`. O botão ocupa o lugar da sombra, como uma tecla;
  - **soltar:** volta ao hover em 160 ms, com um pequeno quique (`cubic-bezier(.34, 1.56, .64, 1)`);
  - só `transform` e `box-shadow`, para rodar leve; desabilitado não se mexe;
  - com `prefers-reduced-motion`, nada se desloca: só a sombra muda, sem transição;
  - **parada, a peça continua como no desenho.** Se ela não tem sombra (nome do dia, bloco da Semana, pílula de matéria), a sombra só aparece no hover. Se não tem nem contorno (item de menu, alça ⠿, dia do mês, linha da fila, opção de lista), os dois aparecem no hover;
  - **cartão que é a opção** ("Só esta semana", "A fila anda"): move-se inteiro e se clica inteiro;
  - **não se movem:** a palavra marcada (é texto), os campos de escrever, o que está desligado, o dia que passou, o bloco que já começou e os itens do menu que ainda não abrem tela;
  - **no código:** as classes de `adesivo.module.css` (`adesivo`, com `rente`, `liso` ou `vazado`). O que vem pronto do Mantine (item de menu, "Fechar" da janela, opção de lista, setas do número) recebe isso no tema, por `scripts/gerar-tema.ts`. O teste `clicavel.spec.ts` passa o mouse em cada peça e acusa a que ficou parada.
- **Painel de seleção: a marca desliza.** Vale para lista ou troca em que um só item fica marcado e escolher outro muda o que a tela mostra, como o menu lateral e o cartão "Seções" da Configuração. Pedido do dono em 2026-12-24:
  - a marca (fundo, contorno e sombra) é uma peça só, que vai do item de antes até o novo em 200 ms, `ease-out`, por trás dos nomes. O conteúdo troca na hora, sem esperar a marca;
  - outra escolha no meio do caminho: ela segue de onde está, sem pular;
  - ao abrir a tela, nada desliza;
  - não vale para respostas dentro de janelas e formulários, nem onde dá para marcar vários: ali o botão só muda de cor.
- **Passar páginas: o conteúdo desliza para o lado da seta.** Vale para setas de anterior e seguinte, como as do mês e as da semana. Pedido do dono em 2026-12-24:
  - o conteúdo novo entra do lado da seta, com 16 px de deslize e opacidade de 0,35 a 1, em 200 ms, `ease-out`. De 0, piscava;
  - o conteúdo de antes fica na tela até o novo chegar: nada some nem fica em branco;
  - numa janela, se a altura muda, ela acompanha nos mesmos 200 ms;
  - só o conteúdo se mexe: título e setas ficam parados, e o foco continua na seta.
- **Nas duas,** com `prefers-reduced-motion` a troca é na hora. As peças prontas são `MarcaDoItem.tsx` e `deslize.module.css`, em `app/src/componentes/`.
- **Foco:** contorno de foco `outline: 2.5px dashed` na cor do contorno, `outline-offset: 3px`, em toda peça clicável.
- O selo do cronômetro na pílula ATUAL marca o tempo andando. Com `prefers-reduced-motion`, fica parado.
- A saudação muda com o período ("Bom dia", "Boa tarde", "Boa noite"), e a mensagem acompanha.

## Ideias em aberto
- Estado "Preenchido" no Campo, com o valor em tinta escura em vez de cinza.
- "Fim de noite" saiu, confirmado em 2026-12-11; "Treino" na grade fica para a revisão da Configuração.

## Como rodar
```bash
cd ~/Documents/Figma/Bosco/gerador
python3 gen_tokens.py            # tokens + contraste (--criar só na primeira vez)
python3 gen_ds.py                # componentes
python3 prancha.py && python3 prancha.py quinas
python3 gen_telas.py             # todas as telas (ou: hoje semana mes plano pendencias simulados desempenho config)
python3 test_conferencia.py && python3 lint_tokens.py && python3 rebarba.py
python3 medir.py "Hoje" && python3 checklist.py "Hoje" "Hoje" --com "Hoje — calendário aberto" --com "Hoje — metas abertas" --com "Hoje — notificações abertas"
```

Related: Inventário de funções · Spec v2 · Plano · Diário
