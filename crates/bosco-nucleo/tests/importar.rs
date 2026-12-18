//! Importar um plano inteiro (o ENEM Medicina da fixture) como um lote que dá para desfazer.

use std::error::Error;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{AssuntoId, Plano, Tarefa};
use bosco_nucleo::motor::encaixar;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use jiff::civil::date;

#[test]
fn importar_enem_por_cima_do_exemplo_e_desfazer() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-importar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    // uma feita, para o import ter de tirá-la e o desfazer, de devolvê-la
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::MarcarFeita(Tarefa {
            dia: date(2026, 12, 14),
            bloco: 0,
            assunto: AssuntoId(1),
            parte: 1,
        })],
    })?;
    let antes = banco.estado().clone();

    let plano: Plano = include_str!("fixtures/enem_medicina.json").parse()?;
    assert_eq!(banco.importar(Autor::Pessoa, plano.clone())?, 3);
    let depois = banco.recarregar()?.clone();
    assert_eq!(depois, plano);
    let nomes: Vec<_> = depois.materias.values().map(|m| m.nome.as_str()).collect();
    assert_eq!(
        nomes,
        [
            "Matemática",
            "Física",
            "Química",
            "Biologia",
            "História",
            "Filosofia",
            "Sociologia",
            "Português"
        ]
    );
    assert_eq!(depois.filas.values().map(Vec::len).sum::<usize>(), 642);
    // todos os assuntos são de 1 bloco e cabem antes do limite
    assert_eq!(encaixar(&depois, depois.inicio).tarefas.len(), 642);

    // um desfazer só volta ao exemplo com a feita
    assert_eq!(banco.desfazer()?, Some(3));
    assert_eq!(banco.estado(), &antes);
    assert_eq!(Banco::abrir(&pasta.join("bosco.db"))?.estado(), &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
