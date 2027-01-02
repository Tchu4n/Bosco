//! Importar um plano inteiro (o ENEM Medicina da fixture) como um lote que dá para desfazer.

#[path = "comum/aula.rs"]
mod aula;
#[allow(dead_code)] // cada suíte usa uma parte
#[path = "comum/simulados.rs"]
mod simulados;

use std::error::Error;

use aula::com_aula;
use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{
    Aniversario, AssuntoId, Ate, BlocoDaRotina, Categoria, CategoriaDeSimuladoId, CategoriaId,
    Conteudo, Lembrete, LembreteFeito, LembreteId, Linha, MateriaId, MudancaNaGrade, Perfil, Plano,
    Repeticao, RespostaDaRevisao, RevisaoRespondida, RotinaDoPlano, Simulado, SimuladoId, Tarefa,
    TipoDeLembrete, TipoDia,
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
    assert_eq!(depois, com_aula(plano));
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
    assert_eq!(depois, com_aula(plano));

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
    let plano = com_aula(plano);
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
    let plano = com_aula(plano);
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

/// Importar tira os lembretes, as vezes feitas e as categorias e põe os do plano novo, num lote só: o
/// número de uma matéria pode ser de outra no plano novo.
#[test]
fn importar_troca_os_lembretes() -> Result<(), Box<dyn Error>> {
    let pasta =
        std::env::temp_dir().join(format!("bosco-importar-lembretes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    let categoria = |nome: &str| Categoria {
        nome: nome.into(),
        icone: "flag".into(),
    };
    let lembrete = |texto: &str, materia: u32, categoria: Option<u32>| Lembrete {
        texto: texto.into(),
        referencia: String::new(),
        materia: Some(MateriaId(materia)),
        criado: date(2027, 1, 6),
        tipo: categoria.map_or(TipoDeLembrete::Questao, |c| TipoDeLembrete::Tarefa {
            categoria: CategoriaId(c),
            desde: date(2027, 1, 8),
            repete: Repeticao::TodaSemana,
            ate: None,
        }),
        apagado: None,
    };
    let feito = |id, vez, errou| LembreteFeito {
        lembrete: LembreteId(id),
        vez: date(2027, 1, vez),
        dia: date(2027, 1, 16),
        errou,
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![
            Operacao::CriarCategoria(CategoriaId(1), categoria("Aula")),
            Operacao::CriarCategoria(CategoriaId(2), categoria("Lista")),
            Operacao::CriarLembrete(LembreteId(1), lembrete("Questão 12", 3, None)),
            Operacao::CriarLembrete(LembreteId(2), lembrete("Lista 3", 1, Some(2))),
            Operacao::MarcarLembrete(feito(1, 15, true)),
            Operacao::MarcarLembrete(feito(2, 8, false)),
        ],
    })?;
    let antes = banco.estado().clone();

    // os mesmos números, de outras coisas; a matéria 8 só existe no plano novo, e um está apagado
    let mut plano: Plano = include_str!("fixtures/enem_medicina.json").parse()?;
    plano.categorias = [(CategoriaId(2), categoria("Aula"))].into();
    let mut apagado = lembrete("Redação", 8, Some(2));
    apagado.apagado = Some(date(2027, 1, 16));
    plano.lembretes = [
        (LembreteId(1), apagado),
        (LembreteId(5), lembrete("Questão 7", 8, None)),
    ]
    .into();
    plano.lembretes_feitos = [feito(1, 15, false), feito(5, 15, true)].into();
    let lote = banco.importar(Autor::Pessoa, plano.clone())?;
    assert_eq!(banco.recarregar()?, &plano);

    // um desfazer devolve tudo, e o refazer, o importado
    assert_eq!(banco.desfazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &antes);
    assert_eq!(banco.refazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &plano);
    banco.desfazer()?;

    // o JSON antigo não os tem: saem os de agora, e fica só a "Aula"
    let antigo: Plano = include_str!("fixtures/enem_medicina_plano1.json").parse()?;
    assert!(antigo.categorias.is_empty());
    banco.importar(Autor::Pessoa, antigo)?;
    let depois = banco.recarregar()?.clone();
    assert_eq!(depois, com_aula(depois.clone()));
    assert!(depois.lembretes.is_empty() && depois.lembretes_feitos.is_empty());
    banco.desfazer()?;
    assert_eq!(banco.recarregar()?, &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// As respostas das revisões e os intervalos são os do plano novo; a resposta sem dono do JSON não
/// entra, e a do plano antigo volta com o desfazer (D4 do plano 13).
#[test]
fn importar_troca_as_revisoes() -> Result<(), Box<dyn Error>> {
    let pasta =
        std::env::temp_dir().join(format!("bosco-importar-revisoes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    let resposta = |id, dia, resposta| RevisaoRespondida {
        assunto: AssuntoId(id),
        dia: date(2027, 1, dia),
        resposta,
    };
    // o 5 sai depois de respondido: a resposta fica sem dono
    let orfa = resposta(5, 11, RespostaDaRevisao::VaiRever);
    for operacoes in [
        vec![
            Operacao::MarcarRevisao(resposta(1, 11, RespostaDaRevisao::Revisou)),
            Operacao::MarcarRevisao(orfa),
            Operacao::DefinirIntervalos(Some(vec![1, 7, 15, 30])),
        ],
        vec![Operacao::RemoverAssunto(AssuntoId(5))],
    ] {
        banco.aplicar(Lote {
            id: 0,
            autor: Autor::Pessoa,
            operacoes,
        })?;
    }
    let antes = banco.estado().clone();
    assert!(antes.revisoes.contains(&orfa));

    // o JSON do núcleo inteiro, com uma de outro assunto com o mesmo número e uma sem dono
    let mut plano: Plano = include_str!("fixtures/enem_medicina.json").parse()?;
    assert!(plano.revisoes.is_empty() && plano.intervalos.is_none());
    let primeiro = plano.filas[&MateriaId(1)][0].id.0;
    let com_dono = resposta(primeiro, 11, RespostaDaRevisao::Dispensou);
    plano.revisoes = [com_dono, resposta(999_999, 11, RespostaDaRevisao::Revisou)].into();
    plano.intervalos = Some(vec![]);
    let json = serde_json::to_string(&plano)?;
    let lote = banco.importar(Autor::Pessoa, json.parse()?)?;
    plano.revisoes = [com_dono].into();
    let plano = com_aula(plano);
    assert_eq!(banco.recarregar()?, &plano);
    assert_eq!(banco.desfazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &antes);
    assert_eq!(banco.refazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &plano);
    banco.desfazer()?;

    // o JSON antigo não os tem: saem as respostas, e valem 7 e 30
    for antigo in [
        include_str!("fixtures/enem_medicina.json"),
        include_str!("fixtures/enem_medicina_plano1.json"),
    ] {
        banco.importar(Autor::Pessoa, antigo.parse()?)?;
        let depois = banco.recarregar()?;
        assert!(depois.revisoes.is_empty());
        assert_eq!(depois.intervalos, None);
        assert_eq!(depois.intervalos_das_revisoes(), [7, 30]);
        banco.desfazer()?;
        assert_eq!(banco.recarregar()?, &antes);
    }
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// As categorias de simulado e os registros são os do plano novo, com os mesmos números ou não, e
/// também os apagados; o JSON que não os tem deixa o plano sem nenhum.
#[test]
fn importar_troca_os_simulados() -> Result<(), Box<dyn Error>> {
    let pasta =
        std::env::temp_dir().join(format!("bosco-importar-simulados-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    let (um, dois) = (CategoriaDeSimuladoId(1), CategoriaDeSimuladoId(2));
    let apagado = Some(date(2027, 1, 3));
    let mut escondida = simulados::inteira("Listas", Some(40));
    escondida.apagada = apagado;
    let da_lista = Simulado {
        categoria: dois,
        ..simulados::simulado("Lista 1", &[(0, 11, 15)])
    };
    let sem = Simulado {
        apagado,
        ..simulados::simulado("ENEM 2010", &[])
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![
            Operacao::CriarCategoriaDeSimulado(um, simulados::com_areas("ENEM", &[2, 1])),
            Operacao::CriarCategoriaDeSimulado(dois, escondida.clone()),
            Operacao::CriarSimulado(
                SimuladoId(1),
                simulados::simulado("ENEM 2011", &[(1, 35, 45)]),
            ),
            Operacao::CriarSimulado(SimuladoId(2), da_lista.clone()),
            Operacao::CriarSimulado(SimuladoId(3), sem.clone()),
        ],
    })?;
    let antes = banco.estado().clone();
    assert_eq!(antes.simulados.len(), 3);

    // os mesmos números, de outras coisas
    let mut plano = com_aula(include_str!("fixtures/enem_medicina.json").parse()?);
    plano.categorias_de_simulado = [
        (um, escondida),
        (CategoriaDeSimuladoId(7), simulados::com_areas("ENEM", &[5])),
    ]
    .into();
    plano.simulados = [
        (
            SimuladoId(1),
            Simulado {
                categoria: um,
                ..da_lista
            },
        ),
        (
            SimuladoId(9),
            Simulado {
                categoria: CategoriaDeSimuladoId(7),
                ..sem
            },
        ),
    ]
    .into();
    let json = serde_json::to_string(&plano)?;
    let lote = banco.importar(Autor::Pessoa, json.parse()?)?;
    assert_eq!(banco.recarregar()?, &plano);
    assert_eq!(banco.desfazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &antes);
    assert_eq!(banco.refazer()?, Some(lote));
    assert_eq!(banco.recarregar()?, &plano);
    banco.desfazer()?;

    banco.importar(
        Autor::Pessoa,
        include_str!("fixtures/enem_medicina.json").parse()?,
    )?;
    let depois = banco.recarregar()?;
    assert!(depois.categorias_de_simulado.is_empty() && depois.simulados.is_empty());
    banco.desfazer()?;
    assert_eq!(banco.recarregar()?, &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
