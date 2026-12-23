---
title: Fatia 1 — dados em tabelas, assistente e app que começa vazio
date: 2026-12-18
tags: [decisao, dados, assistente, plano-2]
---

# Fatia 1 — dados em tabelas, assistente e app que começa vazio

Decisões do dono para o [Plano 2](../planos/2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md), aprovadas em 2026-12-18. O detalhe de cada uma está na seção "Decisões" do plano; a regra que mudou foi editada em `sistema/`.

- **O app instalado começa vazio.** Nada de plano de exemplo no banco novo: a pessoa cai em "Boas-vindas ao Bosco". O exemplo fica só nos testes. Para testar rápido, há a importação do ENEM Medicina.
- **D1. Dados em tabelas já na fatia 1**, enquanto o banco da cliente só tinha dados de teste. A migração 3 converte o banco antigo ([ADR-003](../stack/adr/ADR-003-dados-sqlite-oplog.md)).
- **D2. Tempo livre em minutos por semana** ([motor](../sistema/motor.md)). "Por mês" e "por fase" ficam para depois.
- **D3. A cor da matéria é guardada como nome do token** (`materia/mat`), nunca como hex ([modelo de dados](../sistema/modelo-de-dados.md)).
- **D4. O rascunho do assistente fica em `rascunho.json`**, ao lado do banco, fora do histórico.
- **D5. Datas padrão do modelo ENEM:** prova no primeiro domingo de novembro, reta final 9 semanas antes ([assistente inicial](../sistema/assistente-inicial.md)).
- **D6. Fora da fatia 1:** arrasto, "Ficou de ontem", "Usar minha IA", "Configurar mais detalhes", planilha e PDF.
- **D7. Campo de data digitado** (DD / MM / AAAA), sem biblioteca nova de calendário.
- **D8. Teste visual automático** só no Hoje, no Hoje vazio e no Assistente "3 Matérias"; as outras telas o dono confere a olho.
- **Registro de erros aprovado** ([diagnóstico](../sistema/diagnostico.md)).

Related: [Decisões](INDEX.md) · [Plano 2](../planos/2026-12-18-fatia-1-do-hoje-vazio-ao-dia.md) · [Assistente inicial](../sistema/assistente-inicial.md)
