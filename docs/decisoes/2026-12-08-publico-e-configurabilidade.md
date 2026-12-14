---
title: "Decisão: público e configurabilidade"
date: 2026-12-08
tags: [decisao, produto]
---

# Decisão: público e configurabilidade

**Status:** decidida em 2026-12-08, pelo dono do projeto.

## Contexto

O app nasce da entrevista com a Fulana, mas poderia ser feito só para ela (matérias, cores e cursos fixos) ou para qualquer estudante.

## Decisão

Modular e altamente configurável, para servir a ela e potencialmente a outras pessoas. O caso da Fulana é o principal e o primeiro caso de uso. As planilhas de 2026 mostram como ela estuda hoje; o objetivo é facilitar 2027.

## Consequências

- Matérias, cores, cursos, blocos, categorias de lembrete e de simulado, metas e datas são **dados**, não código.
- O app vem com um **modelo inicial** (o perfil da Fulana / ENEM) para não exigir configurar tudo antes de usar (ver anti-metas na [visão geral](../visao-geral.md)).
- O modelo de dados precisa ter usuário (ou perfil) desde o começo, mesmo que o login venha depois.

Related: [Visão geral](../visao-geral.md) · Requisitos
