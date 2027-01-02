//! Os comandos chamados pelo IPC do Tauri (runtime de teste, sem janela), com banco temporário.

use std::error::Error;
use std::path::{Path, PathBuf};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{Ate, Conteudo, Linha, MateriaId, MudancaNaGrade};
use bosco_nucleo::operacoes::{Autor, Operacao};
use bosco_nucleo::{datas, horarios, lembretes, modelos, motor, rotina, simulados};
use jiff::civil::{date, datetime};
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
fn marcar_e_desmarcar_a_atividade() -> R {
    let (caminho, banco) = banco("atividade")?;
    let pasta = caminho.parent().ok_or("sem pasta")?.to_path_buf();
    let (_app, janela) = app(banco, &pasta)?;
    let agora = "2027-01-11T05:00:00"; // segunda
    let mudanca = json!({ "Grade": { "celulas": [{ "dia": 1, "bloco": 2 }], "conteudo": { "AtividadeFixa": "Treino" } } });
    invocar(
        &janela,
        "mudar_rotina",
        json!({ "mudanca": mudanca, "agora": agora }),
    )?;
    let feita = || -> R<Value> {
        let hoje = invocar(&janela, "hoje", json!({ "agora": agora }))?;
        Ok(hoje["blocos"][2]["atividade"]["feita"].clone())
    };
    assert_eq!(feita()?, json!(false));
    let args = json!({ "dia": "2027-01-11", "bloco": 2, "agora": agora });
    for (cmd, depois) in [("marcar_atividade", true), ("desmarcar_atividade", false)] {
        assert_eq!(invocar(&janela, cmd, args.clone())?, Value::Null);
        assert_eq!(feita()?, json!(depois), "{cmd}");
    }
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn importar_e_criar_um_lote_cada() -> R {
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
    invocar(
        &janela,
        "mudar_fila",
        json!({
            "mudanca": { "Importar": { "materia": materia.0, "texto": texto, "blocos": 2, "lugar": "Fim" } },
            "agora": "2026-12-14T07:00:00",
        }),
    )?;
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
        "mudar_fila",
        json!({
            "mudanca": { "Criar": { "dados": assunto("Um", materia.0, 1), "lugar": "Fim" } },
            "agora": "2026-12-14T07:00:00",
        }),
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
    let previa = invocar(
        &janela,
        "previa",
        json!({ "r": r, "agora": "2026-12-18T09:00:00" }),
    )?;
    assert!(previa["semana"][0]["dia_semana"].is_number());
    assert_eq!(previa["materias"].as_array().map(Vec::len), Some(6));
    assert_eq!(previa["fim"]["nao_terminam"], json!([]));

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
    let tarde = json!({ "nome": "Tarde", "inicio": "14:00:00", "fim": "18:00:00" });
    let partes = invocar(
        &janela,
        "dividir_bloco",
        json!({ "bloco": tarde, "partes": 2 }),
    )?;
    assert_eq!(
        partes,
        json!([
            { "nome": "Tarde 1", "inicio": "14:00:00", "fim": "16:00:00" },
            { "nome": "Tarde 2", "inicio": "16:00:00", "fim": "18:00:00" },
        ])
    );
    // o `invocar` devolve a recusa do comando como erro
    assert!(
        invocar(
            &janela,
            "dividir_bloco",
            json!({ "bloco": tarde, "partes": 1 })
        )
        .is_err()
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

/// Segunda 04/01/2027, 05:00: o primeiro dia da fixture da Semana, sem nada para trás nem
/// começado.
const INICIO: &str = "2027-01-04T05:00:00";

/// Tudo o que a tela Configuração lê: a fila de `materia` e o Histórico inteiro.
fn tela(janela: &WebviewWindow<MockRuntime>, materia: u32, agora: &str) -> R<(Value, Value)> {
    Ok((
        invocar(
            janela,
            "configuracao",
            json!({ "materia": materia, "agora": agora }),
        )?,
        invocar(
            janela,
            "historico",
            json!({ "quantas": 1000, "agora": agora }),
        )?,
    ))
}

fn nomes_da_fila(janela: &WebviewWindow<MockRuntime>, materia: u32) -> R<Vec<String>> {
    Ok(tela(janela, materia, INICIO)?.0["linhas"]
        .as_array()
        .ok_or("sem linhas")?
        .iter()
        .filter_map(|l| l["nome"].as_str().map(str::to_owned))
        .collect())
}

fn linhas_do_historico(janela: &WebviewWindow<MockRuntime>) -> R<Vec<Value>> {
    Ok(tela(janela, 1, INICIO)?.1["linhas"]
        .as_array()
        .ok_or("sem histórico")?
        .clone())
}

fn assunto(nome: &str, materia: u32, blocos: u8) -> Value {
    json!({ "nome": nome, "materia": materia, "tipo": "Aula", "blocos": blocos })
}

fn criar_na_fila(janela: &WebviewWindow<MockRuntime>, nome: &str, materia: u32) -> R {
    invocar(
        janela,
        "mudar_fila",
        json!({
            "mudanca": { "Criar": { "dados": assunto(nome, materia, 1), "lugar": "Fim" } },
            "agora": INICIO,
        }),
    )?;
    Ok(())
}

#[test]
fn efeito_na_fila_nao_grava_e_mudar_fila_faz_o_que_ele_mostrou() -> R {
    let (pasta, _app, janela) = app_da_semana("fila-efeito")?;
    // outra conexão: a `versao_dados` dela muda com qualquer gravação do app, a do app não
    let mut fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let previsao = |banco: &mut Banco| -> R<Value> {
        let hoje = jiff::civil::date(2027, 1, 4);
        let encaixe = motor::encaixar(banco.recarregar()?, hoje);
        Ok(json!(encaixe.previsao.get(&MateriaId(1))))
    };
    // cada mudança, com o começo que a fila passa a ter
    let (m1, m3) = ("Matemática 1", "Matemática 3");
    let mudancas = [
        (
            json!({ "Mover": { "assunto": 1003, "lugar": "Comeco" } }),
            vec![m3, m1],
        ),
        (
            json!({ "Criar": { "dados": assunto("Matrizes", 1, 6), "lugar": { "DepoisDe": 1001 } } }),
            vec![m3, m1, "Matrizes", "Matemática 2"],
        ),
        (
            json!({ "Editar": { "assunto": 1002, "dados": assunto("Razões", 1, 6), "lugar": null } }),
            vec![m3, m1, "Matrizes", "Razões"],
        ),
        (
            json!({ "Apagar": { "assunto": 1002 } }),
            vec![m3, m1, "Matrizes", "Matemática 4"],
        ),
        (
            json!({ "Importar": { "materia": 1, "texto": "1. Vetores\n2. Cônicas", "blocos": 3, "lugar": { "DepoisDe": 1001 } } }),
            vec![m3, m1, "Vetores", "Cônicas", "Matrizes"],
        ),
    ];
    for (i, (mudanca, comeco)) in mudancas.iter().enumerate() {
        let args = json!({ "mudanca": mudanca, "agora": INICIO });
        let antes = tela(&janela, 1, INICIO)?;
        let versao = invocar(&janela, "versao_dados", json!({}))?;
        let versao_de_fora = fora.versao_dados()?;
        let previa = previsao(&mut fora)?;

        let efeito = invocar(&janela, "efeito_na_fila", args.clone())?;
        assert_eq!(tela(&janela, 1, INICIO)?, antes, "{mudanca}");
        assert_eq!(invocar(&janela, "versao_dados", json!({}))?, versao);
        assert_eq!(fora.versao_dados()?, versao_de_fora, "{mudanca}");

        assert_eq!(invocar(&janela, "mudar_fila", args)?, efeito, "{mudanca}");
        assert_ne!(fora.versao_dados()?, versao_de_fora, "{mudanca}");
        let depois = tela(&janela, 1, INICIO)?;
        assert_ne!(depois.0["linhas"], antes.0["linhas"], "{mudanca}");
        let nomes = nomes_da_fila(&janela, 1)?;
        assert_eq!(nomes.get(..comeco.len()).ok_or("fila curta")?, comeco);
        assert_eq!(
            depois.1["linhas"].as_array().map(Vec::len),
            antes.1["linhas"].as_array().map(|l| l.len() + 1),
        );
        // `configuracao` não traz a previsão: ela sai do banco que o comando gravou
        let termina = previsao(&mut fora)?;
        if i == 0 {
            // reordenar não muda a data em que a matéria termina
            assert_eq!((efeito, termina), (json!([]), previa));
        } else {
            assert_ne!(termina, previa, "{mudanca}");
            assert_eq!(efeito[0]["materia"], 1, "{mudanca}");
            assert_eq!(efeito[0]["antes"], previa, "{mudanca}");
            assert_eq!(efeito[0]["termina"], termina, "{mudanca}");
        }
    }
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn mostrado_e_gravado_com_tarefa_feita_em_bloco_ja_comecado() -> R {
    let (pasta, _app, janela) = app_da_semana("fila-comecado")?;
    let mut fora = Banco::abrir(&pasta.join("bosco.db"))?;
    // segunda 08:00: só a Manhã (Matemática) começou
    let agora = "2027-01-04T08:00:00";
    let manha = || -> R<Vec<Value>> {
        let hoje = invocar(&janela, "hoje", json!({ "agora": agora }))?;
        Ok(hoje["blocos"][0]["tarefas"]
            .as_array()
            .ok_or("sem a manhã")?
            .iter()
            .map(|t| json!([t["assunto"], t["parte"], t["estado"]]))
            .collect())
    };
    // com 3 blocos o 1001 continua aberto depois da parte feita, e "no começo" é antes dele
    let editar = json!({ "Editar": { "assunto": 1001, "dados": assunto("Matemática 1", 1, 3), "lugar": null } });
    invocar(
        &janela,
        "mudar_fila",
        json!({ "mudanca": editar, "agora": INICIO }),
    )?;
    let t = json!({ "dia": "2027-01-04", "bloco": 0, "assunto": 1001, "parte": 1 });
    invocar(&janela, "marcar_feita", json!({ "t": t, "agora": agora }))?;
    let antes = manha()?;
    assert_eq!(antes, [json!([1001, 1, "Feita"])]);

    let args = json!({
        "mudanca": { "Criar": { "dados": assunto("Matrizes", 1, 6), "lugar": "Comeco" } },
        "agora": agora,
    });
    let efeito = invocar(&janela, "efeito_na_fila", args.clone())?;
    assert_eq!(invocar(&janela, "mudar_fila", args)?, efeito);
    // a feita fica presa no bloco dela, e a nova não entra na Manhã
    assert_eq!(manha()?, antes);
    let gravado = motor::encaixar(fora.recarregar()?, jiff::civil::date(2027, 1, 4));
    assert_eq!(
        efeito[0]["termina"],
        json!(gravado.previsao.get(&MateriaId(1)))
    );
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn recusa_da_fila_volta_como_codigo_sem_gravar() -> R {
    let (pasta, _app, janela) = app_da_semana("fila-recusa")?;
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let recusar = |cmd: &str, args: Value, codigo: &str| -> R {
        let agora = args["agora"].as_str().ok_or("sem agora")?.to_owned();
        let antes = (tela(&janela, 1, &agora)?, fora.versao_dados()?);
        assert_eq!(recusa(&janela, cmd, args)?, json!(codigo), "{cmd}");
        assert_eq!((tela(&janela, 1, &agora)?, fora.versao_dados()?), antes);
        Ok(())
    };
    let nas_duas = |mudanca: Value, agora: &str, codigo: &str| -> R {
        let args = json!({ "mudanca": mudanca, "agora": agora });
        recusar("efeito_na_fila", args.clone(), codigo)?;
        recusar("mudar_fila", args, codigo)
    };
    // a segunda ficou sem resposta, e a mudança trocaria o que ela vai perguntar
    nas_duas(
        json!({ "Mover": { "assunto": 1003, "lugar": "Comeco" } }),
        "2027-01-05T08:00:00",
        "ontem_sem_resposta",
    )?;
    // já está logo depois do 1001
    nas_duas(
        json!({ "Mover": { "assunto": 1002, "lugar": { "DepoisDe": 1001 } } }),
        INICIO,
        "lote_vazio",
    )?;

    // o 1001 passa a ter 3 blocos, e a parte 2 é feita
    let editar = |blocos| json!({ "Editar": { "assunto": 1001, "dados": assunto("Matemática 1", 1, blocos), "lugar": null } });
    invocar(
        &janela,
        "mudar_fila",
        json!({ "mudanca": editar(3), "agora": INICIO }),
    )?;
    let t = json!({ "dia": "2027-01-04", "bloco": 0, "assunto": 1001, "parte": 2 });
    invocar(&janela, "marcar_feita", json!({ "t": t, "agora": INICIO }))?;
    nas_duas(
        json!({ "Apagar": { "assunto": 1001 } }),
        INICIO,
        "assunto_com_parte_feita",
    )?;
    nas_duas(editar(1), INICIO, "blocos_abaixo_do_feito")?;

    // o assunto criado foi editado depois: a criação não sai sozinha
    criar_na_fila(&janela, "Alfa", 2)?;
    let criacao = linhas_do_historico(&janela)?[0]["lote"].clone();
    invocar(
        &janela,
        "mudar_fila",
        json!({ "mudanca": editar(4), "agora": INICIO }),
    )?;
    let alfa = tela(&janela, 2, INICIO)?.0["linhas"]
        .as_array()
        .and_then(|ls| ls.iter().find(|l| l["nome"] == "Alfa"))
        .ok_or("sem Alfa")?["assunto"]
        .clone();
    invocar(
        &janela,
        "mudar_fila",
        json!({
            "mudanca": { "Editar": { "assunto": alfa, "dados": assunto("Beta", 2, 1), "lugar": null } },
            "agora": INICIO,
        }),
    )?;
    recusar(
        "desfazer_lote",
        json!({ "lote": criacao, "agora": INICIO }),
        "nao_desfaz",
    )?;
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn desfazer_lote_tira_so_aquele_e_recusa_o_que_ja_saiu() -> R {
    let (pasta, _app, janela) = app_da_semana("fila-desfazer")?;
    let matematica = nomes_da_fila(&janela, 1)?;
    criar_na_fila(&janela, "Alfa", 1)?;
    criar_na_fila(&janela, "Beta", 2)?;
    let linhas = linhas_do_historico(&janela)?;
    let (alfa, beta) = (linhas[1]["lote"].clone(), linhas[0]["lote"].clone());

    // um lote do meio: sai só ele
    let desfazer = |lote: &Value| json!({ "lote": lote, "agora": INICIO });
    assert_eq!(
        invocar(&janela, "desfazer_lote", desfazer(&alfa))?,
        Value::Null
    );
    assert_eq!(nomes_da_fila(&janela, 1)?, matematica);
    assert!(nomes_da_fila(&janela, 2)?.contains(&"Beta".to_owned()));
    let linhas = linhas_do_historico(&janela)?;
    assert_eq!(
        linhas[0]["acao"],
        json!({ "Desfez": { "CriouAssunto": { "nome": "Alfa", "materia": "Matemática" } } })
    );
    assert_eq!((&linhas[1]["lote"], &linhas[2]["lote"]), (&beta, &alfa));
    assert_eq!(linhas[1]["impedimento"], Value::Null);
    assert_eq!(linhas[2]["impedimento"], "JaDesfeita");
    assert_eq!(
        recusa(&janela, "desfazer_lote", desfazer(&alfa))?,
        json!("nao_desfaz")
    );

    // um lote que o Ctrl+Z já tirou: o plano fica como está, e o Refazer continua de pé
    criar_na_fila(&janela, "Gama", 1)?;
    let gama = linhas_do_historico(&janela)?[0]["lote"].clone();
    assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    let sem_gama = tela(&janela, 1, INICIO)?;
    assert_eq!(
        recusa(&janela, "desfazer_lote", desfazer(&gama))?,
        json!("nao_desfaz")
    );
    assert_eq!(tela(&janela, 1, INICIO)?, sem_gama);
    assert_eq!(invocar(&janela, "refazer", json!({}))?, json!(true));
    assert!(nomes_da_fila(&janela, 1)?.contains(&"Gama".to_owned()));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn a_linha_mais_nova_do_historico_e_a_mudanca_gravada() -> R {
    let (pasta, _app, janela) = app_da_semana("fila-historico")?;
    let antes = tela(&janela, 1, INICIO)?;
    invocar(
        &janela,
        "mudar_fila",
        json!({ "mudanca": { "Mover": { "assunto": 1003, "lugar": "Comeco" } }, "agora": INICIO }),
    )?;
    // o aviso com Desfazer da tela pega o lote daqui
    let h = invocar(
        &janela,
        "historico",
        json!({ "quantas": 1, "agora": INICIO }),
    )?;
    assert_eq!(h["linhas"].as_array().map(Vec::len), Some(1));
    assert_eq!(h["tem_mais"], true);
    let nova = &h["linhas"][0];
    assert_eq!(
        nova["acao"],
        json!({ "ReordenouFila": { "materia": "Matemática" } })
    );
    assert_eq!(nova["autor"], "Pessoa");
    assert_eq!(nova["impedimento"], Value::Null);
    assert_ne!(nova["lote"], antes.1["linhas"][0]["lote"]);
    invocar(
        &janela,
        "desfazer_lote",
        json!({ "lote": nova["lote"], "agora": INICIO }),
    )?;
    assert_eq!(tela(&janela, 1, INICIO)?, antes);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn configuracao_sem_plano_ou_com_materia_que_nao_existe() -> R {
    let (pasta, banco) = banco_vazio("config-vazia")?;
    let (_vazio, janela) = app(banco, &pasta)?;
    assert_eq!(
        invocar(
            &janela,
            "configuracao",
            json!({ "materia": null, "agora": INICIO })
        )?,
        Value::Null
    );
    let _ = std::fs::remove_dir_all(&pasta);

    let (pasta, _app, janela) = app_da_semana("config-materia")?;
    let ler = |materia: Value, agora: &str| {
        invocar(
            &janela,
            "configuracao",
            json!({ "materia": materia, "agora": agora }),
        )
    };
    // segunda 15:00: a tarefa atual é a de Física
    let tarde = "2027-01-04T15:00:00";
    assert_eq!(ler(json!(3), tarde)?["materia"], 3);
    assert_eq!(ler(Value::Null, tarde)?["materia"], 2);
    // matéria que não existe é como nenhuma: a da tarefa atual e, sem tarefa, a primeira
    assert_eq!(ler(json!(99), tarde)?, ler(Value::Null, tarde)?);
    assert_eq!(ler(json!(99), INICIO)?["materia"], 1);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn rotina_le_mostra_o_efeito_e_so_grava_no_mudar() -> R {
    let (pasta, _app, janela) = app_da_semana("rotina-efeito")?;
    let mut fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let agora = datetime(2027, 1, 4, 5, 0, 0, 0);
    let lida = invocar(&janela, "rotina", json!({ "agora": INICIO }))?;
    let esperada = serde_json::to_value(rotina::ler(fora.recarregar()?, agora))?;
    assert_eq!(lida, esperada);

    let criar =
        json!({ "CriarMateria": { "nome": "Redação", "icone": "pen", "cor": "materia/mat" } });
    let grade =
        json!({ "Grade": { "celulas": [{ "dia": 4, "bloco": 1 }], "conteudo": { "Materia": 3 } } });
    for (mudanca, criada) in [(criar, json!(6)), (grade, Value::Null)] {
        let args = json!({ "mudanca": mudanca, "agora": INICIO });
        let (_, efeito) = rotina::mudar(
            fora.recarregar()?,
            &serde_json::from_value(mudanca.clone())?,
            agora,
        )?;
        let versao = fora.versao_dados()?;
        assert_eq!(
            invocar(&janela, "efeito_na_rotina", args.clone())?,
            serde_json::to_value(efeito)?,
            "{mudanca}"
        );
        assert_eq!(fora.versao_dados()?, versao, "{mudanca}");
        assert_eq!(invocar(&janela, "mudar_rotina", args)?, criada, "{mudanca}");
        assert_ne!(fora.versao_dados()?, versao, "{mudanca}");
    }
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// Os cartões Plano e Blocos e dias: ler, ver o efeito sem gravar, gravar e desfazer tudo.
#[test]
fn blocos_e_datas_mostram_o_efeito_e_so_gravam_no_mudar() -> R {
    let (pasta, _app, janela) = app_da_semana("blocos-e-datas")?;
    let caminho = pasta.join("bosco.db");
    let fora = Banco::abrir(&caminho)?;
    let inicio = fora.estado().clone();
    let agora = datetime(2027, 1, 4, 5, 0, 0, 0);

    let mut pedido = invocar(&janela, "horarios", json!({ "agora": INICIO }))?;
    assert_eq!(pedido, serde_json::to_value(horarios::ler(&inicio, agora))?);
    pedido["blocos"]
        .as_array_mut()
        .ok_or("sem blocos")?
        .remove(1);
    pedido["desde"] = json!("Amanha");
    let (_, nos_horarios) =
        horarios::mudar(&inicio, &serde_json::from_value(pedido.clone())?, agora)?;
    let lido = invocar(&janela, "dados_do_plano", json!({ "agora": INICIO }))?;
    assert_eq!(lido, serde_json::to_value(datas::ler(&inicio, agora))?);
    let mudanca = json!({ "Datas": { "inicio": "2027-01-04", "limite": "2027-11-21", "reta_final": "Junto" } });
    let (_, no_plano) = datas::mudar(&inicio, &serde_json::from_value(mudanca.clone())?, agora)?;

    for (efeito, mudar, args, esperado) in [
        (
            "efeito_no_plano",
            "mudar_plano",
            json!({ "mudanca": mudanca, "agora": INICIO }),
            serde_json::to_value(no_plano)?,
        ),
        (
            "efeito_nos_horarios",
            "mudar_horarios",
            json!({ "pedido": pedido, "agora": INICIO }),
            serde_json::to_value(nos_horarios)?,
        ),
    ] {
        let versao = fora.versao_dados()?;
        assert_eq!(invocar(&janela, efeito, args.clone())?, esperado);
        assert_eq!(fora.versao_dados()?, versao, "{efeito}");
        assert_eq!(invocar(&janela, mudar, args.clone())?, Value::Null);
        assert_ne!(fora.versao_dados()?, versao, "{mudar}");
        assert_eq!(recusa(&janela, efeito, args)?, json!("lote_vazio"));
        assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
        assert_eq!(Banco::abrir(&caminho)?.estado(), &inicio, "{mudar}");
    }
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn apagar_e_trocar_celula_desfazem_identico_tambem_reabrindo() -> R {
    let (pasta, mut banco) = banco_vazio("rotina-desfazer")?;
    let caminho = pasta.join("bosco.db");
    banco.importar(Autor::Pessoa, serde_json::from_str(SEMANA_JSON)?)?;
    // uma mudança sem fim que só começa em fevereiro: a de agora entra com duas inserções
    let futura = Operacao::InserirMudancaNaGrade {
        mudanca: MudancaNaGrade::Celula {
            desde: date(2027, 2, 4),
            ate: Ate::Sempre,
            bloco: Linha(1),
            conteudo: Conteudo::Materia(MateriaId(1)),
        },
        posicao: 0,
    };
    banco.aplicar_montando(Autor::Pessoa, |_| Ok(vec![futura]))?;
    let antes = banco.estado().clone();
    let (_app, janela) = app(banco, &pasta)?;

    let apagar = json!({ "ApagarMateria": { "id": 3 } });
    let trocar =
        json!({ "Grade": { "celulas": [{ "dia": 4, "bloco": 1 }], "conteudo": { "Materia": 2 } } });
    for mudanca in [apagar, trocar] {
        let args = json!({ "mudanca": mudanca, "agora": INICIO });
        assert_eq!(invocar(&janela, "mudar_rotina", args)?, Value::Null);
    }
    let gravado = Banco::abrir(&caminho)?.estado().clone();
    assert_eq!(gravado.mudancas.len(), antes.mudancas.len() + 2);
    assert_eq!(gravado.materias_ativas().count(), 4);

    for _ in 0..2 {
        assert_eq!(invocar(&janela, "desfazer", json!({}))?, json!(true));
    }
    assert_eq!(Banco::abrir(&caminho)?.estado(), &antes);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn recusa_da_rotina_volta_como_codigo_sem_gravar() -> R {
    let (pasta, _app, janela) = app_da_semana("rotina-recusa")?;
    for id in 1..5 {
        let args = json!({ "mudanca": { "ApagarMateria": { "id": id } }, "agora": INICIO });
        invocar(&janela, "mudar_rotina", args)?;
    }
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let versao = fora.versao_dados()?;
    let atividade = json!({ "Grade": { "celulas": [{ "dia": 1, "bloco": 2 }], "conteudo": { "AtividadeFixa": " " } } });
    for (mudanca, codigo) in [
        (json!({ "ApagarMateria": { "id": 5 } }), "ultima_materia"),
        (atividade, "nome_de_atividade_invalido"),
    ] {
        for cmd in ["efeito_na_rotina", "mudar_rotina"] {
            let args = json!({ "mudanca": mudanca, "agora": INICIO });
            assert_eq!(recusa(&janela, cmd, args)?, json!(codigo), "{cmd}");
        }
    }
    assert_eq!(fora.versao_dados()?, versao);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn dia_livre_nao_grava_e_planejar_dia_faz_o_que_ele_mostrou() -> R {
    let (pasta, _app, janela) = app_da_semana("dia-livre")?;
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let dom = "2027-01-10";
    let pedido = |escolhas: Value| json!({ "dia": dom, "escolhas": escolhas, "agora": INICIO });
    let antes = dia_da_semana(&janela, dom, INICIO)?;
    assert_eq!(antes["estudar"], "Sim");

    let vazio = invocar(&janela, "dia_livre", pedido(json!([])))?;
    let matematica = vazio["materias"]
        .as_array()
        .and_then(|ms| ms.iter().find(|m| m["materia"] == 1))
        .ok_or("sem Matemática")?;
    let escolhas = json!([
        { "bloco": 0, "assunto": matematica["assuntos"][0]["assunto"] },
        { "bloco": 1, "assunto": matematica["assuntos"][1]["assunto"] },
    ]);

    let versao = fora.versao_dados()?;
    let mostrado = invocar(&janela, "dia_livre", pedido(escolhas.clone()))?;
    assert_eq!(mostrado["muda"], json!(true));
    assert_ne!(mostrado["efeitos"], json!([]));
    // ler não grava
    assert_eq!(dia_da_semana(&janela, dom, INICIO)?, antes);
    assert_eq!(fora.versao_dados()?, versao);

    let gravado = invocar(&janela, "planejar_dia", pedido(escolhas.clone()))?;
    assert_eq!(gravado, mostrado["efeitos"]);
    assert_ne!(fora.versao_dados()?, versao);
    let depois = dia_da_semana(&janela, dom, INICIO)?;
    for (bloco, escolha) in escolhas
        .as_array()
        .ok_or("sem escolhas")?
        .iter()
        .enumerate()
    {
        assert_eq!(
            depois["celulas"][bloco]["tarefas"][0]["tarefa"]["assunto"],
            escolha["assunto"]
        );
    }

    // as recusas voltam como código, sem gravar
    let versao = fora.versao_dados()?;
    let sumido = pedido(json!([{ "bloco": 2, "assunto": 9999 }]));
    assert_eq!(
        recusa(&janela, "planejar_dia", sumido.clone())?,
        json!("escolha_nao_vale")
    );
    // a leitura tolera a escolha que caiu e diz qual foi
    assert_eq!(invocar(&janela, "dia_livre", sumido)?["cairam"], json!([2]));
    let segunda = json!({ "dia": "2027-01-11", "escolhas": [], "agora": INICIO });
    for cmd in ["dia_livre", "planejar_dia"] {
        assert_eq!(
            recusa(&janela, cmd, segunda.clone())?,
            json!("dia_nao_trocavel")
        );
    }
    assert_eq!(fora.versao_dados()?, versao);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// O que as telas leem de Pendências em `agora`.
fn pendencias(janela: &WebviewWindow<MockRuntime>, agora: &str) -> R<Value> {
    invocar(janela, "pendencias", json!({ "agora": agora }))
}

/// O que a janela "Novo lembrete" manda para uma tarefa de uma vez só.
fn tarefa(texto: &str, categoria: &Value, desde: &str) -> Value {
    let tipo = json!({ "Tarefa": {
        "categoria": categoria, "desde": desde, "repete": "Nao", "ate": null,
    } });
    json!({ "texto": texto, "referencia": "", "materia": null, "tipo": tipo })
}

#[test]
fn lembrete_de_ponta_a_ponta() -> R {
    let (pasta, _app, janela) = app_da_semana("lembrete")?;
    let salvar = |mostrado: Value, dados: Value| json!({ "mostrado": mostrado, "dados": dados, "agora": INICIO });
    let anki = json!({ "id": null, "categoria": { "nome": "Anki", "icone": "star" } });
    let anki = invocar(&janela, "salvar_categoria", anki)?;
    // mudar devolve o mesmo número
    let mudar = json!({ "id": anki, "categoria": { "nome": "Cartões", "icone": "star" } });
    assert_eq!(invocar(&janela, "salvar_categoria", mudar)?, anki);
    let dados = tarefa("Fazer cartões", &anki, "2027-01-04");
    invocar(&janela, "salvar_lembrete", salvar(Value::Null, dados))?;
    let questao =
        json!({ "texto": "Questão 12", "referencia": "", "materia": 1, "tipo": "Questao" });
    invocar(&janela, "salvar_lembrete", salvar(Value::Null, questao))?;

    // ler não grava
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let versao = fora.versao_dados()?;
    let lidas = pendencias(&janela, INICIO)?;
    let volta = invocar(&janela, "volta_na_revisao", json!({ "agora": INICIO }))?;
    assert_eq!(fora.versao_dados()?, versao);
    // os dois comandos só convertem: a resposta é a conta do núcleo, serializada
    let agora = date(2027, 1, 4).at(5, 0, 0, 0);
    let plano = fora.estado();
    assert_eq!(lidas, serde_json::to_value(lembretes::ler(plano, agora))?);
    assert_eq!(
        volta,
        serde_json::to_value(lembretes::volta(plano, agora.date()))?
    );
    assert_eq!(lidas["sino"]["lembretes"], 1);
    assert_eq!(lidas["questoes"][0]["lembrete"]["texto"], "Questão 12");

    let linha = lidas["hoje"][0].clone();
    let vez = json!({ "id": linha["id"], "vez": linha["vez"], "agora": INICIO });
    let mut marcar = vez.clone();
    marcar["errou"] = json!(false);
    invocar(&janela, "marcar_lembrete", marcar.clone())?;
    assert_eq!(pendencias(&janela, INICIO)?["hoje"][0]["estado"], "Feita");
    // a segunda marcação e a janela que leu outro lembrete recebem o código, sem gravar
    let versao = fora.versao_dados()?;
    let codigo = json!("lembrete_mudou");
    assert_eq!(recusa(&janela, "marcar_lembrete", marcar)?, codigo);
    let mut mostrado = linha.clone();
    mostrado["lembrete"]["texto"] = json!("Outro");
    let dados = tarefa("Novo", &anki, "2027-01-04");
    let velho = salvar(mostrado, dados);
    assert_eq!(recusa(&janela, "salvar_lembrete", velho)?, codigo);
    assert_eq!(fora.versao_dados()?, versao);

    invocar(&janela, "desmarcar_lembrete", vez)?;
    assert_eq!(pendencias(&janela, INICIO)?["hoje"][0], linha);
    let id = json!({ "id": linha["id"], "agora": INICIO });
    invocar(&janela, "apagar_lembrete", id.clone())?;
    assert_eq!(pendencias(&janela, INICIO)?["hoje"], json!([]));
    assert_eq!(recusa(&janela, "apagar_lembrete", id)?, codigo);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn revisao_de_ponta_a_ponta() -> R {
    let (pasta, _app, janela) = app_da_semana("revisao")?;
    let t = json!({ "dia": "2027-01-04", "bloco": 0, "assunto": 1001, "parte": 1 });
    invocar(&janela, "marcar_feita", json!({ "t": t, "agora": INICIO }))?;

    // os comandos só convertem: a lista é a conta do núcleo, serializada
    let agora = "2027-01-11T05:00:00";
    let lidas = pendencias(&janela, agora)?;
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let conta = lembretes::ler(fora.estado(), date(2027, 1, 11).at(5, 0, 0, 0));
    assert_eq!(lidas, serde_json::to_value(conta)?);
    let linha = lidas["revisoes"][0]["abertas"][0].clone();
    assert_eq!(linha["assunto"], 1001);

    let responder = json!({
        "assunto": linha["assunto"], "resposta": "VaiRever", "visto": "2027-01-11", "agora": agora,
    });
    invocar(&janela, "responder_revisao", responder.clone())?;
    let bloco = pendencias(&janela, agora)?["revisoes"][0].clone();
    assert_eq!(bloco["abertas"], json!([]));
    assert_eq!(bloco["respondidas"][0]["resposta"]["resposta"], "VaiRever");
    let versao = fora.versao_dados()?;
    let codigo = json!("revisao_mudou");
    assert_eq!(recusa(&janela, "responder_revisao", responder)?, codigo);
    assert_eq!(fora.versao_dados()?, versao);

    let desmarcar = json!({ "assunto": 1001, "dia": "2027-01-11", "agora": agora });
    invocar(&janela, "desmarcar_revisao", desmarcar.clone())?;
    assert_eq!(pendencias(&janela, agora)?, lidas);
    assert_eq!(recusa(&janela, "desmarcar_revisao", desmarcar)?, codigo);

    let valem = || -> R<Value> {
        let lida = json!({ "materia": null, "agora": agora });
        Ok(invocar(&janela, "configuracao", lida)?["intervalos"].clone())
    };
    assert_eq!(valem()?, json!([7, 30]));
    let definir = |dias: &[u16]| json!({ "intervalos": dias });
    invocar(&janela, "definir_intervalos", definir(&[1, 7, 15]))?;
    assert_eq!(valem()?, json!([1, 7, 15]));
    for (dias, codigo) in [
        (&[1, 7, 15][..], "lote_vazio"),
        (&[7, 1], "intervalos_invalidos"),
    ] {
        let r = recusa(&janela, "definir_intervalos", definir(dias))?;
        assert_eq!(r, json!(codigo));
    }
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

/// A categoria UERJ com estas áreas, como (número, nome).
fn uerj(areas: &[(u8, &str)]) -> Value {
    let area = |&(id, nome): &(u8, &str)| json!({ "id": id, "nome": nome, "cor": "materia/mat", "questoes": 30 });
    let areas: Vec<Value> = areas.iter().map(area).collect();
    json!({ "nome": "UERJ", "formato": { "Areas": areas }, "apagada": null })
}

fn salvar_categoria(mostrada: &Value, categoria: &Value) -> Value {
    json!({ "mostrada": mostrada, "categoria": categoria })
}

fn categorias_de_simulado(janela: &WebviewWindow<MockRuntime>) -> R<Vec<Value>> {
    let lidas = invocar(janela, "simulados", json!({}))?;
    Ok(lidas["categorias"].as_array().ok_or("sem lista")?.clone())
}

#[test]
fn categoria_de_simulado_de_ponta_a_ponta() -> R {
    let (pasta, _app, janela) = app_da_semana("categoria-de-simulado")?;
    let comando = "salvar_categoria_de_simulado";
    let mudou = "categoria_de_simulado_mudou";
    let ler = || categorias_de_simulado(&janela);
    assert_eq!(ler()?, [] as [Value; 0]);

    // as do ENEM, uma vez só
    invocar(&janela, "usar_categorias_do_enem", json!({}))?;
    let r = recusa(&janela, "usar_categorias_do_enem", json!({}))?;
    assert_eq!(r, mudou);
    let lidas: Vec<Value> = ler()?.iter().map(|c| c["categoria"].clone()).collect();
    let prontas = serde_json::to_value(modelos::categorias_de_simulado())?;
    assert_eq!(json!(lidas), prontas);

    // criar devolve o número novo; mudar, o mesmo
    let criar = salvar_categoria(&Value::Null, &uerj(&[(0, "Exatas")]));
    let id = invocar(&janela, comando, criar.clone())?;
    assert_eq!(id, 4);
    let r = recusa(&janela, comando, criar)?;
    assert_eq!(r, "nome_de_categoria_de_simulado_repetido");
    let gravada = uerj(&[(1, "Exatas")]);
    assert_eq!(ler()?[3]["categoria"], gravada);
    let maior = uerj(&[(1, "Exatas"), (0, "Humanas")]);
    let editar = salvar_categoria(&json!([id, gravada]), &maior);
    assert_eq!(invocar(&janela, comando, editar.clone())?, id);
    assert_eq!(recusa(&janela, comando, editar)?, mudou);
    let duas = uerj(&[(1, "Exatas"), (2, "Humanas")]);
    assert_eq!(ler()?[3]["categoria"], duas);

    // cada recusa com o código, sem gravar
    let registro = json!({
        "mostrado": null, "agora": INICIO,
        "dados": {
            "categoria": id, "prova": "UERJ 2026", "data": "2026-11-08", "minutos": null,
            "acertos": [{ "area": 1, "certas": 19, "questoes": 30 }],
        },
    });
    invocar(&janela, "salvar_simulado", registro)?;
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let versao = fora.versao_dados()?;
    let inteira = |questoes: u16, meta: u16| {
        let formato = json!({ "Inteira": { "questoes": questoes, "meta": meta } });
        json!({ "nome": "Lista", "formato": formato, "apagada": null })
    };
    let mut sem_nome = uerj(&[(0, "Exatas")]);
    sem_nome["nome"] = json!("");
    let mostrada = json!([id, duas]);
    for (mostrada, categoria, codigo) in [
        (&mostrada, duas, "lote_vazio"),
        (&mostrada, uerj(&[]), "areas_invalidas"),
        (&mostrada, uerj(&[(2, "Humanas")]), "area_em_uso"),
        (
            &Value::Null,
            sem_nome,
            "nome_de_categoria_de_simulado_invalido",
        ),
        (&Value::Null, inteira(0, 40), "questoes_invalidas"),
        (&Value::Null, inteira(15, 0), "meta_invalida"),
    ] {
        let args = salvar_categoria(mostrada, &categoria);
        assert_eq!(recusa(&janela, comando, args)?, codigo);
    }
    assert_eq!(fora.versao_dados()?, versao);

    let apagar = json!({ "id": id, "agora": INICIO });
    invocar(&janela, "apagar_categoria_de_simulado", apagar.clone())?;
    let r = recusa(&janela, "apagar_categoria_de_simulado", apagar)?;
    assert_eq!(r, mudou);
    assert_eq!(ler()?.len(), 3);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

#[test]
fn simulado_de_ponta_a_ponta() -> R {
    let (pasta, _app, janela) = app_da_semana("simulado")?;
    let categoria = salvar_categoria(&Value::Null, &uerj(&[(0, "Exatas")]));
    let id = invocar(&janela, "salvar_categoria_de_simulado", categoria)?;
    let dados = |data: &str, certas: u16| {
        json!({
            "categoria": id, "prova": " UERJ  2026", "data": data, "minutos": 312,
            "acertos": [{ "area": 1, "certas": certas, "questoes": 30 }],
        })
    };
    let salvar = |mostrado: &Value, dados: Value| json!({ "mostrado": mostrado, "dados": dados, "agora": INICIO });
    let novo = Value::Null;
    invocar(
        &janela,
        "salvar_simulado",
        salvar(&novo, dados("2026-11-08", 19)),
    )?;

    // ler não grava, e os comandos só convertem: a resposta é a conta do núcleo, serializada
    let fora = Banco::abrir(&pasta.join("bosco.db"))?;
    let versao = fora.versao_dados()?;
    let lidas = invocar(&janela, "simulados", json!({}))?;
    assert_eq!(lidas, serde_json::to_value(simulados::ler(fora.estado()))?);
    // a segunda vez da mesma área iria para outra linha; na edição, o próprio não conta
    for (id, vez) in [(Value::Null, 2), (json!(1), 1)] {
        let args = json!({ "id": id, "dados": dados("2027-01-04", 20) });
        assert_eq!(invocar(&janela, "lugar_do_simulado", args)?, vez);
    }
    let linha = lidas["categorias"][0]["linhas"][0].clone();
    assert_eq!(linha["prova"], "UERJ 2026");
    let total = json!({ "certas": 19, "questoes": 30, "por_cento": 63 });
    assert_eq!(linha["total"], total);

    // cada recusa com o código, sem gravar
    let mostrado = linha["registros"][0].clone();
    let com = |campo: &str, valor: Value| {
        let mut d = dados("2026-11-08", 19);
        d[campo] = valor;
        d
    };
    let acertos =
        |certas: u16, questoes: u16| json!([{ "area": 1, "certas": certas, "questoes": questoes }]);
    let mudou = "categoria_de_simulado_mudou";
    for (mostrado, dados, codigo) in [
        (&mostrado, dados("2026-11-08", 19), "lote_vazio"),
        (&mostrado, com("categoria", json!(99)), "simulado_mudou"),
        (&novo, com("categoria", json!(99)), mudou),
        (&novo, dados("2027-01-05", 19), "data_do_simulado_invalida"),
        (&novo, com("prova", json!(" ")), "prova_invalida"),
        (&novo, com("minutos", json!(1441)), "tempo_invalido"),
        (&novo, com("acertos", acertos(31, 30)), "acertos_invalidos"),
        (&novo, com("acertos", acertos(0, 0)), "questoes_invalidas"),
    ] {
        let r = recusa(&janela, "salvar_simulado", salvar(mostrado, dados))?;
        assert_eq!(r, codigo);
    }
    assert_eq!(fora.versao_dados()?, versao);

    // editar, e a janela que ainda mostra o de antes
    let editar = salvar(&mostrado, dados("2026-11-08", 20));
    invocar(&janela, "salvar_simulado", editar.clone())?;
    let r = recusa(&janela, "salvar_simulado", editar)?;
    assert_eq!(r, "simulado_mudou");
    let linhas = || -> R<Value> { Ok(categorias_de_simulado(&janela)?[0]["linhas"].clone()) };
    assert_eq!(linhas()?[0]["total"]["certas"], 20);

    let apagar = json!({ "id": 1, "agora": INICIO });
    invocar(&janela, "apagar_simulado", apagar.clone())?;
    let r = recusa(&janela, "apagar_simulado", apagar)?;
    assert_eq!(r, "simulado_mudou");
    assert_eq!(linhas()?, json!([]));
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
