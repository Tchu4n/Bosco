//! Os comandos chamados pelo IPC do Tauri (runtime de teste, sem janela), com banco temporário.

use std::error::Error;
use std::path::{Path, PathBuf};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::motor;
use bosco_nucleo::operacoes::Autor;
use jiff::civil::datetime;
use serde_json::{Value, json};
use tauri::http::HeaderMap;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{App, WebviewUrl, WebviewWindow};

type R<T = ()> = Result<T, Box<dyn Error>>;

// A origem que o Tauri trata como o próprio app (só ela chama comandos do app).
#[cfg(windows)]
const ORIGEM_DO_APP: &str = "http://tauri.localhost";
#[cfg(not(windows))]
const ORIGEM_DO_APP: &str = "tauri://localhost";

fn banco(nome: &str) -> R<(PathBuf, Banco)> {
    let pasta = std::env::temp_dir().join(format!("bosco-app-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    let mut banco = bosco_app::preparar(&caminho)?;
    banco.semear_exemplo()?;
    Ok((caminho, banco))
}

fn app(banco: Banco, pasta: &Path) -> R<(App<MockRuntime>, WebviewWindow<MockRuntime>)> {
    let app = mock_builder()
        .invoke_handler(bosco_app::construtor().invoke_handler())
        .manage(bosco_app::Dados::novo(banco, pasta.to_path_buf()))
        .build(mock_context(noop_assets()))?;
    let janela = tauri::WebviewWindowBuilder::new(&app, "main", WebviewUrl::default()).build()?;
    Ok((app, janela))
}

fn invocar(janela: &WebviewWindow<MockRuntime>, cmd: &str, args: Value) -> R<Value> {
    let pedido = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: ORIGEM_DO_APP.parse()?,
        body: InvokeBody::Json(args),
        headers: HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    let resposta = get_ipc_response(janela, pedido).map_err(|e| format!("{cmd} falhou: {e:?}"))?;
    Ok(resposta.deserialize()?)
}

#[test]
fn banco_novo_comeca_vazio() -> R {
    let pasta = std::env::temp_dir().join(format!("bosco-app-vazio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    // decisão do dono (2026-12-18): o app instalado começa sem plano nenhum
    let (_app, janela) = app(bosco_app::preparar(&pasta.join("bosco.db"))?, &pasta)?;
    let hoje = invocar(&janela, "hoje", json!({ "agora": "2027-01-11T09:00:00" }))?;
    assert_eq!(
        hoje,
        json!({ "situacao": "SemPlano", "blocos": [], "inicio_do_plano": null, "arrastadas": [], "dia_completo": false, "nome": "", "saudacao": "Bom dia", "mensagem": "" })
    );
    assert_eq!(invocar(&janela, "rascunho", json!({}))?, Value::Null);
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(false));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn hoje_devolve_o_dia_do_banco() -> R {
    let (caminho, banco) = banco("hoje")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    // o comando só converte: a resposta é o dia do núcleo, serializado
    let esperado = serde_json::to_value(motor::hoje(
        banco.estado(),
        datetime(2027, 1, 11, 9, 0, 0, 0),
    ))?;
    let (_app, janela) = app(banco, &pasta)?;
    let hoje = invocar(&janela, "hoje", json!({ "agora": "2027-01-11T09:00:00" }))?;
    assert_eq!(hoje, esperado);
    assert_eq!(hoje["situacao"], "DiaDeEstudo");
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// A primeira tarefa do bloco que tiver alguma, num dia de estudo às 5h (antes do primeiro
/// bloco, então nenhuma é a Atual nem a Atrasada).
fn primeira_tarefa(janela: &WebviewWindow<MockRuntime>) -> R<(Value, Value)> {
    let hoje = invocar(janela, "hoje", json!({ "agora": "2027-01-11T05:00:00" }))?;
    let (bloco, tarefa) = hoje["blocos"]
        .as_array()
        .and_then(|bs| {
            bs.iter().enumerate().find_map(|(i, b)| {
                b["tarefas"]
                    .as_array()
                    .and_then(|ts| ts.first())
                    .map(|t| (i, t.clone()))
            })
        })
        .ok_or("nenhuma tarefa")?;
    let t = json!({
        "dia": "2027-01-11", "bloco": bloco,
        "assunto": tarefa["assunto"], "parte": tarefa["parte"],
    });
    Ok((t, tarefa))
}

#[test]
fn marcar_e_desmarcar() -> R {
    let (caminho, banco) = banco("marcar")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let (t, antes) = primeira_tarefa(&janela)?;
    assert_eq!(antes["estado"], "Pendente");
    let ver = |janela: &WebviewWindow<MockRuntime>| -> R<Value> {
        let (_, depois) = primeira_tarefa(janela)?;
        Ok(depois["estado"].clone())
    };
    assert_eq!(
        invocar(
            &janela,
            "marcar_feita",
            json!({ "t": t, "agora": "2027-01-11T05:00:00" })
        )?,
        Value::Null
    );
    assert_eq!(ver(&janela)?, "Feita");
    // desfazer volta ao pendente; refazer, ao feito
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(ver(&janela)?, "Pendente");
    assert_eq!(invocar(&janela, "refazer", json!({}))?, json!(true));
    assert_eq!(ver(&janela)?, "Feita");
    assert_eq!(
        invocar(
            &janela,
            "desmarcar_feita",
            json!({ "t": t, "agora": "2027-01-11T05:00:00" })
        )?,
        Value::Null
    );
    assert_eq!(ver(&janela)?, "Pendente");
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn colar_assuntos_um_lote() -> R {
    let (caminho, banco) = banco("colar")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let materia = banco
        .estado()
        .materias
        .iter()
        .find_map(|(id, m)| (m.nome == "Física").then_some(*id))
        .ok_or("sem Física")?;
    let fila = |b: &Banco| b.estado().filas.get(&materia).map_or(0, Vec::len);
    let antes = (Banco::abrir(&caminho)?.historico()?.len(), fila(&banco));
    let (_app, janela) = app(banco, &pasta)?;
    let linhas: Vec<String> = (1..=10).map(|n| format!("  Assunto {n}  ")).collect();
    let texto = linhas.join("\n\n");
    let r = invocar(
        &janela,
        "colar_assuntos",
        json!({ "materia": materia.0, "texto": texto, "tipo": "Questoes", "blocos": 2, "agora": "2026-12-14T07:00:00" }),
    )?;
    assert_eq!(r, Value::Null);
    let depois = Banco::abrir(&caminho)?;
    assert_eq!(depois.historico()?.len(), antes.0 + 1);
    assert_eq!(fila(&depois), antes.1 + 10);
    // nenhum dia passado aberto: o mesmo lote resolve até ontem, e o assunto novo não aparece lá
    assert_eq!(
        depois.estado().dia_resolvido,
        Some(jiff::civil::date(2026, 12, 13))
    );
    // um assunto só, e um só desfazer desfaz o assunto
    invocar(
        &janela,
        "criar_assunto",
        json!({ "materia": materia.0, "nome": "Um", "tipo": "Leitura", "blocos": 1, "agora": "2026-12-14T07:00:00" }),
    )?;
    assert_eq!(fila(&Banco::abrir(&caminho)?), antes.1 + 11);
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(fila(&Banco::abrir(&caminho)?), antes.1 + 10);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

fn banco_vazio(nome: &str) -> R<(PathBuf, Banco)> {
    let pasta = std::env::temp_dir().join(format!("bosco-app-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let banco = bosco_app::preparar(&pasta.join("bosco.db"))?;
    Ok((pasta, banco))
}

#[test]
fn fluxo_do_assistente() -> R {
    let (pasta, banco) = banco_vazio("fluxo")?;
    let (_app, janela) = app(banco, &pasta)?;
    let r = invocar(
        &janela,
        "novo_rascunho",
        json!({ "modelo": "Enem", "hoje": "2026-12-18" }),
    )?;
    // o Weekday vai como número ISO, o mesmo que o TS gerado diz
    assert_eq!(r["dias_ativos"], json!([1, 2, 3, 4, 5, 6]));
    assert_eq!(r["inicio"], "2026-12-21");
    assert_eq!(r["passo"], 1);
    // a prévia aceita o rascunho de volta e traz a semana com o dia como número
    let previa = invocar(&janela, "previa", json!({ "r": r }))?;
    assert!(previa["semana"][0]["dia_semana"].is_number());
    assert_eq!(previa["materias"].as_array().map(Vec::len), Some(6));

    let c = invocar(&janela, "salvar_rascunho", json!({ "r": r }))?;
    assert_eq!(c["erros"], json!([]));
    assert!(pasta.join("rascunho.json").exists());
    assert_eq!(invocar(&janela, "rascunho", json!({}))?, r);

    assert_eq!(invocar(&janela, "comecar", json!({ "r": r }))?, Value::Null);
    let de_novo = invocar(&janela, "comecar", json!({ "r": r }));
    assert!(
        de_novo.is_err_and(|e| e.to_string().contains(r#""ja_tem_plano""#)),
        "o segundo Começar devia devolver o código ja_tem_plano"
    );
    let hoje = invocar(&janela, "hoje", json!({ "agora": "2026-12-21T09:00:00" }))?;
    assert_eq!(hoje["situacao"], "DiaDeEstudo");
    assert_eq!(invocar(&janela, "rascunho", json!({}))?, Value::Null);
    assert!(!pasta.join("rascunho.json").exists());
    // o Desfazer do Começar volta ao Hoje vazio
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    let vazio = invocar(&janela, "hoje", json!({ "agora": "2026-12-21T09:00:00" }))?;
    assert_eq!(vazio["situacao"], "SemPlano");
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn salvar_rascunho_devolve_erros() -> R {
    let (pasta, banco) = banco_vazio("erros")?;
    let (_app, janela) = app(banco, &pasta)?;
    let mut r = invocar(
        &janela,
        "novo_rascunho",
        json!({ "modelo": "Enem", "hoje": "2026-12-18" }),
    )?;
    for m in r["materias"].as_array_mut().ok_or("sem matérias")? {
        m["marcada"] = json!(false);
    }
    // a conferência é do passo em que a pessoa está: o 3 é o das matérias
    r["passo"] = json!(3);
    let c = invocar(&janela, "salvar_rascunho", json!({ "r": r }))?;
    assert_eq!(c["erros"], json!(["sem_materia"]));
    // gravou mesmo com erro: Voltar não apaga nada
    assert_eq!(invocar(&janela, "rascunho", json!({}))?, r);
    // e o Começar com erro é recusado, sem plano e sem apagar o arquivo
    let recusa = invocar(&janela, "comecar", json!({ "r": r }));
    // o erro vai como o código fixo, que a tela traduz (`mensagemDoErro`), não como o `Display`
    assert!(
        recusa.is_err_and(|e| e.to_string().contains(r#""sem_materia""#)),
        "o Começar recusado devia devolver o código sem_materia"
    );
    assert!(pasta.join("rascunho.json").exists());
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn rascunho_ilegivel_volta_nulo() -> R {
    let (pasta, banco) = banco_vazio("ilegivel")?;
    std::fs::write(pasta.join("rascunho.json"), "{ isto não é json")?;
    let (_app, janela) = app(banco, &pasta)?;
    assert_eq!(invocar(&janela, "rascunho", json!({}))?, Value::Null);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn versao_dados_muda_com_escrita_de_fora() -> R {
    let (caminho, banco) = banco("versao")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let antes = invocar(&janela, "versao_dados", json!({}))?;
    assert_eq!(invocar(&janela, "versao_dados", json!({}))?, antes);
    // outra conexão (o bosco-mcp) grava no mesmo arquivo
    Banco::abrir(&caminho)?.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Óptica".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    assert_ne!(invocar(&janela, "versao_dados", json!({}))?, antes);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

fn nomes_do_dia(hoje: &Value) -> Vec<String> {
    hoje["blocos"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|b| b["tarefas"].as_array().into_iter().flatten())
        .filter_map(|t| t["nome"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn desfazer_desfaz_o_ultimo_lote_mesmo_de_fora() -> R {
    let (caminho, banco) = banco("desfazer")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let agora = json!({ "agora": "2027-01-11T12:00:00" });
    let antes = nomes_do_dia(&invocar(&janela, "hoje", agora.clone())?);
    Banco::abrir(&caminho)?.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Óptica".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(nomes_do_dia(&invocar(&janela, "hoje", agora)?), antes);
    // o lote da semente também se desfaz; depois, nada a desfazer
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(false));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn refazer_devolve_o_lote_desfeito() -> R {
    let (caminho, banco) = banco("refazer")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let dia = || invocar(&janela, "hoje", json!({ "agora": "2027-01-11T12:00:00" }));
    let antes = dia()?;
    // nada desfeito ainda: nada a refazer
    assert_eq!(invocar(&janela, "refazer", json!({}))?, json!(false));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_ne!(dia()?, antes);
    assert_eq!(invocar(&janela, "refazer", json!({}))?, json!(true));
    assert_eq!(dia()?, antes);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn linhas_da_lista_devolve_as_linhas_limpas_sem_gravar() -> R {
    let (caminho, banco) = banco("linhas")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let antes = Banco::abrir(&caminho)?.historico()?.len();
    let (_app, janela) = app(banco, &pasta)?;
    let r = invocar(
        &janela,
        "linhas_da_lista",
        json!({ "texto": "  A  \n\n B\n   \n" }),
    )?;
    assert_eq!(r, json!(["A", "B"]));
    assert_eq!(
        invocar(&janela, "linhas_da_lista", json!({ "texto": " \n" }))?,
        json!([])
    );
    assert_eq!(Banco::abrir(&caminho)?.historico()?.len(), antes);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn comandos_de_padroes_do_assistente() -> R {
    let (pasta, banco) = banco_vazio("padroes")?;
    let (_app, janela) = app(banco, &pasta)?;
    let s = invocar(&janela, "sugestao_de_materia", json!({ "posicao": 1 }))?;
    assert_eq!(s, json!({ "icone": "atom", "cor": "materia/fis" }));
    let b = invocar(
        &janela,
        "bloco_novo",
        json!({ "blocos": [{ "nome": "Manhã", "inicio": "06:00:00", "fim": "10:50:00" }] }),
    )?;
    assert_eq!(
        b,
        json!({ "nome": "Bloco 2", "inicio": "10:50:00", "fim": "11:50:00" })
    );
    let d = invocar(
        &janela,
        "data_da_reta_final",
        json!({ "limite": "2027-11-07", "semanas": 8 }),
    )?;
    assert_eq!(d, json!("2027-09-12"));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

const SEG: &str = "2026-12-14";

/// As tarefas do dia de `agora`, como o `hoje` as mostra (com o bloco onde estão desenhadas).
fn tarefas_de(janela: &WebviewWindow<MockRuntime>, agora: &str) -> R<Vec<Value>> {
    let hoje = invocar(janela, "hoje", json!({ "agora": agora }))?;
    let mut v = Vec::new();
    for (i, b) in hoje["blocos"]
        .as_array()
        .ok_or("sem blocos")?
        .iter()
        .enumerate()
    {
        for t in b["tarefas"].as_array().ok_or("sem tarefas")? {
            v.push(json!({ "dia": &agora[..10], "bloco": i, "assunto": t["assunto"], "parte": t["parte"] }));
        }
    }
    Ok(v)
}

#[test]
fn ontem_de_ponta_a_ponta() -> R {
    let (caminho, banco) = banco("ontem")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let seg = format!("{SEG}T07:00:00");
    let tarefas = tarefas_de(&janela, &seg)?;
    assert!(tarefas.len() >= 2);
    // só a primeira fica aberta
    for t in &tarefas[1..] {
        invocar(&janela, "marcar_feita", json!({ "t": t, "agora": seg }))?;
    }
    let terca = "2026-12-15T09:00:00";
    let f = invocar(&janela, "ficou_de_ontem", json!({ "agora": terca }))?;
    assert_eq!(f["tarefas"].as_array().map(Vec::len), Some(1));
    let aberta = f["tarefas"][0]["tarefa"].clone();
    let destino = json!({ "Dia": { "dia": "2026-12-16", "bloco": 1 } });
    let escolhas = json!([[aberta, destino]]);
    // as leituras não gravam
    let efeito = invocar(
        &janela,
        "efeito",
        json!({ "escolhas": escolhas, "agora": terca }),
    )?;
    // um bloco de outra matéria: a tarefa vai a mais e a fila de Matemática não anda
    assert_eq!(
        efeito,
        json!({
            "efeitos": [{
                "materia": 1,
                "nome": "Matemática",
                "dias": 0,
                // a tarefa a mais é uma parte a mais antes do próximo evento
                "blocos": 1,
                "termina": "2026-12-17",
                "passa_do_limite": false,
                "passa_do_evento": false,
                "apertada": false,
                "perde": false
            }],
            "tempo_livre": null
        })
    );
    assert_eq!(
        invocar(
            &janela,
            "bloco_cheio",
            json!({ "dia": "2026-12-16", "bloco": 1 })
        )?,
        json!(false)
    );
    invocar(
        &janela,
        "resolver_ficou_de_ontem",
        json!({ "escolhas": escolhas, "agora": terca }),
    )?;
    assert_eq!(
        invocar(&janela, "ficou_de_ontem", json!({ "agora": terca }))?,
        Value::Null
    );
    let quarta = invocar(&janela, "hoje", json!({ "agora": "2026-12-16T05:00:00" }))?;
    let na_tarde = quarta["blocos"][1]["tarefas"]
        .as_array()
        .ok_or("sem tarde")?;
    assert!(na_tarde.iter().any(|t| t["assunto"] == aberta["assunto"]));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    let de_novo = invocar(&janela, "ficou_de_ontem", json!({ "agora": terca }))?;
    assert_eq!(de_novo["tarefas"].as_array().map(Vec::len), Some(1));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn prender_e_desfazer() -> R {
    let (caminho, banco) = banco("prender")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    // a Manhã acabou às 10:50: a tarefa aberta dela aparece na Tarde como Atrasada
    let agora = json!({ "agora": "2026-12-14T12:00:00" });
    let antes = invocar(&janela, "hoje", agora.clone())?;
    let arrasto = antes["arrastadas"].get(0).ok_or("sem arrasto")?.clone();
    assert_eq!(arrasto["tarefa"]["bloco"], 0);
    invocar(
        &janela,
        "prender_no_bloco",
        json!({ "t": arrasto["tarefa"] }),
    )?;
    let preso = invocar(&janela, "hoje", agora.clone())?;
    assert_eq!(preso["arrastadas"], json!([]));
    let manha = preso["blocos"][0]["tarefas"]
        .as_array()
        .ok_or("sem manhã")?;
    assert!(
        manha
            .iter()
            .any(|t| t["assunto"] == arrasto["tarefa"]["assunto"])
    );
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(invocar(&janela, "hoje", agora)?, antes);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn dourado_pelo_comando() -> R {
    let (caminho, banco) = banco("dourado")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let agora = format!("{SEG}T07:00:00");
    let dourado = |janela: &WebviewWindow<MockRuntime>| -> R<bool> {
        let m = invocar(
            janela,
            "mes",
            json!({ "ano": 2026, "mes": 12, "hoje": SEG }),
        )?;
        let d = m["dias"]
            .as_array()
            .and_then(|ds| ds.iter().find(|d| d["dia"] == SEG));
        Ok(d.ok_or("sem o dia")?["dourado"] == true)
    };
    let tarefas = tarefas_de(&janela, &agora)?;
    let (ultima, resto) = tarefas.split_last().ok_or("sem tarefas")?;
    for t in resto {
        invocar(&janela, "marcar_feita", json!({ "t": t, "agora": agora }))?;
    }
    assert!(!dourado(&janela)?);
    invocar(
        &janela,
        "marcar_feita",
        json!({ "t": ultima, "agora": agora }),
    )?;
    assert!(dourado(&janela)?);
    assert_eq!(
        invocar(&janela, "hoje", json!({ "agora": agora }))?["dia_completo"],
        true
    );
    invocar(
        &janela,
        "desmarcar_feita",
        json!({ "t": ultima, "agora": agora }),
    )?;
    assert!(!dourado(&janela)?);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn bloco_que_comeca() -> R {
    let (caminho, banco) = banco("comeca")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let atual = |agora: &str| -> R<Option<usize>> {
        let h = invocar(&janela, "hoje", json!({ "agora": agora }))?;
        Ok(h["blocos"]
            .as_array()
            .ok_or("sem blocos")?
            .iter()
            .position(|b| {
                b["tarefas"]
                    .as_array()
                    .is_some_and(|ts| ts.iter().any(|t| t["estado"] == "Atual"))
            }))
    };
    // o exemplo só tem tarefa na Manhã e na Noite (a Tarde é de Física, sem assunto)
    assert_eq!(atual("2026-12-14T18:59:00")?, None);
    assert_eq!(atual("2026-12-14T19:00:00")?, Some(2));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

const SEMANA_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../crates/bosco-nucleo/tests/fixtures/semana.json"
));
/// Segunda 11/01/2027, 08:00, na fixture da Semana (Química na terça à tarde).
const SEG_SEMANA: &str = "2027-01-11T08:00:00";
const TER: &str = "2027-01-12";
const QUI: &str = "2027-01-14";

/// O app com o plano da fixture `semana.json` do núcleo, importado num lote.
fn app_da_semana(nome: &str) -> R<(PathBuf, App<MockRuntime>, WebviewWindow<MockRuntime>)> {
    let (pasta, mut banco) = banco_vazio(nome)?;
    banco.importar(Autor::Pessoa, serde_json::from_str(SEMANA_JSON)?)?;
    let (app, janela) = app(banco, &pasta)?;
    Ok((pasta, app, janela))
}

/// O erro que o comando devolve (ele precisa falhar).
fn recusa(janela: &WebviewWindow<MockRuntime>, cmd: &str, args: Value) -> R<Value> {
    let pedido = InvokeRequest {
        cmd: cmd.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: ORIGEM_DO_APP.parse()?,
        body: InvokeBody::Json(args),
        headers: HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    match get_ipc_response(janela, pedido) {
        Ok(_) => Err(format!("{cmd} devia falhar").into()),
        Err(e) => Ok(e),
    }
}

/// O dia `dia` da `semana` lida em `agora`.
fn dia_da_semana(janela: &WebviewWindow<MockRuntime>, dia: &str, agora: &str) -> R<Value> {
    let s = invocar(janela, "semana", json!({ "dia": dia, "agora": agora }))?;
    Ok(s["dias"]
        .as_array()
        .and_then(|ds| ds.iter().find(|d| d["dia"] == dia))
        .ok_or("dia fora da semana")?
        .clone())
}

/// Cada célula do dia como (bloco, conteúdo, nomes das tarefas).
fn celulas(d: &Value) -> R<Vec<Value>> {
    Ok(d["celulas"]
        .as_array()
        .ok_or("sem células")?
        .iter()
        .map(|c| {
            let nomes: Vec<Value> = c["tarefas"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|t| t["nome"].clone())
                .collect();
            json!([c["bloco"], c["conteudo"], nomes])
        })
        .collect())
}

fn conteudo_da_tarde(janela: &WebviewWindow<MockRuntime>) -> R<Value> {
    let terca = dia_da_semana(janela, TER, SEG_SEMANA)?;
    Ok(terca["celulas"]
        .as_array()
        .and_then(|cs| cs.iter().find(|c| c["bloco"] == 1))
        .ok_or("sem a tarde")?["conteudo"]
        .clone())
}

#[test]
fn troca_de_celula_de_ponta_a_ponta() -> R {
    let (pasta, _app, janela) = app_da_semana("troca-celula")?;
    assert_eq!(conteudo_da_tarde(&janela)?, json!({ "Materia": 3 }));
    let troca = json!({ "Celula": { "dia": TER, "bloco": 1, "conteudo": { "Materia": 2 } } });
    let opcoes = invocar(
        &janela,
        "alcances",
        json!({ "troca": troca, "agora": SEG_SEMANA }),
    )?;
    let quais: Vec<&Value> = opcoes
        .as_array()
        .ok_or("sem opções")?
        .iter()
        .map(|o| &o["alcance"])
        .collect();
    assert_eq!(quais, ["SoEstaSemana", "AteOFimDaFase", "DaquiPraFrente"]);
    // a leitura não grava
    assert_eq!(conteudo_da_tarde(&janela)?, json!({ "Materia": 3 }));
    let marcada = &opcoes[0];
    let efeitos = invocar(
        &janela,
        "mudar_semana",
        json!({
            "mudanca": { "Troca": { "troca": troca, "alcance": marcada["alcance"] } },
            "agora": SEG_SEMANA,
        }),
    )?;
    // o efeito aplicado é o que a opção mostrou
    assert_eq!(efeitos, marcada["efeitos"]);
    assert!(efeitos.as_array().is_some_and(|e| !e.is_empty()));
    assert_eq!(conteudo_da_tarde(&janela)?, json!({ "Materia": 2 }));
    let terca = invocar(
        &janela,
        "hoje",
        json!({ "agora": format!("{TER}T05:00:00") }),
    )?;
    let tarde = terca["blocos"][1]["tarefas"]
        .as_array()
        .ok_or("sem a tarde")?;
    assert_ne!(tarde.as_slice(), &[] as &[Value]);
    assert!(tarde.iter().all(|t| t["materia"] == "Física"));
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(conteudo_da_tarde(&janela)?, json!({ "Materia": 3 }));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn folga_pelo_comando() -> R {
    let (pasta, _app, janela) = app_da_semana("folga")?;
    let sab = "2027-01-16";
    let cores = |janela: &WebviewWindow<MockRuntime>| -> R<Value> {
        let m = invocar(
            janela,
            "mes",
            json!({ "ano": 2027, "mes": 1, "hoje": &SEG_SEMANA[..10] }),
        )?;
        Ok(m["dias"]
            .as_array()
            .and_then(|ds| ds.iter().find(|d| d["dia"] == sab))
            .ok_or("sem o sábado")?["cores"]
            .clone())
    };
    assert_ne!(cores(&janela)?, json!([]));
    invocar(
        &janela,
        "mudar_semana",
        json!({
            "mudanca": { "TipoDoDia": { "dia": sab, "tipo": "Folga" } },
            "agora": SEG_SEMANA,
        }),
    )?;
    assert_eq!(dia_da_semana(&janela, sab, SEG_SEMANA)?["tipo"], "Folga");
    assert_eq!(cores(&janela)?, json!([]));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn troca_de_dias_pelo_comando() -> R {
    let (pasta, _app, janela) = app_da_semana("troca-dias")?;
    let terca = celulas(&dia_da_semana(&janela, TER, SEG_SEMANA)?)?;
    let quinta = celulas(&dia_da_semana(&janela, QUI, SEG_SEMANA)?)?;
    assert_ne!(terca, quinta);
    invocar(
        &janela,
        "mudar_semana",
        json!({
            "mudanca": { "Troca": { "troca": { "Dias": { "a": TER, "b": QUI } }, "alcance": "SoEstaSemana" } },
            "agora": SEG_SEMANA,
        }),
    )?;
    // a terça recebe as matérias e os assuntos que a quinta teria, e a quinta os da terça
    assert_eq!(celulas(&dia_da_semana(&janela, TER, SEG_SEMANA)?)?, quinta);
    assert_eq!(celulas(&dia_da_semana(&janela, QUI, SEG_SEMANA)?)?, terca);
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    assert_eq!(celulas(&dia_da_semana(&janela, TER, SEG_SEMANA)?)?, terca);
    assert_eq!(celulas(&dia_da_semana(&janela, QUI, SEG_SEMANA)?)?, quinta);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn bloco_que_comeca_entre_abrir_e_aplicar() -> R {
    let (pasta, _app, janela) = app_da_semana("bloco-comeca")?;
    let troca = json!({ "Celula": { "dia": TER, "bloco": 1, "conteudo": { "Materia": 2 } } });
    // a janela abre às 13:59, antes da Tarde (14:00)
    let opcoes = invocar(
        &janela,
        "alcances",
        json!({ "troca": troca, "agora": format!("{TER}T13:59:00") }),
    )?;
    // e a pessoa aplica às 14:00: o núcleo recusa, com o código que a janela traduz
    let erro = recusa(
        &janela,
        "mudar_semana",
        json!({
            "mudanca": { "Troca": { "troca": troca, "alcance": opcoes[0]["alcance"] } },
            "agora": format!("{TER}T14:00:00"),
        }),
    )?;
    assert_eq!(erro, json!("bloco_ja_comecou"));
    assert_eq!(conteudo_da_tarde(&janela)?, json!({ "Materia": 3 }));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
