//! Ponta a ponta sem a janela do Tauri: os comandos do app (IPC de teste) e um processo
//! `bosco-mcp` de verdade no mesmo arquivo. É o teste manual da tarefa 5, automatizado.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use serde_json::{Value, json};
use tauri::http::HeaderMap;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindow};

type R<T = ()> = Result<T, Box<dyn Error>>;

#[cfg(windows)]
const ORIGEM_DO_APP: &str = "http://tauri.localhost";
#[cfg(not(windows))]
const ORIGEM_DO_APP: &str = "tauri://localhost";

/// Uma segunda-feira dentro da fase do plano de exemplo.
const DIA: &str = "2027-01-11";

fn invocar(janela: &WebviewWindow<MockRuntime>, cmd: &str, args: Value) -> R<Value> {
    let pedido = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: ORIGEM_DO_APP.parse()?,
        body: InvokeBody::Json(args),
        headers: HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    let resposta = get_ipc_response(janela, pedido).map_err(|e| format!("{cmd} falhou: {e:?}"))?;
    Ok(resposta.deserialize()?)
}

fn fisica_hoje(janela: &WebviewWindow<MockRuntime>) -> R<Vec<String>> {
    let dia = invocar(janela, "hoje", json!({ "data": DIA }))?;
    Ok(dia
        .as_array()
        .ok_or("hoje não é lista")?
        .iter()
        .filter(|t| t["materia"] == "Física")
        .map(|t| t["nome"].as_str().unwrap_or_default().to_owned())
        .collect())
}

#[test]
fn ia_cria_dez_assuntos_e_o_app_desfaz() -> R {
    let pasta = std::env::temp_dir().join(format!("bosco-ponta-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");

    // o app abre o banco vazio e semeia o plano de exemplo
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(Mutex::new(bosco_app::preparar(&caminho)?))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    assert_eq!(fisica_hoje(&janela)?, Vec::<String>::new());
    let versao = invocar(&janela, "versao_dados", json!({}))?;

    // a IA, por outro processo, cria 10 assuntos de Física
    let nomes: Vec<String> = (1..=10).map(|i| format!("Física {i}")).collect();
    let pedidos = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":nomes,"blocos":1}}}),
    ];
    let mut mcp = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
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
    assert_ne!(invocar(&janela, "versao_dados", json!({}))?, versao);
    assert_eq!(fisica_hoje(&janela)?, ["Física 1"]);

    // Desfazer no app tira os 10 de uma vez (o lote da IA)
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(fisica_hoje(&janela)?, Vec::<String>::new());

    drop(janela);
    drop(app);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
