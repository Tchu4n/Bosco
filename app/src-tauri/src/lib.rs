//! A ponte entre a interface e o núcleo: comandos que só convertem e chamam `bosco_nucleo`.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::motor::TarefaDoDia;
use jiff::civil::Date;
use tauri::{Manager, Runtime, State};

const TRAVADO: &str = "Não deu para ler o plano. Feche e abra o Bosco de novo.";

fn travar<'a>(banco: &'a State<'_, Mutex<Banco>>) -> Result<MutexGuard<'a, Banco>, String> {
    banco.lock().map_err(|_| TRAVADO.to_string())
}

// Os comandos não são `pub` porque o Tauri não aceita comando público no `lib.rs`, e levam
// `State` por valor porque o Tauri só entrega assim (`needless_pass_by_value`). O
// tauri-specta 2.0.0-rc.30 lê a assinatura do próprio `#[tauri::command]`.

/// As tarefas de `data`, relidas do banco (A-14).
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn hoje(data: Date, banco: State<'_, Mutex<Banco>>) -> Result<Vec<TarefaDoDia>, String> {
    travar(&banco)?.dia(data).map_err(|e| e.to_string())
}

/// Muda quando outra conexão (a IA pelo `bosco-mcp`) grava; a interface consulta a cada 500 ms
/// e só compara. Vai como texto porque o specta não exporta `i64` sem perda.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn versao_dados(banco: State<'_, Mutex<Banco>>) -> Result<String, String> {
    travar(&banco)?
        .versao_dados()
        .map(|v| v.to_string())
        .map_err(|e| e.to_string())
}

/// Desfaz o último passo do histórico, seja da pessoa ou da IA; `false` se não havia nada.
///
/// # Errors
/// O banco não pôde gravar; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desfazer(banco: State<'_, Mutex<Banco>>) -> Result<bool, String> {
    Ok(travar(&banco)?
        .desfazer()
        .map_err(|e| e.to_string())?
        .is_some())
}

/// Os comandos que a interface chama; também gera `app/src/bindings.ts`.
#[must_use]
pub fn construtor<R: Runtime>() -> tauri_specta::Builder<R> {
    tauri_specta::Builder::<R>::new().commands(tauri_specta::collect_commands![
        hoje,
        versao_dados,
        desfazer
    ])
}

/// Abre o banco e, se estiver vazio, grava o plano de exemplo da tela Hoje.
///
/// # Errors
/// O banco não abriu ou não gravou.
pub fn preparar(caminho: &Path) -> Result<Banco, Erro> {
    let mut banco = Banco::abrir(caminho)?;
    banco.semear_exemplo()?;
    Ok(banco)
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
            app.manage(Mutex::new(preparar(&pasta.join("bosco.db"))?));
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
