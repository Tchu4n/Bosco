//! O registro de erros do conector: acha o arquivo na pasta certa e nunca leva o conteúdo da pessoa.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

type R<T = ()> = Result<T, Box<dyn Error>>;

const PEDIDOS: [&str; 3] = [
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}"#,
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"listar_assuntos","arguments":{"materia":"Alquimia Secreta"}}}"#,
];

fn pasta(nome: &str) -> R<PathBuf> {
    let p = std::env::temp_dir().join(format!("bosco-mcp-registro-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

/// O conector com a pasta de dados do sistema apontada para `casa`.
fn conector(casa: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"));
    c.env("XDG_DATA_HOME", casa)
        .env("LOCALAPPDATA", casa)
        .env("HOME", casa);
    c
}

/// As linhas do registro do conector (um arquivo só) e o texto inteiro dele.
fn registro(casa: &Path) -> R<(Vec<Value>, String)> {
    let logs = casa.join("dev.bosco.estudos").join("logs");
    let arquivo = std::fs::read_dir(logs)?
        .next()
        .ok_or("sem arquivo de registro")??
        .path();
    let nome = arquivo
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("sem nome")?
        .to_owned();
    assert!(
        nome.starts_with("bosco-mcp.") && nome.ends_with("log"),
        "{nome}"
    );
    let texto = std::fs::read_to_string(arquivo)?;
    let linhas = texto
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    Ok((linhas, texto))
}

#[test]
fn ferramenta_com_materia_inexistente_registra_sem_o_nome_pedido() -> R {
    let casa = pasta("ferramenta")?;
    let banco = casa.join("bosco.db");
    bosco_nucleo::banco::Banco::abrir(&banco)?;
    let mut mcp = conector(&casa)
        .arg(&banco)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut entrada = mcp.stdin.take().ok_or("sem stdin")?;
    for pedido in PEDIDOS {
        writeln!(entrada, "{pedido}")?;
    }
    let mut resposta = None;
    for linha in BufReader::new(mcp.stdout.take().ok_or("sem stdout")?).lines() {
        let linha = linha?;
        if linha.contains(r#""id":2"#) {
            resposta = Some(linha);
            break;
        }
    }
    drop(entrada);
    assert!(mcp.wait()?.success());
    // a IA continua recebendo a mensagem completa
    assert!(resposta.ok_or("sem resposta")?.contains("Alquimia Secreta"));

    let (linhas, texto) = registro(&casa)?;
    assert!(
        !texto.contains("Alquimia") && !texto.contains("Secreta"),
        "{texto}"
    );
    assert!(!texto.contains("bosco.db"), "{texto}");
    let v = linhas
        .iter()
        .find(|v| v["ferramenta"] == "listar_assuntos")
        .ok_or(texto)?;
    assert_eq!(v["level"], "ERROR");
    assert_eq!(v["tipo"], "materia_nao_encontrada");
    assert_eq!(v["error"], "materia_nao_encontrada");
    assert_eq!(v["programa"], "bosco-mcp");
    for campo in [
        "timestamp",
        "target",
        "message",
        "error_debug",
        "app_version",
        "os",
    ] {
        assert!(v[campo].is_string(), "{campo} em {v}");
    }
    let _ = std::fs::remove_dir_all(casa);
    Ok(())
}

#[test]
fn importar_com_arquivo_invalido_registra_sem_caminho_nem_conteudo() -> R {
    let casa = pasta("importar")?;
    let arquivo = casa.join("plano-secreto.json");
    std::fs::write(&arquivo, r#"{"materias": "Alquimia Secreta""#)?;
    let saida = conector(&casa)
        .arg("--importar")
        .arg(&arquivo)
        .arg(casa.join("bosco.db"))
        .output()?;
    assert!(!saida.status.success());
    let (linhas, texto) = registro(&casa)?;
    let caminho = casa.to_string_lossy();
    assert!(
        !texto.contains("Alquimia") && !texto.contains("secreto") && !texto.contains(&*caminho),
        "{texto}"
    );
    let v = linhas
        .iter()
        .find(|v| v["ferramenta"] == "--importar")
        .ok_or(texto)?;
    assert_eq!(v["level"], "ERROR");
    assert_eq!(v["tipo"], "json");
    let _ = std::fs::remove_dir_all(casa);
    Ok(())
}

#[test]
fn servir_registra_banco_que_nao_abre_sem_o_caminho() -> R {
    let casa = pasta("servir-banco")?;
    // uma pasta no lugar do arquivo do banco
    let banco = casa.join("minha-pasta-secreta");
    std::fs::create_dir_all(&banco)?;
    let saida = conector(&casa).arg(&banco).stdin(Stdio::null()).output()?;
    assert!(!saida.status.success());
    let (linhas, texto) = registro(&casa)?;
    assert!(
        !texto.contains("secreta") && !texto.contains(&*casa.to_string_lossy()),
        "{texto}"
    );
    let v = linhas
        .iter()
        .find(|v| v["ferramenta"] == "servir")
        .ok_or(texto)?;
    assert_eq!(v["level"], "ERROR");
    assert_eq!(v["tipo"], "sqlite");
    let _ = std::fs::remove_dir_all(casa);
    Ok(())
}

#[test]
fn servir_registra_falha_do_transporte() -> R {
    let casa = pasta("servir-transporte")?;
    let banco = casa.join("bosco.db");
    bosco_nucleo::banco::Banco::abrir(&banco)?;
    // a entrada fecha antes de o cliente se apresentar
    let saida = conector(&casa).arg(&banco).stdin(Stdio::null()).output()?;
    assert!(!saida.status.success());
    let (linhas, texto) = registro(&casa)?;
    let v = linhas
        .iter()
        .find(|v| v["ferramenta"] == "servir")
        .ok_or(texto)?;
    assert_eq!(v["level"], "ERROR");
    assert_eq!(v["tipo"], "transporte");
    let _ = std::fs::remove_dir_all(casa);
    Ok(())
}
