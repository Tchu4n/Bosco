//! O modelo ampliado da Tarefa 2 do Plano 2: perfil, blocos com horário, dias de estudo,
//! tempo livre em minutos e operações antigas que ainda leem.

use std::collections::BTreeSet;
use std::error::Error;
use std::path::PathBuf;

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::modelo::{
    Agendada, Aniversario, Assunto, AssuntoId, Ate, Bloco, Estado, MateriaId, Perfil, Plano,
    TipoAssunto,
};
use bosco_nucleo::motor::encaixar;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use bosco_nucleo::{exemplo, modelos};
use jiff::civil::{Time, Weekday, date, time};

type R = Result<(), Box<dyn Error>>;

fn pasta(nome: &str) -> Result<PathBuf, Box<dyn Error>> {
    let p = std::env::temp_dir().join(format!("bosco-modelo-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

fn bloco(nome: &str, inicio: Time, fim: Time) -> Bloco {
    Bloco {
        nome: nome.into(),
        inicio,
        fim,
    }
}

fn definir(estado: &Estado, blocos: Vec<Bloco>, dias: Vec<Weekday>) -> Operacao {
    Operacao::DefinirPlano {
        nome: estado.nome.clone(),
        inicio: estado.inicio,
        limite: estado.limite,
        // sem fases: os testes de bloco não dependem da grade do exemplo
        fases: Vec::new(),
        blocos,
        dias_ativos: dias,
        tempo_livre_minutos_semana: 0,
    }
}

/// O plano de exemplo, aplicado a um estado vazio.
fn exemplo_aplicado() -> Result<Estado, Box<dyn Error>> {
    let mut estado = Estado::default();
    for op in exemplo::operacoes() {
        op.aplicar(&mut estado)?;
    }
    Ok(estado)
}

#[test]
fn perfil_nome_ate_40() -> R {
    let estado = Estado::default();
    let perfil = |n: usize| {
        Operacao::DefinirPerfil(Perfil {
            nome: "ç".repeat(n),
            aniversario: Some(Aniversario { dia: 3, mes: 7 }),
        })
    };
    perfil(40).validar(&estado)?;
    assert!(matches!(perfil(41).validar(&estado), Err(Erro::NomeLongo)));
    // nome vazio é permitido: o perfil é opcional
    perfil(0).validar(&estado)?;
    Ok(())
}

#[test]
fn definir_perfil_tem_inversa() -> R {
    let p = pasta("perfil")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    let perfil = Perfil {
        nome: "Ana".into(),
        aniversario: Some(Aniversario { dia: 9, mes: 12 }),
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::DefinirPerfil(perfil.clone())],
    })?;
    assert_eq!(banco.estado().perfil, perfil);
    assert_eq!(Banco::abrir(&p.join("bosco.db"))?.estado().perfil, perfil);
    assert_eq!(banco.desfazer()?, Some(1));
    assert_eq!(banco.estado().perfil, Perfil::default());
    assert_eq!(banco.refazer()?, Some(1));
    assert_eq!(banco.estado().perfil, perfil);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn blocos_sem_sobreposicao() -> R {
    let estado = exemplo_aplicado()?;
    let dias = vec![Weekday::Monday];
    let manha = bloco("Manhã", time(6, 0, 0, 0), time(10, 50, 0, 0));
    let sobreposta = bloco("Tarde", time(10, 0, 0, 0), time(12, 0, 0, 0));
    assert!(matches!(
        definir(&estado, vec![manha.clone(), sobreposta], dias.clone()).validar(&estado),
        Err(Erro::BlocosSobrepostos)
    ));
    // um começando onde o outro termina não se sobrepõe
    let colada = bloco("Tarde", time(10, 50, 0, 0), time(12, 0, 0, 0));
    definir(&estado, vec![manha.clone(), colada.clone()], dias.clone()).validar(&estado)?;
    // o índice na lista é o número do bloco: fora de ordem de horário é recusado
    let tarde = bloco("Tarde", time(14, 0, 0, 0), time(18, 0, 0, 0));
    assert!(matches!(
        definir(&estado, vec![tarde, manha.clone()], dias.clone()).validar(&estado),
        Err(Erro::BlocosSobrepostos)
    ));
    assert!(matches!(
        definir(&estado, vec![colada.clone(), manha.clone()], dias.clone()).validar(&estado),
        Err(Erro::BlocosSobrepostos)
    ));
    assert!(matches!(
        definir(&estado, vec![], dias).validar(&estado),
        Err(Erro::SemBloco)
    ));
    assert!(matches!(
        definir(&estado, vec![manha, colada], vec![]).validar(&estado),
        Err(Erro::SemDia)
    ));
    Ok(())
}

#[test]
fn bloco_com_fim_antes_do_inicio_e_invalido() {
    let Ok(estado) = exemplo_aplicado() else {
        panic!("exemplo");
    };
    for (inicio, fim) in [
        (time(5, 0, 0, 0), time(4, 0, 0, 0)),
        (time(19, 0, 0, 0), time(19, 0, 0, 0)),
    ] {
        let op = definir(
            &estado,
            vec![bloco("Estranho", inicio, fim)],
            vec![Weekday::Monday],
        );
        assert!(matches!(op.validar(&estado), Err(Erro::BlocoInvalido)));
    }
}

#[test]
fn celula_com_bloco_inexistente_e_recusada() -> R {
    let estado = exemplo_aplicado()?;
    // a grade do exemplo usa os blocos 0 a 2; com 2 blocos, o 2 não existe
    let com = |blocos: Vec<Bloco>| match definir(&estado, blocos, vec![Weekday::Monday]) {
        Operacao::DefinirPlano {
            nome,
            inicio,
            limite,
            blocos,
            dias_ativos,
            tempo_livre_minutos_semana,
            ..
        } => Operacao::DefinirPlano {
            nome,
            inicio,
            limite,
            fases: estado.fases.clone(),
            blocos,
            dias_ativos,
            tempo_livre_minutos_semana,
        },
        outra => outra,
    };
    assert!(matches!(
        com(modelos::blocos_padrao()[..2].to_vec()).validar(&estado),
        Err(Erro::FasesInvalidas)
    ));
    com(modelos::blocos_padrao()).validar(&estado)?;
    Ok(())
}

#[test]
fn aniversario_valido() {
    let estado = Estado::default();
    let com = |dia, mes| {
        Operacao::DefinirPerfil(Perfil {
            nome: String::new(),
            aniversario: Some(Aniversario { dia, mes }),
        })
        .validar(&estado)
    };
    for (dia, mes) in [(1, 1), (31, 12), (29, 2), (30, 4)] {
        assert!(com(dia, mes).is_ok(), "{dia}/{mes}");
    }
    for (dia, mes) in [(0, 5), (31, 2), (30, 2), (31, 4), (5, 13), (5, 0), (-1, 3)] {
        assert!(
            matches!(com(dia, mes), Err(Erro::AniversarioInvalido)),
            "{dia}/{mes}"
        );
    }
}

#[test]
fn motor_ignora_dias_fora_dos_dias_ativos() -> R {
    // a grade do exemplo tem os 7 dias, mas o plano só estuda de segunda a sábado
    let plano = plano_cheio(0)?;
    assert_eq!(plano.dias_ativos.len(), 6);
    let enc = encaixar(&plano, date(2027, 1, 11));
    assert!(
        enc.tarefas
            .iter()
            .all(|t| t.dia.weekday() != Weekday::Sunday)
    );
    Ok(())
}

/// O plano de exemplo com 40 assuntos de 1 bloco em cada matéria, e o tempo livre pedido.
fn plano_cheio(tempo_livre: u16) -> Result<Plano, Box<dyn Error>> {
    let mut plano = exemplo_aplicado()?;
    plano.tempo_livre_minutos_semana = tempo_livre;
    plano.filas.clear();
    let mut id = 0;
    for m in 1..=3 {
        let fila = (0..40)
            .map(|_| {
                id += 1;
                Assunto {
                    id: AssuntoId(id),
                    materia: MateriaId(m),
                    nome: format!("assunto {id}"),
                    blocos: 1,
                    adiamentos: 0,
                    tipo: TipoAssunto::Aula,
                }
            })
            .collect();
        plano.filas.insert(MateriaId(m), fila);
    }
    Ok(plano)
}

/// Os (dia, bloco) encaixados na semana de segunda 2027-01-11.
fn usados(plano: &Plano) -> BTreeSet<(i32, u8)> {
    let segunda = date(2027, 1, 11);
    encaixar(plano, segunda)
        .tarefas
        .iter()
        .filter(|t| t.dia >= segunda && t.dia < date(2027, 1, 18))
        .map(|t| ((t.dia - segunda).get_days(), t.bloco))
        .collect()
}

#[test]
fn tempo_livre_libera_ultimos_blocos() -> R {
    // semana de 18 blocos de matéria (seg a sáb), do fim para o começo: Noite 120 min, Tarde 240
    let todos: BTreeSet<(i32, u8)> = (0..6).flat_map(|d| (0..3).map(move |b| (d, b))).collect();
    assert_eq!(usados(&plano_cheio(0)?), todos);

    // 240 minutos: a Noite de sábado (120) não basta, a Tarde de sábado (240) completa
    let mut esperado = todos.clone();
    esperado.remove(&(5, 2));
    esperado.remove(&(5, 1));
    assert_eq!(usados(&plano_cheio(240)?), esperado);

    // exatamente a duração do último bloco: só ele
    let mut esperado = todos.clone();
    esperado.remove(&(5, 2));
    assert_eq!(usados(&plano_cheio(120)?), esperado);

    // arredonda para cima em blocos inteiros: 121 minutos já tira dois
    assert_eq!(usados(&plano_cheio(121)?), {
        let mut e = todos.clone();
        e.remove(&(5, 2));
        e.remove(&(5, 1));
        e
    });
    Ok(())
}

#[test]
fn operacao_antiga_ainda_le() -> R {
    let antiga = r#"{"DefinirPlano":{"inicio":"2026-12-14","limite":"2027-08-08","fases":[],"tempo_livre_blocos_semana":2}}"#;
    let Operacao::DefinirPlano {
        nome,
        inicio,
        blocos,
        dias_ativos,
        tempo_livre_minutos_semana,
        ..
    } = serde_json::from_str(antiga)?
    else {
        return Err("não é DefinirPlano".into());
    };
    assert_eq!(inicio, date(2026, 12, 14));
    assert_eq!(nome, "");
    assert!(blocos.is_empty() && dias_ativos.is_empty());
    assert_eq!(tempo_livre_minutos_semana, 0);

    let materia = r#"{"CriarMateria":[1,{"nome":"Física"}]}"#;
    let Operacao::CriarMateria(id, m) = serde_json::from_str(materia)? else {
        return Err("não é CriarMateria".into());
    };
    assert_eq!((id, m.nome.as_str()), (MateriaId(1), "Física"));
    assert_eq!(m.icone, "");
    assert_eq!(m.cor, "");

    let assunto =
        r#"{"CriarAssunto":{"id":3,"materia":1,"nome":"Óptica","blocos":1,"adiamentos":0}}"#;
    let Operacao::CriarAssunto(a) = serde_json::from_str(assunto)? else {
        return Err("não é CriarAssunto".into());
    };
    assert_eq!(a.tipo, TipoAssunto::Aula);

    // o estado do Plano 1 (tempo livre em blocos) lê, com o tempo livre em 0 minutos
    let estado = r#"{"inicio":"2026-12-14","limite":"2027-08-08","fases":[],"filas":{},"feitas":[],"tempo_livre_blocos_semana":4}"#;
    let plano: Plano = estado.parse()?;
    assert_eq!(plano.tempo_livre_minutos_semana, 0);
    assert_eq!(plano.perfil, Perfil::default());
    Ok(())
}

#[test]
fn modelo_novo_vai_e_volta_em_json() -> R {
    let estado = exemplo_aplicado()?;
    assert_eq!(estado.blocos.len(), 3);
    assert_eq!(estado.dias_ativos.len(), 6);
    let json = serde_json::to_string(&estado)?;
    assert!(json.contains(r#""inicio":"06:00:00""#), "{json}");
    assert!(json.contains(r#""dias_ativos":[1,2,3,4,5,6]"#), "{json}");
    assert_eq!(serde_json::from_str::<Plano>(&json)?, estado);
    Ok(())
}

#[test]
fn validar_agendar() -> R {
    let estado = exemplo_aplicado()?;
    // o assunto 1 do exemplo tem 1 bloco; o plano vai de 14/12/2026 a 8/8/2027, com 3 blocos
    let boa = Agendada {
        assunto: AssuntoId(1),
        parte: 1,
        dia: date(2026, 12, 15),
        bloco: 2,
        minutos: 0,
    };
    assert!(Operacao::Agendar(boa).validar(&estado).is_ok());
    let recusa = |a: Agendada| Operacao::Agendar(a).validar(&estado);
    assert!(matches!(
        recusa(Agendada {
            assunto: AssuntoId(99),
            ..boa
        }),
        Err(Erro::AssuntoInexistente(AssuntoId(99)))
    ));
    assert!(matches!(
        recusa(Agendada { parte: 2, ..boa }),
        Err(Erro::ParteInexistente(_))
    ));
    assert!(matches!(
        recusa(Agendada { parte: 0, ..boa }),
        Err(Erro::ParteInexistente(_))
    ));
    assert!(matches!(
        recusa(Agendada { bloco: 3, ..boa }),
        Err(Erro::BlocoInexistente(3))
    ));
    for dia in [date(2026, 12, 13), date(2027, 8, 9)] {
        assert!(matches!(
            recusa(Agendada { dia, ..boa }),
            Err(Erro::DiaForaDoPlano(_))
        ));
    }
    // as pontas do plano valem
    assert!(
        recusa(Agendada {
            dia: date(2026, 12, 14),
            ..boa
        })
        .is_ok()
    );
    assert!(
        recusa(Agendada {
            dia: date(2027, 8, 8),
            ..boa
        })
        .is_ok()
    );
    Ok(())
}

/// `Ate::ultimo_dia`: `FimDaFase` acompanha a fase que começa em `inicio`; sem ela, vale o fim
/// guardado.
#[test]
fn ate_ultimo_dia() -> R {
    let plano = exemplo_aplicado()?;
    let inicio = plano.fases[0].inicio;
    let guardado = date(2027, 6, 27);
    let ate = Ate::FimDaFase {
        inicio,
        fim: guardado,
    };
    // a fase que começa em `inicio` tem outro fim: vale o dela
    assert_eq!(ate.ultimo_dia(&plano), Some(plano.fases[0].fim));
    assert_ne!(plano.fases[0].fim, guardado);
    // nenhuma fase começa mais em `inicio` (removida ou movida): vale o guardado
    let mut sem = plano.clone();
    sem.fases[0].inicio = date(2026, 12, 15);
    assert_eq!(ate.ultimo_dia(&sem), Some(guardado));
    sem.fases.clear();
    assert_eq!(ate.ultimo_dia(&sem), Some(guardado));
    assert_eq!(Ate::Dia(guardado).ultimo_dia(&plano), Some(guardado));
    assert_eq!(Ate::Sempre.ultimo_dia(&plano), None);
    Ok(())
}
