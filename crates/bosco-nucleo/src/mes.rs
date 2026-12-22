//! O calendário do mês (decisão D7 do plano 3): os dias dourados, o hoje e um ponto por matéria.

use std::collections::BTreeMap;

use jiff::ToSpan;
use jiff::civil::Date;
use serde::Serialize;

use crate::modelo::{Assunto, AssuntoId, Plano};
use crate::motor;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Mes {
    /// Todos os dias do mês, em ordem.
    pub dias: Vec<DiaDoMes>,
    /// O mês anterior ainda tem dias dentro do plano.
    pub anterior: bool,
    /// O mês seguinte ainda tem dias dentro do plano.
    pub seguinte: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DiaDoMes {
    pub dia: Date,
    pub dourado: bool,
    pub hoje: bool,
    /// A cor de cada matéria do dia, como gravada (`materia/mat`), sem repetir: das feitas, nos
    /// dias que passaram; do motor, de `hoje` em diante.
    pub cores: Vec<String>,
}

/// O mês `mes` de `ano` (mês inválido: sem dias). Uma só chamada do motor serve o mês inteiro.
#[must_use]
pub fn mes(plano: &Plano, ano: i16, mes: i8, hoje: Date) -> Mes {
    let Ok(primeiro) = Date::new(ano, mes, 1) else {
        return Mes {
            dias: Vec::new(),
            anterior: false,
            seguinte: false,
        };
    };
    let ultimo = primeiro.last_of_month();
    let assuntos: BTreeMap<AssuntoId, &Assunto> =
        plano.filas.values().flatten().map(|a| (a.id, a)).collect();
    // as feitas (todas) e as futuras: o passado só tem as feitas
    let encaixe = motor::encaixar(plano, hoje);
    let mut por_dia: BTreeMap<Date, Vec<String>> = BTreeMap::new();
    for t in encaixe
        .tarefas
        .iter()
        .filter(|t| (primeiro..=ultimo).contains(&t.dia))
        // o passado só tem as feitas: uma agendada que ninguém fez não dá ponto
        .filter(|t| t.dia >= hoje || plano.feitas.contains(t))
    {
        let cor = assuntos
            .get(&t.assunto)
            .and_then(|a| plano.materias.get(&a.materia))
            .map(|m| m.cor.clone());
        if let Some(cor) = cor {
            let cores = por_dia.entry(t.dia).or_default();
            if !cores.contains(&cor) {
                cores.push(cor);
            }
        }
    }
    let dias = primeiro
        .series(1.day())
        .take_while(|d| *d <= ultimo)
        .map(|dia| DiaDoMes {
            dia,
            dourado: plano.dias_completos.contains(&dia),
            hoje: dia == hoje,
            cores: por_dia.remove(&dia).unwrap_or_default(),
        })
        .collect();
    Mes {
        dias,
        anterior: !plano.fases.is_empty() && plano.inicio < primeiro,
        seguinte: !plano.fases.is_empty() && plano.limite > ultimo,
    }
}
