//! `bosco-mcp --importar <arquivo.json> <banco.db>`: troca o plano do banco num lote só.

use std::error::Error;
use std::path::PathBuf;
use std::process::Command;

use bosco_nucleo::banco::Banco;
use serde_json::{Value, json};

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

/// Os lembretes do plano, no JSON: os `vivos` e, depois deles, um apagado, que não conta.
fn com_lembretes(vivos: u32) -> Result<String, Box<dyn Error>> {
    let mut plano: Value = serde_json::from_str(&std::fs::read_to_string(FIXTURE)?)?;
    let lembretes = (1..=vivos + 1).map(|id| {
        let lembrete = json!({
            "texto": format!("Questão {id}"), "referencia": "", "materia": 1, "criado": "2027-01-04",
            "tipo": "Questao", "apagado": (id > vivos).then_some("2027-01-05"),
        });
        (id.to_string(), lembrete)
    });
    plano["lembretes"] = Value::Object(lembretes.collect());
    Ok(plano.to_string())
}

#[test]
fn a_mensagem_conta_os_lembretes_que_sairam_e_entraram() -> R {
    let (pasta, banco) = banco_com_exemplo("lembretes")?;
    drop(banco);
    // sem nenhum antes, depois dois entram; no fim os dois saem e nenhum entra
    for (arquivo, conteudo, frase) in [
        (
            "dois.json",
            com_lembretes(2)?,
            "(lote 2). Lembretes: saíram 0, entraram 2",
        ),
        (
            "tres.json",
            com_lembretes(3)?,
            "(lote 3). Lembretes: saíram 2, entraram 3",
        ),
        (
            "nenhum.json",
            std::fs::read_to_string(FIXTURE)?,
            "(lote 4). Lembretes: saíram 3, entraram 0",
        ),
    ] {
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
        let texto = String::from_utf8(saida.stdout)?;
        assert!(saida.status.success(), "{texto}{:?}", saida.stderr);
        assert!(texto.contains(frase), "{arquivo}: {texto}");
    }
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// O plano com uma categoria de simulado e `vivos` registros, mais um apagado, que não conta.
fn com_simulados(vivos: u32) -> Result<String, Box<dyn Error>> {
    let mut plano: Value = serde_json::from_str(&com_lembretes(0)?)?;
    plano["categorias_de_simulado"] = json!({
        "1": { "nome": "Listas", "formato": { "Inteira": { "questoes": 15, "meta": 40 } }, "apagada": null },
    });
    let simulados = (1..=vivos + 1).map(|id| {
        let simulado = json!({
            "categoria": 1, "prova": format!("Lista {id}"), "data": "2026-12-20", "minutos": null,
            "acertos": [], "apagado": (id > vivos).then_some("2027-01-05"),
        });
        (id.to_string(), simulado)
    });
    plano["simulados"] = Value::Object(simulados.collect());
    Ok(plano.to_string())
}

/// Importar troca também os simulados: a pessoa precisa saber que os dela saíram.
#[test]
fn a_mensagem_conta_os_simulados_que_sairam_e_entraram() -> R {
    let (pasta, banco) = banco_com_exemplo("simulados")?;
    drop(banco);
    for (arquivo, conteudo, frase) in [
        (
            "dois.json",
            com_simulados(2)?,
            "(lote 2). Simulados: saíram 0, entraram 2",
        ),
        (
            "nenhum.json",
            std::fs::read_to_string(FIXTURE)?,
            "(lote 3). Simulados: saíram 2, entraram 0",
        ),
    ] {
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
        let texto = String::from_utf8(saida.stdout)?;
        assert!(saida.status.success(), "{texto}{:?}", saida.stderr);
        assert!(texto.contains(frase), "{arquivo}: {texto}");
    }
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
