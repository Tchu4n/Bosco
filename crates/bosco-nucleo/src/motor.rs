//! Motor de encaixe (`docs/sistema/motor.md`). Puro: o estado e o `hoje` entram por parâmetro.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::Serialize;

use crate::modelo::{
    Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, MateriaId, Plano, Tarefa, TipoAssunto,
    TipoFase,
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
    let (grades, repetida, fim_do_plano) = grades_do_plano(plano);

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
                        Conteudo::Materia(m)
                            if c.dia_semana == dia.weekday() && dia_ativo(plano, dia) =>
                        {
                            Some((dia, c.bloco, m))
                        }
                        _ => None,
                    })
            })
            .collect();
        celulas.sort_unstable();
        deixar_livre(&mut celulas, &plano.blocos, livre);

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

/// A grade em vigor em cada fase (a própria ou a herdada da anterior), a que se repete depois
/// da última fase e o último dia do plano.
#[allow(clippy::type_complexity)] // trio usado só por `encaixar` e `hoje`; um tipo nomeado não clareia
fn grades_do_plano(plano: &Plano) -> (Vec<Option<&[Celula]>>, Option<&[Celula]>, Option<Date>) {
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
    (grades, repetida, fim_do_plano)
}

/// Dia em que a pessoa estuda. Sem `dias_ativos` (estado gravado antes de eles existirem), todos.
fn dia_ativo(plano: &Plano, dia: Date) -> bool {
    plano.dias_ativos.is_empty() || plano.dias_ativos.contains(&dia.weekday())
}

/// Tira de `celulas` (em ordem de dia e bloco) as últimas, do fim para o começo, até somarem
/// pelo menos `livre` minutos; a duração do bloco `b` é a de `blocos[b]` (0 se não houver).
fn deixar_livre(celulas: &mut Vec<(Date, u8, MateriaId)>, blocos: &[Bloco], livre: u32) {
    let mut liberado = 0;
    while liberado < livre {
        let Some((_, bloco, _)) = celulas.pop() else {
            break;
        };
        liberado += blocos
            .get(usize::from(bloco))
            .map_or(0, |b| u32::from(b.minutos()));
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

/// Como o dia de hoje se apresenta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Situacao {
    /// Plano sem fases: nada começou, ou o Começar foi desfeito.
    SemPlano,
    AntesDoInicio,
    DiaDeEstudo,
    /// Dia fora dos `dias_ativos`, ou numa fase de Folga.
    DiaLivre,
    DepoisDoLimite,
}

/// Nesta fatia só estes três; Atrasada, arrasto e cronômetro ficam para a fatia 2 (D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EstadoTarefa {
    Pendente,
    /// A primeira não feita do bloco em que `agora` está.
    Atual,
    Feita,
}

/// Uma tarefa de hoje, com o que a tela precisa para desenhá-la.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TarefaDeHoje {
    pub bloco: u8,
    pub assunto: AssuntoId,
    pub nome: String,
    pub materia: String,
    /// Token de cor do tema da matéria, como `materia/mat`; vazio em matéria antiga.
    pub materia_cor: String,
    /// Nome do ícone da matéria; vazio em matéria antiga.
    pub materia_icone: String,
    pub tipo: TipoAssunto,
    /// Parte do assunto, de 1 a `blocos`.
    pub parte: u8,
    pub blocos: u8,
    pub feita: bool,
    pub estado: EstadoTarefa,
}

/// Um bloco do dia, com as tarefas que o motor pôs nele.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct BlocoDoDia {
    pub nome: String,
    pub inicio: jiff::civil::Time,
    pub fim: jiff::civil::Time,
    /// A hora de `agora` está dentro de [início, fim).
    pub agora: bool,
    pub tarefas: Vec<TarefaDeHoje>,
    /// As matérias que a grade põe neste bloco hoje e que não têm nada a encaixar.
    pub sem_assuntos: Vec<MateriaSemAssuntos>,
}

/// Uma matéria sem assunto a encaixar; o `id` é o que os comandos de criar assunto pedem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaSemAssuntos {
    pub id: MateriaId,
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Hoje {
    pub situacao: Situacao,
    /// Vazio fora de `DiaDeEstudo`.
    pub blocos: Vec<BlocoDoDia>,
}

/// O dia de `agora`: a situação e, num dia de estudo, os blocos com as tarefas e o estado de cada
/// uma. Fase Só simulados é dia de estudo, com os blocos e sem tarefas de assunto.
#[must_use]
pub fn hoje(plano: &Plano, agora: DateTime) -> Hoje {
    let data = agora.date();
    let situacao = if plano.fases.is_empty() {
        Situacao::SemPlano
    } else if data < plano.inicio {
        Situacao::AntesDoInicio
    } else if data > plano.limite {
        Situacao::DepoisDoLimite
    } else if !dia_ativo(plano, data)
        || plano
            .fases
            .iter()
            .find(|f| f.inicio <= data && data <= f.fim)
            .is_some_and(|f| f.tipo == TipoFase::Folga)
    {
        Situacao::DiaLivre
    } else {
        Situacao::DiaDeEstudo
    };
    if situacao != Situacao::DiaDeEstudo {
        return Hoje {
            situacao,
            blocos: Vec::new(),
        };
    }

    let assuntos: BTreeMap<AssuntoId, &Assunto> =
        plano.filas.values().flatten().map(|a| (a.id, a)).collect();
    let encaixe = encaixar(plano, data);
    let (grades, repetida, fim_do_plano) = grades_do_plano(plano);
    let grade = grade_do_dia(&plano.fases, &grades, repetida, fim_do_plano, data);
    let feitas: BTreeSet<(AssuntoId, u8)> =
        plano.feitas.iter().map(|t| (t.assunto, t.parte)).collect();
    let hora = agora.time();

    let blocos = plano
        .blocos
        .iter()
        .zip(0u8..)
        .map(|(b, numero)| {
            let agora_aqui = b.inicio <= hora && hora < b.fim;
            let mut tarefas: Vec<TarefaDeHoje> = encaixe
                .tarefas
                .iter()
                .filter(|t| t.dia == data && t.bloco == numero)
                .filter_map(|t| {
                    let a = assuntos.get(&t.assunto)?;
                    let materia = plano.materias.get(&a.materia);
                    let feita = plano.feitas.contains(t);
                    Some(TarefaDeHoje {
                        bloco: t.bloco,
                        assunto: t.assunto,
                        nome: a.nome.clone(),
                        materia: materia.map_or_else(String::new, |m| m.nome.clone()),
                        materia_cor: materia.map_or_else(String::new, |m| m.cor.clone()),
                        materia_icone: materia.map_or_else(String::new, |m| m.icone.clone()),
                        tipo: a.tipo,
                        parte: t.parte,
                        blocos: a.blocos,
                        feita,
                        estado: if feita {
                            EstadoTarefa::Feita
                        } else {
                            EstadoTarefa::Pendente
                        },
                    })
                })
                .collect();
            if agora_aqui && let Some(t) = tarefas.iter_mut().find(|t| !t.feita) {
                t.estado = EstadoTarefa::Atual;
            }
            let sem_assuntos = grade
                .iter()
                .filter(|c| c.dia_semana == data.weekday() && c.bloco == numero)
                .filter_map(|c| match c.conteudo {
                    Conteudo::Materia(m) => Some(m),
                    _ => None,
                })
                .filter(|m| {
                    !plano.filas.get(m).is_some_and(|fila| {
                        fila.iter()
                            .any(|a| (1..=a.blocos).any(|p| !feitas.contains(&(a.id, p))))
                    })
                })
                .filter_map(|id| {
                    plano.materias.get(&id).map(|m| MateriaSemAssuntos {
                        id,
                        nome: m.nome.clone(),
                    })
                })
                .collect();
            BlocoDoDia {
                nome: b.nome.clone(),
                inicio: b.inicio,
                fim: b.fim,
                agora: agora_aqui,
                tarefas,
                sem_assuntos,
            }
        })
        .collect();
    Hoje { situacao, blocos }
}
