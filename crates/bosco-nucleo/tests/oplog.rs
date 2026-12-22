//! Spike 2: operações com inversa, lote como um passo, histórico que sobrevive a fechar o app.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::modelo::{
    Agendada, Aniversario, Assunto, AssuntoId, Celula, Conteudo, Estado, Fase, Materia, MateriaId,
    Perfil, Tarefa, TipoAssunto, TipoFase,
};
use bosco_nucleo::modelos;
use bosco_nucleo::motor::encaixar;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use jiff::civil::{Weekday, date as d};
use proptest::prelude::*;

type R = Result<(), Box<dyn Error>>;

/// Pasta própria por teste (e por caso do proptest), apagada no `Drop`.
struct Pasta(PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let caminho =
            std::env::temp_dir().join(format!("bosco-oplog-{}-{nome}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&caminho);
        Pasta(caminho)
    }

    fn banco(&self) -> PathBuf {
        self.0.join("bosco.db")
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn abrir(caminho: &Path) -> Result<Banco, Box<dyn Error>> {
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai)?;
    }
    Ok(Banco::abrir(caminho)?)
}

fn assunto(id: u32, materia: u32) -> Assunto {
    Assunto {
        id: AssuntoId(id),
        materia: MateriaId(materia),
        nome: format!("assunto {id}"),
        blocos: 1,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    }
}

fn tarefa(assunto: u32) -> Tarefa {
    Tarefa {
        dia: d(2027, 2, 1),
        bloco: 0,
        assunto: AssuntoId(assunto),
        parte: 1,
    }
}

fn materia(id: u32, nome: &str) -> Operacao {
    Operacao::CriarMateria(
        MateriaId(id),
        Materia {
            nome: nome.into(),
            ..Materia::default()
        },
    )
}

fn lote(operacoes: Vec<Operacao>) -> Lote {
    Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes,
    }
}

#[test]
fn desfazer_lote_de_importacao() -> R {
    let pasta = Pasta::nova("importacao");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![Operacao::CriarAssunto(assunto(100, 9))]))?;
    let antes: Estado = banco.estado().clone();

    let importacao = (1..=44)
        .map(|id| Operacao::CriarAssunto(assunto(id, 1 + id % 3)))
        .collect();
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::IaMcp,
        operacoes: importacao,
    })?;
    assert_eq!(banco.estado().filas.values().flatten().count(), 45);
    drop(banco);

    let mut banco = Banco::abrir(&pasta.banco())?;
    assert_eq!(banco.estado().filas.values().flatten().count(), 45);
    assert!(banco.desfazer()?.is_some());
    assert_eq!(banco.estado(), &antes);
    Ok(())
}

#[test]
fn mil_operacoes() -> R {
    let pasta = Pasta::nova("mil");
    let mut banco = abrir(&pasta.banco())?;
    let vazio = banco.estado().clone();
    for id in 1..=1000 {
        banco.aplicar(lote(vec![Operacao::CriarAssunto(assunto(id, id % 7))]))?;
    }
    let mut desfeitos = 0;
    while banco.desfazer()?.is_some() {
        desfeitos += 1;
    }
    assert_eq!(desfeitos, 1000);
    assert_eq!(banco.estado(), &vazio);
    assert_eq!(banco.estado(), &Estado::default());
    Ok(())
}

#[test]
fn recalculo_nao_e_passo() -> R {
    let pasta = Pasta::nova("recalculo");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![Operacao::MarcarFeita(tarefa(1))]))?;
    // o recálculo do motor lê o estado e não grava nada
    let _ = encaixar(banco.estado(), d(2027, 2, 2));
    assert_eq!(banco.historico()?.len(), 1);
    Ok(())
}

#[test]
fn caminho_com_acento() -> R {
    let pasta = Pasta::nova("acento");
    let caminho = pasta.0.join("Conceição").join("bosco.db");
    let mut banco = abrir(&caminho)?;
    banco.aplicar(lote(vec![Operacao::CriarAssunto(assunto(1, 1))]))?;
    drop(banco);
    let banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado().filas.values().flatten().count(), 1);
    Ok(())
}

#[test]
fn duas_conexoes_nao_perdem_escrita() -> R {
    let pasta = Pasta::nova("duas");
    let mut a = abrir(&pasta.banco())?;
    let mut b = Banco::abrir(&pasta.banco())?;
    a.aplicar(lote(vec![Operacao::CriarAssunto(assunto(1, 1))]))?;
    b.aplicar(lote(vec![Operacao::CriarAssunto(assunto(2, 1))]))?;
    let ids = |banco: &Banco| -> Vec<AssuntoId> {
        banco
            .estado()
            .filas
            .values()
            .flatten()
            .map(|x| x.id)
            .collect()
    };
    assert_eq!(
        ids(&Banco::abrir(&pasta.banco())?),
        [AssuntoId(1), AssuntoId(2)]
    );

    assert_eq!(b.desfazer()?, Some(2));
    assert_eq!(ids(&b), [AssuntoId(1)]);
    assert_eq!(ids(&Banco::abrir(&pasta.banco())?), [AssuntoId(1)]);
    Ok(())
}

#[test]
fn criar_e_remover_materia_desfaz_igual() -> R {
    let pasta = Pasta::nova("materia");
    let mut banco = abrir(&pasta.banco())?;
    let vazio = banco.estado().clone();
    banco.aplicar(lote(vec![materia(1, "Física")]))?;
    let com_fisica = banco.estado().clone();
    assert_eq!(
        com_fisica.materias.get(&MateriaId(1)),
        Some(&Materia {
            nome: "Física".into(),
            ..Materia::default()
        })
    );
    banco.aplicar(lote(vec![Operacao::RemoverMateria(MateriaId(1))]))?;
    assert!(banco.estado().materias.is_empty());
    assert!(banco.desfazer()?.is_some());
    assert_eq!(banco.estado(), &com_fisica);
    assert!(banco.desfazer()?.is_some());
    assert_eq!(banco.estado(), &vazio);
    Ok(())
}

#[test]
fn materia_com_nome_repetido_ou_invalido_da_erro() -> R {
    let pasta = Pasta::nova("nome-materia");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![materia(1, "Física")]))?;
    let antes = banco.estado().clone();
    assert!(matches!(
        banco.aplicar(lote(vec![materia(2, "Física")])),
        Err(Erro::NomeDeMateriaRepetido(_))
    ));
    assert!(matches!(
        banco.aplicar(lote(vec![materia(1, "Química")])),
        Err(Erro::MateriaJaExiste(MateriaId(1)))
    ));
    for nome in [String::new(), "   ".into(), "ç".repeat(25)] {
        assert!(matches!(
            banco.aplicar(lote(vec![materia(3, &nome)])),
            Err(Erro::NomeDeMateriaInvalido(_))
        ));
    }
    assert!(matches!(
        banco.aplicar(lote(vec![Operacao::RemoverMateria(MateriaId(9))])),
        Err(Erro::MateriaInexistente(MateriaId(9)))
    ));
    assert_eq!(banco.estado(), &antes);
    // 24 letras com acento são 48 bytes, e cabem: o limite conta caracteres
    banco.aplicar(lote(vec![materia(3, &"ç".repeat(24))]))?;
    Ok(())
}

#[test]
fn criar_assuntos_pelo_nome_da_materia() -> R {
    let pasta = Pasta::nova("criar-assuntos");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![materia(1, "Física"), materia(2, "Química")]))?;
    banco.aplicar(lote(vec![Operacao::CriarAssunto(assunto(7, 2))]))?;

    let n = banco.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Cinemática".into(), "Dinâmica".into()],
        2,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    assert_eq!(n, 3);
    let fila: Vec<_> = banco.estado().filas[&MateriaId(1)]
        .iter()
        .map(|a| (a.id, a.nome.as_str(), a.blocos))
        .collect();
    // ids novos depois do maior que já existe, em qualquer matéria
    assert_eq!(
        fila,
        [
            (AssuntoId(8), "Cinemática", 2),
            (AssuntoId(9), "Dinâmica", 2)
        ]
    );
    let autores: Vec<String> = rusqlite::Connection::open(pasta.banco())?
        .prepare("SELECT DISTINCT autor FROM operacao WHERE lote = 3")?
        .query_map([], |l| l.get(0))?
        .collect::<Result<_, _>>()?;
    assert_eq!(autores, ["IaMcp"]);

    // nome que não bate exato: erro, e nada é gravado
    let antes = banco.estado().clone();
    assert!(matches!(
        banco.criar_assuntos(
            Autor::IaMcp,
            "física",
            vec!["Óptica".into()],
            1,
            jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0)
        ),
        Err(Erro::MateriaNaoEncontrada(_))
    ));
    assert_eq!(banco.estado(), &antes);
    assert_eq!(banco.historico()?.len(), 3);
    Ok(())
}

#[test]
fn id_de_assunto_apagado_nao_volta() -> R {
    let pasta = Pasta::nova("id-apagado");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![materia(1, "Física")]))?;
    banco.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Cinemática".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    banco.aplicar(lote(vec![Operacao::MarcarFeita(tarefa(1))]))?;
    // a feita fica na data em que foi feita (regra 2), mesmo com o assunto removido
    banco.aplicar(lote(vec![Operacao::RemoverAssunto(AssuntoId(1))]))?;
    banco.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Dinâmica".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    let novo = banco.estado().filas[&MateriaId(1)][0].id;
    assert_ne!(novo, AssuntoId(1), "herdaria a feita do assunto apagado");

    // e o motor encaixa o assunto novo
    let mut plano = banco.estado().clone();
    plano.inicio = d(2027, 2, 1);
    plano.limite = d(2027, 2, 28);
    plano.fases = vec![Fase {
        nome: String::new(),
        inicio: d(2027, 2, 1),
        fim: d(2027, 2, 28),
        tipo: TipoFase::Conteudo,
        grade: Some(vec![Celula {
            dia_semana: Weekday::Tuesday,
            bloco: 0,
            conteudo: Conteudo::Materia(MateriaId(1)),
        }]),
    }];
    let encaixe = encaixar(&plano, d(2027, 2, 2));
    assert!(
        encaixe
            .tarefas
            .iter()
            .any(|t| t.assunto == novo && !plano.feitas.contains(t))
    );
    Ok(())
}

#[test]
fn assunto_sem_nome_ou_sem_blocos_da_erro() -> R {
    let pasta = Pasta::nova("assunto-invalido");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![materia(1, "Física")]))?;
    let antes = banco.estado().clone();
    // o lote é tudo ou nada: o nome bom ao lado do vazio também não entra
    for nomes in [vec!["Cinemática".into(), String::new()], vec!["  ".into()]] {
        assert!(matches!(
            banco.criar_assuntos(
                Autor::IaMcp,
                "Física",
                nomes,
                1,
                jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0)
            ),
            Err(Erro::AssuntoSemNome)
        ));
    }
    assert!(matches!(
        banco.criar_assuntos(
            Autor::IaMcp,
            "Física",
            vec!["Cinemática".into()],
            0,
            jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0)
        ),
        Err(Erro::AssuntoSemBlocos(_))
    ));
    let mut zero = assunto(9, 1);
    zero.blocos = 0;
    assert!(matches!(
        banco.aplicar(lote(vec![Operacao::CriarAssunto(zero)])),
        Err(Erro::AssuntoSemBlocos(_))
    ));
    assert_eq!(banco.estado(), &antes);
    assert_eq!(banco.historico()?.len(), 1);
    Ok(())
}

/// Grava o estado direto no banco, sem passar pelas operações: dado de antes das regras.
fn gravar_antigo(caminho: &Path, estado: &Estado) -> R {
    drop(abrir(caminho)?);
    let mut conexao = rusqlite::Connection::open(caminho)?;
    let tx = conexao.transaction()?;
    bosco_nucleo::tabelas::gravar(&tx, estado)?;
    tx.commit()?;
    Ok(())
}

#[test]
fn desfazer_volta_assunto_antigo_de_0_blocos() -> R {
    let pasta = Pasta::nova("antigo-assunto");
    let mut antigo = Estado::default();
    let mut zero = assunto(1, 1);
    zero.blocos = 0;
    zero.nome = String::new();
    antigo.filas.insert(MateriaId(1), vec![zero]);
    gravar_antigo(&pasta.banco(), &antigo)?;

    let mut banco = Banco::abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![Operacao::RemoverAssunto(AssuntoId(1))]))?;
    let removido = banco.estado().clone();
    assert_eq!(banco.desfazer()?, Some(1));
    assert_eq!(banco.estado(), &antigo);
    assert_eq!(banco.refazer()?, Some(1));
    assert_eq!(banco.estado(), &removido);
    Ok(())
}

#[test]
fn desfazer_volta_materia_antiga_de_nome_invalido() -> R {
    let pasta = Pasta::nova("antigo-materia");
    let mut antigo = Estado::default();
    for (id, nome) in [
        (1, "ç".repeat(25)),
        (2, "Física".into()),
        (3, "Física".into()),
    ] {
        antigo.materias.insert(
            MateriaId(id),
            Materia {
                nome,
                ..Materia::default()
            },
        );
    }
    gravar_antigo(&pasta.banco(), &antigo)?;

    let mut banco = Banco::abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![
        Operacao::RemoverMateria(MateriaId(1)),
        Operacao::RemoverMateria(MateriaId(3)),
    ]))?;
    let removido = banco.estado().clone();
    assert_eq!(banco.desfazer()?, Some(1));
    assert_eq!(banco.estado(), &antigo);
    assert_eq!(banco.refazer()?, Some(1));
    assert_eq!(banco.estado(), &removido);
    Ok(())
}

/// O esquema 1 como foi entregue: a tabela `operacao` do brief e o estado em JSON.
const ESQUEMA_1: &str = "
    CREATE TABLE estado (id INTEGER PRIMARY KEY CHECK (id = 1), dados TEXT NOT NULL);
    CREATE TABLE operacao (
        id INTEGER PRIMARY KEY,
        lote INTEGER NOT NULL,
        autor TEXT NOT NULL,
        quando TEXT NOT NULL,
        dados TEXT NOT NULL,
        inversa TEXT NOT NULL
    );
    PRAGMA user_version = 1;
";

#[test]
fn migracao_v1_para_v2() -> R {
    let pasta = Pasta::nova("migracao");
    std::fs::create_dir_all(&pasta.0)?;
    let mut estado = Estado::default();
    estado.filas.insert(MateriaId(1), vec![assunto(7, 1)]);
    {
        let v1 = rusqlite::Connection::open(pasta.banco())?;
        v1.execute_batch(ESQUEMA_1)?;
        v1.execute(
            "INSERT INTO estado (id, dados) VALUES (1, ?1)",
            [serde_json::to_string(&estado)?],
        )?;
        v1.execute(
            "INSERT INTO operacao (lote, autor, quando, dados, inversa) VALUES (1, 'Pessoa', '2026-12-15T00:00:00Z', ?1, ?2)",
            [
                serde_json::to_string(&Operacao::CriarAssunto(assunto(7, 1)))?,
                serde_json::to_string(&Operacao::RemoverAssunto(AssuntoId(7)))?,
            ],
        )?;
    }

    let mut banco = Banco::abrir(&pasta.banco())?;
    assert_eq!(banco.estado(), &estado);
    assert_eq!(banco.historico()?, vec![1]);
    assert_eq!(banco.desfazer()?, Some(1));
    assert_eq!(banco.estado(), &Estado::default());
    drop(banco);

    let v2 = rusqlite::Connection::open(pasta.banco())?;
    let versao: i64 = v2.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 4);
    Ok(())
}

/// Um estado com plano, para as operações novas terem onde cair.
fn banco_com_plano(pasta: &Pasta) -> Result<Banco, Box<dyn Error>> {
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(bosco_nucleo::exemplo::operacoes()))?;
    Ok(banco)
}

#[test]
fn inversas_novas() -> R {
    let pasta = Pasta::nova("inversas-novas");
    let mut banco = banco_com_plano(&pasta)?;
    let agendada = Agendada {
        assunto: AssuntoId(1),
        parte: 1,
        dia: d(2026, 12, 15),
        bloco: 1,
        minutos: 70,
    };
    let dia = d(2026, 12, 14);
    // cada operação: aplicada, muda o estado; desfeita, volta idêntico; refeita, reaplica
    let preparo = [
        Operacao::Agendar(agendada),
        Operacao::MarcarDiaCompleto(dia),
    ];
    let novas = [
        Operacao::Agendar(agendada),
        Operacao::MarcarDiaCompleto(dia),
        Operacao::DefinirDiaResolvido(Some(dia)),
    ];
    for op in novas {
        let antes = banco.estado().clone();
        banco.aplicar(lote(vec![op]))?;
        let depois = banco.estado().clone();
        assert_ne!(depois, antes);
        banco.desfazer()?;
        assert_eq!(banco.estado(), &antes);
        banco.refazer()?;
        assert_eq!(banco.estado(), &depois);
        // relido do disco, igual (os minutos da agendada inclusive)
        assert_eq!(abrir(&pasta.banco())?.estado(), &depois);
        banco.desfazer()?;
    }
    // as inversas das inversas: com o estado já preparado
    banco.aplicar(lote(preparo.to_vec()))?;
    for op in [
        Operacao::Desagendar(agendada),
        Operacao::DesmarcarDiaCompleto(dia),
        Operacao::DefinirDiaResolvido(None),
    ] {
        banco.aplicar(lote(vec![Operacao::DefinirDiaResolvido(Some(dia))]))?;
        let antes = banco.estado().clone();
        banco.aplicar(lote(vec![op]))?;
        assert_ne!(banco.estado(), &antes);
        banco.desfazer()?;
        assert_eq!(banco.estado(), &antes);
        banco.desfazer()?;
    }
    // recusa: agendar duas vezes a mesma parte, desagendar o que não está
    assert!(
        banco
            .aplicar(lote(vec![Operacao::Agendar(agendada)]))
            .is_err()
    );
    assert!(
        banco
            .aplicar(lote(vec![Operacao::DesmarcarDiaCompleto(d(2026, 12, 20))]))
            .is_err()
    );
    Ok(())
}

#[test]
fn id_de_assunto_com_agendada_nao_volta() -> R {
    let pasta = Pasta::nova("id-agendada");
    let mut banco = banco_com_plano(&pasta)?;
    let maior = AssuntoId(5); // o de maior id do exemplo
    banco.aplicar(lote(vec![Operacao::Agendar(Agendada {
        assunto: maior,
        parte: 1,
        dia: d(2026, 12, 15),
        bloco: 0,
        minutos: 0,
    })]))?;
    banco.aplicar(lote(vec![Operacao::RemoverAssunto(maior)]))?;
    assert!(bosco_nucleo::operacoes::proximo_assunto(banco.estado()) > maior);
    Ok(())
}

fn operacao() -> impl Strategy<Value = Operacao> {
    // ids pequenos para gerar repetidos e remoções de assuntos que existem (ou não)
    prop_oneof![
        3 => (1..6u32, 1..3u32).prop_map(|(id, m)| Operacao::CriarAssunto(assunto(id, m))),
        2 => (1..6u32).prop_map(|id| Operacao::RemoverAssunto(AssuntoId(id))),
        1 => (1..4u32).prop_map(|id| Operacao::MarcarFeita(tarefa(id))),
        1 => (1..4u32).prop_map(|id| Operacao::DesmarcarFeita(tarefa(id))),
        1 => (1..4u32, prop::bool::ANY)
            .prop_map(|(id, fisica)| materia(id, if fisica { "Física" } else { "Química" })),
        1 => (1..4u32).prop_map(|id| Operacao::RemoverMateria(MateriaId(id))),
        // início em 3 de janeiro passa do limite e é recusado: o lote inteiro sai
        1 => (0..3i8, 0..3u16, 0..3usize, 1..7usize).prop_map(|(dia, livre, blocos, dias)| {
            Operacao::DefinirPlano {
                nome: format!("plano {livre}"),
                inicio: d(2027, 1, 1 + dia),
                limite: d(2027, 1, 2),
                fases: Vec::new(),
                blocos: modelos::blocos_padrao()[..=blocos].to_vec(),
                dias_ativos: modelos::dias_padrao()[..dias].to_vec(),
                tempo_livre_minutos_semana: livre * 60,
            }
        }),
        // só passam quando um plano com blocos cobre 1º e 2 de janeiro; senão o lote sai
        1 => (1..6u32, 1..3i8, 1..3u8).prop_map(|(id, dia, parte)| Operacao::Agendar(Agendada {
            assunto: AssuntoId(id),
            parte,
            dia: d(2027, 1, dia),
            bloco: 0,
            minutos: 0,
        })),
        1 => (1..6u32, 1..3i8).prop_map(|(id, dia)| Operacao::Desagendar(Agendada {
            assunto: AssuntoId(id),
            parte: 1,
            dia: d(2027, 1, dia),
            bloco: 0,
            minutos: 0,
        })),
        1 => (1..3i8).prop_map(|dia| Operacao::MarcarDiaCompleto(d(2027, 1, dia))),
        1 => (1..3i8).prop_map(|dia| Operacao::DesmarcarDiaCompleto(d(2027, 1, dia))),
        1 => prop::option::of(1..3i8).prop_map(|dia| Operacao::DefinirDiaResolvido(dia.map(|n| d(2027, 1, n)))),
        // com e sem aniversário; o nome de 42 caracteres é recusado e o lote inteiro sai
        1 => (0..3usize, prop::option::of((1..29i8, 1..13i8))).prop_map(|(n, aniversario)| {
            Operacao::DefinirPerfil(Perfil {
                nome: "a".repeat(n * 21),
                aniversario: aniversario.map(|(dia, mes)| Aniversario { dia, mes }),
            })
        }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn aplicar_e_desfazer_volta_igual(
        lotes in prop::collection::vec(prop::collection::vec(operacao(), 1..3), 0..16)
    ) {
        let pasta = Pasta::nova("prop");
        std::fs::create_dir_all(&pasta.0)?;
        let mut banco = Banco::abrir(&pasta.banco())?;
        // o estado depois de cada lote aceito; desfazer volta um a um, refazer avança um a um
        let mut estados = vec![banco.estado().clone()];
        for operacoes in lotes {
            if banco.aplicar(lote(operacoes)).is_ok() {
                estados.push(banco.estado().clone());
            } else {
                // lote inválido é recusado inteiro, sem mudar o estado
                prop_assert_eq!(Some(banco.estado()), estados.last());
            }
        }
        for antes in estados.iter().rev().skip(1) {
            prop_assert!(banco.desfazer()?.is_some());
            prop_assert_eq!(banco.estado(), antes);
        }
        prop_assert_eq!(banco.desfazer()?, None);
        for depois in estados.iter().skip(1) {
            prop_assert!(banco.refazer()?.is_some());
            prop_assert_eq!(banco.estado(), depois);
        }
        prop_assert_eq!(banco.refazer()?, None);
    }
}
