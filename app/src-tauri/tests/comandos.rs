//! Os comandos chamados pelo IPC do Tauri (runtime de teste, sem janela), com banco temporário.

use std::error::Error;
use std::path::PathBuf;
use std::sync::Mutex;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::motor;
use bosco_nucleo::operacoes::Autor;
use jiff::civil::date;
use serde_json::{Value, json};
use tauri::http::HeaderMap;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{App, WebviewUrl, WebviewWindow};

type R<T = ()> = Result<T, Box<dyn Error>>;

// A origem que o Tauri trata como o próprio app (só ela chama comandos do app).
#[cfg(windows)]
const ORIGEM_DO_APP: &str = "http://tauri.localhost";
#[cfg(not(windows))]
const ORIGEM_DO_APP: &str = "tauri://localhost";

fn banco(nome: &str) -> R<(PathBuf, Banco)> {
    let pasta = std::env::temp_dir().join(format!("bosco-app-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    let mut banco = bosco_app::preparar(&caminho)?;
    banco.semear_exemplo()?;
    Ok((caminho, banco))
}

fn app(banco: Banco) -> R<(App<MockRuntime>, WebviewWindow<MockRuntime>)> {
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(Mutex::new(banco))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    Ok((app, janela))
}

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

#[test]
fn banco_novo_comeca_vazio() -> R {
    let pasta = std::env::temp_dir().join(format!("bosco-app-vazio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    // decisão do dono (2026-12-18): o app instalado começa sem plano nenhum
    let (_app, janela) = app(bosco_app::preparar(&pasta.join("bosco.db"))?)?;
    assert_eq!(
        invocar(&janela, "hoje", json!({ "data": "2027-01-11" }))?,
        json!([])
    );
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(false));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn hoje_devolve_o_dia_do_banco() -> R {
    let (caminho, banco) = banco("hoje")?;
    // o comando só converte: a resposta é o dia do núcleo, serializado
    let esperado = serde_json::to_value(motor::dia(banco.estado(), date(2027, 1, 11)))?;
    let (_app, janela) = app(banco)?;
    let dia = invocar(&janela, "hoje", json!({ "data": "2027-01-11" }))?;
    assert_eq!(dia, esperado);
    assert_eq!(dia[0]["nome"], "Razão e proporção — aulas 1 a 4");
    let _ = std::fs::remove_dir_all(caminho.parent().ok_or("sem pasta")?);
    Ok(())
}

#[test]
fn versao_dados_muda_com_escrita_de_fora() -> R {
    let (caminho, banco) = banco("versao")?;
    let (_app, janela) = app(banco)?;
    let antes = invocar(&janela, "versao_dados", json!({}))?;
    assert_eq!(invocar(&janela, "versao_dados", json!({}))?, antes);
    // outra conexão (o bosco-mcp) grava no mesmo arquivo
    Banco::abrir(&caminho)?.criar_assuntos(Autor::IaMcp, "Física", vec!["Óptica".into()], 1)?;
    assert_ne!(invocar(&janela, "versao_dados", json!({}))?, antes);
    let _ = std::fs::remove_dir_all(caminho.parent().ok_or("sem pasta")?);
    Ok(())
}

#[test]
fn desfazer_desfaz_o_ultimo_lote_mesmo_de_fora() -> R {
    let (caminho, banco) = banco("desfazer")?;
    let (_app, janela) = app(banco)?;
    Banco::abrir(&caminho)?.criar_assuntos(Autor::IaMcp, "Física", vec!["Óptica".into()], 1)?;
    let tem_fisica = |dia: &Value| {
        dia.as_array()
            .is_some_and(|ts| ts.iter().any(|t| t["materia"] == "Física"))
    };
    assert!(tem_fisica(&invocar(
        &janela,
        "hoje",
        json!({ "data": "2027-01-11" })
    )?));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert!(!tem_fisica(&invocar(
        &janela,
        "hoje",
        json!({ "data": "2027-01-11" })
    )?));
    // o lote da semente também se desfaz; depois, nada a desfazer
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(false));
    let _ = std::fs::remove_dir_all(caminho.parent().ok_or("sem pasta")?);
    Ok(())
}

#[test]
fn refazer_devolve_o_lote_desfeito() -> R {
    let (caminho, banco) = banco("refazer")?;
    let (_app, janela) = app(banco)?;
    let dia = || invocar(&janela, "hoje", json!({ "data": "2027-01-11" }));
    let antes = dia()?;
    // nada desfeito ainda: nada a refazer
    assert_eq!(invocar(&janela, "refazer", json!({}))?, json!(false));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_ne!(dia()?, antes);
    assert_eq!(invocar(&janela, "refazer", json!({}))?, json!(true));
    assert_eq!(dia()?, antes);
    let _ = std::fs::remove_dir_all(caminho.parent().ok_or("sem pasta")?);
    Ok(())
}
