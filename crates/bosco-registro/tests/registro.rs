//! Formato, rotação e separação dos arquivos de registro, em pasta temporária.

use std::error::Error;
use std::path::PathBuf;

use bosco_registro::montar;

type R<T = ()> = Result<T, Box<dyn Error>>;

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("bosco-registro-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    p
}

fn arquivos(pasta: &PathBuf) -> R<Vec<String>> {
    let mut v: Vec<_> = std::fs::read_dir(pasta)?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    v.sort();
    Ok(v)
}

#[test]
fn erro_vira_uma_linha_json_com_os_campos_fixos() -> R {
    let pasta = pasta("formato");
    let dispatch = montar(&pasta, "app")?;
    tracing::dispatcher::with_default(&dispatch, || {
        tracing::error!(comando = "hoje", error = %"banco: disco cheio", "ler o dia");
        tracing::info!("abaixo do nível padrão");
    });
    drop(dispatch);
    let nome = arquivos(&pasta)?.pop().ok_or("sem arquivo")?;
    assert!(
        nome.starts_with("bosco-app.") && nome.ends_with("log"),
        "{nome}"
    );
    let texto = std::fs::read_to_string(pasta.join(nome))?;
    let linhas: Vec<_> = texto.lines().collect();
    assert_eq!(linhas.len(), 1, "{texto}");
    let v: serde_json::Value = serde_json::from_str(linhas[0])?;
    assert_eq!(v["level"], "ERROR");
    assert_eq!(v["message"], "ler o dia");
    assert_eq!(v["error"], "banco: disco cheio");
    assert_eq!(v["comando"], "hoje");
    assert_eq!(v["programa"], "app");
    assert_eq!(v["app_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(v["os"], std::env::consts::OS);
    assert!(v["target"].is_string());
    let hora = v["timestamp"].as_str().ok_or("sem timestamp")?;
    assert!(hora.contains('T') && hora.ends_with('Z'), "{hora}");
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}

#[test]
fn rotacao_guarda_no_maximo_7_arquivos_e_nao_toca_no_outro_programa() -> R {
    let pasta = pasta("rotacao");
    std::fs::create_dir_all(&pasta)?;
    for dia in 1..=10 {
        std::fs::write(pasta.join(format!("bosco-app.2020-01-{dia:02}.log")), "")?;
        std::fs::write(pasta.join(format!("bosco-mcp.2020-01-{dia:02}.log")), "")?;
    }
    let dispatch = montar(&pasta, "app")?;
    tracing::dispatcher::with_default(&dispatch, || tracing::error!("x"));
    drop(dispatch);
    let nomes = arquivos(&pasta)?;
    let do_app = nomes.iter().filter(|n| n.starts_with("bosco-app.")).count();
    let do_mcp = nomes.iter().filter(|n| n.starts_with("bosco-mcp.")).count();
    assert_eq!((do_app, do_mcp), (7, 10), "{nomes:?}");
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}
