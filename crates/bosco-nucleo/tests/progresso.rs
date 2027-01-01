//! Quantas partes de um assunto já foram feitas: partes distintas, não marcações.

use bosco_nucleo::modelo::{Assunto, AssuntoId, Estado, MateriaId, Tarefa, TipoAssunto};
use bosco_nucleo::operacoes::partes_feitas;
use jiff::civil::date;

fn feita(dia: i8, assunto: u32, parte: u8) -> Tarefa {
    Tarefa {
        dia: date(2026, 12, dia),
        bloco: 1,
        assunto: AssuntoId(assunto),
        parte,
    }
}

fn assunto(id: u32, blocos: u8) -> Assunto {
    Assunto {
        id: AssuntoId(id),
        materia: MateriaId(1),
        nome: String::new(),
        blocos,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    }
}

#[test]
fn conta_partes_distintas_por_assunto() {
    let mut estado = Estado::default();
    assert_eq!(partes_feitas(&estado, &assunto(1, 2)), 0);
    estado.feitas = [
        feita(1, 1, 1),
        feita(2, 1, 1),
        feita(2, 1, 2),
        feita(3, 2, 1),
    ]
    .map(Into::into)
    .to_vec();
    // a parte 1 marcada em dois dias conta uma vez; o assunto 2 não entra
    assert_eq!(partes_feitas(&estado, &assunto(1, 2)), 2);
    assert_eq!(partes_feitas(&estado, &assunto(2, 2)), 1);
    assert_eq!(partes_feitas(&estado, &assunto(3, 2)), 0);
}

#[test]
fn todas_as_partes_feitas() {
    let estado = Estado {
        feitas: [feita(1, 1, 1), feita(2, 1, 2)].map(Into::into).to_vec(),
        ..Estado::default()
    };
    assert_eq!(partes_feitas(&estado, &assunto(1, 2)), 2);
}

#[test]
fn parte_fora_da_faixa_nao_conta() {
    // os blocos do assunto diminuíram de 3 para 2: a parte 3 sobrou nas feitas
    let estado = Estado {
        feitas: [feita(1, 1, 1), feita(2, 1, 3)].map(Into::into).to_vec(),
        ..Estado::default()
    };
    assert_eq!(partes_feitas(&estado, &assunto(1, 2)), 1);
    let so_fora = Estado {
        feitas: vec![feita(1, 1, 3).into()],
        ..Estado::default()
    };
    assert_eq!(partes_feitas(&so_fora, &assunto(1, 2)), 0);
}
