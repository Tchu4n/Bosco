---
title: Diagnóstico e registro de erros
date: 2026-12-18
tags: [sistema, erros, log, suporte]
---

# Diagnóstico e registro de erros

> [!NOTE]
> **Situação em 2026-12-24:** **em parte.** O registro em arquivo está pronto, no app e no conector (crate `bosco-registro`). Ainda não existem o botão Copiar relatório, a seção Ajuda da Configuração e o modo diagnóstico.

O Bosco não tem conta nem servidor. Quando algo dá errado na máquina da pessoa, o app guarda um registro local que ela pode mandar a quem dá suporte. Nada sai do computador sozinho.

## O que fica registrado

- **Sempre:** cada falha, com data e hora, versão do app, sistema (Windows ou Linux, sem a versão), onde aconteceu (tela, comando ou ferramenta da IA) e a mensagem técnica.
- **Não entram:** as recusas do dia a dia ("essa troca não muda nada"), que só aparecem com `BOSCO_LOG=debug`.
- **Só no modo diagnóstico:** também os passos que levaram até lá (qual comando rodou e quanto tempo levou). O modo liga na Configuração e desliga sozinho depois de 24 horas.
- **Nunca:** o conteúdo da pessoa. Nomes de matéria, assunto, meta, pendência e anotação não entram no registro; no lugar deles vai o número (id). Também não entram caminhos com o nome do usuário do computador.

## Onde fica

- Na pasta de registros do app: `%LOCALAPPDATA%\dev.bosco.estudos\logs\` no Windows e `~/.local/share/dev.bosco.estudos/logs/` no Linux. `bosco-app.AAAA-MM-DD.log` é do app e `bosco-mcp.AAAA-MM-DD.log` do conector da IA (cada programa no seu arquivo, para os dois não brigarem pela escrita).
- A gravação é direta, sem fila em segundo plano: com fila, a linha de um travamento se perdia. O núcleo não registra nada; quem registra é a ponte e o conector.
- Um arquivo por dia; ficam no máximo os 7 mais recentes de cada programa.

## Como chega a quem dá suporte

- Quando um erro aparece na tela, a mensagem é curta, sem jargão, e tem o botão **Copiar relatório**.
- Na Configuração, a seção **Ajuda** tem **Copiar relatório**, **Abrir pasta dos registros** e o interruptor do **modo diagnóstico**.
- **Copiar relatório** junta a versão do app, o sistema e o fim dos registros dos dois programas, pronto para colar numa mensagem. A pessoa vê o texto antes de mandar.

## Fora daqui

- Envio automático de erros: não existe (o app é local e sem conta).
- O plano de exemplo e a página do teste visual são assunto dos testes, não deste registro (o app instalado começa vazio).

Related: [Sistema](INDEX.md) · [Operações, desfazer e IA](operacoes-desfazer-ia.md)
