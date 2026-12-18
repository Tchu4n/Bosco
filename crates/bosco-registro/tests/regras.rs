//! Regras puras: de quem é o panic, onde fica a pasta e o nível do filtro.

use std::path::PathBuf;

use bosco_registro::{base_de_dados, eh_do_bosco, montar_com_nivel};

#[test]
fn so_o_codigo_do_bosco_tem_o_texto_do_panic_registrado() {
    assert!(eh_do_bosco("crates/bosco-nucleo/src/banco.rs"));
    assert!(eh_do_bosco("app/src-tauri/src/lib.rs"));
    // dependências e caminhos da máquina (com o nome do usuário) ficam de fora
    assert!(!eh_do_bosco(
        "/home/ana/.cargo/registry/src/x/tauri-2.13.1/src/app.rs"
    ));
    assert!(!eh_do_bosco(
        "C:\\Users\\ana\\.cargo\\registry\\src\\x\\tauri\\src\\app.rs"
    ));
    assert!(!eh_do_bosco("/rustc/abc123/library/core/src/option.rs"));
    assert!(!eh_do_bosco("src/lib.rs"));
}

#[test]
fn pasta_ignora_variavel_vazia_ou_relativa() {
    let caminho = |p: &str| Some(PathBuf::from(p).join("dev.bosco.estudos").join("logs"));
    // caminho absoluto no sistema que roda o teste ("/x" não é absoluto no Windows)
    let a = |p: &str| {
        if cfg!(windows) {
            format!("C:{p}")
        } else {
            p.to_owned()
        }
    };
    // Linux: XDG_DATA_HOME vale; vazio ou relativo cai para o HOME; HOME relativo ou ausente: nada
    assert_eq!(
        base_de_dados(false, None, Some(&a("/xdg")), Some(&a("/home/a"))),
        caminho(&a("/xdg"))
    );
    assert_eq!(
        base_de_dados(false, None, Some(""), Some(&a("/home/a"))),
        caminho(&a("/home/a/.local/share"))
    );
    assert_eq!(
        base_de_dados(false, None, Some("rel"), Some(&a("/home/a"))),
        caminho(&a("/home/a/.local/share"))
    );
    assert_eq!(base_de_dados(false, None, None, Some("rel")), None);
    assert_eq!(base_de_dados(false, None, None, None), None);
    // Windows: só LOCALAPPDATA, absoluto
    let abs = if cfg!(windows) { "C:\\L" } else { "/L" };
    assert_eq!(base_de_dados(true, Some(abs), None, None), caminho(abs));
    assert_eq!(base_de_dados(true, Some(""), None, None), None);
    assert_eq!(base_de_dados(true, Some("rel"), None, None), None);
}

#[test]
fn o_filtro_trava_o_rmcp_em_warn_mesmo_com_nivel_alto() -> Result<(), Box<dyn std::error::Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-registro-filtro-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    let dispatch = montar_com_nivel(&pasta, "bosco-mcp", Some("trace"))?;
    tracing::dispatcher::with_default(&dispatch, || {
        tracing::info!(target: "rmcp::service", "pedido com conteúdo");
        tracing::warn!(target: "rmcp::service", "aviso do rmcp");
        tracing::info!(target: "bosco_mcp", "passo nosso");
    });
    drop(dispatch);
    let nome = std::fs::read_dir(&pasta)?
        .next()
        .ok_or("sem arquivo")??
        .path();
    let texto = std::fs::read_to_string(nome)?;
    assert!(!texto.contains("pedido com conteúdo"), "{texto}");
    assert!(
        texto.contains("aviso do rmcp") && texto.contains("passo nosso"),
        "{texto}"
    );
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}
