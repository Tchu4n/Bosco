//! Spike 2: operações com inversa, lote como um passo, histórico que sobrevive a fechar o app.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{Assunto, AssuntoId, Estado, MateriaId, Tarefa};
use bosco_nucleo::motor::encaixar;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use jiff::civil::date as d;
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
    assert_eq!(versao, 2);
    Ok(())
}

fn operacao() -> impl Strategy<Value = Operacao> {
    // ids pequenos para gerar repetidos e remoções de assuntos que existem (ou não)
    prop_oneof![
        3 => (1..6u32, 1..3u32).prop_map(|(id, m)| Operacao::CriarAssunto(assunto(id, m))),
        2 => (1..6u32).prop_map(|id| Operacao::RemoverAssunto(AssuntoId(id))),
        1 => (1..4u32).prop_map(|id| Operacao::MarcarFeita(tarefa(id))),
        1 => (1..4u32).prop_map(|id| Operacao::DesmarcarFeita(tarefa(id))),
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
