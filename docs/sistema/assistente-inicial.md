---
title: Assistente inicial
date: 2026-12-14
tags: [sistema, assistente, onboarding]
---

# Assistente inicial

> [!NOTE]
> **Situação em 2026-12-24:** **em parte.** Funcionam os 5 passos, a prévia, o rascunho, o Resumo e o Começar. Ainda não existem o "Mais detalhes", o assistente de conectar a IA e a importação por arquivo (só a lista colada). O tempo livre é só por semana.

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
- **Datas:** nome do plano, início e data limite (depois do início). Plano com menos de 4 semanas ganha aviso, sem bloquear. **Reta final:** Sem · Padrão (9 semanas antes da data limite, acompanha a data) · Personalizada (data ou N semanas antes). ENEM vem com Padrão; do zero e plano curto, com Sem. Padrão em plano curto demais (a reta ocuparia o plano todo) vira Sem. **Modelo ENEM (D5, 2026-12-18):** data limite no primeiro domingo de novembro pelo menos 4 semanas depois do início; reta final Padrão = data limite − 63 dias; fases "1º semestre" até 30/jun do ano da prova, "2º semestre" até a véspera da reta final e "Reta final" (Só simulados).
- **Matérias:** ENEM já marcadas; do zero, a pessoa escreve. Ícone e cor sugeridos, trocáveis. Pelo menos uma.
- **Dia:** blocos, dias de estudo e **tempo livre planejado** (quanto e por período; ver [Motor](motor.md#tempo-livre-planejado)). Um botão de ajuda (?) junto dos blocos explica que cada bloco recebe uma matéria por vez: para estudar duas matérias no mesmo período, a pessoa cria dois blocos menores (ex.: Tarde 1 e Tarde 2). Pedido do dono em 2026-12-20, depois do teste com a cliente.
- **Assuntos:** por matéria, Importar cronograma, Digitar (janela Novo assunto, com seletor de matéria) ou Depois (padrão). Cartão "Planejar com a sua IA" sempre visível; em destaque com plano de 6 meses ou mais.
- **Resumo:** o que veio pronto, cada item com Ajustar. Começar leva ao Hoje; Configurar mais detalhes abre a lista opcional.
- **Mais detalhes:** Eventos, Fases, Metas, Atividades fixas, Simulados, Lembretes, Revisão e Conectar a IA. Cada item usa as janelas da Configuração; o que já foi feito mostra um resumo e Editar. Concluir a qualquer momento.
- O plano só existe ao clicar Começar (ou ao seguir para a IA). Antes é rascunho. Sair no meio guarda as respostas, e o Hoje vazio mostra **Continuar configuração**.
- Primeiro Hoje: matéria sem assuntos aparece como "sem assuntos ainda", com Adicionar assuntos; sem pendência nem notificação.

Related: [Sistema](INDEX.md) · [Plano, fases e eventos](plano-fases-eventos.md) · [Motor](motor.md)
