//! O plano nas tabelas do modelo (ADR-003): `ler` monta o `Plano` e `gravar` troca o conteúdo
//! das tabelas por ele. O histórico (`operacao`) não passa por aqui.

use std::collections::BTreeMap;

use jiff::civil::{Date, Weekday};
use rusqlite::types::Type;
use rusqlite::{OptionalExtension, Transaction, params};

use crate::banco::Erro;
use crate::modelo::{
    Assunto, AssuntoId, Celula, Conteudo, Fase, Materia, MateriaId, Plano, Tarefa, TipoFase,
};

/// Troca tudo o que as tabelas guardam por `plano`.
///
/// shortcut: apaga e regrava todas as tabelas a cada lote (~650 linhas no ENEM Medicina);
/// trocar por uma escrita por operação se a mediana de um lote passar de 50 ms.
///
/// # Errors
/// Falha do SQLite.
pub fn gravar(tx: &Transaction<'_>, plano: &Plano) -> Result<(), Erro> {
    for tabela in [
        "feita", "assunto", "fila", "materia", "celula", "fase", "plano",
    ] {
        tx.execute(&format!("DELETE FROM {tabela}"), [])?;
    }
    tx.execute(
        "INSERT INTO plano (id, inicio, limite, tempo_livre_blocos_semana) VALUES (1, ?1, ?2, ?3)",
        params![
            plano.inicio.to_string(),
            plano.limite.to_string(),
            plano.tempo_livre_blocos_semana
        ],
    )?;
    gravar_fases(tx, &plano.fases)?;
    let mut materia = tx.prepare_cached("INSERT INTO materia (id, nome) VALUES (?1, ?2)")?;
    for (id, m) in &plano.materias {
        materia.execute(params![id.0, m.nome])?;
    }
    let mut fila = tx.prepare_cached("INSERT INTO fila (materia) VALUES (?1)")?;
    let mut assunto = tx.prepare_cached(
        "INSERT INTO assunto (id, materia, ordem, nome, blocos, adiamentos) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (id, assuntos) in &plano.filas {
        fila.execute([id.0])?;
        for (ordem, a) in (0_u32..).zip(assuntos) {
            assunto.execute(params![
                a.id.0,
                a.materia.0,
                ordem,
                a.nome,
                a.blocos,
                a.adiamentos
            ])?;
        }
    }
    let mut feita = tx.prepare_cached(
        "INSERT INTO feita (ordem, dia, bloco, assunto, parte) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (ordem, t) in (0_u32..).zip(&plano.feitas) {
        feita.execute(params![
            ordem,
            t.dia.to_string(),
            t.bloco,
            t.assunto.0,
            t.parte
        ])?;
    }
    Ok(())
}

fn gravar_fases(tx: &Transaction<'_>, fases: &[Fase]) -> Result<(), Erro> {
    let mut fase = tx.prepare_cached(
        "INSERT INTO fase (posicao, inicio, fim, tipo, tem_grade) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    let mut celula = tx.prepare_cached(
        "INSERT INTO celula (fase, ordem, dia_semana, bloco, tipo, materia, texto) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for (posicao, f) in (0_u32..).zip(fases) {
        fase.execute(params![
            posicao,
            f.inicio.to_string(),
            f.fim.to_string(),
            tipo_da_fase(f.tipo),
            f.grade.is_some()
        ])?;
        for (ordem, c) in (0_u32..).zip(f.grade.iter().flatten()) {
            let (tipo, materia, texto) = match &c.conteudo {
                Conteudo::Materia(id) => ("Materia", Some(id.0), None),
                Conteudo::Revisao => ("Revisao", None, None),
                Conteudo::Simulado => ("Simulado", None, None),
                Conteudo::AtividadeFixa(texto) => ("AtividadeFixa", None, Some(texto.as_str())),
                Conteudo::Livre => ("Livre", None, None),
            };
            celula.execute(params![
                posicao,
                ordem,
                c.dia_semana.to_monday_one_offset(),
                c.bloco,
                tipo,
                materia,
                texto
            ])?;
        }
    }
    Ok(())
}

/// O plano que as tabelas guardam; vazias, o plano vazio.
///
/// # Errors
/// Falha do SQLite, ou dado gravado que não é data, dia ou tipo conhecido.
pub fn ler(tx: &Transaction<'_>) -> Result<Plano, Erro> {
    let cabecalho = tx
        .query_row(
            "SELECT inicio, limite, tempo_livre_blocos_semana FROM plano WHERE id = 1",
            [],
            |l| Ok((data(l, 0)?, data(l, 1)?, l.get::<_, u8>(2)?)),
        )
        .optional()?;
    let Some((inicio, limite, tempo_livre_blocos_semana)) = cabecalho else {
        return Ok(Plano::default());
    };
    let mut materias = BTreeMap::new();
    let mut consulta = tx.prepare_cached("SELECT id, nome FROM materia ORDER BY id")?;
    for linha in consulta.query_map([], |l| {
        Ok((MateriaId(l.get(0)?), Materia { nome: l.get(1)? }))
    })? {
        let (id, materia) = linha?;
        materias.insert(id, materia);
    }
    let mut filas: BTreeMap<MateriaId, Vec<Assunto>> = BTreeMap::new();
    let mut consulta = tx.prepare_cached("SELECT materia FROM fila ORDER BY materia")?;
    for linha in consulta.query_map([], |l| l.get::<_, u32>(0))? {
        filas.insert(MateriaId(linha?), Vec::new());
    }
    let mut consulta = tx.prepare_cached(
        "SELECT id, materia, nome, blocos, adiamentos FROM assunto ORDER BY materia, ordem",
    )?;
    let assuntos = consulta.query_map([], |l| {
        Ok(Assunto {
            id: AssuntoId(l.get(0)?),
            materia: MateriaId(l.get(1)?),
            nome: l.get(2)?,
            blocos: l.get(3)?,
            adiamentos: l.get(4)?,
        })
    })?;
    for linha in assuntos {
        let a = linha?;
        filas.entry(a.materia).or_default().push(a);
    }
    let mut consulta =
        tx.prepare_cached("SELECT dia, bloco, assunto, parte FROM feita ORDER BY ordem")?;
    let feitas = consulta
        .query_map([], |l| {
            Ok(Tarefa {
                dia: data(l, 0)?,
                bloco: l.get(1)?,
                assunto: AssuntoId(l.get(2)?),
                parte: l.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(Plano {
        inicio,
        limite,
        fases: ler_fases(tx)?,
        materias,
        filas,
        feitas,
        tempo_livre_blocos_semana,
    })
}

fn ler_fases(tx: &Transaction<'_>) -> Result<Vec<Fase>, Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT posicao, inicio, fim, tipo, tem_grade FROM fase ORDER BY posicao",
    )?;
    let mut celulas = tx.prepare_cached(
        "SELECT dia_semana, bloco, tipo, materia, texto FROM celula WHERE fase = ?1 ORDER BY ordem",
    )?;
    let fases = consulta
        .query_map([], |l| {
            Ok((
                l.get::<_, u32>(0)?,
                data(l, 1)?,
                data(l, 2)?,
                tipo_lido(l, 3)?,
                l.get::<_, bool>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut saida = Vec::with_capacity(fases.len());
    for (posicao, inicio, fim, tipo, tem_grade) in fases {
        let grade = if tem_grade {
            let linhas = celulas.query_map([posicao], |l| {
                Ok(Celula {
                    dia_semana: dia_da_semana(l.get(0)?)?,
                    bloco: l.get(1)?,
                    conteudo: conteudo(l.get::<_, String>(2)?, l.get(3)?, l.get(4)?)?,
                })
            })?;
            Some(linhas.collect::<Result<_, _>>()?)
        } else {
            None
        };
        saida.push(Fase {
            inicio,
            fim,
            tipo,
            grade,
        });
    }
    Ok(saida)
}

fn tipo_da_fase(tipo: TipoFase) -> &'static str {
    match tipo {
        TipoFase::Conteudo => "Conteudo",
        TipoFase::SoSimulados => "SoSimulados",
        TipoFase::Folga => "Folga",
    }
}

/// Um dado gravado que o núcleo não conhece: erro de leitura, não pânico.
fn invalido(coluna: usize, texto: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        coluna,
        Type::Text,
        format!("valor desconhecido: {texto}").into(),
    )
}

fn data(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<Date> {
    let texto: String = linha.get(coluna)?;
    texto.parse().map_err(|_| invalido(coluna, &texto))
}

fn tipo_lido(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<TipoFase> {
    let texto: String = linha.get(coluna)?;
    match texto.as_str() {
        "Conteudo" => Ok(TipoFase::Conteudo),
        "SoSimulados" => Ok(TipoFase::SoSimulados),
        "Folga" => Ok(TipoFase::Folga),
        _ => Err(invalido(coluna, &texto)),
    }
}

fn dia_da_semana(n: i8) -> rusqlite::Result<Weekday> {
    Weekday::from_monday_one_offset(n).map_err(|_| invalido(0, &n.to_string()))
}

fn conteudo(
    tipo: String,
    materia: Option<u32>,
    texto: Option<String>,
) -> rusqlite::Result<Conteudo> {
    match (tipo.as_str(), materia, texto) {
        ("Materia", Some(id), _) => Ok(Conteudo::Materia(MateriaId(id))),
        ("Revisao", ..) => Ok(Conteudo::Revisao),
        ("Simulado", ..) => Ok(Conteudo::Simulado),
        ("AtividadeFixa", _, Some(texto)) => Ok(Conteudo::AtividadeFixa(texto)),
        ("Livre", ..) => Ok(Conteudo::Livre),
        _ => Err(invalido(2, &tipo)),
    }
}

/// Parte da migração 3: leva o estado em JSON do Plano 1 (tabela `estado`) para as tabelas e
/// apaga a tabela antiga. Sem linha em `estado` (banco novo), só apaga.
///
/// # Errors
/// Falha do SQLite ou JSON ilegível.
pub(crate) fn copiar_estado_antigo(tx: &Transaction<'_>) -> Result<(), Erro> {
    let json = tx
        .query_row("SELECT dados FROM estado WHERE id = 1", [], |l| {
            l.get::<_, String>(0)
        })
        .optional()?;
    if let Some(json) = json {
        gravar(tx, &serde_json::from_str(&json)?)?;
    }
    tx.execute_batch("DROP TABLE estado;")?;
    Ok(())
}
