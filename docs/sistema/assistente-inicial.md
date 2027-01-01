---
title: Assistente inicial
date: 2026-12-14
tags: [sistema, assistente, onboarding]
---

# Assistente inicial

> [!NOTE]
> **Situação em 2026-12-26:** **em parte.** Funcionam os 5 passos, a prévia, o botão Dividir, o aviso de que a lista não cabe, o rascunho, o Resumo e o Começar. Ainda não existem o "Mais detalhes", o assistente de conectar a IA e a importação por arquivo (só a lista colada). O tempo livre é só por semana.

Aprovado pela cliente em 2026-12-14. Origem: [spec do assistente](../specs/2026-12-13-assistente-configuracao-design.md).

## Ideia

Quem abre o Bosco pela primeira vez sai com um plano rodando em poucos minutos. O assistente pergunta só o que o motor precisa; o resto vem pronto, com os padrões à vista, ou fica para **Mais detalhes** (opcional) ou para a hora de usar.

```mermaid
flowchart LR
    V[Hoje vazio] -->|Modelo ENEM ou do zero| P1[1 Perfil] --> P2[2 Datas<br/>e reta final] --> P3[3 Matérias] --> P4[4 Dia<br/>e tempo livre] --> P5[5 Assuntos] --> R[Resumo]
    R -->|Começar| H[Hoje]
    R -->|Configurar mais detalhes| MD[Mais detalhes<br/>opcional] -->|Concluir| H
    P5 -.Usar minha IA.-> IA[Conectar a IA]
```

## Regras

- Tela cheia, sem menu: perguntas à esquerda, **prévia do plano** à direita, que cresce a cada passo. Nada na prévia é clicável.
- Pulam-se o Perfil, o Dia e os Assuntos; ficam os padrões. Datas e Matérias são obrigatórias.
- **Datas:** nome do plano, início e data limite (depois do início e até 31/12/2150). Plano com menos de 4 semanas ganha aviso, sem bloquear. **Reta final:** uma chave de liga e desliga (desligada = Sem) e, com ela ligada, Padrão (9 semanas antes da data limite, acompanha a data) · Personalizada (data ou N semanas antes). ENEM vem com Padrão; do zero e plano curto, desligada. Padrão em plano curto demais (a reta ocuparia o plano todo) vira Sem. **Modelo ENEM (D5, 2026-12-18):** data limite no primeiro domingo de novembro pelo menos 4 semanas depois do início; reta final Padrão = data limite − 63 dias; fases "1º semestre" até 30/jun do ano da prova, "2º semestre" até a véspera da reta final e "Reta final" (Só simulados).
- **Matérias:** ENEM já marcadas; do zero, a pessoa escreve. Ícone e cor sugeridos, trocáveis. Pelo menos uma.
- **Dia:** blocos, dias de estudo e **tempo livre planejado** (quanto e por período; ver [Motor](motor.md#tempo-livre-planejado)). Cada bloco recebe uma matéria por vez: para estudar duas no mesmo período, a pessoa divide o bloco em dois menores (ex.: Tarde 1 e Tarde 2). O "?" ao lado do título do passo ensina isso ([dicas](../specs/2026-12-27-dicas-design.md)).
  - **Dividir:** o botão ao lado da lixeira parte o bloco em 2 ou em 3 de duração igual, com os nomes numerados (Tarde 1, Tarde 2, Tarde 3); a pessoa ajusta os horários depois. Bloco curto demais, ou com a hora errada, é recusado e nada se perde. Só no assistente: na Configuração, dividir mexeria numa grade que já tem tarefas.
  - **Quando um período tem mais de um bloco** (só no modelo ENEM, e só quando muda a grade): **Matérias diferentes** (padrão) ou **Uma matéria só**. [Decisão do dono](../decisoes/2026-12-26-tempo-e-caso-2026.md): os dois jeitos têm que ser possíveis, e quem monta o tempo é a pessoa.
- **Assuntos:** por matéria, Importar cronograma, Digitar (janela Novo assunto, com seletor de matéria) ou Depois (padrão). Cartão "Planejar com a sua IA" sempre visível; em destaque com plano de 6 meses ou mais.
- **Aviso de que não cabe:** do passo Dia em diante, a prévia avisa em vermelho, sem bloquear, quando uma matéria passa da véspera da reta final (sem reta final, da data limite) ou não termina por falta de blocos na grade, e diz o que fazer: dividir os blocos ou diminuir o tempo livre e, no plano do zero, também estudar em mais dias (no ENEM a grade deixa o domingo livre). É a mesma conta do cartão Grade semanal da Configuração. Sem assuntos no rascunho, não há aviso.
- **Resumo:** o que veio pronto, cada item com Ajustar. O aviso de que não cabe aparece aqui também, e o Ajustar dele leva ao passo Dia. Começar leva ao Hoje; Configurar mais detalhes abre a lista opcional.
- **Mais detalhes:** Eventos, Fases, Metas, Atividades fixas, Simulados, Lembretes, Revisão e Conectar a IA. Cada item usa as janelas da Configuração; o que já foi feito mostra um resumo e Editar. Concluir a qualquer momento.
- **Grade que nasce pronta:** no modelo ENEM ela segue os blocos da pessoa, pela [grade do modelo ENEM](#grade-do-modelo-enem). Do zero, as matérias marcadas se revezam nos blocos, dia a dia; com 10 blocos ou mais na semana, o último vira Revisão.
- O plano só existe ao clicar Começar (ou ao seguir para a IA). Antes é rascunho. Sair no meio guarda as respostas, e o Hoje vazio mostra **Continuar configuração**.
- Primeiro Hoje: matéria sem assuntos aparece como "sem assuntos ainda", com Adicionar assuntos; sem pendência nem notificação.

## Grade do modelo ENEM

O período de um bloco vem da hora em que ele começa: **Manhã** antes das 12:00, **Tarde** antes das 18:00, **Noite** depois. A regra está em `modelos.rs`. Depois do Começar, cada bloco se troca em Configuração > Grade semanal.

O modelo começa com três blocos, um por período:

| | Seg | Ter | Qua | Qui | Sex | Sáb |
|---|---|---|---|---|---|---|
| Manhã | Matemática | Matemática | Matemática | Matemática | Matemática | Simulado |
| Tarde | Física | Química | Humanas | Biologia | Linguagens | Simulado |
| Noite | Linguagens | Biologia | Física | Química | Revisão | Livre |

- **Dois blocos por dia, de segunda a sexta:** Matemática em quatro dias, as outras matérias uma vez por semana, e Revisão na sexta. Com um dia útil desmarcado, Matemática fica com três dias e a semana, sem Revisão; com dois, falta também Biologia. **Um bloco:** só Matemática.
- **Outros formatos, do primeiro ao penúltimo dia útil marcado:** Matemática fica com a manhã, ou só com o primeiro bloco do dia se não houver manhã ou se só houver manhã. Linguagens fica com um bloco no primeiro dia. Química, Física, Humanas e Biologia dividem o resto na proporção 5, 4, 4 e 3, variando dentro do período ou com uma matéria por período, conforme a escolha do passo Dia.
- **No último dia útil:** Matemática de manhã (sem manhã, no primeiro bloco), um bloco de Revisão e, depois dele, Humanas e Linguagens, com a frente para a matéria que ainda não apareceu na semana. Se só sobrar uma vaga, a matéria que falta fica com ela, e a semana fica sem Revisão.
- **Sábado:** Simulado de manhã e à tarde. **Domingo:** livre.
- Matéria do modelo desmarcada deixa o bloco livre. Matéria acrescentada pela pessoa nasce sem bloco, e o aviso diz isso.
- Estar na grade não garante receber assunto: o [tempo livre](motor.md#tempo-livre-planejado) sai dos últimos blocos da semana.

Related: [Sistema](INDEX.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Motor](motor.md)
