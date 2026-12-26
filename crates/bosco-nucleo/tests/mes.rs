//! O calendário do mês (decisão D7 do plano 3).

use std::error::Error;

use bosco_nucleo::exemplo;
use bosco_nucleo::mes::mes;
use bosco_nucleo::modelo::{Agendada, AssuntoId, Plano, Tarefa};
use jiff::civil::date;

type R = Result<(), Box<dyn Error>>;

fn exemplo_pronto() -> Result<Plano, Box<dyn Error>> {
    let mut estado = Plano::default();
    for op in exemplo::operacoes() {
        op.aplicar(&mut estado)?;
    }
    Ok(estado)
}

fn cores(m: &bosco_nucleo::mes::Mes, dia: i8) -> Vec<&str> {
    m.dias
        .iter()
        .find(|d| d.dia.day() == dia)
        .map_or_else(Vec::new, |d| d.cores.iter().map(String::as_str).collect())
}

#[test]
fn mes_de_janeiro() -> R {
    let mut p = exemplo_pronto()?;
    p.dias_completos = vec![date(2027, 1, 4)];
    // passado: só as feitas dão ponto
    p.feitas = vec![
        Tarefa {
            dia: date(2027, 1, 5),
            bloco: 0,
            assunto: AssuntoId(1),
            parte: 1,
        }
        .into(),
    ];
    let m = mes(&p, 2027, 1, date(2027, 1, 11));

    assert_eq!(m.dias.len(), 31);
    assert!(m.anterior && m.seguinte);
    let douradas: Vec<i8> = m
        .dias
        .iter()
        .filter(|d| d.dourado)
        .map(|d| d.dia.day())
        .collect();
    assert_eq!(douradas, vec![4]);
    let de_hoje: Vec<i8> = m
        .dias
        .iter()
        .filter(|d| d.hoje)
        .map(|d| d.dia.day())
        .collect();
    assert_eq!(de_hoje, vec![11]);

    assert_eq!(cores(&m, 5), vec!["materia/mat"]); // feita
    assert_eq!(cores(&m, 6), Vec::<&str>::new()); // passou sem feita
    assert_eq!(cores(&m, 11), vec!["materia/mat", "materia/bio"]); // motor
    assert_eq!(cores(&m, 12), vec!["materia/mat"]);
    assert_eq!(cores(&m, 17), Vec::<&str>::new()); // a fila acabou
    Ok(())
}

#[test]
fn mes_do_inicio_e_do_fim() -> R {
    let p = exemplo_pronto()?;
    let dez = mes(&p, 2026, 12, date(2026, 12, 21));
    assert!(!dez.anterior && dez.seguinte);
    let ago = mes(&p, 2027, 8, date(2026, 12, 21));
    assert!(ago.anterior && !ago.seguinte);
    Ok(())
}

#[test]
fn agendada_nunca_feita_no_passado_nao_da_ponto() -> R {
    let mut p = exemplo_pronto()?;
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(1),
        parte: 1,
        dia: date(2027, 1, 6),
        bloco: 0,
        minutos: 0,
    }];
    let m = mes(&p, 2027, 1, date(2027, 1, 11));
    assert_eq!(cores(&m, 6), Vec::<&str>::new());
    Ok(())
}

#[test]
fn depois_do_limite_so_as_feitas_dao_ponto() -> R {
    let mut p: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
    // a data limite na quarta 20, com fila sobrando
    p.fases.truncate(1);
    p.fases[0].fim = date(2027, 1, 20);
    p.limite = date(2027, 1, 20);
    let m = mes(&p, 2027, 1, date(2027, 1, 11));
    assert_ne!(cores(&m, 20), Vec::<&str>::new());
    for dia in 21..=31 {
        assert_eq!(cores(&m, dia), Vec::<&str>::new(), "dia {dia}");
    }
    p.feitas = vec![
        Tarefa {
            dia: date(2027, 1, 22),
            bloco: 0,
            assunto: AssuntoId(1001),
            parte: 1,
        }
        .into(),
    ];
    let m = mes(&p, 2027, 1, date(2027, 1, 22));
    assert_eq!(cores(&m, 22), vec!["materia/mat"]);
    Ok(())
}
