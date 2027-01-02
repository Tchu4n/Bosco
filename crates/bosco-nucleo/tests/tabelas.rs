//! O plano em tabelas (migração 3): ida e volta, banco antigo do Plano 1 e tempo do lote.

#[path = "comum/aula.rs"]
mod aula;
#[allow(dead_code)] // cada suíte usa uma parte
#[path = "comum/simulados.rs"]
mod simulados;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;
use std::time::Instant;

use aula::com_aula;
use bosco_nucleo::banco::Banco;
use bosco_nucleo::exemplo;
use bosco_nucleo::lembretes;
use bosco_nucleo::modelo::{
    Agendada, Aniversario, AssuntoId, Ate, AtividadeFeita, Bloco, BlocoDaRotina,
    CategoriaDeSimuladoId, CategoriaId, Conteudo, DiaEspecial, Estado, Lembrete, LembreteFeito,
    LembreteId, Linha, MateriaId, MudancaNaGrade, Perfil, Plano, Repeticao, RespostaDaRevisao,
    RevisaoRespondida, RotinaDoPlano, Simulado, SimuladoId, Tarefa, TipoAssunto, TipoDeLembrete,
    TipoDia,
};
use bosco_nucleo::modelos::{self, Modelo};
use bosco_nucleo::motor;
use bosco_nucleo::operacoes::{Autor, Lote, Operacao};
use bosco_nucleo::rascunho::Rascunho;
use bosco_nucleo::tabelas;
use jiff::civil::{Date, DateTime, Weekday, date, time};
use rusqlite::{Connection, TransactionBehavior};

type R = Result<(), Box<dyn Error>>;

fn pasta(nome: &str) -> Result<PathBuf, Box<dyn Error>> {
    let p = std::env::temp_dir().join(format!("bosco-tabelas-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

fn enem() -> Result<Plano, Box<dyn Error>> {
    Ok(include_str!("fixtures/enem_medicina.json").parse()?)
}

/// O estado do plano de exemplo, aplicando as operações a um estado vazio.
fn exemplo_aplicado() -> Result<Estado, Box<dyn Error>> {
    let mut estado = Estado::default();
    for op in exemplo::operacoes() {
        op.aplicar(&mut estado)?;
    }
    Ok(estado)
}

/// Grava `plano` nas tabelas de um banco recém-aberto e o lê de volta, por outra conexão.
fn ida_e_volta(nome: &str, plano: &Plano) -> Result<Plano, Box<dyn Error>> {
    let p = pasta(nome)?;
    let caminho = p.join("bosco.db");
    drop(Banco::abrir(&caminho)?);
    let mut conexao = Connection::open(&caminho)?;
    let tx = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tabelas::gravar(&tx, plano)?;
    tx.commit()?;
    // regravar por cima também não pode deixar resto
    let tx = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tabelas::gravar(&tx, plano)?;
    let lido = tabelas::ler(&tx)?;
    tx.commit()?;
    let _ = std::fs::remove_dir_all(&p);
    Ok(lido)
}

#[test]
fn gravar_e_ler_volta_igual() -> R {
    let mut exemplo = exemplo_aplicado()?;
    // os campos do modelo ampliado também voltam: perfil com aniversário, nome, ícone e cor
    exemplo.nome = "Plano de teste".to_owned();
    exemplo.perfil = Perfil {
        nome: "Ana".to_owned(),
        aniversario: Some(Aniversario { dia: 9, mes: 12 }),
    };
    exemplo.tempo_livre_minutos_semana = 240;
    assert!(
        exemplo
            .materias
            .values()
            .all(|m| !m.icone.is_empty() && !m.cor.is_empty())
    );
    if let Some(a) = exemplo.filas.values_mut().flatten().next() {
        a.tipo = TipoAssunto::Leitura;
    }
    if let Some(a) = exemplo.filas.values_mut().flatten().nth(1) {
        a.tipo = TipoAssunto::Projeto;
    }
    // fila vazia e matéria sem fila têm de sobreviver, e a atividade fixa leva o texto
    assert_eq!(ida_e_volta("exemplo", &exemplo)?, exemplo);
    exemplo.feitas.push(
        Tarefa {
            dia: date(2026, 12, 14),
            bloco: 0,
            assunto: AssuntoId(1),
            parte: 1,
        }
        .into(),
    );
    assert_eq!(ida_e_volta("exemplo-feita", &exemplo)?, exemplo);
    assert_eq!(ida_e_volta("vazio", &Estado::default())?, Estado::default());
    let enem = enem()?;
    assert_eq!(ida_e_volta("enem", &enem)?, enem);
    Ok(())
}

#[test]
fn atividade_fixa_guarda_o_texto() -> R {
    use bosco_nucleo::modelo::{Celula, Conteudo, Fase, TipoFase};
    use jiff::civil::Weekday;
    let mut plano = exemplo_aplicado()?;
    plano.fases = vec![Fase {
        nome: "Reta, com acento".to_owned(),
        inicio: plano.inicio,
        fim: plano.limite,
        tipo: TipoFase::Conteudo,
        grade: Some(vec![
            Celula {
                dia_semana: Weekday::Monday,
                bloco: 0,
                conteudo: Conteudo::AtividadeFixa("Natação, com acento".to_owned()),
            },
            Celula {
                dia_semana: Weekday::Monday,
                bloco: 1,
                conteudo: Conteudo::Revisao,
            },
            Celula {
                dia_semana: Weekday::Tuesday,
                bloco: 0,
                conteudo: Conteudo::Livre,
            },
            Celula {
                dia_semana: Weekday::Tuesday,
                bloco: 1,
                conteudo: Conteudo::Simulado,
            },
        ]),
    }];
    assert_eq!(ida_e_volta("fixa", &plano)?, plano);
    Ok(())
}

/// Tira de um JSON do modelo novo o que o Plano 1 não conhecia: o que ele gravava.
fn como_no_plano_1(json: &mut serde_json::Value) {
    use serde_json::Value;
    fn tirar(v: &mut Value, chaves: &[&str]) {
        if let Value::Object(o) = v {
            for c in chaves {
                o.remove(*c);
            }
        }
    }
    const PLANO: [&str; 5] = [
        "nome",
        "perfil",
        "blocos",
        "dias_ativos",
        "tempo_livre_minutos_semana",
    ];
    match json {
        // o estado
        Value::Object(o) if o.contains_key("filas") => {
            tirar(json, &PLANO);
            if let Value::Object(o) = json {
                o.insert("tempo_livre_blocos_semana".into(), 0.into());
                for m in o
                    .get_mut("materias")
                    .into_iter()
                    .filter_map(|m| m.as_object_mut())
                {
                    m.values_mut().for_each(|m| tirar(m, &["icone", "cor"]));
                }
                let filas = o.get_mut("filas").and_then(Value::as_object_mut);
                for fila in filas.into_iter().flat_map(|f| f.values_mut()) {
                    for a in fila.as_array_mut().into_iter().flatten() {
                        tirar(a, &["tipo"]);
                    }
                }
            }
        }
        // as operações
        Value::Object(o) => {
            if let Some(p) = o.get_mut("DefinirPlano") {
                tirar(p, &PLANO);
                if let Value::Object(p) = p {
                    p.insert("tempo_livre_blocos_semana".into(), 0.into());
                }
            }
            if let Some(Value::Array(c)) = o.get_mut("CriarMateria") {
                for m in c {
                    tirar(m, &["icone", "cor"]);
                }
            }
            // o Plano 1 gravava `CriarAssunto`, sem a posição
            if let Some(mut i) = o.remove("InserirAssunto") {
                o.insert("CriarAssunto".into(), i["assunto"].take());
            }
            if let Some(a) = o.get_mut("CriarAssunto") {
                tirar(a, &["tipo"]);
            }
        }
        _ => {}
    }
}

fn no_plano_1<T: serde::Serialize>(valor: &T) -> Result<String, Box<dyn Error>> {
    let mut json = serde_json::to_value(valor)?;
    como_no_plano_1(&mut json);
    Ok(json.to_string())
}

/// O banco como o Plano 1 o deixava: migrações 1 e 2, estado e operações em JSON do Plano 1
/// (sem os campos do modelo ampliado), lote 1 feito. Devolve o estado lido desse JSON.
fn banco_do_plano_1(caminho: &std::path::Path) -> Result<Estado, Box<dyn Error>> {
    let conexao = Connection::open(caminho)?;
    conexao.execute_batch(
        "CREATE TABLE estado (id INTEGER PRIMARY KEY CHECK (id = 1), dados TEXT NOT NULL);
         CREATE TABLE operacao (
             id INTEGER PRIMARY KEY, lote INTEGER NOT NULL, autor TEXT NOT NULL,
             quando TEXT NOT NULL, dados TEXT NOT NULL, inversa TEXT NOT NULL
         );
         ALTER TABLE operacao ADD COLUMN desfeita INTEGER NOT NULL DEFAULT 0;",
    )?;
    let mut estado = Estado::default();
    for op in exemplo::operacoes() {
        let inversa = op.inversa(&estado);
        op.aplicar(&mut estado)?;
        conexao.execute(
            "INSERT INTO operacao (lote, autor, quando, dados, inversa) VALUES (1, 'Pessoa', '2026-12-14T10:00:00Z', ?1, ?2)",
            [no_plano_1(&op)?, no_plano_1(&inversa)?],
        )?;
    }
    let antigo = no_plano_1(&estado)?;
    conexao.execute("INSERT INTO estado (id, dados) VALUES (1, ?1)", [&antigo])?;
    conexao.pragma_update(None, "user_version", 2)?;
    // o Plano 1 não conhecia os campos novos: eles chegam com os padrões
    let lido: Estado = antigo.parse()?;
    assert_eq!(lido.tempo_livre_minutos_semana, 0);
    assert!(lido.blocos.is_empty() && lido.materias.values().all(|m| m.cor.is_empty()));
    Ok(lido)
}

#[test]
fn banco_v1_migra() -> R {
    let p = pasta("v1")?;
    let caminho = p.join("bosco.db");
    let antes = com_aula(banco_do_plano_1(&caminho)?);
    let banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &antes);
    assert_eq!(banco.historico()?, [1]);
    drop(banco);
    {
        let conexao = Connection::open(&caminho)?;
        let versao: u32 = conexao.pragma_query_value(None, "user_version", |l| l.get(0))?;
        assert_eq!(versao, 11);
        let sobrou: bool = conexao.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'estado')",
            [],
            |l| l.get(0),
        )?;
        assert!(!sobrou, "a tabela estado some depois de copiada");
    }
    // reabrir não converte de novo, e o histórico antigo continua desfazendo e refazendo
    let mut banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &antes);
    assert_eq!(banco.desfazer()?, Some(1));
    let vazio = com_aula(Estado::default());
    assert_eq!(banco.estado(), &vazio);
    assert_eq!(Banco::abrir(&caminho)?.estado(), &vazio);
    assert_eq!(banco.refazer()?, Some(1));
    assert_eq!(banco.estado(), &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn banco_novo_nasce_vazio_e_sem_estado() -> R {
    let p = pasta("novo")?;
    let caminho = p.join("bosco.db");
    let banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &Estado::default());
    drop(banco);
    let conexao = Connection::open(&caminho)?;
    let tabelas: Vec<String> = conexao
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?
        .query_map([], |l| l.get(0))?
        .collect::<Result<_, _>>()?;
    for esperada in [
        "assunto",
        "bloco_da_rotina",
        "bloco_inicial",
        "celula",
        "dia_ativo",
        "dia_da_rotina",
        "fase",
        "feita",
        "fila",
        "materia",
        "perfil",
        "plano",
        "rotina",
    ] {
        assert!(tabelas.iter().any(|t| t == esperada), "falta {esperada}");
    }
    assert!(!tabelas.iter().any(|t| t == "estado" || t == "bloco"));
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn lote_enem_mede_o_tempo() -> R {
    let p = pasta("tempo")?;
    let mut banco = Banco::abrir(&p.join("bosco.db"))?;
    banco.importar(Autor::Pessoa, enem()?)?;
    let primeiro = banco
        .estado()
        .filas
        .values()
        .flatten()
        .map(|a| a.id)
        .min()
        .ok_or("fila vazia")?;
    let mut medidas = Vec::new();
    for bloco in 0..20_u8 {
        let t = Tarefa {
            dia: date(2026, 1, 5),
            bloco,
            assunto: primeiro,
            parte: 1,
        };
        let comeco = Instant::now();
        banco.aplicar(Lote {
            id: 0,
            autor: Autor::Pessoa,
            operacoes: vec![Operacao::MarcarFeita(t.into())],
        })?;
        medidas.push(comeco.elapsed());
    }
    medidas.sort();
    // sem reprovar: o disco do CI varia; o limite de 50 ms é conferido em --release
    println!("mediana de 20 MarcarFeita no ENEM: {:?}", medidas[10]);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

fn agendada(assunto: u32, dia: i8) -> Agendada {
    Agendada {
        assunto: AssuntoId(assunto),
        parte: 1,
        dia: date(2026, 12, dia),
        bloco: 1,
        // a coluna nova vai e volta: 70, e não a duração do bloco
        minutos: 70,
    }
}

/// Uma operação gravada antes de a agendada ter `minutos` continua lendo, com 0.
#[test]
fn agendar_antigo_sem_minutos_le() -> R {
    let antiga: Operacao = serde_json::from_str(
        r#"{"Agendar":{"assunto":1,"parte":1,"dia":"2026-12-15","bloco":1}}"#,
    )?;
    let Operacao::Agendar(a) = antiga else {
        return Err("não é Agendar".into());
    };
    assert_eq!(a.minutos, 0);
    assert_eq!(
        (a.assunto, a.dia, a.bloco),
        (AssuntoId(1), date(2026, 12, 15), 1)
    );
    Ok(())
}

#[test]
fn ida_e_volta_das_tabelas() -> R {
    let mut plano = exemplo_aplicado()?;
    plano.agendadas = vec![agendada(1, 15), agendada(2, 16)];
    plano.dias_completos = vec![date(2026, 12, 14), date(2026, 12, 15)];
    plano.dia_resolvido = Some(date(2026, 12, 14));
    assert_eq!(ida_e_volta("novas", &plano)?, plano);
    // sem as três coisas novas, voltam vazias
    let vazio = exemplo_aplicado()?;
    let lido = ida_e_volta("sem-novas", &vazio)?;
    assert!(lido.agendadas.is_empty() && lido.dias_completos.is_empty());
    assert_eq!(lido.dia_resolvido, None);
    assert!(lido.mudancas.is_empty() && lido.dias_especiais.is_empty());
    assert!(lido.atividades_feitas.is_empty());
    // a matéria apagada com a data, e as atividades fixas feitas
    let mut plano = exemplo_aplicado()?;
    plano
        .materias
        .get_mut(&MateriaId(2))
        .ok_or("sem Física")?
        .apagada = Some(date(2026, 12, 16));
    plano.atividades_feitas = [(15, 2, "Natação"), (14, 0, "Inglês, com acento")]
        .map(|(dia, bloco, nome)| AtividadeFeita {
            dia: date(2026, 12, dia),
            bloco,
            nome: nome.into(),
            minutos: 120,
        })
        .into();
    assert_eq!(ida_e_volta("apagada", &plano)?, plano);
    // mudanças dos dois tipos, com os três `Ate` e cada conteúdo, na ordem de gravação; e os
    // dias especiais em ordem de dia
    let ates = [
        Ate::Dia(date(2026, 12, 15)),
        Ate::FimDaFase {
            inicio: date(2026, 12, 14),
            fim: date(2027, 8, 8),
        },
        Ate::Sempre,
    ];
    let conteudos = [
        Conteudo::Materia(MateriaId(2)),
        Conteudo::Revisao,
        Conteudo::Simulado,
        Conteudo::AtividadeFixa("Inglês".into()),
        Conteudo::Livre,
    ];
    let mut plano = exemplo_aplicado()?;
    for (i, ate) in ates.iter().cloned().enumerate() {
        for conteudo in conteudos.iter().cloned() {
            plano.mudancas.push(MudancaNaGrade::Celula {
                desde: date(2026, 12, 15),
                ate: ate.clone(),
                bloco: Linha(2 - u8::try_from(i)?),
                conteudo,
            });
        }
        plano.mudancas.push(MudancaNaGrade::Troca {
            desde: date(2026, 12, 15),
            ate: ate.clone(),
            a: Weekday::Tuesday,
            b: Weekday::Sunday,
        });
    }
    // a repetida fica duas vezes, na posição em que foi gravada
    plano.mudancas.push(plano.mudancas[0].clone());
    plano.dias_especiais = vec![
        DiaEspecial {
            dia: date(2026, 12, 18),
            tipo: TipoDia::Folga,
        },
        DiaEspecial {
            dia: date(2026, 12, 20),
            tipo: TipoDia::Simulado,
        },
    ];
    assert_eq!(ida_e_volta("mudancas", &plano)?, plano);
    Ok(())
}

#[test]
fn banco_v3_migra() -> R {
    // fixtures/banco_v3.db: criado pelo código da versão 3, com o plano de exemplo e 4 lotes
    // (o importado e 3 `MarcarFeita`)
    let p = pasta("v3")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v3.db", &caminho)?;
    let mut banco = Banco::abrir(&caminho)?;
    // o mesmo estado, montado do zero com o código novo
    let q = pasta("v3-igual")?;
    let mut igual = Banco::abrir(&q.join("bosco.db"))?;
    igual.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: exemplo::operacoes(),
    })?;
    for (dia, a) in [(14, 1), (14, 2), (15, 3)] {
        let t = Tarefa {
            dia: date(2026, 12, dia),
            bloco: 0,
            assunto: AssuntoId(a),
            parte: 1,
        };
        igual.aplicar(Lote {
            id: 0,
            autor: Autor::Pessoa,
            operacoes: vec![Operacao::MarcarFeita(t.into())],
        })?;
    }
    assert_eq!(banco.estado(), &com_aula(igual.estado().clone()));
    drop(igual);
    let _ = std::fs::remove_dir_all(&q);
    assert_eq!(banco.estado().feitas.len(), 3);
    assert_eq!(banco.estado().agendadas.len(), 0);
    assert_eq!(banco.estado().dias_completos.len(), 0);
    assert_eq!(banco.estado().dia_resolvido, None);
    assert_eq!(banco.estado().mudancas.len(), 0);
    assert_eq!(banco.estado().dias_especiais.len(), 0);
    assert_eq!(banco.historico()?, vec![1, 2, 3, 4]);
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    // o último lote antigo desfaz, e o novo vive junto do antigo
    assert_eq!(banco.desfazer()?, Some(4));
    assert_eq!(banco.estado().feitas.len(), 2);
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::Agendar(agendada(1, 15))],
    })?;
    assert_eq!(banco.estado().agendadas, vec![agendada(1, 15)]);
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn banco_v4_migra() -> R {
    // fixtures/banco_v4.db: criado pelo código da versão 4, com o plano de exemplo e 6 lotes: o
    // importado, 3 `MarcarFeita`, 1 `Agendar` e 1 com `MarcarDiaCompleto` e `DefinirDiaResolvido`
    let p = pasta("v4")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v4.db", &caminho)?;
    let mut banco = Banco::abrir(&caminho)?;
    let q = pasta("v4-igual")?;
    let mut igual = Banco::abrir(&q.join("bosco.db"))?;
    let mut lote = |operacoes| {
        igual.aplicar(Lote {
            id: 0,
            autor: Autor::Pessoa,
            operacoes,
        })
    };
    lote(exemplo::operacoes())?;
    for (dia, a) in [(14, 1), (14, 2), (15, 3)] {
        lote(vec![Operacao::MarcarFeita(
            Tarefa {
                dia: date(2026, 12, dia),
                bloco: 0,
                assunto: AssuntoId(a),
                parte: 1,
            }
            .into(),
        )])?;
    }
    let presa = Agendada {
        assunto: AssuntoId(4),
        parte: 1,
        dia: date(2026, 12, 16),
        bloco: 1,
        minutos: 120,
    };
    lote(vec![Operacao::Agendar(presa)])?;
    lote(vec![
        Operacao::MarcarDiaCompleto(date(2026, 12, 14)),
        Operacao::DefinirDiaResolvido(Some(date(2026, 12, 14))),
    ])?;
    assert_eq!(banco.estado(), &com_aula(igual.estado().clone()));
    drop(igual);
    let _ = std::fs::remove_dir_all(&q);
    assert_eq!(banco.estado().feitas.len(), 3);
    assert_eq!(banco.estado().agendadas, vec![presa]);
    assert_eq!(banco.estado().dias_completos, vec![date(2026, 12, 14)]);
    assert_eq!(banco.estado().mudancas.len(), 0);
    assert_eq!(banco.estado().dias_especiais.len(), 0);
    assert_eq!(banco.historico()?, vec![1, 2, 3, 4, 5, 6]);
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    // o último lote antigo desfaz, e as tabelas novas vivem junto do histórico antigo
    assert_eq!(banco.desfazer()?, Some(6));
    assert_eq!(banco.estado().dias_completos.len(), 0);
    assert_eq!(banco.estado().dia_resolvido, None);
    assert_eq!(banco.estado().agendadas, vec![presa]);
    let mudanca = MudancaNaGrade::Celula {
        desde: date(2026, 12, 17),
        ate: Ate::Sempre,
        bloco: Linha(0),
        conteudo: Conteudo::Livre,
    };
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![
            Operacao::MudarGrade(mudanca.clone()),
            Operacao::DefinirTipoDia {
                dia: date(2026, 12, 18),
                tipo: TipoDia::Folga,
            },
        ],
    })?;
    assert_eq!(banco.estado().mudancas, vec![mudanca]);
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn banco_v5_migra() -> R {
    // fixtures/banco_v5.db: criado pelo código da versão 5, com o plano de exemplo e 11 lotes:
    // assuntos criados e removidos do meio, feitas, mudanças na grade (a do meio tirada), presa e
    // folga. fixtures/banco_v5_passos.json: o estado do banco e, em ordem, o de cada desfazer até
    // o vazio e de cada refazer até o fim, como o código da versão 5 os deixou.
    let p = pasta("v5")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v5.db", &caminho)?;
    let passos: Vec<Estado> = serde_json::from_str(include_str!("fixtures/banco_v5_passos.json"))?;
    let passos: Vec<Estado> = passos.into_iter().map(com_aula).collect();
    let mut passos = passos.iter();
    let mut banco = Banco::abrir(&caminho)?;
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    assert_eq!(banco.historico()?, (1..=11).collect::<Vec<_>>());
    assert_eq!(Some(banco.estado()), passos.next());
    while let Some(lote) = banco.desfazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "desfazer {lote}");
    }
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    while let Some(lote) = banco.refazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "refazer {lote}");
    }
    assert_eq!(passos.next(), None);
    // o novo vive junto do antigo: mover na fila migrada e desfazer
    let antes = banco.estado().clone();
    banco.aplicar(Lote {
        id: 0,
        autor: Autor::Pessoa,
        operacoes: vec![Operacao::MoverAssunto {
            assunto: AssuntoId(9),
            antes_de: Some(AssuntoId(1)),
        }],
    })?;
    assert_eq!(banco.estado().filas[&MateriaId(1)][0].id, AssuntoId(9));
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn banco_da_versao_6() -> R {
    // fixtures/banco_v6.db: criado pelo código da versão 6, com o plano de exemplo e 20 lotes:
    // perfil, matéria nova, assuntos, feitas, trocas de célula e de dias nos três alcances (uma
    // tirada do meio pelo Histórico), folga, presa e desmarcação. fixtures/banco_v6_passos.json:
    // o estado em cada desfazer até o vazio e em cada refazer até o fim, como na versão 6.
    let p = pasta("v6")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v6.db", &caminho)?;
    let passos: Vec<Estado> = serde_json::from_str(include_str!("fixtures/banco_v6_passos.json"))?;
    let passos: Vec<Estado> = passos.into_iter().map(com_aula).collect();
    let mut passos = passos.iter();
    let mut banco = Banco::abrir(&caminho)?;
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    assert_eq!(banco.historico()?, (1..=20).collect::<Vec<_>>());
    assert_eq!(Some(banco.estado()), passos.next());
    assert_eq!(banco.estado().materias.len(), 4);
    assert!(
        banco
            .estado()
            .materias
            .values()
            .all(|m| m.apagada.is_none())
    );
    assert!(banco.estado().atividades_feitas.is_empty());
    while let Some(lote) = banco.desfazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "desfazer {lote}");
    }
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    while let Some(lote) = banco.refazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "refazer {lote}");
    }
    assert_eq!(passos.next(), None);
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// O que a versão 7 deixou em `banco_v7_passos.json`.
#[derive(serde::Deserialize)]
struct PassosDaV7 {
    hoje: Date,
    previsao: BTreeMap<MateriaId, Date>,
    /// O estado do banco e, em ordem, o de cada desfazer até o vazio e de cada refazer até o fim.
    passos: Vec<Estado>,
}

fn passos_da_v7() -> Result<PassosDaV7, Box<dyn Error>> {
    let mut v7: PassosDaV7 = serde_json::from_str(include_str!("fixtures/banco_v7_passos.json"))?;
    v7.passos = v7.passos.into_iter().map(com_aula).collect();
    Ok(v7)
}

#[test]
fn banco_da_versao_7() -> R {
    // fixtures/banco_v7.db: criado pelo código da versão 7, com o plano de exemplo e 29 lotes:
    // feitas (uma Atrasada), uma desmarcada, atividade feita, presas com e sem minutos, trocas de
    // célula e de dias nos três alcances, matéria apagada, simulado, folga desfeita pelo Histórico
    // e, no fim, um lote por refazer.
    let p = pasta("v7")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v7.db", &caminho)?;
    let v7 = passos_da_v7()?;
    let mut passos = v7.passos.iter();
    let mut banco = Banco::abrir(&caminho)?;
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    assert_eq!(banco.historico()?, (1..=28).collect::<Vec<_>>());
    let estado = banco.estado();
    assert_eq!(Some(estado), passos.next());
    assert_eq!(motor::encaixar(estado, v7.hoje).previsao, v7.previsao);
    assert_eq!(estado.rotinas, []);
    assert_eq!(estado.feitas.len(), 5);
    assert!(estado.feitas.iter().all(|f| f.minutos == 0));
    assert_eq!(estado.agendadas.len(), 2);
    assert_eq!(estado.mudancas.len(), 8);
    assert_eq!(estado.atividades_feitas.len(), 1);
    while let Some(lote) = banco.desfazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "desfazer {lote}");
    }
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    while let Some(lote) = banco.refazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "refazer {lote}");
    }
    assert_eq!(passos.next(), None);
    assert_eq!(banco.historico()?, (1..=29).collect::<Vec<_>>());
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// A migração é tudo ou nada: uma falha no último comando dela deixa o banco na versão 7, inteiro, e
/// ele abre quando a causa sai.
#[test]
fn migracao_que_falha_nao_deixa_pela_metade() -> R {
    fn tudo(caminho: &std::path::Path) -> Result<Vec<String>, Box<dyn Error>> {
        let conexao = Connection::open(caminho)?;
        let versao: i64 = conexao.pragma_query_value(None, "user_version", |l| l.get(0))?;
        let mut tudo = vec![versao.to_string()];
        let tabelas: Vec<(String, String)> = conexao
            .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'table' ORDER BY name")?
            .query_map([], |l| Ok((l.get(0)?, l.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for (nome, sql) in tabelas {
            tudo.push(sql);
            let mut consulta = conexao.prepare(&format!("SELECT * FROM {nome}"))?;
            let colunas = consulta.column_count();
            let mut linhas = consulta.query([])?;
            while let Some(l) = linhas.next()? {
                let valores = (0..colunas).map(|i| l.get::<_, rusqlite::types::Value>(i));
                tudo.push(format!("{:?}", valores.collect::<Result<Vec<_>, _>>()?));
            }
        }
        Ok(tudo)
    }

    let p = pasta("v7-falha")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v7.db", &caminho)?;
    // a última tabela que a migração cria já existe
    Connection::open(&caminho)?.execute_batch("CREATE TABLE dia_da_rotina (x INTEGER);")?;
    let antes = tudo(&caminho)?;
    assert_eq!(antes[0], "7");
    assert!(Banco::abrir(&caminho).is_err());
    assert_eq!(tudo(&caminho)?, antes);
    Connection::open(&caminho)?.execute_batch("DROP TABLE dia_da_rotina;")?;
    let banco = Banco::abrir(&caminho)?;
    assert_eq!(Some(banco.estado()), passos_da_v7()?.passos.first());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// O `bosco-mcp` da versão 7, aberto antes da migração, não confere a versão; mas lê e apaga a
/// tabela `bloco` antes de gravar, e ela mudou de nome.
#[test]
fn conector_da_versao_7() -> R {
    /// As três consultas à tabela, como no código da versão 7: guardadas na conexão entre um lote
    /// e outro, e numa transação, que aqui não grava.
    fn usar(conector: &mut Connection) -> Result<Vec<rusqlite::Result<()>>, Box<dyn Error>> {
        let tx = conector.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rodar = |sql: &str, valores: &[&str]| {
            let mut consulta = tx.prepare_cached(sql)?;
            let mut linhas = consulta.query(rusqlite::params_from_iter(valores))?;
            while linhas.next()?.is_some() {}
            Ok(())
        };
        Ok(vec![
            rodar("SELECT nome, inicio, fim FROM bloco ORDER BY posicao", &[]),
            rodar("DELETE FROM bloco", &[]),
            rodar(
                "INSERT INTO bloco (posicao, nome, inicio, fim) VALUES (?1, ?2, ?3, ?4)",
                &["0", "Manhã", "06:00:00", "10:50:00"],
            ),
        ])
    }

    let p = pasta("conector-v7")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v7.db", &caminho)?;
    let mut conector = Connection::open(&caminho)?;
    for r in usar(&mut conector)? {
        r?;
    }
    drop(Banco::abrir(&caminho)?);
    for r in usar(&mut conector)? {
        let erro = r.err().ok_or("a consulta da versão 7 ainda roda")?;
        assert!(erro.to_string().contains("no such table: bloco"), "{erro}");
    }
    drop(conector);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// Os blocos `(linha, nome, início, fim, cortado)`, em ordem de horário.
fn rotina(desde: Date, blocos: &[(u8, &str, i8, i8, Option<u16>)]) -> RotinaDoPlano {
    RotinaDoPlano {
        desde,
        blocos: blocos
            .iter()
            .map(|(linha, nome, inicio, fim, cortado)| BlocoDaRotina {
                linha: Linha(*linha),
                bloco: Bloco {
                    nome: (*nome).into(),
                    inicio: time(*inicio, 0, 0, 0),
                    fim: time(*fim, 30, 0, 0),
                },
                cortado: *cortado,
            })
            .collect(),
        dias_ativos: vec![Weekday::Sunday, Weekday::Monday, Weekday::Thursday],
        tempo_livre_minutos_semana: 135,
    }
}

#[test]
fn rotina_vai_e_volta() -> R {
    let p = pasta("rotina")?;
    let caminho = p.join("bosco.db");
    let mut banco = Banco::abrir(&caminho)?;
    banco.semear_exemplo()?;
    let inicial = banco.estado().clone();
    // a linha não segue a posição, e o bloco de hoje foi cortado
    let hoje = rotina(
        date(2026, 12, 15),
        &[
            (3, "Madrugada", 4, 5, None),
            (0, "Manhã", 6, 9, Some(290)),
            (2, "Noite", 19, 20, None),
        ],
    );
    let amanha = rotina(date(2026, 12, 16), &[(2, "Noite", 18, 21, None)]);
    let mut gravar = |rotinas: Vec<RotinaDoPlano>| {
        banco.aplicar(Lote {
            id: 0,
            autor: Autor::Pessoa,
            operacoes: vec![Operacao::DefinirRotinas(rotinas)],
        })
    };
    gravar(vec![hoje.clone()])?;
    gravar(vec![hoje.clone(), amanha.clone()])?;
    assert_eq!(banco.estado().rotinas, [hoje.clone(), amanha]);
    let com_duas = banco.estado().clone();
    drop(banco);

    let mut banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &com_duas);
    banco.desfazer()?;
    assert_eq!(banco.estado().rotinas, [hoje]);
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    banco.desfazer()?;
    assert_eq!(banco.estado(), &inicial);
    assert_eq!(Banco::abrir(&caminho)?.estado(), &inicial);
    banco.refazer()?;
    banco.refazer()?;
    assert_eq!(Banco::abrir(&caminho)?.estado(), &com_duas);
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// O que a versão 8 deixou em `banco_v8_passos.json`.
#[derive(serde::Deserialize)]
struct PassosDaV8 {
    hoje: Date,
    agora: DateTime,
    /// O `motor::hoje` em `agora`.
    tela: serde_json::Value,
    previsao: BTreeMap<MateriaId, Date>,
    /// O estado do banco e, em ordem, o de cada desfazer até o vazio e de cada refazer até o fim.
    passos: Vec<Estado>,
}

/// Os `passos` já com a "Aula" que a migração soma.
fn passos_da_v8() -> Result<PassosDaV8, Box<dyn Error>> {
    let mut v8: PassosDaV8 = serde_json::from_str(include_str!("fixtures/banco_v8_passos.json"))?;
    v8.passos = v8.passos.into_iter().map(com_aula).collect();
    Ok(v8)
}

/// Tudo o que `antigo` tem está igual em `novo`, que pode ter campos a mais.
fn contem(novo: &serde_json::Value, antigo: &serde_json::Value) -> bool {
    use serde_json::Value::{Array, Object};
    match (novo, antigo) {
        (Object(n), Object(a)) => a
            .iter()
            .all(|(chave, valor)| n.get(chave).is_some_and(|x| contem(x, valor))),
        (Array(n), Array(a)) => n.len() == a.len() && n.iter().zip(a).all(|(x, y)| contem(x, y)),
        _ => novo == antigo,
    }
}

#[test]
fn banco_da_versao_8() -> R {
    // fixtures/banco_v8.db: criado pelo código da versão 8, com o plano de exemplo e 25 lotes:
    // perfil, assuntos da IA, atividade fixa e Revisão na grade, feitas com minutos, uma
    // desmarcada, dia dourado, folga desfeita pelo Histórico e outra que ficou, simulado, troca de
    // dias, presa, rotina nova, reta final, matéria apagada e, no fim, um lote por refazer.
    let p = pasta("v8")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v8.db", &caminho)?;
    let v8 = passos_da_v8()?;
    let mut passos = v8.passos.iter();
    let mut banco = Banco::abrir(&caminho)?;
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    assert_eq!(banco.historico()?, (1..=24).collect::<Vec<_>>());
    let estado = banco.estado();
    assert_eq!(Some(estado), passos.next());
    let tela = serde_json::to_value(motor::hoje(estado, v8.agora))?;
    assert!(contem(&tela, &v8.tela), "{tela:#}");
    assert_eq!(motor::encaixar(estado, v8.hoje).previsao, v8.previsao);
    assert!(estado.lembretes.is_empty() && estado.lembretes_feitos.is_empty());
    while let Some(lote) = banco.desfazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "desfazer {lote}");
    }
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    while let Some(lote) = banco.refazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "refazer {lote}");
    }
    assert_eq!(passos.next(), None);
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// O banco da versão 8 com tudo desfeito, como ela o deixava: as tabelas vazias, menos as linhas
/// únicas de `plano` e `perfil`, com os valores padrão.
fn banco_v8_desfeito(caminho: &std::path::Path) -> R {
    std::fs::copy("tests/fixtures/banco_v8.db", caminho)?;
    let conexao = Connection::open(caminho)?;
    for tabela in [
        "dia_da_rotina",
        "bloco_da_rotina",
        "rotina",
        "atividade_feita",
        "dia_especial",
        "mudanca_na_grade",
        "dia_completo",
        "agendada",
        "feita",
        "assunto",
        "fila",
        "materia",
        "celula",
        "fase",
        "dia_ativo",
        "bloco_inicial",
    ] {
        conexao.execute(&format!("DELETE FROM {tabela}"), [])?;
    }
    conexao.execute(
        "UPDATE plano SET nome = '', inicio = ?1, limite = ?1, tempo_livre_minutos_semana = 0, dia_resolvido = NULL",
        [Date::default().to_string()],
    )?;
    conexao.execute_batch(
        "UPDATE perfil SET nome = '', aniversario_dia = NULL, aniversario_mes = NULL;
         UPDATE operacao SET desfeita = 1;",
    )?;
    Ok(())
}

fn nomes_das_categorias(plano: &Plano) -> Vec<&str> {
    plano.categorias.values().map(|c| c.nome.as_str()).collect()
}

#[test]
fn banco_v8_sem_plano() -> R {
    // refazer devolve o plano, com uma "Aula" só
    let p = pasta("v8-refazer")?;
    let caminho = p.join("bosco.db");
    banco_v8_desfeito(&caminho)?;
    let mut banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    while banco.refazer()?.is_some() {}
    assert_eq!(Some(banco.estado()), passos_da_v8()?.passos.last());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);

    // Começar de novo também
    let p = pasta("v8-comecar")?;
    let caminho = p.join("bosco.db");
    banco_v8_desfeito(&caminho)?;
    let mut banco = Banco::abrir(&caminho)?;
    banco.criar_plano(&Rascunho::novo(Modelo::Enem, date(2026, 12, 27)))?;
    assert_eq!(
        nomes_das_categorias(banco.estado()),
        ["Aula", "Anki", "Isolada"]
    );
    banco.desfazer()?;
    assert_eq!(banco.estado(), &com_aula(Estado::default()));
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn banco_v1_ganha_aula() -> R {
    let p = pasta("v1-aula")?;
    let caminho = p.join("bosco.db");
    let antes = banco_do_plano_1(&caminho)?;
    assert!(antes.categorias.is_empty());
    assert_eq!(Banco::abrir(&caminho)?.estado(), &com_aula(antes));
    // reabrir não soma outra
    assert_eq!(
        nomes_das_categorias(Banco::abrir(&caminho)?.estado()),
        ["Aula"]
    );

    // o novo e vazio só a ganha no Começar
    let novo = p.join("novo.db");
    drop(Banco::abrir(&novo)?);
    let mut banco = Banco::abrir(&novo)?;
    assert!(banco.estado().categorias.is_empty());
    banco.criar_plano(&Rascunho::novo(Modelo::Enem, date(2026, 12, 27)))?;
    assert_eq!(
        nomes_das_categorias(banco.estado()),
        ["Aula", "Anki", "Isolada"]
    );
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn lembretes_vao_e_voltam() -> R {
    let mut plano = exemplo_aplicado()?;
    plano.categorias = (1..)
        .map(CategoriaId)
        .zip(modelos::categorias(Modelo::Enem))
        .collect();
    let tarefa = |categoria, repete, ate| TipoDeLembrete::Tarefa {
        categoria: CategoriaId(categoria),
        desde: date(2027, 1, 8),
        repete,
        ate,
    };
    let fim = Some(date(2027, 8, 31));
    let tipos = [
        TipoDeLembrete::Questao,
        tarefa(1, Repeticao::Nao, None),
        tarefa(1, Repeticao::Nao, Some(date(2027, 1, 8))),
        tarefa(2, Repeticao::TodoDia, None),
        tarefa(3, Repeticao::TodaSemana, fim),
        tarefa(1, Repeticao::TodoMes, fim),
    ];
    let mut id = 0;
    for tipo in tipos {
        for apagado in [None, Some(date(2027, 1, 20))] {
            id += 1;
            plano.lembretes.insert(
                LembreteId(id),
                Lembrete {
                    texto: format!("Questão {id}, razão e proporção"),
                    referencia: if id % 2 == 0 { "" } else { "PDF, página 4" }.into(),
                    materia: (id < 4).then_some(MateriaId(2)),
                    criado: date(2027, 1, 6),
                    tipo,
                    apagado,
                },
            );
        }
    }
    // um com duas vezes, em ordens diferentes de vez e de dia
    plano.lembretes_feitos = [
        (1, 15, 15, true),
        (1, 22, 22, false),
        (9, 8, 13, false),
        (9, 1, 14, false),
    ]
    .map(|(id, vez, dia, errou)| LembreteFeito {
        lembrete: LembreteId(id),
        vez: date(2027, 1, vez),
        dia: date(2027, 1, dia),
        errou,
    })
    .into();
    assert_eq!(ida_e_volta("lembretes", &plano)?, plano);
    Ok(())
}

/// O que a versão 9 deixou em `banco_v9_passos.json`.
#[derive(serde::Deserialize)]
struct PassosDaV9 {
    agora: DateTime,
    /// O `motor::hoje` e o `lembretes::ler` em `agora`.
    tela: serde_json::Value,
    pendencias: serde_json::Value,
    previsao: BTreeMap<MateriaId, Date>,
    /// Como em `PassosDaV8`.
    passos: Vec<Estado>,
}

#[test]
fn banco_da_versao_9() -> R {
    // fixtures/banco_v9.db: criado pelo código da versão 9, com os 24 primeiros lotes do da versão 8
    // e mais 16: três de categoria, questões erradas (uma errada de novo), uma série com a vez de
    // hoje marcada, desmarcada e marcada, um prazo vencido, um lembrete apagado, um desfeito pelo
    // Histórico e, no fim, um lote por refazer.
    let p = pasta("v9")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v9.db", &caminho)?;
    let v9: PassosDaV9 = serde_json::from_str(include_str!("fixtures/banco_v9_passos.json"))?;
    let mut passos = v9.passos.iter();
    let mut banco = Banco::abrir(&caminho)?;
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    assert_eq!(banco.historico()?, (1..=39).collect::<Vec<_>>());
    let estado = banco.estado();
    assert_eq!(Some(estado), passos.next());
    let tela = serde_json::to_value(motor::hoje(estado, v9.agora))?;
    assert!(contem(&tela, &v9.tela), "{tela:#}");
    let pendencias = serde_json::to_value(lembretes::ler(estado, v9.agora))?;
    assert!(contem(&pendencias, &v9.pendencias), "{pendencias:#}");
    assert_eq!(
        motor::encaixar(estado, v9.agora.date()).previsao,
        v9.previsao
    );
    assert!(estado.revisoes.is_empty());
    assert_eq!(estado.intervalos, None);
    assert_eq!(estado.intervalos_das_revisoes(), [7, 30]);
    while let Some(lote) = banco.desfazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "desfazer {lote}");
    }
    assert_eq!(banco.estado(), &Estado::default());
    while let Some(lote) = banco.refazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "refazer {lote}");
    }
    assert_eq!(passos.next(), None);
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// O que a versão 10 deixou em `banco_v10_passos.json`.
#[derive(serde::Deserialize)]
struct PassosDaV10 {
    agora: DateTime,
    /// O `motor::hoje` e o `lembretes::ler` em `agora`.
    tela: serde_json::Value,
    pendencias: serde_json::Value,
    previsao: BTreeMap<MateriaId, Date>,
    /// Como em `PassosDaV8`.
    passos: Vec<Estado>,
}

#[test]
fn banco_da_versao_10() -> R {
    // fixtures/banco_v10.db: criado pelo código da versão 10, com os 39 primeiros lotes do da versão 9
    // e mais 11: intervalos mudados duas vezes, respostas de revisão (uma desmarcada e respondida de
    // novo, outra desfeita pelo Histórico), dois dias de revisão e, no fim, um lote por refazer.
    let p = pasta("v10")?;
    let caminho = p.join("bosco.db");
    std::fs::copy("tests/fixtures/banco_v10.db", &caminho)?;
    let v10: PassosDaV10 = serde_json::from_str(include_str!("fixtures/banco_v10_passos.json"))?;
    let mut passos = v10.passos.iter();
    let mut banco = Banco::abrir(&caminho)?;
    let versao: i64 =
        Connection::open(&caminho)?.pragma_query_value(None, "user_version", |l| l.get(0))?;
    assert_eq!(versao, 11);
    assert_eq!(banco.historico()?, (1..=49).collect::<Vec<_>>());
    let estado = banco.estado();
    assert_eq!(Some(estado), passos.next());
    let tela = serde_json::to_value(motor::hoje(estado, v10.agora))?;
    assert!(contem(&tela, &v10.tela), "{tela:#}");
    let pendencias = serde_json::to_value(lembretes::ler(estado, v10.agora))?;
    assert!(contem(&pendencias, &v10.pendencias), "{pendencias:#}");
    assert_eq!(
        motor::encaixar(estado, v10.agora.date()).previsao,
        v10.previsao
    );
    assert!(!estado.revisoes.is_empty() && estado.intervalos.is_some());
    assert!(estado.categorias_de_simulado.is_empty() && estado.simulados.is_empty());
    while let Some(lote) = banco.desfazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "desfazer {lote}");
    }
    assert_eq!(banco.estado(), &Estado::default());
    while let Some(lote) = banco.refazer()? {
        assert_eq!(Some(banco.estado()), passos.next(), "refazer {lote}");
    }
    assert_eq!(passos.next(), None);
    assert_eq!(Banco::abrir(&caminho)?.estado(), banco.estado());
    drop(banco);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

/// O padrão, "nenhum" e os da pessoa são três coisas diferentes (D3 do plano 13).
#[test]
fn revisoes_e_intervalos_vao_e_voltam() -> R {
    let mut plano = exemplo_aplicado()?;
    // o 99 não está na fila: a resposta de um assunto apagado fica
    plano.revisoes = [
        (1, 11, RespostaDaRevisao::Revisou),
        (1, 12, RespostaDaRevisao::VaiRever),
        (2, 11, RespostaDaRevisao::Dispensou),
        (99, 11, RespostaDaRevisao::Revisou),
    ]
    .map(|(id, dia, resposta)| RevisaoRespondida {
        assunto: AssuntoId(id),
        dia: date(2027, 1, dia),
        resposta,
    })
    .into();
    for (intervalos, valem) in [
        (None, &[7, 30][..]),
        (Some(vec![]), &[]),
        (Some(vec![1, 7, 15, 30]), &[1, 7, 15, 30]),
    ] {
        plano.intervalos = intervalos;
        assert_eq!(plano.intervalos_das_revisoes(), valem);
        assert_eq!(ida_e_volta("revisoes", &plano)?, plano);
    }
    Ok(())
}

/// Um valor que o núcleo não conhece é erro de leitura, como nas outras colunas, e não pânico; e sai
/// com a causa.
#[test]
fn revisao_ilegivel() -> R {
    let p = pasta("revisao-ilegivel")?;
    let caminho = p.join("bosco.db");
    Banco::abrir(&caminho)?.semear_exemplo()?;
    let conexao = Connection::open(&caminho)?;
    for (estraga, conserta) in [
        (
            "UPDATE plano SET intervalos = '[7,'",
            "UPDATE plano SET intervalos = NULL",
        ),
        (
            "UPDATE plano SET intervalos = '[-7]'",
            "UPDATE plano SET intervalos = NULL",
        ),
        (
            "INSERT INTO revisao VALUES (1, '2027-01-11', 'Talvez')",
            "DELETE FROM revisao",
        ),
        (
            "INSERT INTO revisao VALUES (1, '11 de janeiro', 'Revisou')",
            "DELETE FROM revisao",
        ),
    ] {
        conexao.execute(estraga, [])?;
        let erro = Banco::abrir(&caminho).err().ok_or(estraga)?;
        assert_eq!(erro.tipo(), "sqlite", "{estraga}");
        conexao.execute(conserta, [])?;
        Banco::abrir(&caminho)?;
    }
    drop(conexao);
    let _ = std::fs::remove_dir_all(&p);
    Ok(())
}

#[test]
fn dia_de_revisao_vai_e_volta() -> R {
    let mut plano = exemplo_aplicado()?;
    plano.dias_especiais = vec![DiaEspecial {
        dia: date(2026, 12, 20),
        tipo: TipoDia::Revisao,
    }];
    assert_eq!(ida_e_volta("dia-de-revisao", &plano)?, plano);
    Ok(())
}

/// A ordem das áreas é a da tela, e não a dos números; zero acerto não é área em branco.
#[test]
fn simulados_vao_e_voltam() -> R {
    let mut plano = exemplo_aplicado()?;
    let mut apagada = simulados::com_areas("ENEM", &[1]);
    apagada.apagada = Some(date(2027, 1, 20));
    plano.categorias_de_simulado = (1..)
        .map(CategoriaDeSimuladoId)
        .zip([
            simulados::com_areas("ENEM", &[3, 1, 7, 2]),
            simulados::inteira("Treinamento", Some(40)),
            simulados::inteira("Redação", None),
            apagada,
        ])
        .collect();
    let registros = [
        simulados::simulado("Só feita", &[]),
        simulados::simulado("ENEM 2011 Regular", &[(2, 0, 45)]),
        Simulado {
            minutos: Some(312),
            ..simulados::simulado(
                "Todas",
                &[(1, 35, 45), (2, 27, 45), (3, 24, 45), (7, 20, 25)],
            )
        },
        Simulado {
            categoria: CategoriaDeSimuladoId(2),
            minutos: Some(25),
            ..simulados::simulado("Lista 1", &[(0, 11, 15)])
        },
        Simulado {
            apagado: Some(date(2027, 1, 3)),
            ..simulados::simulado("ENEM 2010", &[(1, 30, 45)])
        },
    ];
    plano.simulados = (1..).map(SimuladoId).zip(registros).collect();
    assert_eq!(ida_e_volta("simulados", &plano)?, plano);
    Ok(())
}
