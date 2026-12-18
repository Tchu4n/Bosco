//! Gera os arquivos que a interface recebe do Rust, a cada `cargo test`. O CI falha se eles
//! mudarem sem estar no pull request (`git diff --exit-code`, A-03).

use std::error::Error;
use std::path::Path;

use bosco_nucleo::exemplo;
use bosco_nucleo::modelo::Estado;

#[test]
fn gera_bindings_ts() -> Result<(), Box<dyn Error>> {
    let destino = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts");
    bosco_app::construtor::<tauri::Wry>()
        .export(specta_typescript::Typescript::default(), &destino)?;
    assert!(std::fs::read_to_string(&destino)?.contains("hoje"));
    Ok(())
}

/// O plano de exemplo do núcleo, em JSON, para a página de exemplo do teste visual: os nomes
/// da tela Hoje saem de um lugar só (`bosco_nucleo::exemplo`).
#[test]
fn gera_semente_json() -> Result<(), Box<dyn Error>> {
    let mut plano = Estado::default();
    for op in exemplo::operacoes() {
        op.aplicar(&mut plano)?;
    }
    let destino = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/telas/semente.json");
    std::fs::write(&destino, serde_json::to_string_pretty(&plano)? + "\n")?;
    Ok(())
}
