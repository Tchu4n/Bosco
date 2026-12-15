//! A ponte entre a interface e o núcleo: comandos que só convertem e chamam `bosco_nucleo`.

use std::sync::Mutex;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::motor::{self, Encaixe};
use jiff::civil::Date;
use tauri::{Manager, Runtime, State};

/// O encaixe do plano gravado, de `data` em diante (A-14).
///
/// # Errors
/// O banco ficou inutilizável porque outro comando falhou no meio.
// O tauri-specta 2.0.0-rc.30 lê a assinatura do próprio `#[tauri::command]`, sem
// `#[specta::specta]`. Não é `pub` porque o Tauri não aceita comando público no `lib.rs`.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn hoje(data: Date, banco: State<'_, Mutex<Banco>>) -> Result<Encaixe, String> {
    let banco = banco
        .lock()
        .map_err(|_| "Não deu para ler o plano. Feche e abra o Bosco de novo.".to_string())?;
    Ok(motor::encaixar(banco.estado(), data))
}

/// Os comandos que a interface chama; também gera `app/src/bindings.ts`.
#[must_use]
pub fn construtor<R: Runtime>() -> tauri_specta::Builder<R> {
    tauri_specta::Builder::<R>::new().commands(tauri_specta::collect_commands![hoje])
}

/// Abre o banco na pasta de dados do app e mostra a janela.
///
/// # Errors
/// O banco não abriu, ou o Tauri não conseguiu criar a janela.
pub fn rodar() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .invoke_handler(construtor().invoke_handler())
        .setup(|app| {
            let pasta = app.path().app_data_dir()?;
            std::fs::create_dir_all(&pasta)?;
            app.manage(Mutex::new(Banco::abrir(&pasta.join("bosco.db"))?));
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
