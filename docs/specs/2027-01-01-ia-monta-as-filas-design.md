---
title: "Spec: Configuração C, parte 1: a IA monta as filas"
date: 2027-01-01
tags: [spec, configuracao, filas, ia, mcp]
status: proposta, para depois de Simulados
---

# Configuração C, parte 1: a IA monta as filas

> **Espera em 2027-01-01.** Antes vêm [Revisão](2027-01-01-revisao-design.md) e Simulados, o mínimo que a cliente pediu para começar a usar. A ordem abaixo é a de dentro da Configuração C.

## Por que esta parte vem primeiro

O dono avisou em 2027-01-01: a cliente vai montar o plano com o Antigravity, e não copiando a planilha à mão. Por isso a [colagem da planilha](2027-01-01-importar-planilha-design.md), que era a parte 1, passa para o fim.

| Parte | O que a pessoa passa a fazer |
|---|---|
| **C1. A IA monta as filas** (esta spec) | entregar a planilha à IA dela, que preenche as filas, confere e corrige |
| **C2. Guardar e refazer o plano** | salvar o plano num arquivo e abrir em outro computador; duplicar e arquivar |
| **C3. Eventos** | marcar provas e entregas, e ver se a matéria termina antes |
| **C4. Ajuda e detalhes do assunto** | copiar o relatório de erro; pôr link, material e prazo no assunto |
| **C5. Colar a planilha** | o mesmo que a C1, para quem não usa IA |

Cada parte ganha a própria spec, e a ordem se confirma ao fim de cada uma.

## O que já funciona

Teste de 2027-01-01, com a planilha de 2026 e um banco descartável: o plano tinha as 8 matérias e nenhum assunto, e um script leu a planilha e chamou o conector no lugar da IA. Os 642 assuntos entraram em 8 chamadas, uma por matéria, e voltaram iguais e na ordem. **Não prova** que o Antigravity separa bem os assuntos: isso é da IA, e se confere no fim desta parte.

O que falta ao conector:

| Falta | Consequência |
|---|---|
| ver o plano | a IA não sabe as datas, a grade, nem se as matérias terminam a tempo |
| corrigir | não dá para renomear, mover nem apagar. Nesta planilha há um nome cortado em dois e 10 repetidos dentro da mesma matéria |
| gravar tudo de uma vez | 8 matérias são 8 passos no Histórico. Achar um erro na primeira obriga a desfazer as outras 7 |
| dizer o que desfez | no teste, o terceiro "desfazer" tirou o plano inteiro e a resposta foi só "lote 1 desfeito" |

## Como fica para a pessoa

1. No Bosco, ela faz o assistente inicial: datas, matérias, blocos e grade. No passo 5, Assuntos, deixa as matérias em "Depois", que é o padrão.
2. No Antigravity, entrega a planilha e cola o pedido pronto.
3. A IA lê o plano, separa os assuntos e mostra quantos vão para cada matéria, com as dúvidas. Só grava depois do "pode".
4. As filas aparecem no Bosco aberto. A IA diz quando cada matéria termina e quais não cabem, e ela decide o que mudar.
5. Ela pede correções na conversa, ou corrige em Configuração > Cursos e filas.

Tudo aparece no Histórico como feito pela IA, e a montagem inteira se desfaz num passo.

## O conector

Os nomes são provisórios.

| Ferramenta | O que faz |
|---|---|
| `ver_plano` (nova) | nome, datas, reta final, blocos, a grade da semana e, por matéria, quantos assuntos, quantos blocos por semana, quando termina e se passa da data |
| `criar_assuntos` (muda) | recebe várias matérias na mesma chamada, com o tamanho de cada assunto. Grava tudo ou nada, num passo só, e responde com a data de término de cada matéria |
| `mudar_assuntos` (nova) | uma lista de correções num passo só: nome, blocos, matéria, lugar na fila ou apagar |
| `desfazer_ultimo` (muda) | diz de quem era o passo e o que era |
| `listar_materias`, `listar_assuntos` | iguais |

## Regras

1. As ferramentas usam as operações e as contas que o núcleo já tem. As datas são as mesmas da tela.
2. Valem as proteções da fila: a tarefa de hoje que já começou não sai do bloco, assunto com parte feita não se apaga, e "Primeiro responda o que ficou de ontem" também vale para a IA.
3. Se um nome de matéria não existe, nada grava, e a resposta diz qual é e lista as que existem.
4. Nome vazio ou com quebra de linha é recusado, com a posição na lista. O conector não limpa nem separa nomes: isso é da IA, que mostra antes.
5. Assunto com o mesmo nome na mesma matéria entra, e a resposta avisa quais são. Repetir pode ser de propósito.
6. O registro de erros continua sem nenhum conteúdo da pessoa.

O banco não muda, e nenhuma dependência entra.

## O pedido pronto

Um texto curto em [Presets](../presets/INDEX.md), para ela colar no Antigravity. Diz como ler a planilha, manda perguntar na dúvida, mostrar antes de gravar e não cortar assunto por conta própria. O [ENEM Medicina](../presets/enem-medicina.md) continua rascunho: pede fases, simulados e metas, que ainda não existem.

## Não-metas

- criar o plano, as matérias, os blocos ou a grade pela IA: o assistente inicial já faz, e fica para a fatia IA completa;
- o assistente que ensina a instalar e ligar a IA, e a seção IA da Configuração;
- marcar como feito o que a planilha mostra em verde: o plano de 2027 vai ser todo reajustado;
- tela nova.

## Caminhos considerados

- **Só escrever o pedido pronto, sem mudar o conector.** Já preenche as filas hoje. Mas a IA não corrige o que errou nem avisa que não cabe.
- **Filas completas (escolhido).** Ver, criar, corrigir e desfazer. Pouco código, porque as contas já existem no núcleo.
- **O plano inteiro pela IA.** Inclui datas, matérias e grade. É mais trabalho, para poupar minutos de assistente inicial.

## Como saber que está pronto

- A planilha de 2026 entra inteira, com 642 assuntos em 8 matérias, numa chamada e num passo do Histórico. Um Desfazer volta às filas vazias.
- As datas de término que `ver_plano` diz são as de Configuração, na tela.
- Juntar um nome cortado em dois e apagar um repetido é um passo só, e se desfaz.
- Com o Bosco aberto, as filas aparecem sem fechar o app.
- **Teste final, no computador do dono:** uma IA de verdade recebe a planilha e o pedido pronto, e faz tudo do começo ao fim. A planilha não entra no repositório, e mandá-la ao Antigravity depende da autorização do dono.

Related: [Colar a planilha](2027-01-01-importar-planilha-design.md) · [Operações, desfazer e IA](../sistema/operacoes-desfazer-ia.md) · [ADR-004](../stack/adr/ADR-004-mcp-local.md) · [Assistente de conectar a IA](2026-12-14-assistente-ia-design.md) · [Próximas fatias](../proximas-fatias.md)
