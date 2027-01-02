//! Um comando que falha grava uma linha de registro útil e sem o conteúdo da pessoa.
//! Fica num arquivo só: o registro é global do processo.

use std::error::Error;

use bosco_nucleo::banco::Banco;
use bosco_nucleo::operacoes::Autor;
use serde_json::Value;
use std::path::Path;
use tauri::Manager;
use tauri::http::HeaderMap;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindow};

#[cfg(windows)]
const ORIGEM_DO_APP: &str = "http://tauri.localhost";
#[cfg(not(windows))]
const ORIGEM_DO_APP: &str = "tauri://localhost";

fn chamar(janela: &WebviewWindow<MockRuntime>, cmd: &str, args: Value) -> Result<(), String> {
    let pedido = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: ORIGEM_DO_APP.parse().map_err(|e| format!("{e}"))?,
        body: InvokeBody::Json(args),
        headers: HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(janela, pedido)
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

/// Troca `de` por `para` (do mesmo tamanho) nos bytes do arquivo do banco; devolve quantas vezes.
/// Só vale com o banco fechado (sem o arquivo `-wal` pendente).
/// O banco com o plano de exemplo, que tem nomes de matéria e assunto.
fn semeado(caminho: &Path) -> Result<Banco, Box<dyn Error>> {
    let mut banco = bosco_app::preparar(caminho)?;
    banco.semear_exemplo()?;
    Ok(banco)
}

fn remendar(arquivo: &Path, de: &str, para: &str) -> Result<usize, Box<dyn Error>> {
    assert_eq!(de.len(), para.len());
    let mut bytes = std::fs::read(arquivo)?;
    let (de, para) = (de.as_bytes(), para.as_bytes());
    let mut n = 0;
    for i in 0..bytes.len().saturating_sub(de.len()) {
        if &bytes[i..i + de.len()] == de {
            bytes[i..i + de.len()].copy_from_slice(para);
            n += 1;
        }
    }
    std::fs::write(arquivo, bytes)?;
    Ok(n)
}

fn linha_de_erro_completa(v: &Value) {
    assert_eq!(v["level"], "ERROR");
    assert_eq!(v["programa"], "app");
    for campo in [
        "timestamp",
        "target",
        "message",
        "error",
        "error_debug",
        "app_version",
    ] {
        assert!(v[campo].is_string(), "{campo} em {v}");
    }
}

/// A quinta já é dia normal: nada mudaria, e a recusa `lote_vazio` não é falha.
fn recusar_lote_vazio(janela: &WebviewWindow<MockRuntime>) -> Result<(), Box<dyn Error>> {
    let vazio = chamar(
        janela,
        "mudar_semana",
        serde_json::json!({
            "mudanca": { "TipoDoDia": { "dia": "2027-01-14", "tipo": "Normal" } },
            "agora": "2027-01-11T08:00:00",
        }),
    )
    .err()
    .ok_or("deveria recusar")?;
    assert!(vazio.contains("lote_vazio"), "{vazio}");
    Ok(())
}

/// Recusa do dia a dia não é falha: desses comandos, só o assunto que não existe deixa erro.
fn sem_erro_de_recusa(linhas: &[Value], texto: &str) {
    let recusam = [
        "mudar_semana",
        "mudar_fila",
        "desfazer_lote",
        "dia_livre",
        "planejar_dia",
        "salvar_lembrete",
        "marcar_lembrete",
        "desmarcar_lembrete",
        "apagar_lembrete",
        "salvar_categoria",
        "responder_revisao",
        "desmarcar_revisao",
        "definir_intervalos",
        "salvar_simulado",
        "apagar_simulado",
        "salvar_categoria_de_simulado",
        "apagar_categoria_de_simulado",
        "usar_categorias_do_enem",
    ];
    let erro = linhas.iter().find(|v| {
        v["level"] == "ERROR"
            && v["tipo"] != "assunto_inexistente"
            && recusam.iter().any(|c| v["comando"] == *c)
    });
    assert!(erro.is_none(), "{texto}");
}

/// As recusas do dia a dia da tela Configuração (o registro delas é conferido no fim).
fn recusar_na_fila(pasta: &Path) -> Result<(), Box<dyn Error>> {
    let mut banco = bosco_app::preparar(&pasta.join("fila.db"))?;
    banco.importar(
        Autor::Pessoa,
        serde_json::from_str(include_str!(
            "../../../crates/bosco-nucleo/tests/fixtures/semana.json"
        ))?,
    )?;
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(bosco_app::Dados::novo(banco, pasta.to_path_buf()))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    // segunda 04/01/2027, o primeiro dia do plano
    let agora = "2027-01-04T05:00:00";
    let mudar = |mudanca: Value, agora: &str| {
        chamar(
            &janela,
            "mudar_fila",
            serde_json::json!({ "mudanca": mudanca, "agora": agora }),
        )
    };
    let recusada = |r: Result<(), String>, codigo: &str| {
        assert!(
            r.as_ref().is_err_and(|e| e.contains(codigo)),
            "{codigo}: {r:?}"
        );
    };
    let mover = serde_json::json!({ "Mover": { "assunto": 1003, "lugar": "Comeco" } });
    recusada(mudar(mover, "2027-01-05T08:00:00"), "ontem_sem_resposta");
    let desfazer = serde_json::json!({ "lote": 999, "agora": agora });
    recusada(chamar(&janela, "desfazer_lote", desfazer), "nao_desfaz");
    let editar = |blocos: u8| {
        serde_json::json!({ "Editar": {
            "assunto": 1001, "lugar": null,
            "dados": { "nome": "Um", "materia": 1, "tipo": "Aula", "blocos": blocos },
        } })
    };
    mudar(editar(3), agora)?;
    let t = serde_json::json!({ "dia": "2027-01-04", "bloco": 0, "assunto": 1001, "parte": 2 });
    chamar(
        &janela,
        "marcar_feita",
        serde_json::json!({ "t": t, "agora": agora }),
    )?;
    let apagar = serde_json::json!({ "Apagar": { "assunto": 1001 } });
    recusada(mudar(apagar, agora), "assunto_com_parte_feita");
    recusada(mudar(editar(1), agora), "blocos_abaixo_do_feito");
    // "Estudar neste dia": a escolha que deixou de valer com a janela aberta
    let dia = |dia: &str| {
        serde_json::json!({
            "dia": dia, "agora": agora, "escolhas": [{ "bloco": 0, "assunto": 9999 }],
        })
    };
    let planejar = chamar(&janela, "planejar_dia", dia("2027-01-10"));
    recusada(planejar, "escolha_nao_vale");
    let abrir = chamar(&janela, "dia_livre", dia("2027-01-11"));
    recusada(abrir, "dia_nao_trocavel");
    let planejar = chamar(&janela, "planejar_dia", dia("2027-01-11"));
    recusada(planejar, "dia_nao_trocavel");
    // falha de verdade continua no registro (conferida no fim)
    let sumido = serde_json::json!({ "Apagar": { "assunto": 9999 } });
    recusada(mudar(sumido, agora), "assunto_inexistente");
    Ok(())
}

/// As recusas de Pendências, com o texto da pessoa em cada pedido. A matéria apagada e a categoria
/// desfeita noutro lugar, com a janela aberta, também são recusa comum.
fn recusar_lembretes(janela: &WebviewWindow<MockRuntime>) -> Result<(), Box<dyn Error>> {
    let agora = "2027-01-11T08:00:00";
    let salvar = |materia: Value, categoria: u32, texto: &str| {
        let tipo = serde_json::json!({ "Tarefa": {
            "categoria": categoria, "desde": "2027-01-11", "repete": "Nao", "ate": null,
        } });
        let dados = serde_json::json!({
            "texto": texto, "referencia": "SegredoDoLink", "materia": materia, "tipo": tipo,
        });
        let args = serde_json::json!({ "mostrado": null, "dados": dados, "agora": agora });
        chamar(janela, "salvar_lembrete", args)
    };
    let recusada = |r: Result<(), String>, codigo: &str| {
        assert!(
            r.as_ref().is_err_and(|e| e.contains(codigo)),
            "{codigo}: {r:?}"
        );
    };
    let categoria = |id: Value, nome: &str| {
        let categoria = serde_json::json!({ "nome": nome, "icone": "star" });
        let args = serde_json::json!({ "id": id, "categoria": categoria });
        chamar(janela, "salvar_categoria", args)
    };
    categoria(Value::Null, "SegredoDaCategoria")?;
    recusada(
        categoria(Value::Null, "SegredoDaCategoria"),
        "nome_de_categoria_repetido",
    );
    recusada(
        categoria(999.into(), "SegredoDaCategoria"),
        "categoria_inexistente",
    );
    salvar(Value::Null, 1, "SegredoDoLembrete")?;
    recusada(
        salvar(999.into(), 1, "SegredoDoLembrete"),
        "materia_inexistente",
    );
    recusada(
        salvar(Value::Null, 999, "SegredoDoLembrete"),
        "categoria_inexistente",
    );
    let longo = "SegredoDoLembrete".repeat(20);
    recusada(salvar(Value::Null, 1, &longo), "texto_de_lembrete_invalido");
    // a vez que não é a da linha
    let marcar =
        serde_json::json!({ "id": 1, "vez": "2027-01-01", "errou": false, "agora": agora });
    recusada(chamar(janela, "marcar_lembrete", marcar), "lembrete_mudou");
    // a que não está marcada, e o lembrete que não existe
    let desmarcar = serde_json::json!({ "id": 1, "vez": "2027-01-11", "agora": agora });
    recusada(
        chamar(janela, "desmarcar_lembrete", desmarcar),
        "lembrete_mudou",
    );
    let apagar = serde_json::json!({ "id": 999, "agora": agora });
    recusada(chamar(janela, "apagar_lembrete", apagar), "lembrete_mudou");
    Ok(())
}

/// As recusas da revisão: a linha que mudou noutro lugar e os intervalos fora da regra.
fn recusar_revisoes(janela: &WebviewWindow<MockRuntime>) {
    let dia = "2027-01-11";
    let agora = "2027-01-11T08:00:00";
    let responder = serde_json::json!({
        "assunto": 999, "resposta": "Revisou", "visto": dia, "agora": agora,
    });
    let desmarcar = serde_json::json!({ "assunto": 999, "dia": dia, "agora": agora });
    let definir = serde_json::json!({ "intervalos": [0] });
    for (comando, args, codigo) in [
        ("responder_revisao", responder, "revisao_mudou"),
        ("desmarcar_revisao", desmarcar, "revisao_mudou"),
        ("definir_intervalos", definir, "intervalos_invalidos"),
    ] {
        let r = chamar(janela, comando, args);
        let recusou = r.as_ref().is_err_and(|e| e.contains(codigo));
        assert!(recusou, "{comando}: {r:?}");
    }
}

/// As recusas dos simulados, com o nome da prova ou da categoria em cada pedido que leva um.
fn recusar_simulados(janela: &WebviewWindow<MockRuntime>) -> Result<(), Box<dyn Error>> {
    let agora = "2027-01-11T08:00:00";
    let area = |id: u8, questoes: u16| serde_json::json!([{ "id": id, "nome": "SegredoDaArea", "cor": "materia/mat", "questoes": questoes }]);
    let categoria = |nome: &str, formato: Value| {
        let categoria = serde_json::json!({ "nome": nome, "formato": formato, "apagada": null });
        serde_json::json!({ "mostrada": null, "categoria": categoria })
    };
    let areas = |id, questoes| serde_json::json!({ "Areas": area(id, questoes) });
    let inteira = |meta: u16| serde_json::json!({ "Inteira": { "questoes": 15, "meta": meta } });
    let registro = |categoria: u32, prova: &str, data: &str, minutos: u16, certas: u16| {
        let acertos = serde_json::json!([{ "area": 1, "certas": certas, "questoes": 45 }]);
        let dados = serde_json::json!({
            "categoria": categoria, "prova": prova, "data": data, "minutos": minutos, "acertos": acertos,
        });
        serde_json::json!({ "mostrado": null, "dados": dados, "agora": agora })
    };
    let (prova, dia) = ("SegredoDaProva", "2027-01-11");
    let nome = "SegredoDoSimulado";
    chamar(
        janela,
        "salvar_categoria_de_simulado",
        categoria(nome, areas(0, 45)),
    )?;
    chamar(janela, "salvar_simulado", registro(1, prova, dia, 60, 30))?;
    let id = serde_json::json!({ "id": 999, "agora": agora });
    let sem_area = serde_json::json!({
        "nome": nome, "formato": inteira(40), "apagada": null,
    });
    let gravada =
        serde_json::json!([1, { "nome": nome, "formato": areas(1, 45), "apagada": null }]);
    let troca = serde_json::json!({ "mostrada": gravada, "categoria": sem_area });
    let longo = nome.repeat(4);
    for (comando, args, codigo) in [
        (
            "salvar_simulado",
            registro(1, prova, "2027-01-12", 60, 30),
            "data_do_simulado_invalida",
        ),
        (
            "salvar_simulado",
            registro(1, &longo, dia, 60, 30),
            "prova_invalida",
        ),
        (
            "salvar_simulado",
            registro(1, prova, dia, 0, 30),
            "tempo_invalido",
        ),
        (
            "salvar_simulado",
            registro(1, prova, dia, 60, 46),
            "acertos_invalidos",
        ),
        (
            "salvar_simulado",
            registro(999, prova, dia, 60, 30),
            "categoria_de_simulado_mudou",
        ),
        ("apagar_simulado", id.clone(), "simulado_mudou"),
        (
            "salvar_categoria_de_simulado",
            categoria(&longo, areas(0, 45)),
            "nome_de_categoria_de_simulado_invalido",
        ),
        (
            "salvar_categoria_de_simulado",
            categoria(nome, areas(0, 45)),
            "nome_de_categoria_de_simulado_repetido",
        ),
        (
            "salvar_categoria_de_simulado",
            categoria("Segredo", areas(9, 45)),
            "areas_invalidas",
        ),
        (
            "salvar_categoria_de_simulado",
            categoria("Segredo", areas(0, 0)),
            "questoes_invalidas",
        ),
        (
            "salvar_categoria_de_simulado",
            categoria("Segredo", inteira(0)),
            "meta_invalida",
        ),
        ("salvar_categoria_de_simulado", troca, "area_em_uso"),
        (
            "apagar_categoria_de_simulado",
            id,
            "categoria_de_simulado_mudou",
        ),
        (
            "usar_categorias_do_enem",
            serde_json::json!({}),
            "categoria_de_simulado_mudou",
        ),
    ] {
        let r = chamar(janela, comando, args);
        let recusou = r.as_ref().is_err_and(|e| e.contains(codigo));
        assert!(recusou, "{comando}, {codigo}: {r:?}");
    }
    Ok(())
}

/// Um panic com o banco travado o deixa envenenado: o comando passa a falhar.
fn envenenar(app: &tauri::App<MockRuntime>) {
    let estado = app.state::<bosco_app::Dados>();
    let _ = std::thread::scope(|s| {
        s.spawn(|| {
            let _trava = estado.banco.lock();
            std::panic::panic_any("envenenar");
        })
        .join()
    });
}

#[test]
fn comando_que_falha_registra_o_erro_sem_conteudo_da_pessoa() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-app-registro-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    let logs = pasta.join("logs");
    let dispatch = bosco_registro::montar(&logs, "app")?;
    tracing::dispatcher::set_global_default(dispatch)?;

    // o banco tem o plano de exemplo (com nomes de matéria e assunto)
    let banco = semeado(&pasta.join("bosco.db"))?;
    // um rascunho que não abre, com um texto da pessoa dentro
    std::fs::write(pasta.join("rascunho.json"), "{ \"nome\": \"SegredoDaPessoa")?;
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(bosco_app::Dados::novo(banco, pasta.clone()))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    // o rascunho ilegível vira um aviso e `None`, sem derrubar o comando
    chamar(&janela, "rascunho", serde_json::json!({}))?;
    recusar_lote_vazio(&janela)?;
    recusar_na_fila(&pasta)?;
    recusar_lembretes(&janela)?;
    recusar_revisoes(&janela);
    recusar_simulados(&janela)?;
    envenenar(&app);
    assert!(
        chamar(
            &janela,
            "hoje",
            serde_json::json!({ "agora": "2027-01-11T09:00:00" })
        )
        .is_err()
    );

    drop(app);

    // erro real do núcleo, cujo texto repete conteúdo: o histórico gravado tem uma operação
    // ilegível, e o serde diz "unknown variant `AlquimiaSecret`"
    let b2 = pasta.join("b2.db");
    semeado(&b2)?.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Óptica".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    assert!(remendar(&b2, "RemoverAssunto", "AlquimiaSecret")? > 0);
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(bosco_app::Dados::novo(
            bosco_app::preparar(&b2)?,
            pasta.clone(),
        ))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    let erro_da_tela = chamar(&janela, "desfazer", serde_json::json!({}))
        .err()
        .ok_or("deveria falhar")?;
    assert!(
        erro_da_tela.contains("Alquimia"),
        "a tela continua com o texto de sempre"
    );
    drop(app);

    // a abertura do banco (o setup) devolve só o texto sem conteúdo
    let b3 = pasta.join("b3.db");
    drop(semeado(&b3)?);
    assert!(remendar(&b3, "Conteudo", "Alquimia")? > 0);
    // criar a pasta de dados: o texto devolvido e o registrado não levam o caminho
    let arquivo = pasta.join("arquivo-secreto");
    std::fs::write(&arquivo, "")?;
    let e = bosco_app::criar_pasta(&arquivo.join("dentro"))
        .err()
        .ok_or("deveria falhar")?;
    assert!(!e.contains("secreto"), "{e}");
    let e = bosco_app::abrir(&b3).err().ok_or("deveria falhar")?;
    assert!(!e.contains("Alquimia"), "{e}");

    let arquivo = std::fs::read_dir(&logs)?
        .next()
        .ok_or("sem arquivo")??
        .path();
    let texto = std::fs::read_to_string(arquivo)?;
    let linhas: Vec<Value> = texto
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    let achar = |comando: &str, tipo: &str| {
        linhas
            .iter()
            .find(|v| v["comando"] == comando && v["tipo"] == tipo)
            .ok_or(format!("sem {comando}/{tipo} em {texto}"))
    };
    for (comando, tipo) in [
        ("hoje", "mutex_envenenado"),
        ("desfazer", "json"),
        ("abrir", "sqlite"),
        ("mudar_fila", "assunto_inexistente"),
    ] {
        let v = achar(comando, tipo)?;
        linha_de_erro_completa(v);
    }
    let aviso = achar("rascunho", "rascunho_ilegivel")?;
    assert_eq!(aviso["level"], "WARN");
    sem_erro_de_recusa(&linhas, &texto);
    // "SegredoDaPessoa", "SegredoDoLembrete", "SegredoDoLink", "SegredoDaCategoria",
    // "SegredoDaProva", "SegredoDoSimulado", "SegredoDaArea"
    assert!(!texto.contains("Segredo"), "{texto}");
    // nenhum nome do plano de exemplo
    assert!(
        !texto.contains("Alquimia") && !texto.contains("Razão") && !texto.contains("proporção"),
        "{texto}"
    );
    assert!(!texto.contains("bosco.db"), "{texto}");
    let _ = std::fs::remove_dir_all(pasta);
    Ok(())
}
