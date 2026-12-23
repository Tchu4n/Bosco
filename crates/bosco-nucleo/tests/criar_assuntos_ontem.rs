//! `Banco::criar_assuntos` (o caminho do conector MCP) resolve até ontem como o app: o lote leva
//! o `DefinirDiaResolvido` só quando nenhum dia passado ficou aberto.

use std::error::Error;

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use jiff::civil::{Date, DateTime, date};

type R = Result<(), Box<dyn Error>>;

const ANTIGO: Date = date(2020, 1, 1);

fn banco(nome: &str) -> Result<(Banco, std::path::PathBuf), Box<dyn Error>> {
    let pasta =
        std::env::temp_dir().join(format!("bosco-criar-ontem-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::DefinirDiaResolvido(Some(ANTIGO))],
    })?;
    Ok((banco, pasta))
}

/// Quantas operações do lote `lote` são `DefinirDiaResolvido`.
fn resolvidos(pasta: &std::path::Path, lote: u64) -> Result<u32, Box<dyn Error>> {
    Ok(
        rusqlite::Connection::open(pasta.join("bosco.db"))?.query_row(
            "SELECT COUNT(*) FROM operacao WHERE lote = ?1 AND dados LIKE '%DefinirDiaResolvido%'",
            [i64::try_from(lote)?],
            |l| l.get(0),
        )?,
    )
}

#[test]
fn sem_dia_aberto_o_lote_resolve_ate_ontem() -> R {
    let (mut banco, pasta) = banco("sem")?;
    let agora: DateTime = "2020-06-10T07:00:00".parse()?;
    let lote = banco.criar_assuntos(Autor::IaMcp, "Física", vec!["Ondas".into()], 1, agora)?;
    assert_eq!(banco.estado().dia_resolvido, Some(date(2020, 6, 9)));
    assert_eq!(resolvidos(&pasta, lote)?, 1);
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}

#[test]
fn com_dia_aberto_o_lote_nao_leva_dia_resolvido() -> R {
    let (mut banco, pasta) = banco("com")?;
    let agora: DateTime = "2027-01-20T07:00:00".parse()?;
    let lote = banco.criar_assuntos(Autor::IaMcp, "Física", vec!["Ondas".into()], 1, agora)?;
    assert_eq!(banco.estado().dia_resolvido, Some(ANTIGO));
    assert_eq!(resolvidos(&pasta, lote)?, 0);
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}

#[test]
fn sem_nomes_e_lote_vazio_e_nada_muda() -> R {
    let (mut banco, pasta) = banco("vazio")?;
    let antes = banco.historico()?.len();
    let agora: DateTime = "2020-06-10T07:00:00".parse()?;
    assert!(matches!(
        banco.criar_assuntos(Autor::IaMcp, "Física", vec![], 1, agora),
        Err(Erro::LoteVazio)
    ));
    assert_eq!(banco.estado().dia_resolvido, Some(ANTIGO));
    assert_eq!(banco.historico()?.len(), antes);
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}
