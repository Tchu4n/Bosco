//! `encaixe_enem_medicina`: média de um encaixe completo do plano ENEM Medicina. Meta: < 50 ms.

use std::time::Instant;

use bosco_nucleo::modelo::Plano;
use bosco_nucleo::motor::encaixar;

const VOLTAS: u32 = 100;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plano: Plano = serde_json::from_str(include_str!("../tests/fixtures/enem_medicina.json"))?;
    let inicio = Instant::now();
    let mut tarefas = 0;
    for _ in 0..VOLTAS {
        tarefas = std::hint::black_box(encaixar(&plano, plano.inicio))
            .tarefas
            .len();
    }
    let media = inicio.elapsed() / VOLTAS;
    println!("encaixe_enem_medicina: {media:?} por encaixe ({tarefas} tarefas, {VOLTAS} voltas)");
    Ok(())
}
