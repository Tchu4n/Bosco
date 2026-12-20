//! Ponta a ponta sem Tauri: o núcleo (o que os comandos do app chamam) e um processo
//! `bosco-mcp` de verdade no mesmo arquivo. É o teste manual da tarefa 5, automatizado.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use bosco_nucleo::banco::Banco;
use serde_json::json;

type R<T = ()> = Result<T, Box<dyn Error>>;

/// Uma segunda-feira dentro da fase do plano de exemplo.
const AGORA: &str = "2027-01-11T07:00:00";

/// Os nomes de Física no dia, como o comando `hoje` do app os lê (`Banco::hoje`).
fn fisica_hoje(banco: &mut Banco) -> R<Vec<String>> {
    Ok(banco
        .hoje(AGORA.parse()?)?
        .blocos
        .into_iter()
        .flat_map(|b| b.tarefas)
        .filter(|t| t.materia == "Física")
        .map(|t| t.nome)
        .collect())
}

#[test]
fn ia_cria_dez_assuntos_e_o_app_desfaz() -> R {
    let pasta = std::env::temp_dir().join(format!("bosco-ponta-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");

    // o app abre o banco vazio e semeia o plano de exemplo
    let mut banco = Banco::abrir(&caminho)?;
    banco.semear_exemplo()?;
    assert_eq!(fisica_hoje(&mut banco)?, Vec::<String>::new());
    let versao = banco.versao_dados()?;

    // a IA, por outro processo, cria 10 assuntos de Física
    let nomes: Vec<String> = (1..=10).map(|i| format!("Física {i}")).collect();
    let pedidos = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":nomes,"blocos":1}}}),
    ];
    let mut mcp = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .env("XDG_DATA_HOME", &pasta)
        .env("LOCALAPPDATA", &pasta)
        .env("HOME", &pasta)
        .arg(&caminho)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut entrada = mcp.stdin.take().ok_or("sem stdin")?;
    for pedido in &pedidos {
        writeln!(entrada, "{pedido}")?;
    }
    let resposta = BufReader::new(mcp.stdout.take().ok_or("sem stdout")?)
        .lines()
        .find(|l| l.as_ref().is_ok_and(|l| l.contains(r#""id":2"#)))
        .ok_or("sem resposta ao criar_assuntos")??;
    drop(entrada);
    assert!(mcp.wait()?.success());
    assert!(!resposta.contains(r#""isError":true"#), "{resposta}");

    // a interface vê a versão mudar e relê o dia: o 1º assunto de Física está na Tarde de hoje
    assert_ne!(banco.versao_dados()?, versao);
    assert_eq!(fisica_hoje(&mut banco)?, ["Física 1"]);

    // Desfazer no app tira os 10 de uma vez (o lote da IA)
    assert!(banco.desfazer()?.is_some());
    assert_eq!(fisica_hoje(&mut banco)?, Vec::<String>::new());

    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
