//! O hook de panic grava no mesmo formato (processo próprio: o registro é global). A escrita é direta: a
//! linha não fica presa numa fila, nem a de um erro depois de um panic contido. O filho sai por
//! `process::exit`, como o Tauri.

use std::error::Error;
use std::path::PathBuf;
use std::process::Command;

const FILHO: &str = "BOSCO_TESTE_PANICO_PASTA";

#[test]
fn filho_que_entra_em_panic_e_sai() {
    let Some(pasta) = std::env::var_os(FILHO).map(PathBuf::from) else {
        return; // rodando como teste comum: quem usa isto é o teste abaixo
    };
    assert!(bosco_registro::iniciar(&pasta, "app"));
    let _ = std::panic::catch_unwind(|| panic!("falha provocada"));
    // o panic foi contido (como o rmcp faz) e o processo segue vivo: o erro seguinte também grava
    tracing::error!("depois do panic");
    std::process::exit(0);
}

#[test]
fn panic_e_registrado_com_mensagem_e_local() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-registro-panico-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    for _ in 0..3 {
        let _ = std::fs::remove_dir_all(&pasta);
        let saida = Command::new(std::env::current_exe()?)
            .args(["--exact", "filho_que_entra_em_panic_e_sai", "--nocapture"])
            .env(FILHO, &pasta)
            .output()?;
        assert!(saida.status.success());
        let nome = std::fs::read_dir(&pasta)?
            .next()
            .ok_or("sem arquivo")??
            .path();
        let texto = std::fs::read_to_string(nome)?;
        let mut linhas = texto.lines();
        let v: serde_json::Value = serde_json::from_str(linhas.next().ok_or("vazio")?)?;
        let depois: serde_json::Value =
            serde_json::from_str(linhas.next().ok_or_else(|| texto.clone())?)?;
        assert_eq!(depois["message"], "depois do panic");
        assert_eq!(linhas.next(), None, "{texto}");
        assert_eq!(v["level"], "ERROR");
        assert_eq!(v["tipo"], "panic");
        assert_eq!(v["error"], "falha provocada");
        assert!(
            v["local"].as_str().is_some_and(|l| l.contains("panico.rs")),
            "{v}"
        );
    }
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}
