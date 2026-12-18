//! A ponte entre a interface e o núcleo: comandos que só convertem e chamam `bosco_nucleo`.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::motor::TarefaDoDia;
use jiff::civil::Date;
use tauri::{Manager, Runtime, State};

const TRAVADO: &str = "Não deu para ler o plano. Feche e abra o Bosco de novo.";

fn travar<'a>(
    comando: &str,
    banco: &'a State<'_, Mutex<Banco>>,
) -> Result<MutexGuard<'a, Banco>, String> {
    banco.lock().map_err(|_| {
        tracing::error!(
            comando,
            tipo = "mutex_envenenado",
            error = "o banco ficou travado por uma falha anterior",
            error_debug = "PoisonError",
            "pegar o banco"
        );
        TRAVADO.to_string()
    })
}

/// Registra o erro de um comando, uma vez só e sem o conteúdo da pessoa (só o tipo e o texto
/// técnico de `Erro::detalhe`), e devolve o texto que já ia para a tela.
fn registrar(comando: &str, o_que: &str, e: &Erro) -> String {
    tracing::error!(
        comando,
        tipo = e.tipo(),
        error = %e.detalhe(),
        error_debug = %e.detalhe_debug(),
        "{o_que}"
    );
    e.to_string()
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
    travar("hoje", &banco)?
        .dia(data)
        .map_err(|e| registrar("hoje", "ler o dia", &e))
}

/// Muda quando outra conexão (a IA pelo `bosco-mcp`) grava; a interface consulta a cada 500 ms
/// e só compara. Vai como texto porque o specta não exporta `i64` sem perda.
///
/// # Errors
/// O banco não pôde ser lido.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn versao_dados(banco: State<'_, Mutex<Banco>>) -> Result<String, String> {
    travar("versao_dados", &banco)?
        .versao_dados()
        .map(|v| v.to_string())
        .map_err(|e| registrar("versao_dados", "ler a versão dos dados", &e))
}

/// Desfaz o último passo do histórico, seja da pessoa ou da IA; `false` se não havia nada.
///
/// # Errors
/// O banco não pôde gravar; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn desfazer(banco: State<'_, Mutex<Banco>>) -> Result<bool, String> {
    Ok(travar("desfazer", &banco)?
        .desfazer()
        .map_err(|e| registrar("desfazer", "desfazer o último passo", &e))?
        .is_some())
}

/// Refaz o último lote desfeito; `false` se não havia nada.
///
/// # Errors
/// O banco não pôde gravar; nada muda.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // o Tauri só entrega o `State` por valor
fn refazer(banco: State<'_, Mutex<Banco>>) -> Result<bool, String> {
    Ok(travar("refazer", &banco)?
        .refazer()
        .map_err(|e| registrar("refazer", "refazer o último passo", &e))?
        .is_some())
}

/// Os comandos que a interface chama; também gera `app/src/bindings.ts`.
#[must_use]
pub fn construtor<R: Runtime>() -> tauri_specta::Builder<R> {
    tauri_specta::Builder::<R>::new().commands(tauri_specta::collect_commands![
        hoje,
        versao_dados,
        desfazer,
        refazer
    ])
}

/// Abre o banco e, se nunca teve operação, grava o plano de exemplo da tela Hoje.
///
/// # Errors
/// O banco não abriu ou não gravou.
pub fn preparar(caminho: &Path) -> Result<Banco, Erro> {
    let mut banco = Banco::abrir(caminho)?;
    banco.semear_exemplo()?;
    Ok(banco)
}

/// `preparar` para o setup: registra o erro (uma vez só) e devolve só o texto sem conteúdo da
/// pessoa. O Tauri repete o erro do setup num panic, e um `Erro` com `Display` completo (o do
/// JSON, por exemplo) pode trazer nomes do plano.
///
/// # Errors
/// O banco não abriu ou não gravou.
pub fn abrir(caminho: &Path) -> Result<Banco, String> {
    preparar(caminho).map_err(|e| {
        registrar("abrir", "abrir o banco", &e);
        e.detalhe()
    })
}

/// Cria a pasta (e as de cima). Registra a falha e devolve só o texto do erro do sistema, que
/// não leva o caminho.
///
/// # Errors
/// A pasta não pôde ser criada.
pub fn criar_pasta(pasta: &Path) -> Result<(), String> {
    std::fs::create_dir_all(pasta).map_err(|e| {
        tracing::error!(comando = "criar_pasta", tipo = "io", error = %e, error_debug = ?e.kind(), "criar a pasta de dados");
        e.to_string()
    })
}

/// Abre o banco na pasta de dados do app e mostra a janela.
///
/// # Errors
/// O banco não abriu, ou o Tauri não conseguiu criar a janela.
pub fn rodar() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .invoke_handler(construtor().invoke_handler())
        .setup(|app| {
            // sem registro o app abre do mesmo jeito
            if let Ok(logs) = app.path().app_log_dir() {
                let _ = bosco_registro::iniciar(&logs, "app");
            }
            // o Tauri repete o erro do setup num panic: só texto sem caminho
            let pasta = app.path().app_data_dir().map_err(|_| {
                tracing::error!(
                    comando = "pasta_de_dados",
                    tipo = "tauri",
                    error = "sem pasta de dados do app",
                    error_debug = "app_data_dir",
                    "achar a pasta de dados"
                );
                "sem pasta de dados do app".to_owned()
            })?;
            criar_pasta(&pasta)?;
            app.manage(Mutex::new(abrir(&pasta.join("bosco.db"))?));
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
