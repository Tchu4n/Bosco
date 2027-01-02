---
title: Simulados, parte 1
date: 2027-01-02
tags: [decisao, simulados, historico, dados]
---

# Simulados, parte 1

Decisões que surgiram ao construir o [Plano 14](../planos/2027-01-01-simulados.md). O desenho aprovado pelo dono está na [spec](../specs/2027-01-01-simulados-design.md), e as regras, em [Simulados](../sistema/simulados-e-provas.md).

**O Histórico**
- **Área de mesmo número não é a mesma área.** O número de uma área que saiu pode ir para outra. Sem cuidado, desfazer uma linha antiga poria os acertos de Humanas em Matemática, ou trocaria o nome dela. O Histórico refaz de que mudança cada área veio (`origens_das_areas`, em `historico.rs`) e recusa quando não é a mesma. A que volta por um Desfazer continua sendo a de antes.
- **O registro não troca de categoria,** nem por uma gravação montada à mão.
- **Apagar vale pelo número do registro,** como nos lembretes: se a IA o mudou um instante antes, ele é apagado assim mesmo, e o Desfazer o traz de volta.

**As telas**
- **O aviso da 2ª vez só aparece depois de haver um acerto digitado.** Um registro sem acertos sempre ocupa uma linha só dele, e a janela não avisa.
- **Mudança de fora não se perde na janela da categoria.** Se a IA mudou uma área enquanto a pessoa editava outra, as duas mudanças ficam.
- **Registrar noutra categoria abre a dela.** A janela deixa trocar a categoria; sem isso, o aviso dizia "Simulado registrado" e o registro não aparecia na página.
- **Nome sugerido com mais de 60 letras** é recusado ao salvar, e a pessoa encurta.
- **Ao apagar o último registro de uma linha,** o foco vai para a linha seguinte.

**Para quem mexer nisto depois**
- **O banco passou à versão 11.** O `bosco-mcp` antigo recusa o banco novo: a atualização troca o app e o conector juntos.
- **Importar um plano troca os simulados,** e a resposta do `bosco-mcp --importar` diz quantos saíram e entraram.
- **Os testes de tela não juntam registros na mesma linha:** os dados falsos (`simulados-exemplo.ts`) sempre criam linha nova. Quem confere a junção são os testes do núcleo.
- **A tela não faz conta.** Linha, total, porcentagem, resultado e o aviso da 2ª vez vêm de `simulados.rs`. A exceção é o "82 de 115" da janela de registrar, que soma o que está digitado.
- **Salvar não confere se a categoria mudou** desde que a janela abriu. Hoje só a pessoa mexe em categoria; quando a IA puder (Configuração C), rever.

**Aceito por enquanto**
- Um lote que apagasse a categoria antes do registro não se desfaria pela linha; na ordem contrária, sim. Nada no app grava um lote assim.
- Se a IA desfizer um registro enquanto a pessoa o edita, a janela diz "Este simulado mudou depois" a cada Salvar, sem dizer que é preciso cancelar e registrar de novo.
- Com a linha aberta na tabela, se um registro entra e outro sai dela ao mesmo tempo, a linha pode fechar.

Related: [Plano 14](../planos/2027-01-01-simulados.md) · [Spec](../specs/2027-01-01-simulados-design.md) · [Simulados](../sistema/simulados-e-provas.md) · [Operações](../sistema/operacoes-desfazer-ia.md#simulados) · [Revisão no Hoje e dia de revisão](2027-01-01-revisao-e-dia-de-revisao.md)
