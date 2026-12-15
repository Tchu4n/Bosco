//! Sobe o binário, fala MCP com ele por stdio e confere no banco o que ele gravou.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use bosco_nucleo::banco::Banco;
use bosco_nucleo::modelo::{Materia, MateriaId};
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};

const PEDIDOS: [&str; 5] = [
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"teste","version":"0"}}}"#,
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":["Cinemática","Dinâmica"],"blocos":2}}}"#,
    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Biologia","nomes":["Célula"],"blocos":1}}}"#,
    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"criar_assuntos","arguments":{"materia":"Física","nomes":["Óptica"],"blocos":0}}}"#,
];

#[test]
fn criar_assuntos_por_stdio() -> Result<(), Box<dyn Error>> {
    let pasta = std::env::temp_dir().join(format!("bosco-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    Banco::abrir(&caminho)?.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::CriarMateria(
            MateriaId(1),
            Materia {
                nome: "Física".into(),
            },
        )],
    })?;

    let mut mcp = Command::new(env!("CARGO_BIN_EXE_bosco-mcp"))
        .arg(&caminho)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut entrada = mcp.stdin.take().ok_or("sem stdin")?;
    for pedido in PEDIDOS {
        writeln!(entrada, "{pedido}")?;
    }
    let (mut criou, mut recusou, mut sem_blocos) = (None, None, None);
    for linha in BufReader::new(mcp.stdout.take().ok_or("sem stdout")?).lines() {
        let linha = linha?;
        if linha.contains(r#""id":2"#) {
            criou = Some(linha);
        } else if linha.contains(r#""id":3"#) {
            recusou = Some(linha);
        } else if linha.contains(r#""id":4"#) {
            sem_blocos = Some(linha);
        }
        if criou.is_some() && recusou.is_some() && sem_blocos.is_some() {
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

    let banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.historico()?, [1, 2]);
    let nomes: Vec<_> = banco.estado().filas[&MateriaId(1)]
        .iter()
        .map(|a| a.nome.as_str())
        .collect();
    assert_eq!(nomes, ["Cinemática", "Dinâmica"]);
    drop(banco);
    let _ = std::fs::remove_dir_all(&pasta);
    Ok(())
}
