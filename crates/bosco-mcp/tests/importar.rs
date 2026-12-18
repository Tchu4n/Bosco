//! `bosco-mcp --importar <arquivo.json> <banco.db>`: troca o plano do banco num lote só.

use std::error::Error;
use std::path::PathBuf;
use std::process::Command;

use bosco_nucleo::banco::Banco;

type R = Result<(), Box<dyn Error>>;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../bosco-nucleo/tests/fixtures/enem_medicina.json"
);

const FIXTURE_PLANO_1: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../bosco-nucleo/tests/fixtures/enem_medicina_plano1.json"
);

/// Pasta nova com um banco que já tem o plano de exemplo (o lote 1).
fn banco_com_exemplo(nome: &str) -> Result<(PathBuf, Banco), Box<dyn Error>> {
    let pasta =
        std::env::temp_dir().join(format!("bosco-mcp-importar-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    banco.semear_exemplo()?;
    Ok((pasta, banco))
}

#[test]
fn importar_o_enem_medicina() -> R {
    let (pasta, mut banco) = banco_com_exemplo("ok")?;
    let saida = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .env("XDG_DATA_HOME", &pasta)
        .env("LOCALAPPDATA", &pasta)
        .env("HOME", &pasta)
        .args([
            "--importar".as_ref(),
            FIXTURE.as_ref(),
            pasta.join("bosco.db").as_os_str(),
        ])
        .output()?;
    let texto = String::from_utf8(saida.stdout)?;
    assert!(saida.status.success(), "{texto}");
    assert!(
        texto.contains("8 matérias, 642 assuntos (lote 2)"),
        "{texto}"
    );
    let estado = banco.recarregar()?;
    assert_eq!(estado.materias.len(), 8);
    assert_eq!(estado.filas.values().map(Vec::len).sum::<usize>(), 642);
    assert_eq!(banco.historico()?, [1, 2]);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn importar_o_json_do_plano_1() -> R {
    let (pasta, mut banco) = banco_com_exemplo("plano1")?;
    let saida = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .env("XDG_DATA_HOME", &pasta)
        .env("LOCALAPPDATA", &pasta)
        .env("HOME", &pasta)
        .args([
            "--importar".as_ref(),
            FIXTURE_PLANO_1.as_ref(),
            pasta.join("bosco.db").as_os_str(),
        ])
        .output()?;
    let texto = String::from_utf8(saida.stdout)?;
    assert!(saida.status.success(), "{texto}{:?}", saida.stderr);
    assert!(
        texto.contains("8 matérias, 642 assuntos (lote 2)"),
        "{texto}"
    );
    let estado = banco.recarregar()?;
    assert_eq!(estado.blocos.len(), 3);
    assert_eq!(estado.dias_ativos.len(), 6);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn arquivo_invalido_nao_muda_o_banco() -> R {
    let (pasta, mut banco) = banco_com_exemplo("invalido")?;
    let antes = banco.estado().clone();
    // um JSON quebrado (erro de leitura) e uma matéria sem nome (erro de regra do núcleo)
    let sem_nome = std::fs::read_to_string(FIXTURE)?.replace("\"Português\"", "\"\"");
    for (arquivo, conteudo) in [("quebrado.json", "{ nada"), ("sem_nome.json", &sem_nome)] {
        std::fs::write(pasta.join(arquivo), conteudo)?;
        let saida = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
            .env("XDG_DATA_HOME", &pasta)
            .env("LOCALAPPDATA", &pasta)
            .env("HOME", &pasta)
            .args([
                "--importar".as_ref(),
                pasta.join(arquivo).as_os_str(),
                pasta.join("bosco.db").as_os_str(),
            ])
            .output()?;
        assert!(!saida.status.success(), "{arquivo} passou");
        assert!(!saida.stderr.is_empty(), "{arquivo} sem mensagem");
        assert_eq!(banco.recarregar()?, &antes, "{arquivo} mudou o banco");
    }
    assert_eq!(banco.historico()?, [1]);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
