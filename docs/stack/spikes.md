---
title: "Spikes da stack"
date: 2026-12-14
tags: [stack, spikes]
status: proposta
---

# Spikes da stack

Código descartável, só depois da aprovação do dono. Cada spike tem de 1 a 2 dias e um critério objetivo.

| # | Incerteza | O que fazer | Passa se | Falha se | Decide |
|---|---|---|---|---|---|
| 1 | O motor em Rust cumpre as regras | Motor de encaixe com as regras de [motor.md](../sistema/motor.md), rodando o plano ENEM Medicina (8 matérias, ~640 itens, 44 semanas); testes das 7 regras | reencaixe completo em **< 50 ms**, as 7 regras com teste verde, `clippy` estrito sem aviso | uma regra sem como testar | ADR-002 |
| 1b | O Claude Code gera código melhor em Rust ou em TS | O mesmo trecho (encaixe de uma fila numa semana) gerado em Rust e em TS, em **3 sessões novas por linguagem**, com os mesmos testes; compara a mediana | Rust com igual ou menos erro pego pelos testes e sem repetição de código | Rust pior nos dois | ADR-002 (S2 × S4) |
| 2 | Desfazer por op log é correto | Operações com inversa e lote no SQLite; importar 44 assuntos, fechar, reabrir, desfazer | o estado volta **idêntico** (hash das tabelas) após reiniciar; 1.000 operações sem erro | estado diferente após desfazer, ou o lote desfeito pela metade | ADR-003 |
| 3 | O MCP em outro processo convive com o app aberto | Binário `bosco-mcp` (rmcp) abrindo o banco direto (ADR-004 revisado), ligado ao agy e ao Claude Code, criando 10 assuntos com o app aberto; escritas IMMEDIATE | a interface mostra as mudanças em **< 1 s**, sem "database is locked", e o desfazer reverte o lote da IA | travamento, perda de escrita ou interface desatualizada | ADR-004; S1 × S3 |
| 4 | A identidade fica fiel no Tauri | Tela Hoje e o botão adesivo (5 estados e animação), buildados pelo Vite e abertos no Chromium do Playwright (a WebView2 do Windows 11 é do Edge, baseada no Chromium); Linux (WebKitGTK) só registrado | diferença visual contra o PNG do FigCraft **< 2% dos pixels** no Windows; animação sem queda de quadro; sem ajuste forçado no Mantine | sombra ou contorno diferentes, ou o Mantine exigindo muitos ajustes forçados | ADR-001, ADR-005, ADR-006 |
| 5 | Instalar e rodar numa máquina como a da cliente | Instalador sem assinatura no Windows 11 da cliente (4 GB); plano ENEM Medicina carregado, 10 min de uso, conector da IA ligado; soma de todos os processos (app, WebView2, `bosco-mcp`) | instala (passando pelo aviso do Windows), abre, grava, atualiza; app + conector usando **< 250 MB** de memória [limite proposto] | > 400 MB, ou travar a máquina | ADR-001 |

## Respondido pelo dono (2026-12-14)
Computador da cliente: Ryzen 3, 4 GB, Windows. Prioridade: código confiável gerado pelo Claude Code, sem precisar auditar. Prazo de janeiro: não importa. Backup: arquivo exportado. Instalador: sem assinatura.

Related: [Brainstorm](BRAINSTORM.md) · [ADRs](adr/INDEX.md)
