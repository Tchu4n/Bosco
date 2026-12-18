---
title: "Spec: assistente de conectar a IA"
date: 2026-12-14
tags: [spec, assistente, ia, mcp]
---

# Assistente de conectar a IA

Brainstorm de 2026-12-14 com o dono. **Aprovada** no mesmo dia; telas no plano. Continua a [spec do assistente inicial](2026-12-13-assistente-configuracao-design.md), que deixou este assistente para depois.

## Intenção

Qualquer estudante, inclusive quem só usou IA pelo navegador e nunca instalou nenhuma, sai deste assistente com uma **IA rodando no próprio computador e ligada ao Bosco**. A partir daí, a IA monta filas, importa cronogramas e ajusta o plano conversando. O assistente **ensina a instalar**, a entrar na conta e a ligar, sem pressupor conhecimento técnico.

**Por que no computador:** o Bosco funciona sem conta e sem servidor. As IAs de navegador só se ligam a um endereço na internet, e o ChatGPT grátis nem isso aceita. As IAs instaladas no computador se ligam ao Bosco localmente.

## Metas, não-metas, anti-metas

- **Metas:**
  - quem nunca instalou uma IA consegue sozinho, do zero até o primeiro pedido;
  - a pessoa escolhe entre app e terminal sabendo a vantagem de cada um;
  - a escolha da IA deixa claro o custo: Gemini grátis, Claude a partir do plano Pro;
  - o Bosco faz sozinho tudo o que der (achar a instalação, gravar a ligação, testar).
- **Não-metas:**
  - IA pelo navegador (ChatGPT, Gemini e Claude pelo site) e o caminho de copiar e colar: ficam de fora;
  - chat dentro do Bosco (continua adiado);
  - conta, servidor ou sincronização do Bosco;
  - outras IAs além de Gemini e Claude, por enquanto.
- **Anti-metas:**
  - jogar a pessoa no terminal sem ela ter escolhido;
  - parecer manual técnico (comandos e caminhos de arquivo só aparecem no caminho Terminal ou como saída de erro);
  - a IA mudar o plano sem deixar rastro: tudo vai para o Histórico e pode ser desfeito.

## Restrições

- Ligação por **conector MCP local**: a IA, no computador, conversa com o Bosco no mesmo computador.
- Fatos de 2026-12-14, que podem mudar e devem ser conferidos na construção:
  - **Antigravity** (Google): app de desktop com chat (versão 2) e terminal (`agy`); conta Google pessoal; grátis na fase de teste; aceita conectores locais.
  - **Claude:** app de desktop (o Bosco entra como extensão de um clique, `.mcpb`) e terminal (Claude Code). O Claude Code exige plano Pro ou maior. A extensão no app grátis não foi confirmada; por isso o assistente apresenta o Claude como "a partir do Pro".
- Valem os princípios do [Sistema](../sistema/INDEX.md): avisa, não bloqueia; tudo se desfaz.

## Abordagens consideradas

- **A. Conectar pelo navegador (conector remoto).** Exigiria conta e servidor do Bosco, e o ChatGPT grátis não aceita. Descartada.
- **B. Copiar e colar** (pedido pronto vai para a IA, resposta volta colada). Funciona em qualquer IA, mas a IA não enxerga o plano. Descartada pelo dono: a ideia é todo estudante ter a IA no computador.
- **C. IA no computador, ensinada do zero (escolhida).** O assistente ensina a instalar, entrar e ligar. A pessoa escolhe app ou terminal, e depois a IA.

## Fluxo

```mermaid
flowchart TD
    E[Usar minha IA<br/>passo 5 · Mais detalhes · Configuração] --> J{Já usa agy<br/>ou Claude Code?}
    J -->|sim, atalho| C
    J -->|não| F[1 · App ou terminal]
    F --> M[2 · Qual IA<br/>Gemini grátis · Claude a partir do Pro]
    M --> I[3 · Instalar<br/>o Bosco espera e percebe sozinho]
    I --> L[4 · Entrar na conta]
    L --> C[5 · Ligar ao Bosco<br/>Conectar → testando → conectado]
    C --> P[6 · Pronto<br/>Abrir minha IA com o pedido pronto]
    C -->|falhou| X[Erro com o que fazer<br/>tentar de novo · mostrar passo manual]
    X --> C
```

| App ou terminal | Gemini | Claude |
|---|---|---|
| **App** | Antigravity (app de chat) | app do Claude + extensão do Bosco |
| **Terminal** | `agy` | Claude Code |

## Passos

### 1. Como você prefere usar a IA?
- Duas opções, cada uma com a vantagem em uma linha:
  - **App:** "Uma janela de chat, igual à do navegador. O jeito mais fácil." (já vem marcada)
  - **Terminal:** "Para quem já usa linha de comando. Mais leve e mais rápido de instalar."
- Atalho embaixo: "Já tenho o agy ou o Claude Code instalado" → vai direto ao passo 5.

### 2. Qual IA?
- **Gemini** · grátis com a sua conta Google.
- **Claude** · a partir do plano Pro (pago).
- Escolher Claude mostra um aviso Info: "Precisa do Claude Pro ou maior. Sem ele, o Gemini funciona de graça." Não bloqueia.
- Nota embaixo (pedido do dono): o Bosco funciona com **qualquer IA que rode no computador e aceite conectores (MCP)**; o assistente só ensina estas duas. Para outra IA, o caminho é "Fazer manualmente" no passo 5.

### 3. Instalar
- Botão **Baixar** abre a página oficial da combinação escolhida. Embaixo, o passo a passo do sistema da pessoa (Windows, Mac ou Linux), com imagens.
- No caminho Terminal, em vez do download, a linha de instalação com **Copiar**.
- O Bosco **procura a instalação sozinho** enquanto a tela está aberta: "Esperando a instalação…" vira "Achei o Antigravity ✓" e libera Continuar.
- Se não achar: "Já instalei" força uma nova busca; persistindo, o passo segue e o problema aparece no teste do passo 5.

### 4. Entrar na conta
- Explica que é a mesma conta do navegador (Google ou Claude) e pede para abrir a IA uma vez e entrar.
- Botão **Abrir o Antigravity / Claude**. Continuar quando a pessoa confirmar.

### 5. Ligar ao Bosco
- Botão **Conectar**: o Bosco grava a ligação na IA escolhida (no app do Claude, instala a extensão) e **testa**.
- Estados: Conectar → Testando… → **Conectado ✓** (com o nome da IA).
- Erro: diz o que aconteceu em palavras simples e oferece **Tentar de novo** e **Fazer manualmente** (mostra o comando ou o arquivo, com Copiar).

### 6. Pronto
- "Sua IA já enxerga o Bosco." Três exemplos de pedido, o primeiro em destaque: "Monte as filas de assuntos do meu plano a partir deste cronograma".
- **Abrir minha IA**: abre a IA com o pedido pronto; se a IA não aceitar texto pré-preenchido, copia o pedido e avisa "Pedido copiado: cole na conversa".
- Lembra que tudo o que a IA fizer aparece no Histórico como "IA via MCP" e pode ser desfeito.
- **Presets** em destaque, antes dos exemplos: pedidos longos e prontos que configuram o plano todo. O primeiro é o [ENEM Medicina](../presets/enem-medicina.md), feito a partir das tabelas usadas no ENEM 2026. "Usar preset" abre a IA com o pedido inteiro. Os presets também ficam em Configuração → IA.
- **Concluir** volta de onde a pessoa veio (passo 5 do assistente inicial, Mais detalhes ou Configuração).

## Layout (proposta minha)

- Mesmo molde do assistente inicial: tela cheia, sem menu, perguntas à esquerda, Sair no canto e indicador "N de 6".
- À direita, no lugar da prévia do plano, um painel **"Sua IA no Bosco"** que vai se completando: escolha (app ou terminal), IA, instalada ✓, conta ✓, conectada ✓. No passo 6, mostra o que a IA pode fazer (montar filas, importar cronograma, mudar a grade, criar metas e lembretes).

## Onde fica depois (proposta minha)

- Nova seção **IA** na Configuração, depois de Histórico: estado da ligação ("Conectado ao Antigravity"), **Testar**, **Desconectar** e **Conectar outra IA** (reabre este assistente).
- Uma IA ligada por vez.

## O que fica para quem construir

- Onde cada ferramenta guarda a configuração de conectores, e como detectar a instalação em cada sistema (pode mudar entre versões; conferir na construção).
- O servidor MCP local do Bosco e o empacotamento da extensão `.mcpb`.
- As páginas oficiais de download e as linhas de instalação do terminal, na data da construção.
- **Documentação para a IA** (decisão do dono, 2026-12-14): quando o app estiver pronto, documentar como a IA usa o Bosco da melhor forma e acessa as ferramentas dele. Fica para depois do código, porque depende das ferramentas reais. O preset ENEM Medicina deve ser revisto junto.

Related: [Índice](../INDEX.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [Decisão: IA via MCP](../decisoes/2026-12-08-ia-via-mcp.md)
