//! Motor de encaixe (`docs/sistema/motor.md`). Puro: o estado e o `hoje` entram por parâmetro.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use jiff::ToSpan;
use jiff::civil::Date;
use serde::Serialize;

use crate::modelo::{
    Assunto, AssuntoId, Celula, Conteudo, Fase, MateriaId, Plano, Tarefa, TipoFase,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Encaixe {
    /// As feitas, nas suas datas, e as encaixadas de `hoje` em diante, em ordem de data e bloco.
    pub tarefas: Vec<Tarefa>,
    /// Dia da última tarefa de cada matéria; ausente se a fila não termina.
    pub previsao: BTreeMap<MateriaId, Date>,
    pub avisos: Vec<Aviso>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Aviso {
    /// A matéria termina depois da data limite; `None` quando não termina nunca
    /// (sem bloco na grade que se repete depois da última fase).
    PassaDoLimite {
        materia: MateriaId,
        termina: Option<Date>,
    },
    /// Adiado 3 vezes seguidas (regra 7).
    AssuntoAdiado { assunto: AssuntoId },
}

/// Encaixa o próximo assunto de cada fila nos blocos da sua matéria, de `hoje` em diante.
///
/// Fases Só simulados e Folga não recebem assunto. Em cada semana, os últimos blocos de matéria
/// da grade, do fim para o começo, ficam livres, seja qual for a matéria, até somarem pelo menos
/// `tempo_livre_minutos_semana` minutos de duração (a de cada `Bloco`): arredonda para cima em
/// blocos inteiros, e com 0 nenhum fica livre. Depois da última fase, repete a grade da última fase de Conteúdo.
#[must_use]
pub fn encaixar(plano: &Plano, hoje: Date) -> Encaixe {
    // Grade em vigor em cada fase: a própria ou a herdada da anterior.
    let mut vigente: Option<&[Celula]> = None;
    let grades: Vec<Option<&[Celula]>> = plano
        .fases
        .iter()
        .map(|f| {
            vigente = f.grade.as_deref().or(vigente);
            vigente
        })
        .collect();
    let repetida = plano
        .fases
        .iter()
        .zip(&grades)
        .rev()
        .find(|(f, _)| f.tipo == TipoFase::Conteudo)
        .and_then(|(_, g)| *g);
    let fim_do_plano = plano.fases.iter().map(|f| f.fim).max();

    let materia_de: BTreeMap<AssuntoId, MateriaId> = plano
        .filas
        .values()
        .flatten()
        .map(|a| (a.id, a.materia))
        .collect();
    let feitas: BTreeSet<(AssuntoId, u8)> =
        plano.feitas.iter().map(|t| (t.assunto, t.parte)).collect();
    let ocupadas: BTreeSet<(Date, u8)> = plano.feitas.iter().map(|t| (t.dia, t.bloco)).collect();
    let mut filas: BTreeMap<MateriaId, VecDeque<(AssuntoId, u8)>> = plano
        .filas
        .iter()
        .map(|(m, fila)| {
            let partes = fila
                .iter()
                .flat_map(|a| (1..=a.blocos).map(move |p| (a.id, p)))
                .filter(|parte| !feitas.contains(parte))
                .collect();
            (*m, partes)
        })
        .collect();

    let mut tarefas = plano.feitas.clone();
    let mut previsao: BTreeMap<MateriaId, Date> = BTreeMap::new();
    for t in &plano.feitas {
        if let Some(m) = materia_de.get(&t.assunto) {
            let dia = previsao.entry(*m).or_insert(t.dia);
            *dia = (*dia).max(t.dia);
        }
    }

    let inicio = hoje.max(plano.inicio);
    let livre = u32::from(plano.tempo_livre_minutos_semana);
    let minutos: Vec<u32> = plano
        .blocos
        .iter()
        .map(|b| u32::from(b.minutos()))
        .collect();
    // shortcut: perto de Date::MIN não há segunda anterior e a semana começa no próprio dia; irrelevante fora dessa borda.
    let mut segunda = inicio
        .iso_week_date()
        .first_of_week()
        .map_or(inicio, jiff::civil::ISOWeekDate::date);
    while !filas.values().all(VecDeque::is_empty) {
        let mut celulas: Vec<(Date, u8, MateriaId)> = segunda
            .series(1.day())
            .take(7)
            .flat_map(|dia| {
                grade_do_dia(&plano.fases, &grades, repetida, fim_do_plano, dia)
                    .iter()
                    .filter_map(move |c| match c.conteudo {
                        Conteudo::Materia(m) if c.dia_semana == dia.weekday() => {
                            Some((dia, c.bloco, m))
                        }
                        _ => None,
                    })
            })
            .collect();
        celulas.sort_unstable();
        deixar_livre(&mut celulas, &minutos, livre);

        let mut encaixou = false;
        for (dia, bloco, m) in celulas {
            if dia < inicio || ocupadas.contains(&(dia, bloco)) {
                continue;
            }
            if let Some((assunto, parte)) = filas.get_mut(&m).and_then(VecDeque::pop_front) {
                tarefas.push(Tarefa {
                    dia,
                    bloco,
                    assunto,
                    parte,
                });
                previsao.insert(m, dia);
                encaixou = true;
            }
        }
        // Depois do plano as semanas são iguais: uma semana inteira (sem dias antes de `hoje`)
        // vazia quer dizer que o resto não cabe nunca.
        let projetada = segunda >= inicio && fim_do_plano.is_none_or(|fim| segunda > fim);
        match segunda.checked_add(1.week()).ok() {
            Some(proxima) if encaixou || !projetada => segunda = proxima,
            _ => break,
        }
    }
    tarefas.sort_unstable();
    let avisos = avisos(plano, &filas, &mut previsao);
    Encaixe {
        tarefas,
        previsao,
        avisos,
    }
}

/// Tira de `celulas` (em ordem de dia e bloco) as últimas, do fim para o começo, até somarem
/// pelo menos `livre` minutos; `minutos[b]` é a duração do bloco `b` (0 se não houver).
fn deixar_livre(celulas: &mut Vec<(Date, u8, MateriaId)>, minutos: &[u32], livre: u32) {
    let mut liberado = 0;
    while liberado < livre {
        let Some((_, bloco, _)) = celulas.pop() else {
            break;
        };
        liberado += minutos.get(usize::from(bloco)).copied().unwrap_or(0);
    }
}

/// Uma tarefa de um dia, com os nomes que a tela mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TarefaDoDia {
    pub bloco: u8,
    pub assunto: AssuntoId,
    pub nome: String,
    pub materia: String,
    /// Parte do assunto, de 1 a `blocos`.
    pub parte: u8,
    pub blocos: u8,
    pub feita: bool,
}

/// As tarefas de `data`, em ordem de bloco: as feitas nesse dia e as encaixadas pelo motor
/// (com `hoje = data`). Feita de assunto que já saiu da fila não aparece: não tem mais nome.
#[must_use]
pub fn dia(plano: &Plano, data: Date) -> Vec<TarefaDoDia> {
    let assuntos: BTreeMap<AssuntoId, &Assunto> =
        plano.filas.values().flatten().map(|a| (a.id, a)).collect();
    encaixar(plano, data)
        .tarefas
        .into_iter()
        .filter(|t| t.dia == data)
        .filter_map(|t| {
            let a = assuntos.get(&t.assunto)?;
            Some(TarefaDoDia {
                bloco: t.bloco,
                assunto: t.assunto,
                nome: a.nome.clone(),
                materia: plano
                    .materias
                    .get(&a.materia)
                    .map_or_else(String::new, |m| m.nome.clone()),
                parte: t.parte,
                blocos: a.blocos,
                feita: plano.feitas.contains(&t),
            })
        })
        .collect()
}

/// Assuntos adiados e matérias que passam do limite. Tira da previsão a matéria cuja fila
/// não termina.
fn avisos(
    plano: &Plano,
    restos: &BTreeMap<MateriaId, VecDeque<(AssuntoId, u8)>>,
    previsao: &mut BTreeMap<MateriaId, Date>,
) -> Vec<Aviso> {
    let mut avisos: Vec<Aviso> = plano
        .filas
        .values()
        .flatten()
        .filter(|a| a.adiamentos >= 3)
        .map(|a| Aviso::AssuntoAdiado { assunto: a.id })
        .collect();
    for (m, resto) in restos {
        if !resto.is_empty() {
            previsao.remove(m);
            avisos.push(Aviso::PassaDoLimite {
                materia: *m,
                termina: None,
            });
        } else if let Some(&termina) = previsao.get(m).filter(|t| **t > plano.limite) {
            avisos.push(Aviso::PassaDoLimite {
                materia: *m,
                termina: Some(termina),
            });
        }
    }
    avisos
}

/// Células do dia: as da fase que o contém (só fase de Conteúdo), ou a grade repetida
/// depois da última fase.
fn grade_do_dia<'a>(
    fases: &[Fase],
    grades: &[Option<&'a [Celula]>],
    repetida: Option<&'a [Celula]>,
    fim_do_plano: Option<Date>,
    dia: Date,
) -> &'a [Celula] {
    let grade = match fases
        .iter()
        .zip(grades)
        .find(|(f, _)| f.inicio <= dia && dia <= f.fim)
    {
        Some((f, g)) if f.tipo == TipoFase::Conteudo => *g,
        None if fim_do_plano.is_some_and(|fim| dia > fim) => repetida,
        _ => None,
    };
    grade.unwrap_or_default()
}
