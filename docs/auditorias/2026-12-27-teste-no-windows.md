---
title: Teste no Windows em 2026-12-27
date: 2026-12-27
tags: [auditoria, windows, teste]
---

# Teste no Windows em 2026-12-27

O instalador do commit `cd8115b` num Windows 11 com 15,4 GB de memória, tela de 1920×1080 a 125%, instalado por cima da versão anterior. Uma pessoa clicou; o Antigravity guiou, mediu e escreveu o relatório.

## Passou

- **Instalação:** por cima, sem desinstalar; plano, matérias e tarefas iguais. Nenhum erro nos registros.
- **Janela:** arrastar pela barra, os quatro botões, menu recolhido que continua assim ao reabrir, arquivo do Explorador ignorado, letras nítidas.
- **Calendário:** trocar dois dias, trocar matéria só nesta semana, Folga e volta, Ctrl+Z.
- **Estudar num dia livre, sem ajuda:** achou sozinha em 1 minuto.
- **Configuração:** arrastar na fila, importar, grade, cancelar a data limite, perfil e Histórico.
- **Dicas:** o "?", a palavra sublinhada e o Esc.
- **IA:** criar três assuntos e desfazer, pelo `bosco-mcp`.

## Não passou

- **"Mudanças não salvas" não foi visto** em Configuração > Blocos e dias. No Linux ele aparece em janelas de 1280×720 a 1536×864, com 3, 4 e 6 blocos. [Inferência] Passou despercebido: era um texto igual aos rótulos do formulário. Corrigido no mesmo dia: fundo amarelo e ícone.
- **Memória:** 201 MB com 2 minutos e 256 MB com 37, contra a meta de 250. **O dono aceitou** ([ADR-001](../stack/adr/ADR-001-shell-desktop.md)).
- **O `bosco-mcp` continuou ligado** depois de desativado no Antigravity. Quem o inicia é o Antigravity, não o Bosco.

## Não foi conferido

- A cópia de segurança antes de instalar e a volta do plano no fim. As mudanças do teste ficaram no plano, com a cópia de logo depois da instalação guardada.
- Se os assuntos criados pela IA aparecem com o app aberto, sem fechar: ninguém olhou a tela.
- O assistente inicial, que ficou fora do roteiro.
- A memória nos 4 GB do computador anotado como o da cliente: o deste teste tem 15,4 GB.

## O que falta para começar a usar

Nas palavras de quem testou, "pensando no mínimo": pendências, revisão e simulado.

Related: [Próximas fatias](../proximas-fatias.md) · [Estado do projeto em 2026-12-26](2026-12-26-estado-do-projeto.md) · [Plano 7](../planos/2026-12-25-configuracao-plano-e-blocos.md)
