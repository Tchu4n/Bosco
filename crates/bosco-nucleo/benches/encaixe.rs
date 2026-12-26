//! `encaixe_enem_medicina`: média de um encaixe completo do plano ENEM Medicina. Meta: < 50 ms.
//! Também com 50 mudanças na grade (Plano 4, tarefa 2), sem e com feitas no dia do encaixe (com
//! elas, o `planejados` faz o encaixe do começo do dia).

use std::time::{Duration, Instant};

use bosco_nucleo::modelo::{Ate, Conteudo, Linha, MateriaId, MudancaNaGrade, Plano};
use bosco_nucleo::motor::encaixar;
use jiff::ToSpan;

const VOLTAS: u32 = 100;

fn media(plano: &Plano) -> (Duration, usize) {
    let inicio = Instant::now();
    let mut tarefas = 0;
    for _ in 0..VOLTAS {
        tarefas = std::hint::black_box(encaixar(plano, plano.inicio))
            .tarefas
            .len();
    }
    (inicio.elapsed() / VOLTAS, tarefas)
}

/// 50 mudanças espalhadas pelas semanas do plano: células e trocas, nos três alcances.
fn com_mudancas(plano: &Plano) -> Result<Plano, Box<dyn std::error::Error>> {
    let mut plano = plano.clone();
    let base = plano.fases.first().ok_or("plano sem fase")?;
    let fim_da_fase = Ate::FimDaFase {
        inicio: base.inicio,
        fim: base.fim,
    };
    for k in 0..50i64 {
        let desde = plano.inicio.checked_add((k % 40).weeks())?;
        let desde = desde.checked_add((k % 5).days())?;
        let ate = match k % 3 {
            0 => Ate::Dia(desde.checked_add(1.day())?),
            1 => fim_da_fase.clone(),
            _ => Ate::Sempre,
        };
        let mudanca = if k % 2 == 0 {
            MudancaNaGrade::Celula {
                desde,
                ate,
                bloco: Linha(u8::try_from(k % 3)?),
                conteudo: Conteudo::Materia(MateriaId(u32::try_from(k % 8 + 1)?)),
            }
        } else {
            MudancaNaGrade::Troca {
                desde,
                ate,
                a: desde.weekday(),
                b: desde.weekday().next(),
            }
        };
        plano.mudancas.push(mudanca);
    }
    Ok(plano)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plano: Plano = serde_json::from_str(include_str!("../tests/fixtures/enem_medicina.json"))?;
    let (m, tarefas) = media(&plano);
    println!("encaixe_enem_medicina: {m:?} por encaixe ({tarefas} tarefas, {VOLTAS} voltas)");

    let mudado = com_mudancas(&plano)?;
    let (m, tarefas) = media(&mudado);
    println!("com 50 mudanças, sem feitas no dia: {m:?} por encaixe ({tarefas} tarefas)");

    let mut com_feitas = mudado.clone();
    com_feitas.feitas = encaixar(&mudado, mudado.inicio)
        .tarefas
        .into_iter()
        .filter(|t| t.dia == mudado.inicio)
        .map(Into::into)
        .collect();
    let (m, tarefas) = media(&com_feitas);
    println!(
        "com 50 mudanças e {} feitas no dia (planejados novo): {m:?} por encaixe ({tarefas} tarefas)",
        com_feitas.feitas.len()
    );
    Ok(())
}
