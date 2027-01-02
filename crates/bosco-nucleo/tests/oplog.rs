//! Spike 2: operações com inversa, lote como um passo, histórico que sobrevive a fechar o app.

#[path = "comum/aula.rs"]
mod aula;
#[allow(dead_code)] // cada suíte usa uma parte
#[path = "comum/simulados.rs"]
mod simulados;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use aula::com_aula;
use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::modelo::{
    Acerto, Agendada, Aniversario, Area, Assunto, AssuntoId, Ate, AtividadeFeita, Bloco,
    BlocoDaRotina, Categoria, CategoriaDeSimulado, CategoriaDeSimuladoId, CategoriaId, Celula,
    Conteudo, Estado, Fase, Feita, Formato, Lembrete, LembreteFeito, LembreteId, Linha, Materia,
    MateriaId, MudancaNaGrade, Perfil, Plano, Repeticao, RespostaDaRevisao, RevisaoRespondida,
    RotinaDoPlano, Simulado, SimuladoId, Tarefa, TipoAssunto, TipoDeLembrete, TipoDia, TipoFase,
};
use bosco_nucleo::modelos;
use bosco_nucleo::motor::{self, encaixar};
use bosco_nucleo::operacoes::{self, Autor, Lote, Operacao};
use jiff::civil::{Weekday, date as d, time};
use proptest::prelude::*;
use simulados::{area, com_areas, inteira, simulado};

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
    banco.aplicar(lote(vec![Operacao::MarcarFeita(tarefa(1).into())]))?;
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

/// D7 do plano 6: sem espaços nas pontas e sem repetir entre as ativas, sem olhar maiúsculas.
#[test]
fn nome_repetido() -> R {
    let pasta = Pasta::nova("nome-repetido");
    let mut banco = abrir(&pasta.banco())?;
    banco.aplicar(lote(vec![materia(1, "Física"), materia(2, "Química")]))?;
    let definir = |id: u32, nome: &str, apagada| {
        Operacao::DefinirMateria(
            MateriaId(id),
            Materia {
                nome: nome.into(),
                apagada,
                ..Materia::default()
            },
        )
    };
    let nome = |banco: &Banco, id| banco.estado().materias[&MateriaId(id)].nome.clone();
    let antes = banco.estado().clone();
    for op in [materia(3, "  física "), definir(2, " FÍSICA", None)] {
        assert!(matches!(
            banco.aplicar(lote(vec![op])),
            Err(Erro::NomeDeMateriaRepetido(_))
        ));
    }
    for invalido in ["  ".to_owned(), "ç".repeat(25)] {
        assert!(matches!(
            banco.aplicar(lote(vec![definir(1, &invalido, None)])),
            Err(Erro::NomeDeMateriaInvalido(_))
        ));
    }
    assert!(matches!(
        banco.aplicar(lote(vec![definir(9, "Latim", None)])),
        Err(Erro::MateriaInexistente(MateriaId(9)))
    ));
    assert_eq!(banco.estado(), &antes);

    // a própria matéria não conta, e o limite de 24 é sem os espaços das pontas
    banco.aplicar(lote(vec![definir(1, "FÍSICA", None)]))?;
    assert_eq!(nome(&banco, 1), "FÍSICA");
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    banco.aplicar(lote(vec![definir(
        1,
        &format!(" {} ", "ç".repeat(24)),
        None,
    )]))?;
    assert_eq!(nome(&banco, 1), "ç".repeat(24));
    banco.desfazer()?;

    // apagada, o nome fica livre; e ela não volta enquanto ele é de outra
    banco.aplicar(lote(vec![definir(1, "Física", Some(d(2027, 2, 1)))]))?;
    banco.aplicar(lote(vec![materia(3, "  física ")]))?;
    assert_eq!(nome(&banco, 3), "física");
    assert!(matches!(
        banco.aplicar(lote(vec![definir(1, "Física", None)])),
        Err(Erro::NomeDeMateriaRepetido(_))
    ));
    assert_eq!(Banco::abrir(&pasta.banco())?.estado(), banco.estado());
    banco.desfazer()?;
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    Ok(())
}

/// Um plano antigo pode ter dois nomes que só diferem em maiúsculas: editar o resto da matéria não
/// esbarra neles.
#[test]
fn nome_que_nao_mudou_nao_e_conferido() {
    let com_nome = |nome: &str, apagada| Materia {
        nome: nome.into(),
        apagada,
        ..Materia::default()
    };
    let mut p = Estado::default();
    for (id, nome) in [(1, "Física"), (2, "física"), (3, "Química")] {
        p.materias.insert(MateriaId(id), com_nome(nome, None));
    }
    p.materias
        .insert(MateriaId(4), com_nome("Química", Some(d(2027, 1, 4))));
    let confere = |id, m| Operacao::DefinirMateria(MateriaId(id), m).validar(&p);
    let cor = Materia {
        cor: "materia/bio".into(),
        ..com_nome("física", None)
    };
    assert!(confere(2, cor).is_ok());
    assert!(confere(2, com_nome(" FÍSICA ", None)).is_ok());
    for (id, nome) in [(3, "FÍSICA"), (4, "Química")] {
        assert!(matches!(
            confere(id, com_nome(nome, None)),
            Err(Erro::NomeDeMateriaRepetido(_))
        ));
    }
}

#[test]
fn atividade_feita_vai_e_volta() -> R {
    let pasta = Pasta::nova("atividade");
    let mut banco = banco_com_plano(&pasta)?;
    let treino = AtividadeFeita {
        dia: d(2026, 12, 14),
        bloco: 2,
        nome: "Treino".into(),
        minutos: 120,
    };
    let marcar = |a: &AtividadeFeita| lote(vec![Operacao::MarcarAtividade(a.clone())]);
    let desmarcar = |a: &AtividadeFeita| lote(vec![Operacao::DesmarcarAtividade(a.clone())]);
    let antes = banco.estado().clone();
    assert!(matches!(
        banco.aplicar(desmarcar(&treino)),
        Err(Erro::AtividadeNaoFeita)
    ));
    banco.aplicar(marcar(&treino))?;
    let marcada = banco.estado().clone();
    assert_eq!(marcada.atividades_feitas, [treino.clone()].into());
    drop(banco);
    let mut banco = Banco::abrir(&pasta.banco())?;
    assert_eq!(banco.estado(), &marcada);
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    banco.refazer()?;
    assert_eq!(banco.estado(), &marcada);

    // um bloco de um dia só se marca uma vez, mesmo com outro nome; desmarcar pede a mesma
    let outra = AtividadeFeita {
        nome: "Inglês".into(),
        ..treino.clone()
    };
    for a in [&treino, &outra] {
        assert!(matches!(
            banco.aplicar(marcar(a)),
            Err(Erro::AtividadeJaFeita)
        ));
    }
    assert!(matches!(
        banco.aplicar(desmarcar(&outra)),
        Err(Erro::AtividadeNaoFeita)
    ));
    assert_eq!(banco.estado(), &marcada);
    banco.aplicar(desmarcar(&treino))?;
    assert_eq!(banco.estado(), &antes);
    banco.desfazer()?;
    assert_eq!(banco.estado(), &marcada);

    // trocar o plano leva e traz as marcadas, como as feitas
    let mut importado = antes;
    importado.atividades_feitas = [outra].into();
    banco.importar(Autor::Pessoa, importado.clone())?;
    assert_eq!(banco.estado(), &com_aula(importado));
    banco.desfazer()?;
    assert_eq!(banco.estado(), &marcada);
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
    banco.aplicar(lote(vec![Operacao::MarcarFeita(tarefa(1).into())]))?;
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
            .any(|t| t.assunto == novo && !plano.esta_feita(t))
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
    assert_eq!(banco.estado(), &com_aula(estado));
    assert_eq!(banco.historico()?, vec![1]);
    assert_eq!(banco.desfazer()?, Some(1));
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    drop(banco);

    let v2 = rusqlite::Connection::open(pasta.banco())?;
    let versao: i64 = v2.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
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
    inversas_da_grade(&pasta, &mut banco)?;
    // recusa: tirar a mudança que não está
    assert!(matches!(
        banco.aplicar(lote(vec![Operacao::DesfazerMudancaNaGrade(celula_mudada(
            0,
            Conteudo::Revisao
        ))])),
        Err(Erro::MudancaInexistente)
    ));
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

fn categoria(nome: &str) -> Categoria {
    Categoria {
        nome: nome.into(),
        icone: "star".into(),
    }
}

/// Uma questão de Matemática.
fn questao(texto: &str) -> Lembrete {
    Lembrete {
        texto: texto.into(),
        referencia: "PDF, página 4".into(),
        materia: Some(MateriaId(1)),
        criado: d(2027, 1, 6),
        tipo: TipoDeLembrete::Questao,
        apagado: None,
    }
}

/// Um lembrete da categoria 1, com o prazo em 8 de janeiro.
fn lembrete(repete: Repeticao, ate: Option<jiff::civil::Date>) -> Lembrete {
    Lembrete {
        materia: None,
        tipo: TipoDeLembrete::Tarefa {
            categoria: CategoriaId(1),
            desde: d(2027, 1, 8),
            repete,
            ate,
        },
        ..questao("Isolada de humanas")
    }
}

fn feito(id: u32, vez: i8, dia: i8, errou: bool) -> LembreteFeito {
    LembreteFeito {
        lembrete: LembreteId(id),
        vez: d(2027, 1, vez),
        dia: d(2027, 1, dia),
        errou,
    }
}

fn resposta(assunto: u32, dia: i8, resposta: RespostaDaRevisao) -> RevisaoRespondida {
    RevisaoRespondida {
        assunto: AssuntoId(assunto),
        dia: d(2027, 1, dia),
        resposta,
    }
}

const ENEM: CategoriaDeSimuladoId = CategoriaDeSimuladoId(1);

/// Cada operação de lembrete, categoria, revisão e simulado, aplicada e desfeita, devolve o plano idêntico,
/// também com o banco reaberto no meio.
#[test]
fn inversa() -> R {
    let pasta = Pasta::nova("inversa-lembretes");
    let mut banco = banco_com_plano(&pasta)?;
    let mut apagado = questao("Questão 12");
    apagado.apagado = Some(d(2027, 1, 9));
    let (cat, id) = (CategoriaId(1), LembreteId(1));
    let mut escondida = com_areas("ENEM", &[2, 1]);
    escondida.apagada = Some(d(2027, 1, 9));
    let mut feito_e_apagado = simulado("ENEM 2011", &[(1, 30, 45)]);
    feito_e_apagado.apagado = Some(d(2027, 1, 9));
    for op in [
        Operacao::CriarCategoria(cat, categoria("Anki")),
        Operacao::DefinirCategoria(cat, categoria("Cartões")),
        Operacao::CriarLembrete(id, questao("Questão 12")),
        Operacao::CriarLembrete(LembreteId(2), lembrete(Repeticao::TodaSemana, None)),
        Operacao::DefinirLembrete(id, questao("Questão 13")),
        Operacao::MarcarLembrete(feito(1, 8, 8, true)),
        Operacao::MarcarLembrete(feito(1, 15, 15, false)),
        Operacao::DesmarcarLembrete(feito(1, 8, 8, true)),
        Operacao::DesmarcarLembrete(feito(1, 15, 15, false)),
        Operacao::DefinirLembrete(id, apagado),
        Operacao::RemoverLembrete(id),
        Operacao::RemoverLembrete(LembreteId(2)),
        Operacao::RemoverCategoria(cat),
        Operacao::MarcarRevisao(resposta(1, 11, RespostaDaRevisao::Revisou)),
        Operacao::MarcarRevisao(resposta(1, 12, RespostaDaRevisao::VaiRever)),
        Operacao::MarcarRevisao(resposta(2, 11, RespostaDaRevisao::Dispensou)),
        Operacao::DesmarcarRevisao(resposta(1, 11, RespostaDaRevisao::Revisou)),
        Operacao::DefinirIntervalos(Some(vec![])),
        Operacao::DefinirIntervalos(Some(vec![1, 7])),
        Operacao::DefinirIntervalos(None),
        Operacao::CriarCategoriaDeSimulado(ENEM, com_areas("ENEM", &[1])),
        Operacao::DefinirCategoriaDeSimulado(ENEM, com_areas("ENEM", &[2, 1])),
        Operacao::CriarSimulado(SimuladoId(1), simulado("ENEM 2011", &[])),
        Operacao::DefinirSimulado(SimuladoId(1), feito_e_apagado),
        Operacao::DefinirCategoriaDeSimulado(ENEM, escondida),
        Operacao::RemoverSimulado(SimuladoId(1)),
        Operacao::RemoverCategoriaDeSimulado(ENEM),
    ] {
        let antes = banco.estado().clone();
        banco.aplicar(lote(vec![op.clone()]))?;
        let depois = banco.estado().clone();
        assert_ne!(depois, antes, "{op:?}");
        banco.desfazer()?;
        assert_eq!(banco.estado(), &antes, "{op:?}");
        banco.refazer()?;
        assert_eq!(banco.estado(), &depois, "{op:?}");
        drop(banco);
        banco = Banco::abrir(&pasta.banco())?;
        assert_eq!(banco.estado(), &depois, "{op:?}");
        banco.desfazer()?;
        assert_eq!(Banco::abrir(&pasta.banco())?.estado(), &antes, "{op:?}");
        banco.refazer()?;
    }
    Ok(())
}

/// A mesma revisão respondida de novo, a que não foi respondida, e a de um assunto que não existe.
#[test]
fn revisao_que_mudou_e_recusada() -> R {
    let pasta = Pasta::nova("revisao-mudou");
    let mut banco = banco_com_plano(&pasta)?;
    let [revisou, vai_rever] = [RespostaDaRevisao::Revisou, RespostaDaRevisao::VaiRever];
    banco.aplicar(lote(vec![Operacao::MarcarRevisao(resposta(
        1, 11, revisou,
    ))]))?;
    for op in [
        Operacao::MarcarRevisao(resposta(1, 11, revisou)),
        Operacao::MarcarRevisao(resposta(1, 11, vai_rever)),
        Operacao::DesmarcarRevisao(resposta(1, 12, revisou)),
        Operacao::DesmarcarRevisao(resposta(1, 11, vai_rever)),
        Operacao::DesmarcarRevisao(resposta(2, 11, revisou)),
        Operacao::MarcarRevisao(resposta(99, 11, revisou)),
    ] {
        assert_eq!(recusa(&mut banco, &op)?, "revisao_mudou", "{op:?}");
    }
    // noutro dia e noutro assunto, entra
    banco.aplicar(lote(vec![
        Operacao::MarcarRevisao(resposta(1, 12, revisou)),
        Operacao::MarcarRevisao(resposta(2, 11, vai_rever)),
    ]))?;
    assert_eq!(banco.estado().revisoes.len(), 3);
    Ok(())
}

#[test]
fn intervalos_das_revisoes() -> R {
    let pasta = Pasta::nova("intervalos");
    let mut banco = banco_com_plano(&pasta)?;
    for invalidos in [
        vec![0],
        vec![366],
        vec![7, 7],
        vec![30, 7],
        vec![1, 2, 3, 4, 5, 6, 7],
    ] {
        let op = Operacao::DefinirIntervalos(Some(invalidos));
        assert_eq!(recusa(&mut banco, &op)?, "intervalos_invalidos", "{op:?}");
    }
    for validos in [
        Some(vec![1]),
        Some(vec![365]),
        Some(vec![1, 7, 15, 30, 60, 90]),
        Some(vec![]),
        None,
    ] {
        banco.aplicar(lote(vec![Operacao::DefinirIntervalos(validos.clone())]))?;
        assert_eq!(banco.estado().intervalos, validos);
    }
    Ok(())
}

/// O número do assunto apagado com resposta não vai para outro, que nasceria revisto; e desfazer a
/// exclusão, pelo Ctrl+Z ou pela linha, o traz com ela (D4 do plano 13).
#[test]
fn numero_de_assunto_com_resposta_nao_volta() -> R {
    let pasta = Pasta::nova("id-revisao");
    let mut banco = banco_com_plano(&pasta)?;
    let agora = d(2027, 1, 11).at(7, 0, 0, 0);
    let maior = operacoes::proximo_assunto(banco.estado()).0 - 1;
    let dele = resposta(maior, 11, RespostaDaRevisao::Revisou);
    let feita = Feita::from(tarefa(maior));
    banco.aplicar(lote(vec![Operacao::MarcarFeita(feita)]))?;
    banco.aplicar(lote(vec![Operacao::MarcarRevisao(dele)]))?;
    banco.aplicar(lote(vec![Operacao::DesmarcarFeita(feita)]))?;
    let antes = banco.estado().clone();
    let apagou = banco.aplicar(lote(vec![Operacao::RemoverAssunto(AssuntoId(maior))]))?;
    assert_eq!(banco.estado().revisoes, [dele].into());
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    banco.refazer()?;

    banco.criar_assuntos(Autor::Pessoa, "Física", vec!["Novo".into()], 1, agora)?;
    let numeros = |b: &Banco| -> Vec<u32> {
        let filas = b.estado().filas.values().flatten();
        filas.map(|a| a.id.0).collect()
    };
    assert!(!numeros(&banco).contains(&maior));
    assert!(numeros(&banco).contains(&(maior + 1)));
    banco.desfazer_lote(apagou, agora)?;
    assert!(numeros(&banco).contains(&maior));
    assert_eq!(banco.estado().revisoes, [dele].into());
    Ok(())
}

/// O nome, o texto e a referência são gravados numa linha só e sem os espaços das pontas.
#[test]
fn lembrete_e_gravado_numa_linha() -> R {
    let pasta = Pasta::nova("lembrete-arrumado");
    let mut banco = banco_com_plano(&pasta)?;
    // o "\r\n" do Windows é uma quebra só
    let mut colado = questao(" Questão 12,\r\nrazão ");
    colado.referencia = "PDF\npágina 4\r\n".into();
    banco.aplicar(lote(vec![
        Operacao::CriarCategoria(CategoriaId(1), categoria(" Lista\r\nde Anki\n")),
        Operacao::CriarLembrete(LembreteId(1), colado),
    ]))?;
    let p = banco.estado();
    assert_eq!(p.categorias[&CategoriaId(1)].nome, "Lista de Anki");
    let gravado = &p.lembretes[&LembreteId(1)];
    assert_eq!(gravado.texto, "Questão 12, razão");
    assert_eq!(gravado.referencia, "PDF página 4");
    Ok(())
}

/// Um plano com as categorias 1 e 2 e a questão 1, com a vez do dia 15 marcada.
fn banco_com_lembrete(pasta: &Pasta) -> Result<Banco, Box<dyn Error>> {
    let mut banco = banco_com_plano(pasta)?;
    banco.aplicar(lote(vec![
        Operacao::CriarCategoria(CategoriaId(1), categoria("Aula")),
        Operacao::CriarCategoria(CategoriaId(2), categoria("Anki")),
        Operacao::CriarLembrete(LembreteId(1), questao("Questão 12")),
        Operacao::MarcarLembrete(feito(1, 15, 15, false)),
    ]))?;
    Ok(banco)
}

/// O tipo do erro com que o banco recusa a operação, sem mudar nada.
fn recusa(banco: &mut Banco, op: &Operacao) -> Result<&'static str, Box<dyn Error>> {
    let antes = banco.estado().clone();
    let erro = banco.aplicar(lote(vec![op.clone()])).err();
    assert_eq!(banco.estado(), &antes);
    Ok(erro.ok_or_else(|| format!("aceitou {op:?}"))?.tipo())
}

/// A mesma vez marcada de novo, e o que não existe ou já existe.
#[test]
fn lembrete_que_mudou_e_recusado() -> R {
    let pasta = Pasta::nova("lembrete-mudou");
    let mut banco = banco_com_lembrete(&pasta)?;
    let novo = LembreteId(2);
    for (op, esperado) in [
        // também noutro dia ou com outro resultado
        (
            Operacao::MarcarLembrete(feito(1, 15, 15, false)),
            "lembrete_mudou",
        ),
        (
            Operacao::MarcarLembrete(feito(1, 15, 16, false)),
            "lembrete_mudou",
        ),
        (
            Operacao::MarcarLembrete(feito(1, 15, 15, true)),
            "lembrete_mudou",
        ),
        // não foi marcada, ou não assim
        (
            Operacao::DesmarcarLembrete(feito(1, 22, 22, false)),
            "lembrete_mudou",
        ),
        (
            Operacao::DesmarcarLembrete(feito(1, 15, 16, false)),
            "lembrete_mudou",
        ),
        (
            Operacao::MarcarLembrete(feito(2, 15, 15, false)),
            "lembrete_mudou",
        ),
        (
            Operacao::DefinirLembrete(novo, questao("Questão 12")),
            "lembrete_mudou",
        ),
        (Operacao::RemoverLembrete(novo), "lembrete_mudou"),
        // com vez feita, ficaria a marca: o próximo com o número dele nasceria feito
        (Operacao::RemoverLembrete(LembreteId(1)), "lembrete_mudou"),
        (
            Operacao::CriarLembrete(LembreteId(1), questao("Questão 12")),
            "lembrete_ja_existe",
        ),
        (
            Operacao::DefinirCategoria(CategoriaId(3), categoria("Isolada")),
            "categoria_inexistente",
        ),
        (
            Operacao::RemoverCategoria(CategoriaId(3)),
            "categoria_inexistente",
        ),
        (
            Operacao::CriarCategoria(CategoriaId(1), categoria("Isolada")),
            "categoria_ja_existe",
        ),
    ] {
        assert_eq!(recusa(&mut banco, &op)?, esperado, "{op:?}");
    }
    Ok(())
}

/// Os textos, a matéria, a categoria e as datas, ao criar e ao editar.
#[test]
fn lembrete_que_nao_vale_e_recusado() -> R {
    let pasta = Pasta::nova("lembrete-recusas");
    let mut banco = banco_com_lembrete(&pasta)?;
    let mut sem_materia = questao("Questão 12");
    sem_materia.materia = None;
    let mut outra_materia = lembrete(Repeticao::Nao, None);
    outra_materia.materia = Some(MateriaId(9));
    let mut longa = questao("Questão 12");
    longa.referencia = "ç".repeat(201);
    let mut outra_categoria = lembrete(Repeticao::Nao, None);
    let mut distante = lembrete(Repeticao::TodoDia, None);
    if let TipoDeLembrete::Tarefa { categoria, .. } = &mut outra_categoria.tipo {
        *categoria = CategoriaId(9);
    }
    if let TipoDeLembrete::Tarefa { desde, .. } = &mut distante.tipo {
        *desde = d(2151, 1, 1);
    }
    let ate = |repete, dia| (lembrete(repete, Some(dia)), "prazo_invalido");
    for (l, esperado) in [
        (questao(" "), "texto_de_lembrete_invalido"),
        (questao(&"ç".repeat(121)), "texto_de_lembrete_invalido"),
        (longa, "referencia_longa"),
        (sem_materia, "lembrete_sem_materia"),
        (outra_materia, "materia_inexistente"),
        (outra_categoria, "categoria_inexistente"),
        // vale até antes do prazo
        ate(Repeticao::TodaSemana, d(2027, 1, 7)),
        ate(Repeticao::Nao, d(2027, 1, 7)),
        // sem repetição, só até o prazo
        ate(Repeticao::Nao, d(2027, 1, 9)),
        // depois do último dia que o app aceita
        ate(Repeticao::TodoMes, d(2151, 1, 1)),
        (distante, "prazo_invalido"),
    ] {
        let criar = Operacao::CriarLembrete(LembreteId(2), l.clone());
        assert_eq!(recusa(&mut banco, &criar)?, esperado, "{l:?}");
        let editar = Operacao::DefinirLembrete(LembreteId(1), l.clone());
        assert_eq!(recusa(&mut banco, &editar)?, esperado, "{l:?}");
    }
    // no limite, entram
    let mut no_limite = questao(&"ç".repeat(120));
    no_limite.referencia = "ç".repeat(200);
    let ate_o_prazo = lembrete(Repeticao::Nao, Some(d(2027, 1, 8)));
    let ate_o_fim = lembrete(Repeticao::TodoMes, Some(d(2150, 12, 31)));
    banco.aplicar(lote(
        (2..)
            .zip([no_limite, ate_o_prazo, ate_o_fim])
            .map(|(id, l)| Operacao::CriarLembrete(LembreteId(id), l))
            .collect(),
    ))?;
    Ok(())
}

/// O nome e o ícone, ao criar e ao editar.
#[test]
fn categoria_que_nao_vale_e_recusada() -> R {
    let pasta = Pasta::nova("categoria-recusas");
    let mut banco = banco_com_lembrete(&pasta)?;
    let outro_icone = Categoria {
        icone: "atom".into(),
        ..categoria("Isolada")
    };
    for (c, esperado) in [
        (categoria(" "), "nome_de_categoria_invalido"),
        (categoria(&"ç".repeat(25)), "nome_de_categoria_invalido"),
        (outro_icone, "nome_de_categoria_invalido"),
        (categoria("aula "), "nome_de_categoria_repetido"),
        (categoria("QUESTÃO"), "nome_de_categoria_repetido"),
    ] {
        let criar = Operacao::CriarCategoria(CategoriaId(3), c.clone());
        assert_eq!(recusa(&mut banco, &criar)?, esperado, "{c:?}");
        let editar = Operacao::DefinirCategoria(CategoriaId(2), c.clone());
        assert_eq!(recusa(&mut banco, &editar)?, esperado, "{c:?}");
    }
    // no limite, entra; e o próprio nome, em maiúsculas, não é repetido
    banco.aplicar(lote(vec![
        Operacao::CriarCategoria(CategoriaId(3), categoria(&"ç".repeat(24))),
        Operacao::DefinirCategoria(CategoriaId(2), categoria("ANKI")),
    ]))?;
    Ok(())
}

/// Um plano com a categoria 1, "ENEM", de áreas 1 a 3, a 2, "Treino", inteira, e dois registros da 1:
/// o 1 com a área 1, e o 2, apagado, com a 2.
fn banco_com_simulados(pasta: &Pasta) -> Result<Banco, Box<dyn Error>> {
    let mut banco = banco_com_plano(pasta)?;
    let mut apagado = simulado("ENEM 2010", &[(2, 0, 45)]);
    apagado.apagado = Some(d(2027, 1, 3));
    banco.aplicar(lote(vec![
        Operacao::CriarCategoriaDeSimulado(ENEM, com_areas("ENEM", &[1, 2, 3])),
        Operacao::CriarCategoriaDeSimulado(TREINO, inteira("Treino", Some(40))),
        Operacao::CriarSimulado(SimuladoId(1), simulado("ENEM 2011", &[(1, 30, 45)])),
        Operacao::CriarSimulado(SimuladoId(2), apagado),
    ]))?;
    Ok(banco)
}

const TREINO: CategoriaDeSimuladoId = CategoriaDeSimuladoId(2);
/// Nenhuma categoria tem este número.
const NENHUMA: CategoriaDeSimuladoId = CategoriaDeSimuladoId(9);

#[test]
fn categoria_de_simulado_que_nao_vale_e_recusada() -> R {
    let pasta = Pasta::nova("categoria-de-simulado");
    let mut banco = banco_com_simulados(&pasta)?;
    let chamada = |nome: &str| inteira(nome, None);
    let com = |areas: Vec<Area>| CategoriaDeSimulado {
        formato: Formato::Areas(areas),
        ..chamada("Nova")
    };
    let nome_da_area = |nome: &str| Area {
        nome: nome.into(),
        ..area(1)
    };
    let da_area = |questoes| {
        com(vec![Area {
            questoes,
            ..area(1)
        }])
    };
    let da_prova = |questoes, meta| CategoriaDeSimulado {
        formato: Formato::Inteira { questoes, meta },
        ..chamada("Nova")
    };
    let muitas: Vec<u8> = (1..=11).collect();
    for (c, esperado) in [
        (chamada(" \n "), "nome_de_categoria_de_simulado_invalido"),
        (
            chamada(&"ç".repeat(41)),
            "nome_de_categoria_de_simulado_invalido",
        ),
        (
            chamada(" treino\n"),
            "nome_de_categoria_de_simulado_repetido",
        ),
        (com(vec![]), "areas_invalidas"),
        (com_areas("Nova", &muitas), "areas_invalidas"),
        (com_areas("Nova", &[0]), "areas_invalidas"),
        (com(vec![nome_da_area(" ")]), "areas_invalidas"),
        (com(vec![nome_da_area(&"ç".repeat(25))]), "areas_invalidas"),
        // o mesmo número, e o mesmo nome com outra caixa e mais espaços
        (
            com(vec![nome_da_area("Uma"), nome_da_area("Outra")]),
            "areas_invalidas",
        ),
        (
            com(vec![nome_da_area("área  2 "), area(2)]),
            "areas_invalidas",
        ),
        (da_area(0), "questoes_invalidas"),
        (da_area(1001), "questoes_invalidas"),
        (da_prova(0, None), "questoes_invalidas"),
        (da_prova(1001, None), "questoes_invalidas"),
        (da_prova(15, Some(0)), "meta_invalida"),
        (da_prova(15, Some(1441)), "meta_invalida"),
    ] {
        let criar = Operacao::CriarCategoriaDeSimulado(NENHUMA, c.clone());
        assert_eq!(recusa(&mut banco, &criar)?, esperado, "{c:?}");
    }
    // a 1 é de áreas e tem registro: só o nome chega a ser olhado
    for (c, esperado) in [
        (
            com_areas("TREINO", &[1, 2, 3]),
            "nome_de_categoria_de_simulado_repetido",
        ),
        (
            com_areas("", &[1, 2, 3]),
            "nome_de_categoria_de_simulado_invalido",
        ),
    ] {
        let editar = Operacao::DefinirCategoriaDeSimulado(ENEM, c.clone());
        assert_eq!(recusa(&mut banco, &editar)?, esperado, "{c:?}");
    }
    // nos limites, entram
    let mut dez = com_areas(&"ç".repeat(40), &muitas[..10]);
    if let Formato::Areas(areas) = &mut dez.formato {
        areas[0].nome = "ç".repeat(24);
        (areas[0].questoes, areas[1].questoes) = (1, 1000);
    }
    for c in [dez, da_prova(1, Some(1)), da_prova(1000, Some(1440))] {
        let criar = Operacao::CriarCategoriaDeSimulado(NENHUMA, c.clone());
        banco.aplicar(lote(vec![criar]))?;
        assert_eq!(banco.estado().categorias_de_simulado[&NENHUMA], c);
        banco.desfazer()?;
    }
    Ok(())
}

/// O nome da apagada está livre, o das categorias de lembrete é outra lista, e o próprio nome, em
/// outra caixa, não é repetido.
#[test]
fn nome_livre_de_categoria_de_simulado() -> R {
    let pasta = Pasta::nova("nome-de-categoria-de-simulado");
    let mut banco = banco_com_simulados(&pasta)?;
    let mut apagada = com_areas("ENEM", &[1, 2, 3]);
    apagada.apagada = Some(d(2027, 1, 3));
    banco.aplicar(lote(vec![
        Operacao::DefinirCategoriaDeSimulado(TREINO, inteira("TREINO", None)),
        Operacao::DefinirCategoriaDeSimulado(ENEM, apagada),
        Operacao::CriarCategoriaDeSimulado(NENHUMA, inteira("enem", None)),
        Operacao::CriarCategoria(CategoriaId(1), categoria("Enem")),
    ]))?;
    let volta = Operacao::DefinirCategoriaDeSimulado(ENEM, com_areas("ENEM", &[1, 2, 3]));
    assert_eq!(
        recusa(&mut banco, &volta)?,
        "nome_de_categoria_de_simulado_repetido"
    );
    Ok(())
}

/// O resultado de um registro, também apagado, segura a área e o formato.
#[test]
fn area_com_resultado_nao_sai() -> R {
    let pasta = Pasta::nova("area-em-uso");
    let mut banco = banco_com_simulados(&pasta)?;
    for c in [
        com_areas("ENEM", &[2, 3]),
        com_areas("ENEM", &[1, 3]),
        inteira("ENEM", None),
    ] {
        let op = Operacao::DefinirCategoriaDeSimulado(ENEM, c);
        assert_eq!(recusa(&mut banco, &op)?, "area_em_uso", "{op:?}");
    }
    // a prova só marcada como feita também segura o formato
    let sem_acertos = Simulado {
        categoria: TREINO,
        ..simulado("Lista 1", &[])
    };
    banco.aplicar(lote(vec![Operacao::CriarSimulado(
        SimuladoId(3),
        sem_acertos,
    )]))?;
    let op = Operacao::DefinirCategoriaDeSimulado(TREINO, com_areas("Treino", &[1]));
    assert_eq!(recusa(&mut banco, &op)?, "area_em_uso");

    // sem resultado, sai; e nome, cor, questões e ordem mudam sem mexer nos registros
    let registros = banco.estado().simulados.clone();
    let mut outra = com_areas("Prova", &[4, 2, 1]);
    if let Formato::Areas(areas) = &mut outra.formato {
        for a in areas {
            a.nome = format!("Nova {}", a.id);
            a.cor = "materia/mat".into();
            a.questoes = 10;
        }
    }
    banco.aplicar(lote(vec![Operacao::DefinirCategoriaDeSimulado(
        ENEM,
        outra.clone(),
    )]))?;
    assert_eq!(banco.recarregar()?.categorias_de_simulado[&ENEM], outra);
    assert_eq!(banco.estado().simulados, registros);
    Ok(())
}

#[test]
fn simulado_que_nao_vale_e_recusado() -> R {
    let pasta = Pasta::nova("simulado-recusas");
    let mut banco = banco_com_simulados(&pasta)?;
    let com = |acertos: &[(u8, u16, u16)]| simulado("ENEM 2012", acertos);
    let do_treino = |acertos: &[(u8, u16, u16)]| Simulado {
        categoria: TREINO,
        ..com(acertos)
    };
    let tempo = |minutos| Simulado {
        minutos: Some(minutos),
        ..com(&[])
    };
    for (s, esperado) in [
        (simulado(" ", &[]), "prova_invalida"),
        (simulado(&"ç".repeat(61), &[]), "prova_invalida"),
        (
            Simulado {
                data: d(1999, 12, 31),
                ..com(&[])
            },
            "data_do_simulado_invalida",
        ),
        (
            Simulado {
                categoria: NENHUMA,
                ..com(&[])
            },
            "categoria_de_simulado_mudou",
        ),
        (tempo(0), "tempo_invalido"),
        (tempo(1441), "tempo_invalido"),
        (com(&[(1, 31, 30)]), "acertos_invalidos"),
        (com(&[(4, 1, 45)]), "acertos_invalidos"),
        (com(&[(1, 1, 45), (1, 2, 45)]), "acertos_invalidos"),
        (com(&[(0, 1, 45)]), "acertos_invalidos"),
        (do_treino(&[(1, 1, 15)]), "acertos_invalidos"),
        (com(&[(1, 0, 0)]), "questoes_invalidas"),
        (com(&[(1, 1, 1001)]), "questoes_invalidas"),
    ] {
        let criar = Operacao::CriarSimulado(SimuladoId(3), s.clone());
        assert_eq!(recusa(&mut banco, &criar)?, esperado, "{s:?}");
        let editar = Operacao::DefinirSimulado(SimuladoId(1), s.clone());
        assert_eq!(recusa(&mut banco, &editar)?, esperado, "{s:?}");
    }
    let mut antigo = simulado(&"ç".repeat(60), &[(1, 0, 1), (2, 30, 30), (3, 1000, 1000)]);
    antigo.data = d(2000, 1, 1);
    let aceitos = [antigo, tempo(1), tempo(1440), do_treino(&[(0, 15, 15)])];
    let criar = (3..).map(SimuladoId).zip(aceitos);
    banco.aplicar(lote(
        criar
            .map(|(id, s)| Operacao::CriarSimulado(id, s))
            .collect(),
    ))?;
    Ok(())
}

/// O que não existe, ou já existe, e a categoria que ainda tem registro.
#[test]
fn simulado_que_mudou_e_recusado() -> R {
    let pasta = Pasta::nova("simulado-mudou");
    let mut banco = banco_com_simulados(&pasta)?;
    let s = || simulado("ENEM 2012", &[]);
    let c = || inteira("Nova", None);
    let (registro, da_categoria) = ("simulado_mudou", "categoria_de_simulado_mudou");
    for (op, esperado) in [
        (Operacao::CriarSimulado(SimuladoId(1), s()), registro),
        (Operacao::DefinirSimulado(SimuladoId(3), s()), registro),
        (Operacao::RemoverSimulado(SimuladoId(3)), registro),
        // a categoria do registro não muda: quem errou apaga e registra de novo
        (
            Operacao::DefinirSimulado(
                SimuladoId(1),
                Simulado {
                    categoria: TREINO,
                    ..s()
                },
            ),
            registro,
        ),
        (
            Operacao::CriarCategoriaDeSimulado(TREINO, c()),
            da_categoria,
        ),
        (
            Operacao::DefinirCategoriaDeSimulado(NENHUMA, c()),
            da_categoria,
        ),
        (Operacao::RemoverCategoriaDeSimulado(NENHUMA), da_categoria),
        (Operacao::RemoverCategoriaDeSimulado(ENEM), da_categoria),
    ] {
        assert_eq!(recusa(&mut banco, &op)?, esperado, "{op:?}");
    }
    Ok(())
}

/// D5: os nomes sem espaço a mais nem quebra de linha, e os acertos em ordem de área.
#[test]
fn simulado_e_gravado_arrumado() -> R {
    let pasta = Pasta::nova("simulado-arrumado");
    let mut banco = banco_com_plano(&pasta)?;
    let mut c = com_areas("  ENCCEJA \r\n  2026 ", &[2, 1]);
    if let Formato::Areas(areas) = &mut c.formato {
        areas[0].nome = " Ciências\n da  Natureza ".into();
    }
    banco.aplicar(lote(vec![
        Operacao::CriarCategoriaDeSimulado(ENEM, c),
        Operacao::CriarSimulado(
            SimuladoId(1),
            simulado(" ENEM  2011\nRegular ", &[(2, 20, 25), (1, 35, 45)]),
        ),
    ]))?;
    let p = banco.estado();
    let gravada = &p.categorias_de_simulado[&ENEM];
    assert_eq!(gravada.nome, "ENCCEJA 2026");
    let Formato::Areas(areas) = &gravada.formato else {
        return Err("perdeu as áreas".into());
    };
    let areas: Vec<_> = areas.iter().map(|a| (a.id, a.nome.as_str())).collect();
    assert_eq!(areas, [(2, "Ciências da Natureza"), (1, "Área 1")]);
    let arrumado = simulado("ENEM 2011 Regular", &[(1, 35, 45), (2, 20, 25)]);
    assert_eq!(p.simulados[&SimuladoId(1)], arrumado);
    Ok(())
}

/// As operações da fatia 3: cada uma, aplicada e desfeita, volta ao estado idêntico.
fn inversas_da_grade(pasta: &Pasta, banco: &mut Banco) -> R {
    let dia = d(2026, 12, 14);
    let celula = MudancaNaGrade::Celula {
        desde: dia,
        ate: Ate::Dia(dia),
        bloco: Linha(1),
        conteudo: Conteudo::Livre,
    };
    let troca = MudancaNaGrade::Troca {
        desde: dia,
        ate: Ate::FimDaFase {
            inicio: d(2026, 12, 14),
            fim: d(2027, 8, 8),
        },
        a: Weekday::Tuesday,
        b: Weekday::Thursday,
    };
    let folga = Operacao::DefinirTipoDia {
        dia,
        tipo: TipoDia::Folga,
    };
    for op in [
        Operacao::MudarGrade(celula.clone()),
        Operacao::MudarGrade(troca.clone()),
        folga.clone(),
    ] {
        let antes = banco.estado().clone();
        banco.aplicar(lote(vec![op]))?;
        let depois = banco.estado().clone();
        assert_ne!(depois, antes);
        banco.desfazer()?;
        assert_eq!(banco.estado(), &antes);
        banco.refazer()?;
        assert_eq!(banco.estado(), &depois);
        assert_eq!(abrir(&pasta.banco())?.estado(), &depois);
        banco.desfazer()?;
    }
    // as inversas das inversas, e `Normal` tirando o dia da lista
    banco.aplicar(lote(vec![
        Operacao::MudarGrade(celula),
        Operacao::MudarGrade(troca.clone()),
        folga,
    ]))?;
    for op in [
        Operacao::DesfazerMudancaNaGrade(troca),
        Operacao::DefinirTipoDia {
            dia,
            tipo: TipoDia::Normal,
        },
        Operacao::DefinirTipoDia {
            dia,
            tipo: TipoDia::Simulado,
        },
    ] {
        let antes = banco.estado().clone();
        banco.aplicar(lote(vec![op]))?;
        assert_ne!(banco.estado(), &antes);
        banco.desfazer()?;
        assert_eq!(banco.estado(), &antes);
    }
    banco.aplicar(lote(vec![Operacao::DefinirTipoDia {
        dia,
        tipo: TipoDia::Normal,
    }]))?;
    assert_eq!(banco.estado().dias_especiais.len(), 0);
    banco.desfazer()?;
    banco.desfazer()?;
    Ok(())
}

fn celula_mudada(bloco: u8, conteudo: Conteudo) -> MudancaNaGrade {
    MudancaNaGrade::Celula {
        desde: d(2026, 12, 15),
        ate: Ate::Sempre,
        bloco: Linha(bloco),
        conteudo,
    }
}

/// `DesfazerMudancaNaGrade` tira a última igual: duas iguais e um desfazer deixam uma.
#[test]
fn desfazer_a_ultima_igual() -> R {
    let pasta = Pasta::nova("ultima-igual");
    let mut banco = banco_com_plano(&pasta)?;
    let a = celula_mudada(0, Conteudo::Revisao);
    let b = celula_mudada(1, Conteudo::Livre);
    banco.aplicar(lote(vec![
        Operacao::MudarGrade(a.clone()),
        Operacao::MudarGrade(b.clone()),
        Operacao::MudarGrade(a.clone()),
    ]))?;
    assert_eq!(
        banco.estado().mudancas,
        vec![a.clone(), b.clone(), a.clone()]
    );
    banco.aplicar(lote(vec![Operacao::DesfazerMudancaNaGrade(a.clone())]))?;
    assert_eq!(banco.estado().mudancas, vec![a.clone(), b.clone()]);
    // o desfazer do lote devolve a que saiu, no fim
    banco.desfazer()?;
    assert_eq!(banco.estado().mudancas, vec![a.clone(), b, a]);
    Ok(())
}

/// As regras de entrada das operações novas.
#[test]
fn validar() -> R {
    let pasta = Pasta::nova("validar-grade");
    let mut banco = banco_com_plano(&pasta)?;
    let (dia, inicio) = (d(2026, 12, 15), d(2026, 12, 14));
    let mut recusa = |op: Operacao| {
        let antes = banco.estado().clone();
        let erro = banco.aplicar(lote(vec![op])).err();
        assert_eq!(banco.estado(), &antes);
        erro
    };
    // bloco que não existe (a Celula) e matéria que não existe
    assert!(matches!(
        recusa(Operacao::MudarGrade(celula_mudada(3, Conteudo::Livre))),
        Some(Erro::BlocoInexistente(3))
    ));
    assert!(matches!(
        recusa(Operacao::MudarGrade(celula_mudada(
            0,
            Conteudo::Materia(MateriaId(9))
        ))),
        Some(Erro::MateriaInexistente(MateriaId(9)))
    ));
    // `Ate::Dia` antes de `desde`
    assert!(
        recusa(Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: dia,
            ate: Ate::Dia(inicio),
            bloco: Linha(0),
            conteudo: Conteudo::Livre,
        }))
        .is_some()
    );
    // `FimDaFase` cujo início não é o de uma fase
    assert!(
        recusa(Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: dia,
            ate: Ate::FimDaFase {
                inicio: dia,
                fim: d(2027, 8, 8),
            },
            bloco: Linha(0),
            conteudo: Conteudo::Livre,
        }))
        .is_some()
    );
    // `desde` fora do plano, nos dois tipos
    for desde in [d(2026, 12, 13), d(2027, 8, 9)] {
        assert!(matches!(
            recusa(Operacao::MudarGrade(MudancaNaGrade::Celula {
                desde,
                ate: Ate::Sempre,
                bloco: Linha(0),
                conteudo: Conteudo::Livre,
            })),
            Some(Erro::DiaForaDoPlano(x)) if x == desde
        ));
        assert!(matches!(
            recusa(Operacao::MudarGrade(MudancaNaGrade::Troca {
                desde,
                ate: Ate::Sempre,
                a: Weekday::Tuesday,
                b: Weekday::Thursday,
            })),
            Some(Erro::DiaForaDoPlano(x)) if x == desde
        ));
        assert!(matches!(
            recusa(Operacao::DefinirTipoDia {
                dia: desde,
                tipo: TipoDia::Folga,
            }),
            Some(Erro::DiaForaDoPlano(x)) if x == desde
        ));
    }
    // `Troca` com `a == b`
    assert!(
        recusa(Operacao::MudarGrade(MudancaNaGrade::Troca {
            desde: dia,
            ate: Ate::Sempre,
            a: Weekday::Tuesday,
            b: Weekday::Tuesday,
        }))
        .is_some()
    );
    // as que valem entram
    banco.aplicar(lote(vec![
        Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: dia,
            ate: Ate::FimDaFase {
                inicio,
                fim: d(2027, 8, 8),
            },
            bloco: Linha(2),
            conteudo: Conteudo::Materia(MateriaId(2)),
        }),
        Operacao::MudarGrade(MudancaNaGrade::Troca {
            desde: dia,
            ate: Ate::Dia(dia),
            a: Weekday::Tuesday,
            b: Weekday::Thursday,
        }),
        Operacao::DefinirTipoDia {
            dia,
            tipo: TipoDia::Simulado,
        },
    ]))?;
    assert_eq!(banco.estado().mudancas.len(), 2);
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

/// Um banco com a matéria 1 e a fila dela com os ids `ids`, nessa ordem.
fn banco_com_fila(pasta: &Pasta, ids: &[u32]) -> Result<Banco, Box<dyn Error>> {
    let mut banco = abrir(&pasta.banco())?;
    let mut ops = vec![materia(1, "Física")];
    ops.extend(ids.iter().map(|id| inserir(*id, 1, None)));
    banco.aplicar(lote(ops))?;
    assert_eq!(fila(&banco), ids);
    Ok(banco)
}

fn inserir(id: u32, materia: u32, antes_de: Option<u32>) -> Operacao {
    Operacao::InserirAssunto {
        assunto: assunto(id, materia),
        antes_de: antes_de.map(AssuntoId),
    }
}

fn mover(id: u32, antes_de: Option<u32>) -> Operacao {
    Operacao::MoverAssunto {
        assunto: AssuntoId(id),
        antes_de: antes_de.map(AssuntoId),
    }
}

/// Os ids da fila da matéria 1, em ordem.
fn fila(banco: &Banco) -> Vec<u32> {
    let fila = banco.estado().filas.get(&MateriaId(1));
    fila.into_iter().flatten().map(|a| a.id.0).collect()
}

/// Aplica `op`, confere a fila, desfaz e refaz, conferindo o estado inteiro e o do disco.
fn aplica_e_volta(pasta: &Pasta, banco: &mut Banco, op: Operacao, esperada: &[u32]) -> R {
    let antes = banco.estado().clone();
    banco.aplicar(lote(vec![op]))?;
    assert_eq!(fila(banco), esperada);
    let depois = banco.estado().clone();
    assert_eq!(Banco::abrir(&pasta.banco())?.estado(), &depois);
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    banco.refazer()?;
    assert_eq!(banco.estado(), &depois);
    banco.desfazer()?;
    Ok(())
}

#[test]
fn mover_e_desfazer() -> R {
    let pasta = Pasta::nova("mover");
    let mut banco = banco_com_fila(&pasta, &[1, 2, 3, 4])?;
    for (op, esperada) in [
        (mover(4, Some(2)), [1, 4, 2, 3]),
        (mover(1, None), [2, 3, 4, 1]),
        (mover(1, Some(4)), [2, 3, 1, 4]),
        (mover(3, Some(1)), [3, 1, 2, 4]),
        // no lugar em que já está: antes dele mesmo, antes do seguinte, e o último no fim
        (mover(2, Some(2)), [1, 2, 3, 4]),
        (mover(2, Some(3)), [1, 2, 3, 4]),
        (mover(4, None), [1, 2, 3, 4]),
    ] {
        aplica_e_volta(&pasta, &mut banco, op, &esperada)?;
    }
    Ok(())
}

#[test]
fn inserir_no_meio_e_no_fim() -> R {
    let pasta = Pasta::nova("inserir");
    let mut banco = banco_com_fila(&pasta, &[3, 1, 2])?;
    for (op, esperada) in [
        (inserir(4, 1, Some(3)), [4, 3, 1, 2]),
        (inserir(4, 1, Some(2)), [3, 1, 4, 2]),
        (inserir(4, 1, None), [3, 1, 2, 4]),
    ] {
        aplica_e_volta(&pasta, &mut banco, op, &esperada)?;
    }
    Ok(())
}

#[test]
fn vizinho_que_nao_esta_na_fila_da_erro() -> R {
    let pasta = Pasta::nova("vizinho");
    let mut banco = banco_com_fila(&pasta, &[1, 2])?;
    banco.aplicar(lote(vec![inserir(5, 2, None)]))?;
    let antes = banco.estado().clone();
    for (op, falta) in [
        (inserir(9, 1, Some(8)), 8),
        // o 5 existe, mas na fila de outra matéria
        (inserir(9, 1, Some(5)), 5),
        // matéria ainda sem fila
        (inserir(9, 3, Some(1)), 1),
        (mover(1, Some(8)), 8),
        (mover(1, Some(5)), 5),
        (mover(8, None), 8),
    ] {
        let mut direto = antes.clone();
        assert!(op.aplicar(&mut direto).is_err());
        assert_eq!(direto, antes, "recusada sem mudar nada: {op:?}");
        assert!(matches!(
            banco.aplicar(lote(vec![op])),
            Err(Erro::AssuntoInexistente(AssuntoId(x))) if x == falta
        ));
        assert_eq!(banco.estado(), &antes);
    }
    assert!(matches!(
        banco.aplicar(lote(vec![inserir(5, 1, None)])),
        Err(Erro::AssuntoJaExiste(AssuntoId(5)))
    ));
    Ok(())
}

#[test]
fn remover_volta_ao_lugar() -> R {
    let pasta = Pasta::nova("remover-lugar");
    let mut banco = banco_com_fila(&pasta, &[3, 1, 2])?;
    let remover = |id| Operacao::RemoverAssunto(AssuntoId(id));
    aplica_e_volta(&pasta, &mut banco, remover(1), &[3, 2])?;
    aplica_e_volta(&pasta, &mut banco, remover(3), &[1, 2])?;
    aplica_e_volta(&pasta, &mut banco, remover(2), &[3, 1])?;
    // a fila inteira num lote só
    let antes = banco.estado().clone();
    banco.aplicar(lote([1, 3, 2].map(remover).to_vec()))?;
    assert!(banco.estado().filas.is_empty());
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    Ok(())
}

#[test]
fn criar_entra_no_fim() -> R {
    let pasta = Pasta::nova("criar-fim");
    let mut banco = banco_com_fila(&pasta, &[3, 1, 2])?;
    let agora = d(2027, 1, 11).at(7, 0, 0, 0);
    banco.criar_assuntos(Autor::IaMcp, "Física", vec!["Óptica".into()], 1, agora)?;
    assert_eq!(fila(&banco), [3, 1, 2, 4]);
    banco.colar_assuntos(
        Autor::Pessoa,
        MateriaId(1),
        "Ondas\nCalor",
        TipoAssunto::Questoes,
        1,
        agora,
    )?;
    assert_eq!(fila(&banco), [3, 1, 2, 4, 5, 6]);
    let ultimo = banco.estado().filas[&MateriaId(1)].last();
    assert_eq!(ultimo.map(|a| a.tipo), Some(TipoAssunto::Questoes));
    banco.desfazer()?;
    banco.desfazer()?;
    assert_eq!(fila(&banco), [3, 1, 2]);
    Ok(())
}

#[test]
fn definir_assunto() -> R {
    let pasta = Pasta::nova("definir");
    let mut banco = banco_com_fila(&pasta, &[3, 2])?;
    banco.aplicar(lote(vec![Operacao::InserirAssunto {
        assunto: Assunto {
            adiamentos: 2,
            ..assunto(1, 1)
        },
        antes_de: Some(AssuntoId(2)),
    }]))?;
    let novo = Assunto {
        nome: "Óptica".into(),
        blocos: 3,
        tipo: TipoAssunto::Projeto,
        ..assunto(1, 1)
    };
    let definir = |a: &Assunto| Operacao::DefinirAssunto(a.clone());
    aplica_e_volta(&pasta, &mut banco, definir(&novo), &[3, 1, 2])?;
    banco.aplicar(lote(vec![definir(&novo)]))?;
    // `novo` traz 0 adiamentos; os do assunto ficam
    assert_eq!(novo.adiamentos, 0);
    let editado = Assunto {
        adiamentos: 2,
        ..novo.clone()
    };
    assert_eq!(banco.estado().filas[&MateriaId(1)][1], editado);

    let antes = banco.estado().clone();
    let mut recusa = |a: Assunto| {
        let erro = banco.aplicar(lote(vec![Operacao::DefinirAssunto(a)])).err();
        assert_eq!(banco.estado(), &antes);
        erro
    };
    assert!(matches!(
        recusa(Assunto {
            nome: "  ".into(),
            ..novo.clone()
        }),
        Some(Erro::AssuntoSemNome)
    ));
    assert!(matches!(
        recusa(Assunto {
            blocos: 0,
            ..novo.clone()
        }),
        Some(Erro::AssuntoSemBlocos(_))
    ));
    // outra matéria, e assunto que não existe
    assert!(matches!(
        recusa(Assunto {
            materia: MateriaId(2),
            ..novo
        }),
        Some(Erro::AssuntoInexistente(AssuntoId(1)))
    ));
    assert!(matches!(
        recusa(assunto(9, 1)),
        Some(Erro::AssuntoInexistente(AssuntoId(9)))
    ));
    // as mesmas regras de entrada valem para o assunto novo
    let vazio = Assunto {
        nome: String::new(),
        ..assunto(9, 1)
    };
    assert!(matches!(
        banco.aplicar(lote(vec![Operacao::InserirAssunto {
            assunto: vazio,
            antes_de: None
        }])),
        Err(Erro::AssuntoSemNome)
    ));
    Ok(())
}

#[test]
fn grade_volta_ao_meio() -> R {
    let pasta = Pasta::nova("grade-meio");
    let mut banco = banco_com_plano(&pasta)?;
    let [m1, m2, m3] = [
        celula_mudada(0, Conteudo::Revisao),
        celula_mudada(1, Conteudo::Livre),
        celula_mudada(1, Conteudo::Revisao),
    ];
    let mudar = |m: &MudancaNaGrade| Operacao::MudarGrade(m.clone());
    let tirar = |m: &MudancaNaGrade| Operacao::DesfazerMudancaNaGrade(m.clone());
    banco.aplicar(lote([&m1, &m2, &m3].map(mudar).to_vec()))?;
    let antes = banco.estado().clone();
    banco.aplicar(lote(vec![tirar(&m2)]))?;
    assert_eq!(banco.estado().mudancas, [m1.clone(), m3.clone()]);
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    banco.refazer()?;
    assert_eq!(banco.estado().mudancas, [m1.clone(), m3.clone()]);

    // com uma igual mais adiante, entra depois dela: a inversa tira a última igual
    let inserir = |posicao| Operacao::InserirMudancaNaGrade {
        mudanca: m3.clone(),
        posicao,
    };
    let antes = banco.estado().clone();
    banco.aplicar(lote(vec![inserir(0), mudar(&m2), inserir(0)]))?;
    let depois = banco.estado().clone();
    assert_eq!(
        depois.mudancas,
        [m1, m3.clone(), m3.clone(), m3.clone(), m2]
    );
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    // posição além do fim (a lista encolheu): entra no fim
    banco.aplicar(lote(vec![tirar(&m3), inserir(9)]))?;
    assert_eq!(banco.estado(), &antes);
    Ok(())
}

#[test]
fn desfez_lote_nao_muda_o_plano() -> R {
    let pasta = Pasta::nova("desfez-lote");
    let mut banco = banco_com_plano(&pasta)?;
    let antes = banco.estado().clone();
    let op = Operacao::DesfezLote(1);
    assert_eq!(op.inversa(&antes), op);
    assert_eq!(banco.aplicar(lote(vec![op]))?, 2);
    assert_eq!(banco.estado(), &antes);
    assert_eq!(banco.desfazer()?, Some(2));
    assert_eq!(banco.refazer()?, Some(2));
    assert_eq!(banco.estado(), &antes);
    Ok(())
}

fn mudanca() -> impl Strategy<Value = MudancaNaGrade> {
    (1..3i8, 0..2u8, prop::bool::ANY).prop_map(|(dia, bloco, livre)| MudancaNaGrade::Celula {
        desde: d(2027, 1, dia),
        ate: Ate::Sempre,
        bloco: Linha(bloco),
        conteudo: if livre {
            Conteudo::Livre
        } else {
            Conteudo::Revisao
        },
    })
}

fn revisao_sorteada() -> impl Strategy<Value = RevisaoRespondida> {
    let qual = prop::sample::select(vec![
        RespostaDaRevisao::Revisou,
        RespostaDaRevisao::VaiRever,
        RespostaDaRevisao::Dispensou,
    ]);
    (1..4u32, 1..3i8, qual).prop_map(|(id, dia, r)| resposta(id, dia, r))
}

fn atividade() -> impl Strategy<Value = AtividadeFeita> {
    (1..3i8, 0..2u8, prop::bool::ANY).prop_map(|(dia, bloco, treino)| AtividadeFeita {
        dia: d(2027, 1, dia),
        bloco,
        nome: if treino { "Treino" } else { "Inglês" }.into(),
        minutos: 60,
    })
}

fn operacao() -> impl Strategy<Value = Operacao> {
    // ids pequenos para gerar repetidos e remoções de assuntos que existem (ou não)
    prop_oneof![
        3 => (1..6u32, 1..3u32).prop_map(|(id, m)| Operacao::CriarAssunto(assunto(id, m))),
        2 => (1..6u32).prop_map(|id| Operacao::RemoverAssunto(AssuntoId(id))),
        3 => (1..6u32, 1..3u32, prop::option::of(1..6u32)).prop_map(|(id, m, antes)| inserir(id, m, antes)),
        3 => (1..6u32, prop::option::of(1..6u32)).prop_map(|(id, antes)| mover(id, antes)),
        1 => (1..6u32, 1..3u32, 0..3u8).prop_map(|(id, m, blocos)| {
            Operacao::DefinirAssunto(Assunto {
                nome: format!("editado {id}"),
                blocos,
                tipo: TipoAssunto::Leitura,
                ..assunto(id, m)
            })
        }),
        1 => (0..9u64).prop_map(Operacao::DesfezLote),
        1 => (1..4u32, 0..3u16)
            .prop_map(|(id, minutos)| Operacao::MarcarFeita(Feita { tarefa: tarefa(id), minutos })),
        1 => (1..4u32, 0..3u16)
            .prop_map(|(id, minutos)| Operacao::DesmarcarFeita(Feita { tarefa: tarefa(id), minutos })),
        1 => (1..4u32, prop::bool::ANY)
            .prop_map(|(id, fisica)| materia(id, if fisica { "Física" } else { "Química" })),
        1 => (1..4u32).prop_map(|id| Operacao::RemoverMateria(MateriaId(id))),
        1 => (1..4u32, prop::bool::ANY, prop::option::of(1..3i8)).prop_map(|(id, fisica, dia)| {
            Operacao::DefinirMateria(MateriaId(id), Materia {
                nome: if fisica { "física " } else { "Latim" }.into(),
                apagada: dia.map(|n| d(2027, 1, n)),
                ..Materia::default()
            })
        }),
        1 => atividade().prop_map(Operacao::MarcarAtividade),
        1 => atividade().prop_map(Operacao::DesmarcarAtividade),
        // só passa com o assunto na fila
        4 => revisao_sorteada().prop_map(Operacao::MarcarRevisao),
        2 => revisao_sorteada().prop_map(Operacao::DesmarcarRevisao),
        // `[0]` é recusado e o lote inteiro sai
        1 => prop::option::of(prop::collection::vec(0..3u16, 0..2))
            .prop_map(Operacao::DefinirIntervalos),
        6 => operacao_de_simulado(),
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
        // só passam com um plano que cobre 1º e 2 de janeiro; poucas diferentes, para sair e
        // entrar uma igual a outra da lista
        2 => mudanca().prop_map(Operacao::MudarGrade),
        2 => mudanca().prop_map(Operacao::DesfazerMudancaNaGrade),
        2 => (mudanca(), 0..4u32).prop_map(|(mudanca, posicao)| {
            Operacao::InserirMudancaNaGrade { mudanca, posicao }
        }),
        1 => (1..3i8, prop::bool::ANY).prop_map(|(dia, fim)| {
            Operacao::MudarGrade(MudancaNaGrade::Troca {
                desde: d(2027, 1, dia),
                ate: if fim { Ate::Dia(d(2027, 1, 2)) } else { Ate::Sempre },
                a: Weekday::Tuesday,
                b: Weekday::Thursday,
            })
        }),
        1 => (1..3i8, 0..4u8).prop_map(|(dia, tipo)| Operacao::DefinirTipoDia {
            dia: d(2027, 1, dia),
            tipo: [TipoDia::Normal, TipoDia::Simulado, TipoDia::Folga, TipoDia::Revisao][usize::from(tipo)],
        }),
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
        // já começa com um plano: sem ele, as mudanças na grade são recusadas quase sempre
        let plano = Operacao::DefinirPlano {
            nome: String::new(),
            inicio: d(2027, 1, 1),
            limite: d(2027, 1, 2),
            fases: Vec::new(),
            blocos: modelos::blocos_padrao(),
            dias_ativos: modelos::dias_padrao(),
            tempo_livre_minutos_semana: 0,
        };
        for operacoes in std::iter::once(vec![plano]).chain(lotes) {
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

/// Lembretes, categorias e as matérias deles, com poucos números, para um cair no outro.
fn operacao_de_lembrete() -> impl Strategy<Value = Operacao> {
    let texto = || prop::sample::select(vec!["Questão 12", "Lista 3"]);
    let nome = || prop::sample::select(vec!["Aula", "Anki", "Lista", "Isolada"]);
    let um_lembrete = move || {
        let tipo = prop::sample::select(vec![
            None,
            Some(Repeticao::Nao),
            Some(Repeticao::TodaSemana),
        ]);
        let apagado = prop::option::of(1..4i8);
        (tipo, texto(), 1..3u32, 1..3u32, apagado).prop_map(|(tipo, texto, m, c, apagado)| {
            let mut l = tipo.map_or_else(|| questao(texto), |r| lembrete(r, None));
            l.materia = Some(MateriaId(m));
            l.apagado = apagado.map(|n| d(2027, 1, n));
            if let TipoDeLembrete::Tarefa { categoria, .. } = &mut l.tipo {
                *categoria = CategoriaId(c);
            }
            l
        })
    };
    let um_feito = || {
        (1..3u32, 1..3i8, prop::bool::ANY).prop_map(|(id, vez, errou)| feito(id, vez, vez, errou))
    };
    prop_oneof![
        2 => (1..4u32, nome())
            .prop_map(|(id, n)| Operacao::CriarCategoria(CategoriaId(id), categoria(n))),
        2 => (1..4u32, nome())
            .prop_map(|(id, n)| Operacao::DefinirCategoria(CategoriaId(id), categoria(n))),
        1 => (1..4u32).prop_map(|id| Operacao::RemoverCategoria(CategoriaId(id))),
        3 => (1..3u32, um_lembrete())
            .prop_map(|(id, l)| Operacao::CriarLembrete(LembreteId(id), l)),
        3 => (1..3u32, um_lembrete())
            .prop_map(|(id, l)| Operacao::DefinirLembrete(LembreteId(id), l)),
        2 => (1..3u32).prop_map(|id| Operacao::RemoverLembrete(LembreteId(id))),
        4 => um_feito().prop_map(Operacao::MarcarLembrete),
        6 => um_feito().prop_map(Operacao::DesmarcarLembrete),
        1 => (1..3u32, texto()).prop_map(|(id, n)| materia(id, n)),
        1 => (1..3u32).prop_map(|id| Operacao::RemoverMateria(MateriaId(id))),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Como `aplicar_e_desfazer_volta_igual`, só com lembretes: aquele quase nunca chega a criar um.
    #[test]
    fn lembretes_sorteados_voltam_igual(
        lotes in prop::collection::vec(prop::collection::vec(operacao_de_lembrete(), 1..3), 8..32)
    ) {
        let pasta = Pasta::nova("prop-lembretes");
        std::fs::create_dir_all(&pasta.0)?;
        let mut banco = Banco::abrir(&pasta.banco())?;
        let mut estados = vec![banco.estado().clone()];
        let comeco = vec![
            materia(1, "Física"),
            materia(2, "Química"),
            Operacao::CriarCategoria(CategoriaId(1), categoria("Aula")),
            Operacao::CriarCategoria(CategoriaId(2), categoria("Anki")),
            Operacao::CriarLembrete(LembreteId(1), questao("Questão 7")),
        ];
        for operacoes in std::iter::once(comeco).chain(lotes) {
            if banco.aplicar(lote(operacoes)).is_ok() {
                estados.push(banco.estado().clone());
            } else {
                prop_assert_eq!(Some(banco.estado()), estados.last());
            }
            // a vez feita é sempre de um lembrete que existe
            let p = banco.estado();
            let mut feitos = p.lembretes_feitos.iter();
            prop_assert!(feitos.all(|f| p.lembretes.contains_key(&f.lembrete)));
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
        // o que as tabelas guardaram é o mesmo
        let relido = Banco::abrir(&pasta.banco())?;
        prop_assert_eq!(Some(relido.estado()), estados.last());
    }
}

/// Simulados e as categorias deles, com poucos números, para um cair no outro.
fn operacao_de_simulado() -> impl Strategy<Value = Operacao> {
    let categoria = || {
        let areas = prop::option::of(prop::sample::subsequence(vec![3u8, 1, 2], 1..4));
        let nome = prop::sample::select(vec!["ENEM", "Treino", "Listas"]);
        let apagada = prop::option::weighted(0.2, 1..4i8);
        (nome, areas, apagada).prop_map(|(nome, areas, apagada)| CategoriaDeSimulado {
            apagada: apagada.map(|n| d(2027, 1, n)),
            ..areas.map_or_else(|| inteira(nome, Some(40)), |a| com_areas(nome, &a))
        })
    };
    let registro = || {
        let areas = prop::sample::subsequence(vec![0u8, 1, 2, 3], 0..3);
        let apagado = prop::option::weighted(0.2, 1..4i8);
        (1..4u32, areas, 0..3u16, apagado).prop_map(|(c, areas, certas, apagado)| Simulado {
            categoria: CategoriaDeSimuladoId(c),
            acertos: areas
                .into_iter()
                .map(|area| Acerto {
                    area,
                    certas,
                    questoes: 45,
                })
                .collect(),
            apagado: apagado.map(|n| d(2027, 1, n)),
            ..simulado("ENEM 2011", &[])
        })
    };
    prop_oneof![
        3 => (1..4u32, categoria())
            .prop_map(|(id, c)| Operacao::CriarCategoriaDeSimulado(CategoriaDeSimuladoId(id), c)),
        3 => (1..4u32, categoria())
            .prop_map(|(id, c)| Operacao::DefinirCategoriaDeSimulado(CategoriaDeSimuladoId(id), c)),
        1 => (1..4u32)
            .prop_map(|id| Operacao::RemoverCategoriaDeSimulado(CategoriaDeSimuladoId(id))),
        5 => (1..4u32, registro()).prop_map(|(id, s)| Operacao::CriarSimulado(SimuladoId(id), s)),
        4 => (1..4u32, registro()).prop_map(|(id, s)| Operacao::DefinirSimulado(SimuladoId(id), s)),
        2 => (1..4u32).prop_map(|id| Operacao::RemoverSimulado(SimuladoId(id))),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Como `lembretes_sorteados_voltam_igual`, com os simulados.
    #[test]
    fn simulados_sorteados_voltam_igual(
        lotes in prop::collection::vec(prop::collection::vec(operacao_de_simulado(), 1..3), 8..32)
    ) {
        let pasta = Pasta::nova("prop-simulados");
        std::fs::create_dir_all(&pasta.0)?;
        let mut banco = Banco::abrir(&pasta.banco())?;
        let mut estados = vec![banco.estado().clone()];
        let comeco = vec![
            Operacao::CriarCategoriaDeSimulado(ENEM, com_areas("ENEM", &[1, 2])),
            Operacao::CriarSimulado(SimuladoId(1), simulado("ENEM 2011", &[(1, 30, 45)])),
        ];
        for operacoes in std::iter::once(comeco).chain(lotes) {
            if banco.aplicar(lote(operacoes)).is_ok() {
                estados.push(banco.estado().clone());
            } else {
                prop_assert_eq!(Some(banco.estado()), estados.last());
            }
            // todo resultado é de uma categoria que existe e de uma área dela
            let p = banco.estado();
            for s in p.simulados.values() {
                let formato = p.categorias_de_simulado.get(&s.categoria).map(|c| &c.formato);
                prop_assert!(formato.is_some());
                let dela = |a: &Acerto| match formato {
                    Some(Formato::Areas(areas)) => areas.iter().any(|x| x.id == a.area),
                    _ => a.area == 0,
                };
                prop_assert!(s.acertos.iter().all(dela));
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
        let relido = Banco::abrir(&pasta.banco())?;
        prop_assert_eq!(Some(relido.estado()), estados.last());
    }
}

/// A da Manhã (290 min), feita à noite, guarda os minutos que o Hoje mostrava, e não os do bloco em
/// que foi marcada; trocar os horários depois não os muda.
#[test]
fn feita_atrasada_guarda_os_minutos() -> R {
    let pasta = Pasta::nova("atrasada");
    let mut banco = banco_com_plano(&pasta)?;
    let seg = d(2026, 12, 14);
    let noite = seg.at(20, 0, 0, 0);
    let da_manha = Tarefa {
        dia: seg,
        bloco: 2,
        assunto: AssuntoId(1),
        parte: 1,
    };
    let feita = Feita {
        tarefa: da_manha,
        minutos: 290,
    };
    // marcada depois da meia-noite, com o Hoje de segunda ainda na tela, é igual
    for agora in [seg.tomorrow()?.at(0, 10, 0, 0), noite] {
        assert_eq!(
            operacoes::marcar_feita(banco.estado(), da_manha, agora)[0],
            Operacao::MarcarFeita(feita)
        );
    }
    banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::marcar_feita(p, da_manha, noite))
    })?;
    assert_eq!(banco.estado().feitas, [feita]);
    let marcada = banco.estado().clone();

    // a desmarcada e desfeita volta com os minutos dela, também depois de reabrir
    banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::desmarcar_feita(p, da_manha, noite))
    })?;
    assert_eq!(banco.estado().feitas, []);
    drop(banco);
    let mut banco = abrir(&pasta.banco())?;
    banco.desfazer()?;
    assert_eq!(banco.estado(), &marcada);
    assert_eq!(abrir(&pasta.banco())?.estado(), &marcada);

    // outros horários no mesmo dia: os guardados ficam, e a gravada sem minutos segue o bloco dela
    let minutos_no_hoje = |p: &Plano| -> Vec<u16> {
        let blocos = motor::hoje(p, noite).blocos;
        let tarefas = blocos.iter().flat_map(|b| &b.tarefas);
        tarefas.filter(|t| t.feita).map(|t| t.minutos).collect()
    };
    assert_eq!(minutos_no_hoje(banco.estado()), [290]);
    assert_eq!(motor::minutos_da_feita(banco.estado(), &feita), 290);
    assert_eq!(
        motor::minutos_da_feita(banco.estado(), &da_manha.into()),
        120
    );
    let bloco = |linha, nome: &str, inicio, fim| BlocoDaRotina {
        linha: Linha(linha),
        bloco: Bloco {
            nome: nome.into(),
            inicio: time(inicio, 0, 0, 0),
            fim: time(fim, 0, 0, 0),
        },
        cortado: None,
    };
    let rotina = RotinaDoPlano {
        desde: seg,
        blocos: vec![
            bloco(0, "Manhã", 6, 7),
            bloco(1, "Tarde", 14, 18),
            bloco(2, "Noite", 19, 22),
        ],
        dias_ativos: modelos::dias_padrao(),
        tempo_livre_minutos_semana: 0,
    };
    banco.aplicar(lote(vec![Operacao::DefinirRotinas(vec![rotina])]))?;
    assert_eq!(minutos_no_hoje(banco.estado()), [290]);
    assert_eq!(motor::minutos_da_feita(banco.estado(), &feita), 290);
    assert_eq!(
        motor::minutos_da_feita(banco.estado(), &da_manha.into()),
        180
    );
    Ok(())
}

/// O histórico gravado antes de a feita ter minutos, com o texto exato que está no banco.
#[test]
fn desmarcar_operacao_antiga() -> R {
    const MARCAR: &str =
        r#"{"MarcarFeita":{"dia":"2027-01-04","bloco":0,"assunto":1001,"parte":1}}"#;
    const DESMARCAR: &str =
        r#"{"DesmarcarFeita":{"dia":"2027-01-04","bloco":0,"assunto":1001,"parte":1}}"#;
    let feita = Feita {
        tarefa: Tarefa {
            dia: d(2027, 1, 4),
            bloco: 0,
            assunto: AssuntoId(1001),
            parte: 1,
        },
        minutos: 0,
    };
    assert_eq!(
        serde_json::from_str::<Operacao>(MARCAR)?,
        Operacao::MarcarFeita(feita)
    );
    assert_eq!(
        serde_json::from_str::<Operacao>(DESMARCAR)?,
        Operacao::DesmarcarFeita(feita)
    );
    // a de agora continua com os campos lado a lado
    assert_eq!(
        serde_json::to_string(&Operacao::MarcarFeita(Feita {
            minutos: 290,
            ..feita
        }))?,
        MARCAR.replace("}}", r#","minutos":290}}"#)
    );

    let pasta = Pasta::nova("feita-antiga");
    let mut banco = abrir(&pasta.banco())?;
    let plano: Plano = include_str!("fixtures/semana.json").parse()?;
    banco.importar(Autor::Pessoa, plano)?;
    let aberta = banco.estado().clone();
    // lote 2: marcou; lote 3: desmarcou
    let conexao = rusqlite::Connection::open(pasta.banco())?;
    for (lote, dados, inversa) in [(2, MARCAR, DESMARCAR), (3, DESMARCAR, MARCAR)] {
        conexao.execute(
            "INSERT INTO operacao (lote, autor, quando, dados, inversa) VALUES (?1, 'Pessoa', '2027-01-04T12:00:00Z', ?2, ?3)",
            rusqlite::params![lote, dados, inversa],
        )?;
    }
    drop(conexao);
    let mut marcada = aberta.clone();
    marcada.feitas = vec![feita];
    for _ in 0..2 {
        assert_eq!(banco.desfazer()?, Some(3));
        assert_eq!(banco.estado(), &marcada);
        assert_eq!(banco.desfazer()?, Some(2));
        assert_eq!(banco.estado(), &aberta);
        assert_eq!(banco.refazer()?, Some(2));
        assert_eq!(banco.estado(), &marcada);
        assert_eq!(banco.refazer()?, Some(3));
        assert_eq!(banco.estado(), &aberta);
    }
    // e a antiga, desmarcada agora e desfeita, volta sem minutos
    banco.desfazer()?;
    banco.aplicar_montando(Autor::Pessoa, |p| {
        Ok(operacoes::desmarcar_feita(
            p,
            feita.tarefa,
            d(2027, 1, 4).at(12, 0, 0, 0),
        ))
    })?;
    assert_eq!(banco.estado(), &aberta);
    banco.desfazer()?;
    assert_eq!(banco.estado(), &marcada);
    Ok(())
}
