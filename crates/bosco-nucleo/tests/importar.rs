//! Importar um plano inteiro (o ENEM Medicina da fixture) como um lote que dá para desfazer.

use std::error::Error;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{
    Aniversario, AssuntoId, Ate, BlocoDaRotina, Conteudo, Linha, MateriaId, MudancaNaGrade, Perfil,
    Plano, RotinaDoPlano, Tarefa, TipoDia,
};
use bosco_nucleo::modelos;
use bosco_nucleo::motor::encaixar;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use jiff::civil::{Weekday, date};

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
        operacoes: vec![Operacao::MarcarFeita(
            Tarefa {
                dia: date(2026, 12, 14),
                bloco: 0,
                assunto: AssuntoId(1),
                parte: 1,
            }
            .into(),
        )],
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

/// O `enem_medicina.json` do Plano 1 (sem perfil, blocos nem dias, com o tempo livre em blocos)
/// ainda importa: entram os blocos e os dias padrão, e o perfil da pessoa fica como estava.
#[test]
fn importar_o_json_do_plano_1() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-importar-p1-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    let perfil = Perfil {
        nome: "Ana".into(),
        aniversario: Some(Aniversario { dia: 9, mes: 12 }),
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::DefinirPerfil(perfil.clone())],
    })?;
    let plano: Plano = include_str!("fixtures/enem_medicina_plano1.json").parse()?;
    assert!(plano.blocos.is_empty() && plano.dias_ativos.is_empty());
    banco.importar(Autor::Pessoa, plano)?;
    let depois = banco.recarregar()?.clone();
    assert_eq!(depois.blocos, modelos::blocos_padrao());
    assert_eq!(depois.dias_ativos, modelos::dias_padrao());
    assert_eq!(depois.perfil, perfil);
    assert_eq!(depois.filas.values().map(Vec::len).sum::<usize>(), 642);
    assert_eq!(encaixar(&depois, depois.inicio).tarefas.len(), 642);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// Importar por cima de um plano com mudanças e dias especiais deixa só os do plano novo, e
/// desfazer devolve os antigos.
#[test]
fn importar_troca_tudo() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-importar-grade-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    let antigas = [
        MudancaNaGrade::Celula {
            desde: date(2026, 12, 15),
            ate: Ate::Sempre,
            bloco: Linha(0),
            conteudo: Conteudo::Livre,
        },
        MudancaNaGrade::Troca {
            desde: date(2026, 12, 16),
            ate: Ate::Dia(date(2026, 12, 18)),
            a: Weekday::Tuesday,
            b: Weekday::Thursday,
        },
        // repetida: o desfazer volta as duas, na mesma ordem
        MudancaNaGrade::Celula {
            desde: date(2026, 12, 15),
            ate: Ate::Sempre,
            bloco: Linha(0),
            conteudo: Conteudo::Livre,
        },
    ];
    let mut ops: Vec<_> = antigas.iter().cloned().map(Operacao::MudarGrade).collect();
    ops.push(Operacao::DefinirTipoDia {
        dia: date(2026, 12, 19),
        tipo: TipoDia::Folga,
    });
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: ops,
    })?;
    let antes = banco.estado().clone();
    assert_eq!(antes.mudancas.len(), 3);
    assert_eq!(antes.dias_especiais.len(), 1);

    let mut plano: Plano = include_str!("fixtures/enem_medicina.json").parse()?;
    let nova = MudancaNaGrade::Celula {
        desde: plano.inicio,
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: Conteudo::Revisao,
    };
    plano.mudancas = vec![nova];
    plano.dias_especiais = vec![bosco_nucleo::modelo::DiaEspecial {
        dia: plano.inicio,
        tipo: TipoDia::Simulado,
    }];
    banco.importar(Autor::Pessoa, plano.clone())?;
    let depois = banco.recarregar()?.clone();
    assert_eq!(depois.mudancas, plano.mudancas);
    assert_eq!(depois.dias_especiais, plano.dias_especiais);
    assert_eq!(depois, plano);

    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    assert_eq!(banco.estado().mudancas, antigas);
    assert_eq!(Banco::abrir(&pasta.join("bosco.db"))?.estado(), &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// A ordem da fila do plano é a que fica, e não a dos números.
#[test]
fn importar_mantem_a_ordem() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-importar-ordem-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    let fila =
        |plano: &Plano| -> Vec<u32> { plano.filas[&MateriaId(1)].iter().map(|a| a.id.0).collect() };
    // o plano de antes também está fora da ordem dos números
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::MoverAssunto {
            assunto: AssuntoId(4),
            antes_de: Some(AssuntoId(2)),
        }],
    })?;
    let antes = banco.estado().clone();
    assert_eq!(fila(&antes), [1, 4, 2, 3]);

    let mut plano = antes.clone();
    let da_materia = plano.filas.entry(MateriaId(1)).or_default();
    da_materia.truncate(3);
    for (a, id) in da_materia.iter_mut().zip([3, 1, 2]) {
        a.id = AssuntoId(id);
    }
    banco.importar(Autor::Pessoa, plano.clone())?;
    assert_eq!(fila(banco.estado()), [3, 1, 2]);
    assert_eq!(banco.estado(), &plano);
    assert_eq!(Banco::abrir(&pasta.join("bosco.db"))?.estado(), &plano);
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// Importar por cima de um plano com rotinas as tira (os blocos são os do plano novo), e desfazer as
/// devolve no mesmo passo.
#[test]
fn importar_com_rotinas() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-importar-rotinas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    // só a Noite, na linha 5, com uma mudança na grade: ela não existe nos blocos do começo
    let noite = BlocoDaRotina {
        linha: Linha(5),
        bloco: modelos::blocos_padrao().pop().ok_or("sem blocos")?,
        cortado: None,
    };
    let rotina = RotinaDoPlano {
        desde: date(2026, 12, 16),
        blocos: vec![noite],
        dias_ativos: vec![Weekday::Sunday],
        tempo_livre_minutos_semana: 60,
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![
            Operacao::DefinirRotinas(vec![rotina.clone()]),
            Operacao::MudarGrade(MudancaNaGrade::Celula {
                desde: date(2026, 12, 20),
                ate: Ate::Sempre,
                bloco: Linha(5),
                conteudo: Conteudo::Revisao,
            }),
        ],
    })?;
    let antes = banco.estado().clone();
    assert_eq!(antes.rotinas, std::slice::from_ref(&rotina));

    let plano: Plano = include_str!("fixtures/enem_medicina.json").parse()?;
    let lote = banco.importar(Autor::Pessoa, plano.clone())?;
    assert_eq!(banco.recarregar()?, &plano);
    assert_eq!(plano.rotinas, []);

    assert_eq!(banco.desfazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &antes);
    assert_eq!(banco.refazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &plano);

    // as que vêm no JSON entram com ele
    let mut com = plano;
    com.rotinas = vec![rotina];
    banco.importar(Autor::Pessoa, com.clone())?;
    assert_eq!(banco.recarregar()?, &com);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
