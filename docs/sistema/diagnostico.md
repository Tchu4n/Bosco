---
title: Diagnóstico e registro de erros
date: 2026-12-18
tags: [sistema, erros, log, suporte]
status: aprovada
---

# Diagnóstico e registro de erros

**Status:** aprovada pelo dono em 2026-12-18. O registro em arquivo já existe (crate `bosco-registro`); a tela (Copiar relatório, modo diagnóstico) entra junto com a tela de Configuração, numa fatia seguinte. O prompt da parte do Rust está em [Prompt: registro de erros](../planos/2026-12-18-prompt-log-de-erros.md).

O Bosco não tem conta nem servidor. Quando algo dá errado na máquina da pessoa, o app guarda um registro local que ela pode mandar a quem dá suporte. Nada sai do computador sozinho.

## O que fica registrado

- **Sempre:** cada erro, com data e hora, versão do app, sistema (Windows 11, Linux…), onde aconteceu (tela, comando ou ferramenta da IA) e a mensagem técnica.
- **Só no modo diagnóstico:** também os passos que levaram até lá (qual comando rodou e quanto tempo levou). O modo liga na Configuração e desliga sozinho depois de 24 horas.
- **Nunca:** o conteúdo da pessoa. Nomes de matéria, assunto, meta, pendência e anotação não entram no registro; no lugar deles vai o número (id). Também não entram caminhos com o nome do usuário do computador.

## Onde fica

- Na pasta de registros do app: `%LOCALAPPDATA%\dev.bosco.estudos\logs\` no Windows e `~/.local/share/dev.bosco.estudos/logs/` no Linux. `bosco-app.AAAA-MM-DD.log` é do app e `bosco-mcp.AAAA-MM-DD.log` do conector da IA (cada programa no seu arquivo, para os dois não brigarem pela escrita).
- Um arquivo por dia; ficam no máximo os 7 mais recentes de cada programa.

## Como chega a quem dá suporte

- Quando um erro aparece na tela, a mensagem é curta, sem jargão, e tem o botão **Copiar relatório**.
- Na Configuração, a seção **Ajuda** tem **Copiar relatório**, **Abrir pasta dos registros** e o interruptor do **modo diagnóstico**.
- **Copiar relatório** junta a versão do app, o sistema e o fim dos registros dos dois programas, pronto para colar numa mensagem. A pessoa vê o texto antes de mandar.

## Fora daqui

- Envio automático de erros: não existe (o app é local e sem conta).
- O plano de exemplo e a página do teste visual são assunto dos testes, não deste registro (o app instalado começa vazio).

Related: [Sistema](INDEX.md) · [Operações, desfazer e IA](operacoes-desfazer-ia.md)
