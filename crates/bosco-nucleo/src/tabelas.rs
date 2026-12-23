//! O plano nas tabelas do modelo (ADR-003): `ler` monta o `Plano` e `gravar` troca o conteúdo
//! das tabelas por ele. O histórico (`operacao`) não passa por aqui.

use std::collections::BTreeMap;

use jiff::civil::{Date, Time, Weekday};
use rusqlite::types::Type;
use rusqlite::{OptionalExtension, Transaction, params};

use crate::banco::Erro;
use crate::modelo::{
    Agendada, Aniversario, Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, Materia, MateriaId,
    Perfil, Plano, Tarefa, TipoAssunto, TipoFase,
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
        "dia_completo",
        "agendada",
        "feita",
        "assunto",
        "fila",
        "materia",
        "celula",
        "fase",
        "dia_ativo",
        "bloco",
        "perfil",
        "plano",
    ] {
        tx.execute(&format!("DELETE FROM {tabela}"), [])?;
    }
    tx.execute(
        "INSERT INTO plano (id, nome, inicio, limite, tempo_livre_minutos_semana, dia_resolvido) VALUES (1, ?1, ?2, ?3, ?4, ?5)",
        params![
            plano.nome,
            plano.inicio.to_string(),
            plano.limite.to_string(),
            plano.tempo_livre_minutos_semana,
            plano.dia_resolvido.map(|d| d.to_string())
        ],
    )?;
    tx.execute(
        "INSERT INTO perfil (id, nome, aniversario_dia, aniversario_mes) VALUES (1, ?1, ?2, ?3)",
        params![
            plano.perfil.nome,
            plano.perfil.aniversario.map(|a| a.dia),
            plano.perfil.aniversario.map(|a| a.mes)
        ],
    )?;
    let mut bloco = tx
        .prepare_cached("INSERT INTO bloco (posicao, nome, inicio, fim) VALUES (?1, ?2, ?3, ?4)")?;
    for (posicao, b) in (0_u32..).zip(&plano.blocos) {
        bloco.execute(params![
            posicao,
            b.nome,
            b.inicio.to_string(),
            b.fim.to_string()
        ])?;
    }
    let mut dia = tx.prepare_cached("INSERT INTO dia_ativo (ordem, dia_semana) VALUES (?1, ?2)")?;
    for (ordem, d) in (0_u32..).zip(&plano.dias_ativos) {
        dia.execute(params![ordem, d.to_monday_one_offset()])?;
    }
    gravar_fases(tx, &plano.fases)?;
    let mut materia =
        tx.prepare_cached("INSERT INTO materia (id, nome, icone, cor) VALUES (?1, ?2, ?3, ?4)")?;
    for (id, m) in &plano.materias {
        materia.execute(params![id.0, m.nome, m.icone, m.cor])?;
    }
    let mut fila = tx.prepare_cached("INSERT INTO fila (materia) VALUES (?1)")?;
    let mut assunto = tx.prepare_cached(
        "INSERT INTO assunto (id, materia, ordem, nome, blocos, adiamentos, tipo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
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
                a.adiamentos,
                tipo_do_assunto(a.tipo)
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
    gravar_agenda(tx, plano)?;
    Ok(())
}

/// As partes agendadas e os dias completos.
fn gravar_agenda(tx: &Transaction<'_>, plano: &Plano) -> Result<(), Erro> {
    let mut agendada = tx.prepare_cached(
        "INSERT INTO agendada (ordem, assunto, parte, dia, bloco, minutos) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (ordem, a) in (0_u32..).zip(&plano.agendadas) {
        agendada.execute(params![
            ordem,
            a.assunto.0,
            a.parte,
            a.dia.to_string(),
            a.bloco,
            a.minutos
        ])?;
    }
    let mut completo =
        tx.prepare_cached("INSERT INTO dia_completo (ordem, dia) VALUES (?1, ?2)")?;
    for (ordem, d) in (0_u32..).zip(&plano.dias_completos) {
        completo.execute(params![ordem, d.to_string()])?;
    }
    Ok(())
}

fn gravar_fases(tx: &Transaction<'_>, fases: &[Fase]) -> Result<(), Erro> {
    let mut fase = tx.prepare_cached(
        "INSERT INTO fase (posicao, nome, inicio, fim, tipo, tem_grade) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    let mut celula = tx.prepare_cached(
        "INSERT INTO celula (fase, ordem, dia_semana, bloco, tipo, materia, texto) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for (posicao, f) in (0_u32..).zip(fases) {
        fase.execute(params![
            posicao,
            f.nome,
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
            "SELECT nome, inicio, limite, tempo_livre_minutos_semana, dia_resolvido FROM plano WHERE id = 1",
            [],
            |l| {
                let resolvido = match l.get::<_, Option<String>>(4)? {
                    Some(_) => Some(data(l, 4)?),
                    None => None,
                };
                Ok((
                    l.get::<_, String>(0)?,
                    data(l, 1)?,
                    data(l, 2)?,
                    l.get::<_, u16>(3)?,
                    resolvido,
                ))
            },
        )
        .optional()?;
    let Some((nome, inicio, limite, tempo_livre_minutos_semana, dia_resolvido)) = cabecalho else {
        return Ok(Plano::default());
    };
    let mut materias = BTreeMap::new();
    let mut consulta = tx.prepare_cached("SELECT id, nome, icone, cor FROM materia ORDER BY id")?;
    for linha in consulta.query_map([], |l| {
        Ok((
            MateriaId(l.get(0)?),
            Materia {
                nome: l.get(1)?,
                icone: l.get(2)?,
                cor: l.get(3)?,
            },
        ))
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
        "SELECT id, materia, nome, blocos, adiamentos, tipo FROM assunto ORDER BY materia, ordem",
    )?;
    let assuntos = consulta.query_map([], |l| {
        Ok(Assunto {
            id: AssuntoId(l.get(0)?),
            materia: MateriaId(l.get(1)?),
            nome: l.get(2)?,
            blocos: l.get(3)?,
            adiamentos: l.get(4)?,
            tipo: tipo_de_assunto_lido(l, 5)?,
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
    let (agendadas, dias_completos) = ler_agenda(tx)?;
    Ok(Plano {
        nome,
        perfil: ler_perfil(tx)?,
        blocos: ler_blocos(tx)?,
        dias_ativos: ler_dias_ativos(tx)?,
        inicio,
        limite,
        fases: ler_fases(tx)?,
        materias,
        filas,
        feitas,
        tempo_livre_minutos_semana,
        agendadas,
        dias_completos,
        dia_resolvido,
    })
}

/// As partes agendadas e os dias completos.
fn ler_agenda(tx: &Transaction<'_>) -> Result<(Vec<Agendada>, Vec<Date>), Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT assunto, parte, dia, bloco, minutos FROM agendada ORDER BY ordem",
    )?;
    let agendadas = consulta
        .query_map([], |l| {
            Ok(Agendada {
                assunto: AssuntoId(l.get(0)?),
                parte: l.get(1)?,
                dia: data(l, 2)?,
                bloco: l.get(3)?,
                minutos: l.get(4)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let mut consulta = tx.prepare_cached("SELECT dia FROM dia_completo ORDER BY ordem")?;
    let dias_completos = consulta
        .query_map([], |l| data(l, 0))?
        .collect::<Result<_, _>>()?;
    Ok((agendadas, dias_completos))
}

fn ler_perfil(tx: &Transaction<'_>) -> Result<Perfil, Erro> {
    let perfil = tx
        .query_row(
            "SELECT nome, aniversario_dia, aniversario_mes FROM perfil WHERE id = 1",
            [],
            |l| {
                let dia: Option<i8> = l.get(1)?;
                let mes: Option<i8> = l.get(2)?;
                Ok(Perfil {
                    nome: l.get(0)?,
                    aniversario: dia.zip(mes).map(|(dia, mes)| Aniversario { dia, mes }),
                })
            },
        )
        .optional()?;
    Ok(perfil.unwrap_or_default())
}

fn ler_blocos(tx: &Transaction<'_>) -> Result<Vec<Bloco>, Erro> {
    let mut consulta = tx.prepare_cached("SELECT nome, inicio, fim FROM bloco ORDER BY posicao")?;
    let blocos = consulta
        .query_map([], |l| {
            Ok(Bloco {
                nome: l.get(0)?,
                inicio: hora(l, 1)?,
                fim: hora(l, 2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(blocos)
}

fn ler_dias_ativos(tx: &Transaction<'_>) -> Result<Vec<Weekday>, Erro> {
    let mut consulta = tx.prepare_cached("SELECT dia_semana FROM dia_ativo ORDER BY ordem")?;
    let dias = consulta
        .query_map([], |l| dia_da_semana(l.get(0)?))?
        .collect::<Result<_, _>>()?;
    Ok(dias)
}

fn ler_fases(tx: &Transaction<'_>) -> Result<Vec<Fase>, Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT posicao, nome, inicio, fim, tipo, tem_grade FROM fase ORDER BY posicao",
    )?;
    let mut celulas = tx.prepare_cached(
        "SELECT dia_semana, bloco, tipo, materia, texto FROM celula WHERE fase = ?1 ORDER BY ordem",
    )?;
    let fases = consulta
        .query_map([], |l| {
            Ok((
                l.get::<_, u32>(0)?,
                l.get::<_, String>(1)?,
                data(l, 2)?,
                data(l, 3)?,
                tipo_lido(l, 4)?,
                l.get::<_, bool>(5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut saida = Vec::with_capacity(fases.len());
    for (posicao, nome, inicio, fim, tipo, tem_grade) in fases {
        let grade = if tem_grade {
            let linhas = celulas.query_map([posicao], |l| {
                Ok(Celula {
                    dia_semana: dia_da_semana(l.get(0)?)?,
                    bloco: l.get(1)?,
                    conteudo: conteudo(&l.get::<_, String>(2)?, l.get(3)?, l.get(4)?)?,
                })
            })?;
            Some(linhas.collect::<Result<_, _>>()?)
        } else {
            None
        };
        saida.push(Fase {
            nome,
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
fn invalido(coluna: usize) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(coluna, Type::Text, "valor desconhecido".into())
}

fn tipo_do_assunto(tipo: TipoAssunto) -> &'static str {
    match tipo {
        TipoAssunto::Aula => "Aula",
        TipoAssunto::Questoes => "Questoes",
        TipoAssunto::Leitura => "Leitura",
        TipoAssunto::Projeto => "Projeto",
    }
}

fn tipo_de_assunto_lido(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<TipoAssunto> {
    let texto: String = linha.get(coluna)?;
    match texto.as_str() {
        "Aula" => Ok(TipoAssunto::Aula),
        "Questoes" => Ok(TipoAssunto::Questoes),
        "Leitura" => Ok(TipoAssunto::Leitura),
        "Projeto" => Ok(TipoAssunto::Projeto),
        _ => Err(invalido(coluna)),
    }
}

fn hora(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<Time> {
    let texto: String = linha.get(coluna)?;
    texto.parse().map_err(|_| invalido(coluna))
}

fn data(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<Date> {
    let texto: String = linha.get(coluna)?;
    texto.parse().map_err(|_| invalido(coluna))
}

fn tipo_lido(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<TipoFase> {
    let texto: String = linha.get(coluna)?;
    match texto.as_str() {
        "Conteudo" => Ok(TipoFase::Conteudo),
        "SoSimulados" => Ok(TipoFase::SoSimulados),
        "Folga" => Ok(TipoFase::Folga),
        _ => Err(invalido(coluna)),
    }
}

fn dia_da_semana(n: i8) -> rusqlite::Result<Weekday> {
    Weekday::from_monday_one_offset(n).map_err(|_| invalido(0))
}

fn conteudo(tipo: &str, materia: Option<u32>, texto: Option<String>) -> rusqlite::Result<Conteudo> {
    match (tipo, materia, texto) {
        ("Materia", Some(id), _) => Ok(Conteudo::Materia(MateriaId(id))),
        ("Revisao", ..) => Ok(Conteudo::Revisao),
        ("Simulado", ..) => Ok(Conteudo::Simulado),
        ("AtividadeFixa", _, Some(texto)) => Ok(Conteudo::AtividadeFixa(texto)),
        ("Livre", ..) => Ok(Conteudo::Livre),
        _ => Err(invalido(2)),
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
