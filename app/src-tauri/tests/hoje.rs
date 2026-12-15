//! O comando `hoje` chamado pelo IPC do Tauri (runtime de teste), com um banco temporário.

use std::error::Error;
use std::sync::Mutex;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{Assunto, AssuntoId, Materia, MateriaId, Tarefa};
use bosco_nucleo::motor::encaixar;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use jiff::civil::date;
use serde_json::json;
use tauri::WebviewUrl;
use tauri::http::HeaderMap;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;

// A origem que o Tauri trata como o próprio app (só ela chama comandos do app).
#[cfg(windows)]
const ORIGEM_DO_APP: &str = "http://tauri.localhost";
#[cfg(not(windows))]
const ORIGEM_DO_APP: &str = "tauri://localhost";

#[test]
fn hoje_devolve_o_encaixe_do_banco() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-app-hoje-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut banco = Banco::abrir(&pasta.join("bosco.db"))?;
    let feita = Tarefa {
        dia: date(2026, 1, 12),
        bloco: 0,
        assunto: AssuntoId(1),
        parte: 1,
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![
            Operacao::CriarMateria(
                MateriaId(1),
                Materia {
                    nome: "Matemática".into(),
                },
            ),
            Operacao::CriarAssunto(Assunto {
                id: AssuntoId(1),
                materia: MateriaId(1),
                nome: "Razão e proporção".into(),
                blocos: 1,
                adiamentos: 0,
            }),
            Operacao::MarcarFeita(feita),
        ],
    })?;

    // O comando só converte: a resposta é o encaixe do núcleo, serializado.
    let esperado = serde_json::to_value(encaixar(banco.estado(), date(2026, 1, 12)))?;
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(Mutex::new(banco))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    let resposta = get_ipc_response(
        &janela,
        InvokeRequest {
            cmd: "hoje".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: ORIGEM_DO_APP.parse()?,
            body: InvokeBody::Json(json!({ "data": "2026-01-12" })),
            headers: HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
    )
    .map_err(|e| format!("o comando falhou: {e:?}"))?;

    let encaixe: serde_json::Value = resposta.deserialize()?;
    assert_eq!(
        encaixe["tarefas"],
        json!([{ "dia": "2026-01-12", "bloco": 0, "assunto": 1, "parte": 1 }])
    );
    assert_eq!(encaixe, esperado);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
