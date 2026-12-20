---
title: "Spec: assistente de configuração inicial"
date: 2026-12-13
tags: [spec, assistente, onboarding, configuracao]
---

# Assistente de configuração inicial

Brainstorm de 2026-12-13 com o dono. É o D3 da lista de revisão; a divisão da Configuração em simples e avançado (D2) sai daqui: o que o assistente pergunta é o "simples".

## Intenção

Quem abre o Bosco pela primeira vez sai com um **plano rodando**, em poucos minutos, sem configurar tudo. O assistente pergunta só o que o motor precisa para encaixar a semana; o resto vem pronto (padrões à vista) ou é perguntado na hora em que a pessoa for usar. É o meio-termo entre "poucas perguntas e um Hoje vazio" e "só sai com o plano completo".

## Metas, não-metas, anti-metas

- **Metas:**
  - cair num Hoje com blocos e matérias de verdade ao terminar;
  - ver o plano se montando enquanto responde (prévia ao lado);
  - os padrões ficam visíveis e corrigíveis, nunca escondidos;
  - a pessoa descobre que pode planejar com a própria IA (conector MCP).
- **Não-metas:**
  - chat dentro do Bosco (continua adiado, como decidido em 2026-12-08);
  - fases extras, eventos, metas, simulados, lembretes, atividades fixas e temas no assistente;
  - modelos além do ENEM (por enquanto: ENEM e "Criar do zero");
  - refazer o assistente depois (a Configuração já edita tudo).
- **Anti-metas:**
  - configurar dar mais trabalho que a planilha;
  - obrigar a configurar tudo antes de usar;
  - tour guiado depois do assistente;
  - a prévia poluir a tela a ponto de atrapalhar a pergunta.

## Restrições

- Fase de design: as telas são desenhadas no FigCraft (gerador em `~/Documents/Figma/Bosco/gerador/`, componentes da folha). A stack não foi escolhida; a máquina de estados e a gravação ficam descritas aqui para quem construir.
- Valem os princípios do [Sistema](../sistema/INDEX.md): avisa, não bloqueia; tudo se desfaz; nada fixo de um vestibular.
- Sem conta nem login: o Bosco funciona local.

## Abordagens consideradas

- **A. Janela no centro, sobre o Hoje vazio.** Barata e igual aos modais existentes, mas o plano só aparece no fim e os padrões ficam escondidos.
- **B. Tela dividida: perguntas à esquerda, prévia do plano à direita (escolhida pelo dono).** O plano nasce a cada resposta e os padrões ficam à vista; custa desenhar a prévia em cada estado. **Condição do dono:** não pode ficar poluído. Se a primeira tela desenhada (Matérias, a mais cheia) ficar poluída, volta-se para A.
- **C. Página única com perguntas empilhadas.** Rápida, mas mistura decisões numa tela só.

## Triagem

| | O que | Por quê |
|---|---|---|
| **No assistente** | nome (pode pular), início e data limite, matérias, blocos e dias, de onde vêm os assuntos | sem isso o motor não tem o que encaixar |
| **Padrão pronto** | cor e ícone de cada matéria; blocos Manhã 06:00–10:50, Tarde 14:00–18:00, Noite 19:00–21:00; dias Seg–Sáb, domingo livre; grade montada a partir das matérias e blocos; fases; intervalos de revisão 1/7/15/30 | serve à maioria; perguntar seria atrito |
| **Na hora de usar** | fases extras, eventos, metas, categorias e partes de simulado, categorias de lembrete, atividades fixas, temas, conectar a IA | quem nunca usar não precisa decidir |

## Fluxo

```mermaid
stateDiagram-v2
    [*] --> Entrada: Hoje vazio
    Entrada --> Perfil: Usar modelo ENEM
    Entrada --> Perfil: Criar do zero
    Perfil --> Datas: Continuar ou Pular
    Datas --> Materias: Continuar (datas válidas)
    Materias --> Dia: Continuar (1 matéria ou mais)
    Dia --> Assuntos: Continuar ou Pular
    Assuntos --> Resumo: Continuar ou Pular
    Assuntos --> ConectarIA: Usar minha IA
    Resumo --> Hoje: Começar
    ConectarIA --> Hoje: termina o assistente inicial
    Hoje --> [*]
    Datas --> Perfil: Voltar
    Materias --> Datas: Voltar
    Dia --> Materias: Voltar
    Assuntos --> Dia: Voltar
    Resumo --> Assuntos: Voltar
```

- O assistente ocupa a tela toda, sem o menu lateral. **Sair** (no canto) volta ao Hoje vazio, que passa a mostrar **Continuar configuração** no lugar dos dois botões (decisão minha).
- **Voltar** nunca apaga o que já foi respondido.
- **Fechar no meio** guarda o rascunho; ao abrir o Bosco de novo, o assistente volta no passo em que parou, com tudo preenchido.
- **Ao terminar**, grava `assistente_concluido_v1`. Com a versão no nome, uma novidade futura pode ganhar uma tela de "Novidades" sem obrigar a refazer o assistente.
- O plano só passa a existir de verdade ao clicar **Começar** (ou ao seguir para a IA). Até lá é rascunho, e nada aparece no Hoje nem no histórico.

## As telas

Cada tela tem um título que pede uma ação, uma frase curta dizendo por que a informação importa e os botões **Voltar** (menos na primeira), **Continuar** e, quando a tela não é obrigatória, **Pular por enquanto**. Um indicador "2 de 5" fica no topo da coluna das perguntas.

### Prévia (coluna da direita)

Um retrato do plano que cresce passo a passo: saudação com o nome → faixa do início à data limite com as fases → pílulas das matérias → uma semana com os blocos preenchidos pela grade gerada → contagem de assuntos por matéria.

- **Contra a poluição:** a parte que a pergunta atual muda fica em destaque; o resto fica esmaecido. Nada da prévia é clicável, e ela não mostra números além do necessário.
- A prévia ocupa cerca de 40% da largura; as perguntas, o resto.

### 1. Como te chamamos?

- **Para quê:** "O Bosco usa seu nome nas saudações e lembra do seu aniversário."
- **Campos:** nome; aniversário (Campo de data, dia e mês).
- **Padrões:** vazios.
- **Validação:** nenhuma. Nome até 40 caracteres.
- **Pular:** a saudação fica sem nome ("Bom dia").
- **Prévia:** a saudação "Bom dia, Fulana" aparece.

### 2. Para quando é o plano?

- **Para quê:** "Com o início e a data limite, o Bosco calcula quanto tempo você tem para cada matéria."
- **Campos:** nome do plano; início; data limite.
- **Padrões:**
  - ENEM: nome "ENEM <ano>", início na próxima segunda, data limite no 1º dia do ENEM daquele ano (editável);
  - do zero: nome vazio, início na próxima segunda, data limite vazia.
- **Validação:** data limite obrigatória e depois do início. Plano com menos de 4 semanas ganha um aviso, mas segue (avisa, não bloqueia).
- **Prévia:** a faixa do início à data limite, com as fases. ENEM: 1º semestre, 2º semestre e reta final (Só simulados). A reta final começa cerca de 9 semanas antes da data limite (1º de setembro para uma prova em 7 de novembro) e acompanha a data limite se ela mudar (decisão minha). Do zero: uma fase "Conteúdo" do início à data limite.

### 3. O que você vai estudar?

- **Para quê:** "Cada matéria ganha uma fila de assuntos e um lugar na sua semana."
- **Campos:**
  - ENEM: as matérias do modelo já marcadas, cada uma desmarcável: Matemática, Física, Química, Biologia, Linguagens e Humanas (decisão minha, a partir das matérias das telas);
  - do zero: lista vazia.
  - Em ambos: "+ Matéria" (nome até 24 caracteres; cor e ícone sugeridos sozinhos e trocáveis pelo modal Nova matéria que já existe).
- **Validação:** pelo menos uma matéria.
- **Prévia:** as pílulas das matérias com cor e ícone.

### 4. Como é o seu dia de estudo?

- **Para quê:** "Seus blocos e dias dizem quanto tempo cabe por semana."
- **Campos:** blocos (nome, início, fim; adicionar ou tirar); dias ativos (Seg a Dom).
- **Padrões:** Manhã, Tarde e Noite nos horários do modelo; Seg–Sáb.
- **Validação:** pelo menos um bloco e um dia; horários sem sobreposição.
- **Pular:** ficam os padrões.
- **Prévia:** a semana com os blocos, já preenchida pela grade gerada (ver Grade automática).

### 5. De onde vêm os assuntos?

- **Para quê:** "Os assuntos de cada matéria formam a fila que o Bosco encaixa na sua semana."
- **Campos:** uma linha por matéria, com **Importar cronograma**, **Digitar** e **Depois**. "Depois" já vem marcado.
  - Importar abre o modal Importar cronograma, que já existe (lista colada ou arquivo, prévia, efeito na previsão), na fila daquela matéria.
  - Digitar abre o modal Novo assunto, que já existe, para adicionar um a um.
- **Cartão de IA** (ícone `sparkle`, sempre visível abaixo da lista):
  - plano de 6 meses ou mais: "Seu plano tem 10 meses. Planos longos têm centenas de assuntos: a sua IA (Claude, Gemini) monta as filas pelo conector do Bosco.";
  - plano menor: "Você também pode planejar com a sua IA, pelo conector do Bosco.";
  - botão **Usar minha IA**: abre o assistente de conectar a IA.
- **Pular:** todas as matérias ficam em "Depois".
- **Prévia:** a contagem de assuntos de cada matéria ("Matemática · 44 assuntos", "Física · depois").

### Resumo: seu plano está pronto

- **Para quê:** mostrar o que foi montado e o que veio pronto, antes de entrar.
- **Conteúdo:**
  - a prévia completa em destaque;
  - uma lista curta do que veio por padrão, cada item com **Ajustar** (leva à seção da Configuração): "Sua semana: Matemática de manhã, Física e Química à tarde…", "Fases: 1º semestre, 2º semestre, reta final", "Revisões: 1, 7, 15 e 30 dias depois".
- **Botão:** Começar → Hoje.

## Grade automática

- **ENEM:** a grade do modelo (a mesma das telas de exemplo).
- **Do zero** (proposta minha): as matérias se revezam nos blocos dos dias ativos, em rodízio, e cada matéria ganha ao menos um bloco por semana. Se a semana tiver 10 blocos ou mais, um deles vira bloco de revisão.
- A grade é ajustável depois, na Semana (edição em níveis) ou na Configuração.

## Assistente de conectar a IA

- Só o **conector MCP**: a IA da própria pessoa, no app dela (Claude Desktop, por exemplo), mexe nos dados do Bosco.
- O passo a passo termina num botão **Abrir minha IA**, que abre o app ou o site da IA com um pedido pronto ("Monte as filas de assuntos do meu plano no Bosco…"). Se a IA não aceitar texto pré-preenchido, o botão copia o pedido e abre a IA.
- O desenho detalhado desse assistente é um brainstorm próprio, depois deste. A documentação que dá contexto à IA sobre o Bosco fica para quando o app estiver rodando.

## O primeiro Hoje

- Matéria sem assuntos aparece no bloco como "Matemática · sem assuntos ainda", com o atalho **Adicionar assuntos** (abre a mesma escolha da tela 5 para aquela matéria). Não vira pendência nem notificação, para não fazer barulho logo no primeiro dia.
- Se a pessoa foi para a IA, o Hoje mostra o mesmo atalho até as filas chegarem.

## Telas a desenhar

1. Assistente — 1 Perfil
2. Assistente — 2 Datas (modelo ENEM)
3. Assistente — 3 Matérias (ENEM; **a primeira a desenhar**, para o dono julgar a poluição)
4. Assistente — 3 Matérias (do zero, com uma matéria criada)
5. Assistente — 4 Dia
6. Assistente — 5 Assuntos (plano de 10 meses, com o cartão de IA em destaque)
7. Assistente — Resumo
8. Hoje — primeiro dia, com matérias sem assuntos
9. Ícone `sparkle` acrescentado aos ícones da folha de componentes

## Fica com quem desenhar

Layout, componentes (reaproveitar os da folha: Campo, Campo de data, Botão adesivo, Pílula de matéria, Opção de rádio, Aviso), dados de exemplo coerentes com os dados de exemplo, a forma do indicador de passos e a microcopy fina além do que está aqui.

## Na construção

- Rascunho gravado a cada passo de forma atômica (gravar num arquivo temporário e renomear), para que fechar a janela no meio não corrompa nada.
- A flag `assistente_concluido_v1` e o rascunho ficam junto dos dados locais do plano.

Related: Planejamento configurável · Plano genérico · [Sistema](../sistema/INDEX.md) · [Decisão: IA via MCP](../decisoes/2026-12-08-ia-via-mcp.md)

## Revisão de 2026-12-14 (pedido do dono)

- **Reta final no passo 2:** Sem · Padrão · Personalizada (data de início ou N semanas antes). ENEM vem com Padrão; do zero e plano curto, com Sem.
- **Tempo livre planejado no passo 4:** quanto e por período (semana, mês ou fase). Ver [motor](../sistema/motor.md#tempo-livre-planejado).
- **Digitar assuntos** abre o Novo assunto, que agora tem o seletor de matéria (já preenchido com a matéria da linha).
- **Mais detalhes, opcional, depois do Resumo.** O Resumo ganha "Configurar mais detalhes" ao lado de Começar. A tela Mais detalhes lista o que ficou "na hora de usar" (eventos, fases, metas, atividades fixas, simulados, lembretes, revisão, conectar a IA); cada item abre a seção com as mesmas janelas da Configuração, sem telas duplicadas. Concluir a qualquer momento. Quem clica em Começar segue a regra antiga: configura na hora de usar.
- "Marcos" passa a se chamar **Eventos**.

Related: [Índice](../INDEX.md) · [Assistente inicial](../sistema/assistente-inicial.md) · [Mapa das telas](../design/mapa-telas.md)
