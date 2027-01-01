//! A fila de uma matéria: mudar a ordem, criar, editar, apagar e importar assuntos (Plano 5). O
//! efeito mostrado e o lote gravado saem da mesma função, `mudar`.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{
    Agendada, Assunto, AssuntoId, Ate, Conteudo, Linha, MateriaId, MudancaNaGrade, Plano, Tarefa,
    TipoAssunto,
};
use crate::motor::{self, EventoRelevante};
use crate::ontem;
use crate::operacoes::{self, Operacao};
use crate::rotina;
use crate::semana;

/// Onde o assunto entra, entre os abertos da fila.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Lugar {
    /// Antes do primeiro aberto.
    Comeco,
    Fim,
    /// Logo depois de um aberto da mesma matéria.
    DepoisDe(AssuntoId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DadosDoAssunto {
    pub nome: String,
    pub materia: MateriaId,
    pub tipo: TipoAssunto,
    pub blocos: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum MudancaNaFila {
    Mover {
        assunto: AssuntoId,
        lugar: Lugar,
    },
    Criar {
        dados: DadosDoAssunto,
        lugar: Lugar,
    },
    /// Sem `lugar`, fica onde está (ou no fim, se mudou de matéria).
    Editar {
        assunto: AssuntoId,
        dados: DadosDoAssunto,
        lugar: Option<Lugar>,
    },
    Apagar {
        assunto: AssuntoId,
    },
    /// Uma lista colada, um assunto por linha.
    Importar {
        materia: MateriaId,
        texto: String,
        blocos: u8,
        lugar: Lugar,
    },
}

/// O que a mudança faz com a data em que uma matéria termina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct EfeitoNaFila {
    pub materia: MateriaId,
    pub nome: String,
    pub antes: Option<Date>,
    pub termina: Option<Date>,
    /// Não sobrou nenhum assunto aberto.
    pub vazia: bool,
    pub evento: EventoRelevante,
    /// Não cabe: termina depois do evento, e mais tarde do que antes ou sem ter data antes; ou
    /// tinha data e deixa de terminar.
    pub vermelho: bool,
}

/// O lote da mudança e o efeito dele: as matérias cuja data mudou, a que ficou vazia e a mexida
/// que não termina. O lote leva a proteção do dia em andamento (`proteger`) e, se nenhum dia
/// passado ficou aberto, o `dia_resolvido` até ontem (`ontem::dias_sem_aberta`).
///
/// # Errors
/// `LoteVazio` se nada mudaria; `AssuntoComParteFeita`, `BlocosAbaixoDoFeito`,
/// `OntemSemResposta`, `MateriaInexistente`, e o que as operações recusam.
pub fn mudar(
    plano: &Plano,
    mudanca: &MudancaNaFila,
    agora: DateTime,
) -> Result<(Vec<Operacao>, Vec<EfeitoNaFila>), Erro> {
    let mut ops = montar(plano, mudanca)?;
    if ops.is_empty() {
        return Err(Erro::LoteVazio);
    }
    // como `Banco::aplicar_montando`: cada operação valida no estado deixado pela anterior
    let mut depois = plano.clone();
    for op in &ops {
        op.validar(&depois)?;
        op.aplicar(&mut depois)?;
    }
    ops.extend(proteger(plano, &mut depois, agora)?);
    ops.extend(ontem::dias_sem_aberta(plano, agora));
    let efeitos = efeitos(plano, &depois, &mexidas(plano, mudanca), agora.date());
    Ok((ops, efeitos))
}

fn montar(plano: &Plano, mudanca: &MudancaNaFila) -> Result<Vec<Operacao>, Erro> {
    match mudanca {
        MudancaNaFila::Mover { assunto, lugar } => {
            let a = achar(plano, *assunto)?;
            Ok(mover(plano, a, *lugar)?.into_iter().collect())
        }
        MudancaNaFila::Criar { dados, lugar } => {
            let assunto = com_dados(plano, operacoes::proximo_assunto(plano), 0, dados)?;
            let antes_de = vizinho(plano, dados.materia, *lugar, None)?;
            Ok(vec![Operacao::InserirAssunto { assunto, antes_de }])
        }
        MudancaNaFila::Editar {
            assunto,
            dados,
            lugar,
        } => editar(plano, achar(plano, *assunto)?, dados, *lugar),
        MudancaNaFila::Apagar { assunto } => {
            achar(plano, *assunto)?;
            conferir_sem_feita(plano, *assunto)?;
            let mut ops = soltar(plano, *assunto, 0);
            ops.push(Operacao::RemoverAssunto(*assunto));
            Ok(ops)
        }
        MudancaNaFila::Importar {
            materia,
            texto,
            blocos,
            lugar,
        } => {
            let tipo = TipoAssunto::default();
            let mut ops = operacoes::assuntos_colados(plano, *materia, texto, tipo, *blocos)?;
            let vizinho = vizinho(plano, *materia, *lugar, None)?;
            for op in &mut ops {
                if let Operacao::InserirAssunto { antes_de, .. } = op {
                    *antes_de = vizinho;
                }
            }
            Ok(ops)
        }
    }
}

fn editar(
    plano: &Plano,
    atual: &Assunto,
    dados: &DadosDoAssunto,
    lugar: Option<Lugar>,
) -> Result<Vec<Operacao>, Erro> {
    let novo = com_dados(plano, atual.id, atual.adiamentos, dados)?;
    if novo.materia != atual.materia {
        conferir_sem_feita(plano, atual.id)?;
        let antes_de = vizinho(plano, novo.materia, lugar.unwrap_or(Lugar::Fim), None)?;
        let mut ops = soltar(plano, atual.id, 0);
        ops.push(Operacao::RemoverAssunto(atual.id));
        ops.push(Operacao::InserirAssunto {
            assunto: novo,
            antes_de,
        });
        return Ok(ops);
    }
    let feitas = plano.feitas.iter().filter(|f| f.tarefa.assunto == atual.id);
    if let Some(ultima) = feitas.map(|f| f.tarefa.parte).max()
        && novo.blocos < ultima
    {
        return Err(Erro::BlocosAbaixoDoFeito(ultima));
    }
    let mut ops = soltar(plano, atual.id, novo.blocos);
    if novo != *atual {
        ops.push(Operacao::DefinirAssunto(novo));
    }
    if let Some(lugar) = lugar {
        ops.extend(mover(plano, atual, lugar)?);
    }
    Ok(ops)
}

/// `None` se o assunto já está ali, entre os abertos.
fn mover(plano: &Plano, a: &Assunto, lugar: Lugar) -> Result<Option<Operacao>, Erro> {
    conferir_sem_feita(plano, a.id)?;
    let op = Operacao::MoverAssunto {
        assunto: a.id,
        antes_de: vizinho(plano, a.materia, lugar, Some(a.id))?,
    };
    let mut depois = plano.clone();
    op.aplicar(&mut depois)?;
    // passar só por concluídos não muda a ordem que a pessoa vê
    Ok((abertos(plano, a.materia) != abertos(&depois, a.materia)).then_some(op))
}

fn achar(plano: &Plano, id: AssuntoId) -> Result<&Assunto, Erro> {
    motor::assuntos(plano)
        .remove(&id)
        .ok_or(Erro::AssuntoInexistente(id))
}

fn conferir_sem_feita(plano: &Plano, id: AssuntoId) -> Result<(), Erro> {
    if plano.feitas.iter().any(|f| f.tarefa.assunto == id) {
        return Err(Erro::AssuntoComParteFeita(id));
    }
    Ok(())
}

/// O assunto com o que a janela mandou; uma quebra de linha no nome vira espaço.
fn com_dados(
    plano: &Plano,
    id: AssuntoId,
    adiamentos: u8,
    dados: &DadosDoAssunto,
) -> Result<Assunto, Erro> {
    // as operações não conferem a matéria
    if !plano.materias_ativas().any(|(id, _)| id == dados.materia) {
        return Err(Erro::MateriaInexistente(dados.materia));
    }
    Ok(Assunto {
        id,
        materia: dados.materia,
        nome: dados.nome.replace(['\r', '\n'], " ").trim().to_owned(),
        blocos: dados.blocos,
        adiamentos,
        tipo: dados.tipo,
    })
}

/// Solta as partes presas do assunto que passam de `blocos`.
fn soltar(plano: &Plano, id: AssuntoId, blocos: u8) -> Vec<Operacao> {
    plano
        .agendadas
        .iter()
        .filter(|x| x.assunto == id && x.parte > blocos)
        .map(|x| Operacao::Desagendar(*x))
        .collect()
}

/// Os assuntos da matéria que ainda têm parte a fazer, na ordem da fila.
pub(crate) fn abertos(plano: &Plano, materia: MateriaId) -> Vec<AssuntoId> {
    plano
        .filas
        .get(&materia)
        .into_iter()
        .flatten()
        .filter(|a| operacoes::partes_feitas(plano, a) < usize::from(a.blocos))
        .map(|a| a.id)
        .collect()
}

/// O assunto que fica logo depois do `lugar` na fila de `materia`, sem contar o `mexido`; `None`
/// é o fim.
fn vizinho(
    plano: &Plano,
    materia: MateriaId,
    lugar: Lugar,
    mexido: Option<AssuntoId>,
) -> Result<Option<AssuntoId>, Erro> {
    let mut abertos = abertos(plano, materia);
    abertos.retain(|id| Some(*id) != mexido);
    match lugar {
        Lugar::Comeco => Ok(abertos.first().copied()),
        Lugar::Fim => Ok(None),
        Lugar::DepoisDe(id) if !abertos.contains(&id) => Err(Erro::AssuntoInexistente(id)),
        Lugar::DepoisDe(id) => Ok(plano
            .filas
            .get(&materia)
            .into_iter()
            .flatten()
            .map(|a| a.id)
            .filter(|x| Some(*x) != mexido)
            .skip_while(|x| *x != id)
            .nth(1)),
    }
}

/// As matérias que a mudança mexe: a do assunto e a de destino.
fn mexidas(plano: &Plano, mudanca: &MudancaNaFila) -> Vec<MateriaId> {
    let (assunto, destino) = match mudanca {
        MudancaNaFila::Mover { assunto, .. } | MudancaNaFila::Apagar { assunto } => {
            (Some(assunto), None)
        }
        MudancaNaFila::Criar { dados, .. } => (None, Some(dados.materia)),
        MudancaNaFila::Editar { assunto, dados, .. } => (Some(assunto), Some(dados.materia)),
        MudancaNaFila::Importar { materia, .. } => (None, Some(*materia)),
    };
    assunto
        .and_then(|id| achar(plano, *id).ok())
        .map(|a| a.materia)
        .into_iter()
        .chain(destino)
        .collect()
}

/// Quando termina cada matéria ativa com assunto aberto; fora a que não termina.
pub(crate) fn quando_terminam(plano: &Plano, hoje: Date) -> BTreeMap<MateriaId, Date> {
    let mut previsao = motor::encaixar(plano, hoje).previsao;
    // sem nada aberto, a previsão é o dia da última feita: não é quando termina
    previsao.retain(|id, _| {
        plano.materias_ativas().any(|(m, _)| m == *id) && !abertos(plano, *id).is_empty()
    });
    previsao
}

/// As matérias de `depois` cuja data mudou, a que ficou vazia e a de `mexidas` que não termina. A
/// que a mudança apagou não entra.
pub(crate) fn efeitos(
    antes: &Plano,
    depois: &Plano,
    mexidas: &[MateriaId],
    hoje: Date,
) -> Vec<EfeitoNaFila> {
    let (evento, _) = motor::proximo_evento(antes, hoje);
    let ultimo = motor::ultimo_dia_com_assunto(antes, hoje);
    let previsoes = [antes, depois].map(|p| quando_terminam(p, hoje));
    depois
        .materias_ativas()
        .filter_map(|(id, materia)| {
            let [estava_vazia, vazia] = [antes, depois].map(|p| abertos(p, id).is_empty());
            let [era, termina] = previsoes.each_ref().map(|p| p.get(&id).copied());
            let esvaziou = vazia && !estava_vazia;
            let nao_termina = !vazia && termina.is_none() && mexidas.contains(&id);
            (era != termina || esvaziou || nao_termina).then(|| EfeitoNaFila {
                materia: id,
                nome: materia.nome.clone(),
                antes: era,
                termina,
                vazia,
                evento,
                vermelho: match termina {
                    Some(t) => t > ultimo && era.is_none_or(|e| t > e),
                    None => era.is_some() && !vazia,
                },
            })
        })
        .collect()
}

/// Mantém em `depois` os blocos de hoje que já começaram e tinham tarefa, e devolve o que
/// prendeu: a feita que perderia o bloco para o qual foi planejada, para ele não ganhar outra, e
/// a aberta que sairia (`semana::manter_no_bloco`). O bloco que já acabou também não ganha tarefa,
/// nem vazio (`segurar_acabados`).
///
/// Se nenhum dia passado ficou aberto em `antes`, não há o que perguntar e nada é recusado: quem
/// grava põe `ontem::dias_sem_aberta(antes)` no mesmo lote, para a nova ordem não abrir ontem.
///
/// # Errors
/// `OntemSemResposta` se mudam as tarefas que o "Ficou de ontem" ainda vai perguntar.
pub(crate) fn proteger(
    antes: &Plano,
    depois: &mut Plano,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let hoje = agora.date();
    let mut ops = Vec::new();
    // o `Agendar` pede blocos gravados e um dia do plano; fora disso o Hoje não mostra a fila
    if motor::tem_blocos(depois) && (antes.inicio..=antes.limite).contains(&hoje) {
        // repete: a aberta presa muda a conta do bloco das feitas
        loop {
            let presas = ops.len();
            ops.extend(prender_feitas(antes, depois, hoje)?);
            ops.extend(semana::manter_no_bloco(antes, depois, agora, true)?);
            ops.extend(segurar_acabados(antes, depois, agora)?);
            if ops.len() == presas {
                break;
            }
        }
    }
    // depois de prender: a presa em hoje também sai do que ontem mostraria
    let perguntas = ontem::abertas(antes, hoje);
    if !perguntas.is_empty() && perguntas != ontem::abertas(depois, hoje) {
        return Err(Erro::OntemSemResposta);
    }
    Ok(ops)
}

/// Como `proteger`, e impede outra tarefa de entrar num bloco de hoje já começado que tinha tarefa:
/// ele vira Livre, só hoje (`segurar_livres`). É a proteção das mudanças de blocos e de datas, que
/// mexem no tempo livre e soltam presas.
///
/// # Errors
/// Como `proteger`.
pub(crate) fn proteger_comecados(
    antes: &Plano,
    depois: &mut Plano,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    // o banco do Plano 1 não tem blocos gravados, e a mudança na grade os exige
    if !motor::tem_blocos(depois) {
        return proteger(antes, depois, agora);
    }
    let mut ops = Vec::new();
    // repete: o bloco segurado gasta tempo livre, que pode sair de outro já começado
    loop {
        let mut protegido = depois.clone();
        let presas = proteger(antes, &mut protegido, agora);
        // antes do erro: um bloco que ainda vai virar Livre muda o que ontem mostraria
        let livres = segurar_livres(antes, &protegido, agora);
        if livres.is_empty() {
            ops.extend(presas?);
            *depois = protegido;
            return Ok(ops);
        }
        rotina::aplicar(depois, &livres)?;
        ops.extend(livres);
    }
}

/// O Livre, só hoje, do bloco que já começou com tarefa e em que outra entraria: o tempo livre da
/// semana saiu dele, ou as presas soltas voltaram à fila. A feita dele que passaria a contar em
/// outro bloco, e tomaria ali a vez da próxima, ou que perdeu a presa, é presa onde está, com os
/// minutos que o Hoje mostrava.
fn segurar_livres(antes: &Plano, depois: &Plano, agora: DateTime) -> Vec<Operacao> {
    let hoje = agora.date();
    let blocos = motor::blocos_em(antes, hoje);
    let comecou = |bloco: u8| {
        let bloco = blocos.get(usize::from(bloco));
        bloco.is_some_and(|b| motor::bloco_de_hoje_comecou(hoje, b, agora))
    };
    let [eram, ficam] = [antes, depois].map(|p| {
        let mut tarefas = motor::encaixar(p, hoje).tarefas;
        tarefas.retain(|t| t.dia == hoje);
        tarefas
    });
    // a planejada para ele e feita em outro bloco também o ocupava
    let planejadas = motor::planejados(antes, hoje, &BTreeSet::new());
    let ocupados: BTreeSet<u8> = eram
        .iter()
        .map(|t| t.bloco)
        .chain(planejadas.into_values())
        .collect();
    let [grade_era, grade_fica] = [antes, depois].map(|p| motor::grade_do_dia(p, hoje));
    let presas = motor::presas(depois);
    let mut ops = Vec::new();
    for bloco in ocupados.into_iter().filter(|b| comecou(*b)) {
        // os blocos de hoje podem ter mudado de posição; o que já começou não sai
        let (Some(linha), Some(novo)) = (
            motor::linha_em(antes, hoje, bloco),
            motor::mesma_linha(antes, depois, hoje, bloco),
        ) else {
            continue;
        };
        let entra = |t: &Tarefa| {
            t.bloco == novo
                && !presas.contains(&(t.assunto, t.parte))
                && !eram.contains(&Tarefa { bloco, ..*t })
        };
        if ficam.iter().any(entra) {
            ops.push(so_hoje(hoje, linha, Conteudo::Livre));
        } else if semana::conteudo_em(&grade_fica, hoje, novo) == Conteudo::Livre
            && semana::conteudo_em(&grade_era, hoje, bloco) != Conteudo::Livre
        {
            let [era_em, fica_em] = [antes, depois].map(|p| motor::planejados(p, hoje, &presas));
            let feitas = antes.feitas.iter().map(|f| f.tarefa);
            for t in feitas.filter(|t| (t.dia, t.bloco) == (hoje, bloco)) {
                let parte = (t.assunto, t.parte);
                let era_presa = antes
                    .agendadas
                    .iter()
                    .any(|a| (a.assunto, a.parte) == parte);
                let mudou = !era_em.contains_key(&parte) && fica_em.contains_key(&parte);
                if !presas.contains(&parte) && (mudou || era_presa) {
                    ops.push(Operacao::Agendar(Agendada {
                        assunto: t.assunto,
                        parte: t.parte,
                        dia: hoje,
                        bloco: novo,
                        minutos: motor::minutos_no_hoje(antes, &t, agora.time()),
                    }));
                }
            }
        }
    }
    ops
}

/// Põe em `depois`, e devolve, o Livre, só hoje, do bloco que já acabou e ganharia tarefa: ela já
/// nasceria Atrasada (decisão do dono em 2026-12-26). De folga para normal, ou o contrário, os
/// blocos de hoje mudam mesmo.
pub(crate) fn segurar_acabados(
    antes: &Plano,
    depois: &mut Plano,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let hoje = agora.date();
    if !motor::tem_blocos(depois)
        || !(depois.inicio..=depois.limite).contains(&hoje)
        || motor::dia_especial(antes, hoje) != motor::dia_especial(depois, hoje)
    {
        return Ok(Vec::new());
    }
    let eram = motor::encaixar(antes, hoje).tarefas;
    let blocos = motor::blocos_em(depois, hoje).into_owned();
    let mut ops = Vec::new();
    // repete: o Livre gasta tempo livre, que pode sair de outro bloco que já acabou
    loop {
        let presas = motor::presas(depois);
        let entrou = motor::encaixar(depois, hoje).tarefas.into_iter().find(|t| {
            t.dia == hoje
                && blocos
                    .get(usize::from(t.bloco))
                    .is_some_and(|b| b.fim <= agora.time())
                && !depois.esta_feita(t)
                && !presas.contains(&(t.assunto, t.parte))
                && motor::mesma_linha(depois, antes, hoje, t.bloco)
                    .is_none_or(|bloco| !eram.contains(&Tarefa { bloco, ..*t }))
        });
        let Some(linha) = entrou.and_then(|t| motor::linha_em(depois, hoje, t.bloco)) else {
            return Ok(ops);
        };
        let livre = so_hoje(hoje, linha, Conteudo::Livre);
        rotina::aplicar(depois, std::slice::from_ref(&livre))?;
        ops.push(livre);
        // a que ia para ele anda, e não pode tomar o bloco de uma feita
        ops.extend(prender_feitas(antes, depois, hoje)?);
    }
}

/// O bloco com este conteúdo, só hoje.
pub(crate) fn so_hoje(hoje: Date, bloco: Linha, conteudo: Conteudo) -> Operacao {
    Operacao::MudarGrade(MudancaNaGrade::Celula {
        desde: hoje,
        ate: Ate::Dia(hoje),
        bloco,
        conteudo,
    })
}

/// Prende as feitas de hoje para elas ocuparem em `depois` os mesmos blocos que em `antes`: a que
/// perderia o bloco para o qual foi planejada fica nele; e a que não ocupava nenhum (adiantada de
/// outro dia, ou de um bloco que a Semana trocou) e tomaria a vez de outra fica fora do caminho.
/// Se o bloco só existe em `depois` (o Histórico devolveu a grade do dia), ela não toma a vez de
/// ninguém: volta a ocupar o dela.
fn prender_feitas(antes: &Plano, depois: &mut Plano, hoje: Date) -> Result<Vec<Operacao>, Erro> {
    let era = motor::planejados(antes, hoje, &motor::presas(antes));
    // os blocos de hoje podem ter mudado: na posição que cada um tem em `depois`
    let planejadas: BTreeMap<(AssuntoId, u8), u8> = era
        .iter()
        .filter_map(|(parte, b)| Some((*parte, motor::mesma_linha(antes, depois, hoje, *b)?)))
        .collect();
    let de_hoje = |p: &Plano, assunto, parte| {
        p.feitas
            .iter()
            .map(|f| f.tarefa)
            .find(|t| (t.dia, t.assunto, t.parte) == (hoje, assunto, parte))
    };
    let mut ops = Vec::new();
    loop {
        let presas = motor::presas(depois);
        let ficaram = motor::planejados(depois, hoje, &presas);
        let perdeu = planejadas.iter().find_map(|(&(assunto, parte), &bloco)| {
            let feita = de_hoje(depois, assunto, parte)?;
            (ficaram.get(&(assunto, parte)) != Some(&bloco)
                && !presas.contains(&(assunto, parte))
                && motor::tem_parte(depois, assunto, parte))
            .then_some((feita, bloco))
        });
        let ganhou = || {
            let assuntos = motor::assuntos(depois);
            ficaram
                .iter()
                .filter(|(parte, _)| !planejadas.contains_key(parte))
                .filter(|((assunto, _), bloco)| {
                    assuntos
                        .get(assunto)
                        .zip(motor::mesma_linha(depois, antes, hoje, **bloco))
                        .is_some_and(|(a, b)| motor::recebe_assunto(antes, hoje, b, a.materia))
                })
                .find_map(|(&(assunto, parte), _)| {
                    de_hoje(antes, assunto, parte)?;
                    let feita = de_hoje(depois, assunto, parte)?;
                    Some((feita, fora_do_caminho(depois, &planejadas, feita)?))
                })
        };
        let Some((feita, bloco)) = perdeu.or_else(ganhou) else {
            return Ok(ops);
        };
        let op = Operacao::Agendar(Agendada {
            assunto: feita.assunto,
            parte: feita.parte,
            dia: hoje,
            bloco,
            // a duração que o Hoje mostrava nela: a do bloco planejado, mesmo que ele tenha saído
            minutos: era
                .get(&(feita.assunto, feita.parte))
                .copied()
                .or_else(|| motor::mesma_linha(depois, antes, hoje, feita.bloco))
                .map_or(0, |b| motor::minutos_em(antes, hoje, b)),
        });
        op.validar(depois)?;
        op.aplicar(depois)?;
        ops.push(op);
    }
}

/// Um bloco do dia em que a `feita`, presa, não tira a vez de ninguém: sem a matéria dela na
/// grade, ou já ocupado por outra feita ou presa da matéria. Primeiro, o bloco em que foi marcada.
// shortcut: sem nenhum bloco assim (a matéria no dia inteiro e nada feito no bloco dela), a feita
// toma a vez de uma tarefa e a matéria pode terminar um bloco depois; o mesmo limite muda a
// duração mostrada da feita (150 min em vez de 120) e pode aparecer ao apagar. Se incomodar,
// guardar na feita o bloco planejado.
fn fora_do_caminho(
    plano: &Plano,
    planejadas: &BTreeMap<(AssuntoId, u8), u8>,
    feita: Tarefa,
) -> Option<u8> {
    let assuntos = motor::assuntos(plano);
    let materia = |id: AssuntoId| assuntos.get(&id).map(|a| a.materia);
    let da_feita = materia(feita.assunto)?;
    let grade = motor::grade_do_dia(plano, feita.dia);
    let serve = |bloco: &u8| {
        !grade.iter().any(|c| {
            (c.dia_semana, c.bloco) == (feita.dia.weekday(), *bloco)
                && c.conteudo == Conteudo::Materia(da_feita)
        }) || planejadas
            .iter()
            .any(|((id, _), b)| b == bloco && materia(*id) == Some(da_feita))
            || plano.agendadas.iter().any(|a| {
                (a.dia, a.bloco) == (feita.dia, *bloco) && materia(a.assunto) == Some(da_feita)
            })
    };
    let blocos = (0..=u8::MAX).take(motor::blocos_em(plano, feita.dia).len());
    std::iter::once(feita.bloco).chain(blocos).find(serve)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::{
        Ate, Bloco, BlocoDaRotina, DiaEspecial, Linha, MudancaNaGrade, RotinaDoPlano, TipoDia,
    };
    use jiff::civil::{date, time};

    type R = Result<(), Box<dyn std::error::Error>>;

    const SEG: Date = date(2027, 1, 4);

    /// Matemática na Manhã (1001...) e Física na Tarde (2001...) da segunda.
    fn plano() -> Result<Plano, Box<dyn std::error::Error>> {
        let mut p: Plano = serde_json::from_str(include_str!("../tests/fixtures/semana.json"))?;
        p.dia_resolvido = Some(date(2027, 1, 3));
        Ok(p)
    }

    fn na(bloco: u8, id: u32) -> Tarefa {
        Tarefa {
            dia: SEG,
            bloco,
            assunto: AssuntoId(id),
            parte: 1,
        }
    }

    fn celula(bloco: u8, conteudo: Conteudo) -> MudancaNaGrade {
        MudancaNaGrade::Celula {
            desde: SEG,
            ate: Ate::Sempre,
            bloco: Linha(bloco),
            conteudo,
        }
    }

    fn hoje(p: &Plano) -> Vec<Tarefa> {
        let mut tarefas = motor::encaixar(p, SEG).tarefas;
        tarefas.retain(|t| t.dia == SEG);
        tarefas
    }

    /// Um lote que troca dois de lugar (o do Histórico): prender a aberta da Manhã tira da feita
    /// da Tarde o bloco dela, e a proteção volta a olhar as feitas.
    #[test]
    fn proteger_repete_ate_nada_mudar() -> R {
        let mut antes = plano()?;
        antes.mudancas = [1, 2]
            .map(|bloco| celula(bloco, Conteudo::Materia(MateriaId(1))))
            .to_vec();
        antes.feitas = vec![na(1, 1002).into()];
        let mut depois = antes.clone();
        let fila = depois.filas.get_mut(&MateriaId(1)).ok_or("sem fila")?;
        fila.swap(0, 2);
        proteger(&antes, &mut depois, SEG.at(15, 0, 0, 0))?;
        assert_eq!(hoje(&depois), [na(0, 1001), na(1, 1002), na(2, 1003)]);
        Ok(())
    }

    /// Às 9:00, com a Manhã e a Tarde já feitas, desfazer o que tirou a Tarde da grade: a feita
    /// volta a ocupar o bloco dela, sem ser presa em outro e sem chamar a próxima da fila.
    #[test]
    fn bloco_que_volta_a_grade_e_da_feita() -> R {
        let mut inteiro = plano()?;
        inteiro.feitas = [na(0, 1001), na(1, 2001)].map(Into::into).to_vec();
        let previsao = motor::encaixar(&inteiro, SEG).previsao;
        let mut livre = inteiro.clone();
        livre.mudancas = vec![celula(1, Conteudo::Livre)];
        let mut folga = inteiro.clone();
        folga.dias_especiais = vec![DiaEspecial {
            dia: SEG,
            tipo: TipoDia::Folga,
        }];
        // o tempo livre da semana chegava até a Tarde de hoje
        let mut tempo_livre = inteiro.clone();
        tempo_livre.tempo_livre_minutos_semana = 60 * 60;
        for antes in [livre, folga, tempo_livre] {
            let mut depois = inteiro.clone();
            let ops = proteger(&antes, &mut depois, SEG.at(9, 0, 0, 0))?;
            assert_eq!(ops, []);
            assert_eq!(hoje(&depois), [na(0, 1001), na(1, 2001)]);
            assert_eq!(motor::encaixar(&depois, SEG).previsao, previsao);
        }
        Ok(())
    }

    fn de(linha: u8, inicio: i8, fim: i8, cortado: Option<u16>) -> BlocoDaRotina {
        BlocoDaRotina {
            linha: Linha(linha),
            bloco: Bloco {
                nome: format!("Linha {linha}"),
                inicio: time(inicio, 0, 0, 0),
                fim: time(fim, 0, 0, 0),
            },
            cortado,
        }
    }

    /// `antes` com estes blocos desde hoje; com `troca`, a fila também anda, e a primeira tarefa da
    /// matéria perderia o lugar.
    fn com_blocos(antes: &Plano, blocos: Vec<BlocoDaRotina>, troca: Option<u32>) -> Plano {
        let mut depois = antes.clone();
        depois.rotinas = vec![RotinaDoPlano {
            desde: SEG,
            blocos,
            dias_ativos: antes.dias_ativos.clone(),
            tempo_livre_minutos_semana: 0,
        }];
        if let Some(fila) = troca.and_then(|m| depois.filas.get_mut(&MateriaId(m))) {
            fila.swap(0, 2);
        }
        depois
    }

    fn presa(assunto: u32, bloco: u8, minutos: u16) -> Operacao {
        Operacao::Agendar(Agendada {
            assunto: AssuntoId(assunto),
            parte: 1,
            dia: SEG,
            bloco,
            minutos,
        })
    }

    fn livre_hoje(linha: u8) -> Operacao {
        so_hoje(SEG, Linha(linha), Conteudo::Livre)
    }

    /// Às 11:30, a tarefa da Manhã está Atrasada na Tarde, que sai (D8 do plano 7).
    #[test]
    fn atrasada_cujo_destino_sai_e_protegida() -> R {
        let antes = plano()?;
        let agora = SEG.at(11, 30, 0, 0);
        let blocos = || vec![de(0, 6, 10, None), de(2, 19, 21, None)];
        let mut depois = com_blocos(&antes, blocos(), None);
        assert_eq!(proteger(&antes, &mut depois, agora)?, []);
        let mut depois = com_blocos(&antes, blocos(), Some(1));
        // perderia o lugar: presa na Noite, e não na Manhã, que já acabou e não recebe outra
        assert_eq!(
            proteger(&antes, &mut depois, agora)?,
            [presa(1001, 1, 290), livre_hoje(0)]
        );
        Ok(())
    }

    /// Às 15:00, a Tarde é cortada: a tarefa dela aparece na Noite como Atrasada ou, se perderia o
    /// lugar, é presa lá, com a duração que tinha.
    #[test]
    fn bloco_cortado_passa_a_tarefa_para_o_proximo() -> R {
        let mut antes = plano()?;
        antes.feitas = vec![na(0, 1001).into()];
        let agora = SEG.at(15, 0, 0, 0);
        let blocos = || {
            vec![
                de(0, 6, 10, None),
                de(1, 14, 15, Some(150)),
                de(2, 19, 21, None),
            ]
        };
        let mut depois = com_blocos(&antes, blocos(), None);
        assert_eq!(proteger(&antes, &mut depois, agora)?, []);
        let noite = &motor::hoje(&depois, agora).blocos[2].tarefas;
        assert_eq!((noite[0].assunto, noite[0].minutos), (AssuntoId(2001), 150));
        let mut depois = com_blocos(&antes, blocos(), Some(2));
        assert_eq!(
            proteger(&antes, &mut depois, agora)?,
            [presa(2001, 2, 150), livre_hoje(1)]
        );
        Ok(())
    }

    /// Às 15:00, a Tarde passa para as 17:00: a tarefa vai com ela.
    #[test]
    fn bloco_em_andamento_que_vai_para_mais_tarde_leva_a_tarefa() -> R {
        let mut antes = plano()?;
        antes.feitas = vec![na(0, 1001).into()];
        let agora = SEG.at(15, 0, 0, 0);
        let blocos = || vec![de(0, 6, 10, None), de(1, 17, 18, None), de(2, 19, 21, None)];
        let mut depois = com_blocos(&antes, blocos(), None);
        assert_eq!(proteger(&antes, &mut depois, agora)?, []);
        let mut depois = com_blocos(&antes, blocos(), Some(2));
        assert_eq!(proteger(&antes, &mut depois, agora)?, [presa(2001, 1, 150)]);
        Ok(())
    }

    /// Um bloco novo antes da Manhã: a feita, já na posição nova, continua ocupando o bloco dela; e,
    /// se perderia o lugar, é presa nele, e não na posição de antes.
    #[test]
    fn feita_acompanha_o_bloco_que_mudou_de_posicao() -> R {
        let mut antes = plano()?;
        antes.feitas = vec![na(0, 1001).into()];
        let agora = SEG.at(11, 0, 0, 0);
        let blocos = || vec![de(3, 4, 5, None), de(0, 6, 10, None), de(1, 14, 16, None)];
        let mut depois = com_blocos(&antes, blocos(), None);
        depois.feitas = vec![na(1, 1001).into()];
        assert_eq!(proteger(&antes, &mut depois, agora)?, []);
        let mut depois = com_blocos(&antes, blocos(), Some(1));
        depois.feitas = vec![na(1, 1001).into()];
        assert_eq!(proteger(&antes, &mut depois, agora)?, [presa(1001, 1, 290)]);
        Ok(())
    }
}
