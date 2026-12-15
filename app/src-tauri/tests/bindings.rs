//! Gera `app/src/bindings.ts` a cada `cargo test`; o CI falha se o arquivo mudar sem estar
//! no pull request (`git diff --exit-code app/src/bindings.ts`, A-03).

use std::error::Error;

#[test]
fn gera_bindings_ts() -> Result<(), Box<dyn Error>> {
    let destino = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts");
    bosco_app::construtor::<tauri::Wry>()
        .export(specta_typescript::Typescript::default(), &destino)?;
    assert!(std::fs::read_to_string(&destino)?.contains("hoje"));
    Ok(())
}
