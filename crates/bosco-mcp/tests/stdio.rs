//! Sobe o binário, fala MCP com ele por stdio e confere no banco o que ele gravou.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{
    BlocoDaRotina, Linha, Materia, MateriaId, Plano, RotinaDoPlano, Tarefa,
};
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};

const PEDIDOS: [&str; 6] = [
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}"#,
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":["Cinemática","Dinâmica"],"blocos":2}}}"#,
    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Biologia","nomes":["Célula"],"blocos":1}}}"#,
    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":["Óptica"],"blocos":0}}}"#,
    r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Química","nomes":["Mol"],"blocos":1}}}"#,
];

#[test]
fn criar_assuntos_por_stdio() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    // Química, apagada: a IA não cria assunto nela
    Banco::abrir(&caminho)?.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: [
            ("Física", None),
            ("Química", Some(jiff::civil::date(2027, 1, 4))),
        ]
        .into_iter()
        .zip(1..)
        .map(|((nome, apagada), id)| {
            let materia = Materia {
                nome: nome.into(),
                apagada,
                ..Materia::default()
            };
            Operacao::CriarMateria(MateriaId(id), materia)
        })
        .collect(),
    })?;

    let mut mcp = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .env("XDG_DATA_HOME", &pasta)
        .env("LOCALAPPDATA", &pasta)
        .env("HOME", &pasta)
        .arg(&caminho)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut entrada = mcp.stdin.take().ok_or("sem stdin")?;
    for pedido in PEDIDOS {
        writeln!(entrada, "{pedido}")?;
    }
    let (mut criou, mut recusou, mut sem_blocos, mut apagada) = (None, None, None, None);
    for linha in BufReader::new(mcp.stdout.take().ok_or("sem stdout")?).lines() {
        let linha = linha?;
        if linha.contains(r#""id":2"#) {
            criou = Some(linha);
        } else if linha.contains(r#""id":3"#) {
            recusou = Some(linha);
        } else if linha.contains(r#""id":4"#) {
            sem_blocos = Some(linha);
        } else if linha.contains(r#""id":5"#) {
            apagada = Some(linha);
        }
        if criou.is_some() && recusou.is_some() && sem_blocos.is_some() && apagada.is_some() {
            break;
        }
    }
    // fechar o stdin encerra o conector
    drop(entrada);
    assert!(mcp.wait()?.success());

    let criou = criou.ok_or("sem resposta ao pedido 2")?;
    assert!(!criou.contains(r#""isError":true"#), "{criou}");
    // matéria que não existe: erro para a IA, e nada gravado
    let recusou = recusou.ok_or("sem resposta ao pedido 3")?;
    assert!(recusou.contains(r#""isError":true"#), "{recusou}");
    assert!(recusou.contains("Biologia"), "{recusou}");
    // assunto de 0 blocos: erro de regra do núcleo, e nada gravado
    let sem_blocos = sem_blocos.ok_or("sem resposta ao pedido 4")?;
    assert!(sem_blocos.contains(r#""isError":true"#), "{sem_blocos}");
    assert!(sem_blocos.contains("bloco"), "{sem_blocos}");

    let apagada = apagada.ok_or("sem resposta ao pedido 5")?;
    assert!(apagada.contains(r#""isError":true"#), "{apagada}");

    let banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.historico()?, [1, 2]);
    assert!(!banco.estado().filas.contains_key(&MateriaId(2)));
    let nomes: Vec<_> = banco.estado().filas[&MateriaId(1)]
        .iter()
        .map(|a| a.nome.as_str())
        .collect();
    assert_eq!(nomes, ["Cinemática", "Dinâmica"]);
    drop(banco);
    // o erro esperado foi registrado na pasta de teste, não na do sistema
    assert!(pasta.join("dev.bosco.estudos/logs").is_dir());
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

const PEDIDOS_LISTAR: [&str; 6] = [
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}"#,
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"listar_assuntos","arguments":{"materia":"Física"}}}"#,
    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"listar_assuntos","arguments":{"materia":"Biologia"}}}"#,
    r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"listar_assuntos","arguments":{"materia":"Física"}}}"#,
    r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"listar_materias","arguments":{}}}"#,
];

#[test]
fn listar_assuntos_por_stdio() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-mcp-listar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    Banco::abrir(&caminho)?.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        // Biologia, apagada: para a IA, é como se não existisse
        operacoes: [
            ("Física", None),
            ("Biologia", Some(jiff::civil::date(2027, 1, 4))),
        ]
        .into_iter()
        .zip(1..)
        .map(|((nome, apagada), id)| {
            let materia = Materia {
                nome: nome.into(),
                apagada,
                ..Materia::default()
            };
            Operacao::CriarMateria(MateriaId(id), materia)
        })
        .collect(),
    })?;

    // Cinemática (1): nenhuma parte feita; Dinâmica (2): só a parte 1, marcada em 2 dias;
    // Óptica (3): as duas; Vetores (4): 1 bloco, nenhuma feita
    let mut banco = Banco::abrir(&caminho)?;
    let nomes = vec!["Cinemática".into(), "Dinâmica".into(), "Óptica".into()];
    banco.criar_assuntos(
        Autor::IaMcp,
        "Física",
        nomes,
        2,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    banco.criar_assuntos(
        Autor::IaMcp,
        "Física",
        vec!["Vetores".into()],
        1,
        jiff::civil::date(2027, 1, 11).at(7, 0, 0, 0),
    )?;
    let feita = |dia: &str, assunto: u32, parte: u8| -> Result<Operacao, Box<dyn Error>> {
        let t: Tarefa = serde_json::from_value(serde_json::json!(
            {"dia": dia, "bloco": 1, "assunto": assunto, "parte": parte}
        ))?;
        Ok(Operacao::MarcarFeita(t.into()))
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![
            feita("2026-12-01", 2, 1)?,
            feita("2026-12-02", 2, 1)?,
            feita("2026-12-01", 3, 1)?,
            feita("2026-12-02", 3, 2)?,
        ],
    })?;
    drop(banco);

    let mut mcp = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .env("XDG_DATA_HOME", &pasta)
        .env("LOCALAPPDATA", &pasta)
        .env("HOME", &pasta)
        .arg(&caminho)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut entrada = mcp.stdin.take().ok_or("sem stdin")?;
    for pedido in PEDIDOS_LISTAR {
        writeln!(entrada, "{pedido}")?;
    }
    let mut respostas = [None, None, None, None];
    for linha in BufReader::new(mcp.stdout.take().ok_or("sem stdout")?).lines() {
        let linha = linha?;
        for (i, id) in [3, 4, 5, 6].into_iter().enumerate() {
            if linha.contains(&format!(r#""id":{id},"#)) {
                respostas[i] = Some(linha.clone());
            }
        }
        if respostas.iter().all(Option::is_some) {
            break;
        }
    }
    drop(entrada);
    assert!(mcp.wait()?.success());

    let [lista, inexistente, de_novo, materias] = respostas.map(|r| r.ok_or("sem resposta"));
    let (lista, inexistente, de_novo) = (lista?, inexistente?, de_novo?);
    let materias = materias?;
    assert!(materias.contains(r#""text":"Física""#), "{materias}");
    assert!(!lista.contains(r#""isError":true"#), "{lista}");
    // a resposta é um JSON com as linhas separadas por \n; confere cada linha inteira, em ordem
    let linhas = [
        "1 | Cinemática | 2 blocos",
        "2 | Dinâmica | 2 blocos | 1 de 2 feitos",
        "3 | Óptica | 2 blocos | feito",
        "4 | Vetores | 1 bloco",
    ];
    assert!(lista.contains(&linhas.join("\\n")), "{lista}");
    assert!(inexistente.contains(r#""isError":true"#), "{inexistente}");
    assert!(inexistente.contains("Biologia"), "{inexistente}");
    assert_eq!(lista, de_novo.replace(r#""id":5"#, r#""id":3"#));

    // ler não grava lote
    assert_eq!(Banco::abrir(&caminho)?.historico()?, [1, 2, 3, 4]);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}

const PEDIDOS_COM_ROTINAS: [&str; 5] = [
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}"#,
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"listar_assuntos","arguments":{"materia":"Física"}}}"#,
    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":["Ondas"],"blocos":1}}}"#,
    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"listar_assuntos","arguments":{"materia":"Física"}}}"#,
];

/// Um plano que mudou de blocos: o do começo e, de quinta em diante, sem a Tarde.
#[test]
fn le_e_grava_num_plano_com_rotinas() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-mcp-rotinas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    let plano: Plano = include_str!("../../bosco-nucleo/tests/fixtures/semana.json").parse()?;
    let rotina = |desde, tirar: Option<u8>| RotinaDoPlano {
        desde,
        blocos: (0..)
            .zip(&plano.blocos)
            .filter(|(linha, _)| Some(*linha) != tirar)
            .map(|(linha, b)| BlocoDaRotina {
                linha: Linha(linha),
                bloco: b.clone(),
                cortado: None,
            })
            .collect(),
        dias_ativos: plano.dias_ativos.clone(),
        tempo_livre_minutos_semana: plano.tempo_livre_minutos_semana,
    };
    let rotinas = vec![
        rotina(plano.inicio, None),
        rotina(jiff::civil::date(2027, 1, 7), Some(1)),
    ];
    let mut banco = Banco::abrir(&caminho)?;
    banco.importar(Autor::Pessoa, plano.clone())?;
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::DefinirRotinas(rotinas.clone())],
    })?;
    drop(banco);

    let mut mcp = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .env("XDG_DATA_HOME", &pasta)
        .env("LOCALAPPDATA", &pasta)
        .env("HOME", &pasta)
        .arg(&caminho)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut entrada = mcp.stdin.take().ok_or("sem stdin")?;
    let mut saida = BufReader::new(mcp.stdout.take().ok_or("sem stdout")?).lines();
    let mut respostas = Vec::new();
    // um pedido por vez: a lista de depois tem de vir depois da gravação
    for (i, pedido) in PEDIDOS_COM_ROTINAS.into_iter().enumerate() {
        writeln!(entrada, "{pedido}")?;
        // a notificação não tem resposta
        if i != 1 {
            respostas.push(saida.next().ok_or("o conector fechou")??);
        }
    }
    drop(entrada);
    assert!(mcp.wait()?.success());

    let [_, antes, criou, depois] = respostas.as_slice() else {
        return Err("faltam respostas".into());
    };
    for r in [antes, criou, depois] {
        assert!(!r.contains(r#""isError":true"#), "{r}");
    }
    assert!(!antes.contains("Ondas"), "{antes}");
    assert!(depois.contains("Ondas"), "{depois}");
    // quem gravou não mexeu nos blocos
    assert_eq!(Banco::abrir(&caminho)?.estado().rotinas, rotinas);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
