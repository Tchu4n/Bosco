//! O plano nas tabelas do modelo (ADR-003): `ler` monta o `Plano` e `gravar` troca o conteúdo
//! das tabelas por ele. O histórico (`operacao`) não passa por aqui.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::{Date, Time, Weekday};
use rusqlite::types::Type;
use rusqlite::{OptionalExtension, Transaction, params};

use crate::banco::Erro;
use crate::modelo::{
    Acerto, Agendada, Aniversario, Area, Assunto, AssuntoId, Ate, AtividadeFeita, Bloco,
    BlocoDaRotina, Categoria, CategoriaDeSimulado, CategoriaDeSimuladoId, CategoriaId, Celula,
    Conteudo, DiaEspecial, Fase, Feita, Formato, Lembrete, LembreteFeito, LembreteId, Linha,
    Materia, MateriaId, MudancaNaGrade, Perfil, Plano, Repeticao, RespostaDaRevisao,
    RevisaoRespondida, RotinaDoPlano, Simulado, SimuladoId, Tarefa, TipoAssunto, TipoDeLembrete,
    TipoDia, TipoFase,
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
        "acerto_de_simulado",
        "simulado",
        "area_de_simulado",
        "categoria_de_simulado",
        "revisao",
        "lembrete_feito",
        "lembrete",
        "categoria_de_lembrete",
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
        "perfil",
        "plano",
    ] {
        tx.execute(&format!("DELETE FROM {tabela}"), [])?;
    }
    tx.execute(
        "INSERT INTO plano (id, nome, inicio, limite, tempo_livre_minutos_semana, dia_resolvido, intervalos) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            plano.nome,
            plano.inicio.to_string(),
            plano.limite.to_string(),
            plano.tempo_livre_minutos_semana,
            plano.dia_resolvido.map(|d| d.to_string()),
            plano
                .intervalos
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?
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
    let mut bloco = tx.prepare_cached(
        "INSERT INTO bloco_inicial (posicao, nome, inicio, fim) VALUES (?1, ?2, ?3, ?4)",
    )?;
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
    let mut materia = tx.prepare_cached(
        "INSERT INTO materia (id, nome, icone, cor, apagada) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (id, m) in &plano.materias {
        materia.execute(params![
            id.0,
            m.nome,
            m.icone,
            m.cor,
            m.apagada.map(|d| d.to_string())
        ])?;
    }
    gravar_filas(tx, &plano.filas)?;
    gravar_agenda(tx, plano)?;
    gravar_grade(tx, plano)?;
    gravar_rotinas(tx, &plano.rotinas)?;
    gravar_lembretes(tx, plano)?;
    gravar_revisoes(tx, &plano.revisoes)?;
    gravar_simulados(tx, plano)
}

fn gravar_filas(
    tx: &Transaction<'_>,
    filas: &BTreeMap<MateriaId, Vec<Assunto>>,
) -> Result<(), Erro> {
    let mut fila = tx.prepare_cached("INSERT INTO fila (materia) VALUES (?1)")?;
    let mut assunto = tx.prepare_cached(
        "INSERT INTO assunto (id, materia, ordem, nome, blocos, adiamentos, tipo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for (id, assuntos) in filas {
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
    Ok(())
}

/// Os simulados e as categorias deles.
fn gravar_simulados(tx: &Transaction<'_>, plano: &Plano) -> Result<(), Erro> {
    let mut categoria = tx.prepare_cached(
        "INSERT INTO categoria_de_simulado (id, nome, questoes, meta, apagada) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    let mut area = tx.prepare_cached(
        "INSERT INTO area_de_simulado (categoria, area, ordem, nome, cor, questoes) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (id, c) in &plano.categorias_de_simulado {
        let (areas, questoes, meta) = match &c.formato {
            Formato::Areas(areas) => (&areas[..], None, None),
            Formato::Inteira { questoes, meta } => (&[][..], Some(*questoes), *meta),
        };
        let apagada = c.apagada.map(|d| d.to_string());
        categoria.execute(params![id.0, c.nome, questoes, meta, apagada])?;
        for (ordem, a) in (0_u32..).zip(areas) {
            area.execute(params![id.0, a.id, ordem, a.nome, a.cor, a.questoes])?;
        }
    }
    let mut simulado = tx.prepare_cached(
        "INSERT INTO simulado (id, categoria, prova, data, minutos, apagado) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    let mut acerto = tx.prepare_cached(
        "INSERT INTO acerto_de_simulado (simulado, area, certas, questoes) VALUES (?1, ?2, ?3, ?4)",
    )?;
    for (id, s) in &plano.simulados {
        simulado.execute(params![
            id.0,
            s.categoria.0,
            s.prova,
            s.data.to_string(),
            s.minutos,
            s.apagado.map(|d| d.to_string())
        ])?;
        for a in &s.acertos {
            acerto.execute(params![id.0, a.area, a.certas, a.questoes])?;
        }
    }
    Ok(())
}

fn ler_categorias_de_simulado(
    tx: &Transaction<'_>,
) -> Result<BTreeMap<CategoriaDeSimuladoId, CategoriaDeSimulado>, Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT categoria, area, nome, cor, questoes FROM area_de_simulado ORDER BY categoria, ordem",
    )?;
    let mut areas: BTreeMap<u32, Vec<Area>> = BTreeMap::new();
    for linha in consulta.query_map([], |l| {
        Ok((
            l.get(0)?,
            Area {
                id: l.get(1)?,
                nome: l.get(2)?,
                cor: l.get(3)?,
                questoes: l.get(4)?,
            },
        ))
    })? {
        let (categoria, area) = linha?;
        areas.entry(categoria).or_default().push(area);
    }
    let mut consulta =
        tx.prepare_cached("SELECT id, nome, questoes, meta, apagada FROM categoria_de_simulado")?;
    let categorias = consulta
        .query_map([], |l| {
            let id = l.get(0)?;
            let formato = match l.get(2)? {
                Some(questoes) => Formato::Inteira {
                    questoes,
                    meta: l.get(3)?,
                },
                None => Formato::Areas(areas.remove(&id).unwrap_or_default()),
            };
            Ok((
                CategoriaDeSimuladoId(id),
                CategoriaDeSimulado {
                    nome: l.get(1)?,
                    formato,
                    apagada: data_opcional(l, 4)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    Ok(categorias)
}

fn ler_simulados(tx: &Transaction<'_>) -> Result<BTreeMap<SimuladoId, Simulado>, Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT simulado, area, certas, questoes FROM acerto_de_simulado ORDER BY simulado, area",
    )?;
    let mut acertos: BTreeMap<u32, Vec<Acerto>> = BTreeMap::new();
    for linha in consulta.query_map([], |l| {
        Ok((
            l.get(0)?,
            Acerto {
                area: l.get(1)?,
                certas: l.get(2)?,
                questoes: l.get(3)?,
            },
        ))
    })? {
        let (simulado, acerto) = linha?;
        acertos.entry(simulado).or_default().push(acerto);
    }
    let mut consulta =
        tx.prepare_cached("SELECT id, categoria, prova, data, minutos, apagado FROM simulado")?;
    let simulados = consulta
        .query_map([], |l| {
            let id = l.get(0)?;
            Ok((
                SimuladoId(id),
                Simulado {
                    categoria: CategoriaDeSimuladoId(l.get(1)?),
                    prova: l.get(2)?,
                    data: data(l, 3)?,
                    minutos: l.get(4)?,
                    acertos: acertos.remove(&id).unwrap_or_default(),
                    apagado: data_opcional(l, 5)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    Ok(simulados)
}

fn gravar_revisoes(
    tx: &Transaction<'_>,
    revisoes: &BTreeSet<RevisaoRespondida>,
) -> Result<(), Erro> {
    let mut revisao =
        tx.prepare_cached("INSERT INTO revisao (assunto, dia, resposta) VALUES (?1, ?2, ?3)")?;
    for r in revisoes {
        let resposta = match r.resposta {
            RespostaDaRevisao::Revisou => "Revisou",
            RespostaDaRevisao::VaiRever => "VaiRever",
            RespostaDaRevisao::Dispensou => "Dispensou",
        };
        revisao.execute(params![r.assunto.0, r.dia.to_string(), resposta])?;
    }
    Ok(())
}

fn ler_revisoes(tx: &Transaction<'_>) -> Result<BTreeSet<RevisaoRespondida>, Erro> {
    let mut consulta = tx.prepare_cached("SELECT assunto, dia, resposta FROM revisao")?;
    let revisoes = consulta
        .query_map([], |l| {
            Ok(RevisaoRespondida {
                assunto: AssuntoId(l.get(0)?),
                dia: data(l, 1)?,
                resposta: match l.get::<_, String>(2)?.as_str() {
                    "Revisou" => RespostaDaRevisao::Revisou,
                    "VaiRever" => RespostaDaRevisao::VaiRever,
                    "Dispensou" => RespostaDaRevisao::Dispensou,
                    _ => return Err(invalido(2)),
                },
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(revisoes)
}

/// Os lembretes, as categorias deles e as vezes feitas.
fn gravar_lembretes(tx: &Transaction<'_>, plano: &Plano) -> Result<(), Erro> {
    let mut categoria = tx.prepare_cached(
        "INSERT INTO categoria_de_lembrete (id, nome, icone) VALUES (?1, ?2, ?3)",
    )?;
    for (id, c) in &plano.categorias {
        categoria.execute(params![id.0, c.nome, c.icone])?;
    }
    let mut lembrete = tx.prepare_cached(
        "INSERT INTO lembrete (id, tipo, texto, referencia, materia, criado, apagado, categoria, desde, repete, ate) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
    )?;
    for (id, l) in &plano.lembretes {
        let (tipo, categoria, desde, repete, ate) = match l.tipo {
            TipoDeLembrete::Questao => ("Questao", None, None, None, None),
            TipoDeLembrete::Tarefa {
                categoria,
                desde,
                repete,
                ate,
            } => (
                "Tarefa",
                Some(categoria.0),
                Some(desde.to_string()),
                Some(nome_da_repeticao(repete)),
                ate.map(|d| d.to_string()),
            ),
        };
        lembrete.execute(params![
            id.0,
            tipo,
            l.texto,
            l.referencia,
            l.materia.map(|m| m.0),
            l.criado.to_string(),
            l.apagado.map(|d| d.to_string()),
            categoria,
            desde,
            repete,
            ate
        ])?;
    }
    let mut feito = tx.prepare_cached(
        "INSERT INTO lembrete_feito (lembrete, vez, dia, errou) VALUES (?1, ?2, ?3, ?4)",
    )?;
    for f in &plano.lembretes_feitos {
        feito.execute(params![
            f.lembrete.0,
            f.vez.to_string(),
            f.dia.to_string(),
            f.errou
        ])?;
    }
    Ok(())
}

fn ler_categorias(tx: &Transaction<'_>) -> Result<BTreeMap<CategoriaId, Categoria>, Erro> {
    let mut consulta = tx.prepare_cached("SELECT id, nome, icone FROM categoria_de_lembrete")?;
    let categorias = consulta
        .query_map([], |l| {
            Ok((
                CategoriaId(l.get(0)?),
                Categoria {
                    nome: l.get(1)?,
                    icone: l.get(2)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    Ok(categorias)
}

fn ler_lembretes(tx: &Transaction<'_>) -> Result<BTreeMap<LembreteId, Lembrete>, Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT id, tipo, texto, referencia, materia, criado, apagado, categoria, desde, repete, ate FROM lembrete",
    )?;
    let lembretes = consulta
        .query_map([], |l| {
            let tipo = match l.get::<_, String>(1)?.as_str() {
                "Questao" => TipoDeLembrete::Questao,
                "Tarefa" => TipoDeLembrete::Tarefa {
                    categoria: CategoriaId(l.get(7)?),
                    desde: data(l, 8)?,
                    repete: repeticao_lida(l, 9)?,
                    ate: data_opcional(l, 10)?,
                },
                _ => return Err(invalido(1)),
            };
            Ok((
                LembreteId(l.get(0)?),
                Lembrete {
                    texto: l.get(2)?,
                    referencia: l.get(3)?,
                    materia: l.get::<_, Option<u32>>(4)?.map(MateriaId),
                    criado: data(l, 5)?,
                    tipo,
                    apagado: data_opcional(l, 6)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    Ok(lembretes)
}

fn ler_lembretes_feitos(tx: &Transaction<'_>) -> Result<BTreeSet<LembreteFeito>, Erro> {
    let mut consulta = tx.prepare_cached("SELECT lembrete, vez, dia, errou FROM lembrete_feito")?;
    let feitos = consulta
        .query_map([], |l| {
            Ok(LembreteFeito {
                lembrete: LembreteId(l.get(0)?),
                vez: data(l, 1)?,
                dia: data(l, 2)?,
                errou: l.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(feitos)
}

fn nome_da_repeticao(repete: Repeticao) -> &'static str {
    match repete {
        Repeticao::Nao => "Nao",
        Repeticao::TodoDia => "TodoDia",
        Repeticao::TodaSemana => "TodaSemana",
        Repeticao::TodoMes => "TodoMes",
    }
}

fn repeticao_lida(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<Repeticao> {
    match linha.get::<_, String>(coluna)?.as_str() {
        "Nao" => Ok(Repeticao::Nao),
        "TodoDia" => Ok(Repeticao::TodoDia),
        "TodaSemana" => Ok(Repeticao::TodaSemana),
        "TodoMes" => Ok(Repeticao::TodoMes),
        _ => Err(invalido(coluna)),
    }
}

fn gravar_rotinas(tx: &Transaction<'_>, rotinas: &[RotinaDoPlano]) -> Result<(), Erro> {
    let mut rotina = tx.prepare_cached(
        "INSERT INTO rotina (ordem, desde, tempo_livre_minutos_semana) VALUES (?1, ?2, ?3)",
    )?;
    let mut bloco = tx.prepare_cached(
        "INSERT INTO bloco_da_rotina (rotina, posicao, linha, nome, inicio, fim, cortado) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    let mut dia = tx.prepare_cached(
        "INSERT INTO dia_da_rotina (rotina, ordem, dia_semana) VALUES (?1, ?2, ?3)",
    )?;
    for (numero, r) in (0_u32..).zip(rotinas) {
        rotina.execute(params![
            numero,
            r.desde.to_string(),
            r.tempo_livre_minutos_semana
        ])?;
        for (posicao, b) in (0_u32..).zip(&r.blocos) {
            bloco.execute(params![
                numero,
                posicao,
                b.linha.0,
                b.bloco.nome,
                b.bloco.inicio.to_string(),
                b.bloco.fim.to_string(),
                b.cortado
            ])?;
        }
        for (ordem, d) in (0_u32..).zip(&r.dias_ativos) {
            dia.execute(params![numero, ordem, d.to_monday_one_offset()])?;
        }
    }
    Ok(())
}

fn ler_rotinas(tx: &Transaction<'_>) -> Result<Vec<RotinaDoPlano>, Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT ordem, desde, tempo_livre_minutos_semana FROM rotina ORDER BY ordem",
    )?;
    let mut blocos = tx.prepare_cached(
        "SELECT linha, nome, inicio, fim, cortado FROM bloco_da_rotina WHERE rotina = ?1 ORDER BY posicao",
    )?;
    let mut dias =
        tx.prepare_cached("SELECT dia_semana FROM dia_da_rotina WHERE rotina = ?1 ORDER BY ordem")?;
    let rotinas = consulta
        .query_map([], |l| {
            let numero: u32 = l.get(0)?;
            let blocos = blocos.query_map([numero], |b| {
                Ok(BlocoDaRotina {
                    linha: Linha(b.get(0)?),
                    bloco: Bloco {
                        nome: b.get(1)?,
                        inicio: hora(b, 2)?,
                        fim: hora(b, 3)?,
                    },
                    cortado: b.get(4)?,
                })
            })?;
            let dias = dias.query_map([numero], |d| dia_da_semana(d.get(0)?))?;
            Ok(RotinaDoPlano {
                desde: data(l, 1)?,
                blocos: blocos.collect::<Result<_, _>>()?,
                dias_ativos: dias.collect::<Result<_, _>>()?,
                tempo_livre_minutos_semana: l.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(rotinas)
}

/// As colunas `tipo`, `materia` e `texto` de um conteúdo, como na `celula`.
fn colunas_do_conteudo(c: &Conteudo) -> (&'static str, Option<u32>, Option<&str>) {
    match c {
        Conteudo::Materia(id) => ("Materia", Some(id.0), None),
        Conteudo::Revisao => ("Revisao", None, None),
        Conteudo::Simulado => ("Simulado", None, None),
        Conteudo::AtividadeFixa(texto) => ("AtividadeFixa", None, Some(texto.as_str())),
        Conteudo::Livre => ("Livre", None, None),
    }
}

/// As mudanças na grade e os dias especiais.
fn gravar_grade(tx: &Transaction<'_>, plano: &Plano) -> Result<(), Erro> {
    let mut mudanca = tx.prepare_cached(
        "INSERT INTO mudanca_na_grade (ordem, especie, desde, ate_tipo, ate, fase_inicio, bloco, tipo, materia, texto, dia_a, dia_b) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
    )?;
    for (ordem, m) in (0_u32..).zip(&plano.mudancas) {
        let (desde, ate) = match m {
            MudancaNaGrade::Celula { desde, ate, .. }
            | MudancaNaGrade::Troca { desde, ate, .. } => (desde, ate),
        };
        let (ate_tipo, ate, fase_inicio) = match ate {
            Ate::Dia(dia) => ("Dia", Some(dia.to_string()), None),
            Ate::FimDaFase { inicio, fim } => {
                ("FimDaFase", Some(fim.to_string()), Some(inicio.to_string()))
            }
            Ate::Sempre => ("Sempre", None, None),
        };
        match m {
            MudancaNaGrade::Celula {
                bloco, conteudo, ..
            } => {
                let (tipo, materia, texto) = colunas_do_conteudo(conteudo);
                mudanca.execute(params![
                    ordem,
                    "Celula",
                    desde.to_string(),
                    ate_tipo,
                    ate,
                    fase_inicio,
                    bloco.0,
                    tipo,
                    materia,
                    texto,
                    None::<i8>,
                    None::<i8>
                ])?;
            }
            MudancaNaGrade::Troca { a, b, .. } => {
                mudanca.execute(params![
                    ordem,
                    "Troca",
                    desde.to_string(),
                    ate_tipo,
                    ate,
                    fase_inicio,
                    None::<u8>,
                    None::<&str>,
                    None::<u32>,
                    None::<&str>,
                    a.to_monday_one_offset(),
                    b.to_monday_one_offset()
                ])?;
            }
        }
    }
    let mut especial = tx.prepare_cached("INSERT INTO dia_especial (dia, tipo) VALUES (?1, ?2)")?;
    for e in &plano.dias_especiais {
        let tipo = match e.tipo {
            TipoDia::Normal => "Normal",
            TipoDia::Simulado => "Simulado",
            TipoDia::Folga => "Folga",
            TipoDia::Revisao => "Revisao",
        };
        especial.execute(params![e.dia.to_string(), tipo])?;
    }
    Ok(())
}

fn ler_grade(tx: &Transaction<'_>) -> Result<(Vec<MudancaNaGrade>, Vec<DiaEspecial>), Erro> {
    let mut consulta = tx.prepare_cached(
        "SELECT especie, desde, ate_tipo, ate, fase_inicio, bloco, tipo, materia, texto, dia_a, dia_b FROM mudanca_na_grade ORDER BY ordem",
    )?;
    let mudancas = consulta
        .query_map([], |l| {
            let desde = data(l, 1)?;
            let ate = match l.get::<_, String>(2)?.as_str() {
                "Dia" => Ate::Dia(data(l, 3)?),
                "FimDaFase" => Ate::FimDaFase {
                    inicio: data(l, 4)?,
                    fim: data(l, 3)?,
                },
                "Sempre" => Ate::Sempre,
                _ => return Err(invalido(2)),
            };
            match l.get::<_, String>(0)?.as_str() {
                "Celula" => Ok(MudancaNaGrade::Celula {
                    desde,
                    ate,
                    bloco: Linha(l.get::<_, Option<u8>>(5)?.ok_or_else(|| invalido(5))?),
                    conteudo: conteudo(
                        &l.get::<_, Option<String>>(6)?.ok_or_else(|| invalido(6))?,
                        l.get(7)?,
                        l.get(8)?,
                    )?,
                }),
                "Troca" => Ok(MudancaNaGrade::Troca {
                    desde,
                    ate,
                    a: dia_da_semana(l.get::<_, Option<i8>>(9)?.ok_or_else(|| invalido(9))?)?,
                    b: dia_da_semana(l.get::<_, Option<i8>>(10)?.ok_or_else(|| invalido(10))?)?,
                }),
                _ => Err(invalido(0)),
            }
        })?
        .collect::<Result<_, _>>()?;
    let mut consulta = tx.prepare_cached("SELECT dia, tipo FROM dia_especial ORDER BY dia")?;
    let especiais = consulta
        .query_map([], |l| {
            let tipo = match l.get::<_, String>(1)?.as_str() {
                "Normal" => TipoDia::Normal,
                "Simulado" => TipoDia::Simulado,
                "Folga" => TipoDia::Folga,
                "Revisao" => TipoDia::Revisao,
                _ => return Err(invalido(1)),
            };
            Ok(DiaEspecial {
                dia: data(l, 0)?,
                tipo,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok((mudancas, especiais))
}

/// As feitas, as partes agendadas, os dias completos e as atividades feitas.
fn gravar_agenda(tx: &Transaction<'_>, plano: &Plano) -> Result<(), Erro> {
    let mut feita = tx.prepare_cached(
        "INSERT INTO feita (ordem, dia, bloco, assunto, parte, minutos) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (ordem, f) in (0_u32..).zip(&plano.feitas) {
        let t = f.tarefa;
        feita.execute(params![
            ordem,
            t.dia.to_string(),
            t.bloco,
            t.assunto.0,
            t.parte,
            f.minutos
        ])?;
    }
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
    let mut atividade = tx.prepare_cached(
        "INSERT INTO atividade_feita (dia, bloco, nome, minutos) VALUES (?1, ?2, ?3, ?4)",
    )?;
    for a in &plano.atividades_feitas {
        atividade.execute(params![a.dia.to_string(), a.bloco, a.nome, a.minutos])?;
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
            let (tipo, materia, texto) = colunas_do_conteudo(&c.conteudo);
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
            "SELECT nome, inicio, limite, tempo_livre_minutos_semana, dia_resolvido, intervalos FROM plano WHERE id = 1",
            [],
            |l| {
                Ok((
                    l.get::<_, String>(0)?,
                    data(l, 1)?,
                    data(l, 2)?,
                    l.get::<_, u16>(3)?,
                    data_opcional(l, 4)?,
                    l.get::<_, Option<String>>(5)?
                        .map(|json| serde_json::from_str(&json).map_err(|_| invalido(5)))
                        .transpose()?,
                ))
            },
        )
        .optional()?;
    let Some((nome, inicio, limite, tempo_livre_minutos_semana, dia_resolvido, intervalos)) =
        cabecalho
    else {
        return Ok(Plano::default());
    };
    let mut materias = BTreeMap::new();
    let mut consulta =
        tx.prepare_cached("SELECT id, nome, icone, cor, apagada FROM materia ORDER BY id")?;
    for linha in consulta.query_map([], |l| {
        Ok((
            MateriaId(l.get(0)?),
            Materia {
                nome: l.get(1)?,
                icone: l.get(2)?,
                cor: l.get(3)?,
                apagada: data_opcional(l, 4)?,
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
    let (agendadas, dias_completos) = ler_agenda(tx)?;
    let (mudancas, dias_especiais) = ler_grade(tx)?;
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
        feitas: ler_feitas(tx)?,
        tempo_livre_minutos_semana,
        agendadas,
        dias_completos,
        dia_resolvido,
        mudancas,
        dias_especiais,
        atividades_feitas: ler_atividades(tx)?,
        rotinas: ler_rotinas(tx)?,
        categorias: ler_categorias(tx)?,
        lembretes: ler_lembretes(tx)?,
        lembretes_feitos: ler_lembretes_feitos(tx)?,
        revisoes: ler_revisoes(tx)?,
        intervalos,
        categorias_de_simulado: ler_categorias_de_simulado(tx)?,
        simulados: ler_simulados(tx)?,
    })
}

fn ler_feitas(tx: &Transaction<'_>) -> Result<Vec<Feita>, Erro> {
    let mut consulta =
        tx.prepare_cached("SELECT dia, bloco, assunto, parte, minutos FROM feita ORDER BY ordem")?;
    let feitas = consulta
        .query_map([], |l| {
            Ok(Feita {
                tarefa: Tarefa {
                    dia: data(l, 0)?,
                    bloco: l.get(1)?,
                    assunto: AssuntoId(l.get(2)?),
                    parte: l.get(3)?,
                },
                minutos: l.get(4)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(feitas)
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

fn ler_atividades(tx: &Transaction<'_>) -> Result<BTreeSet<AtividadeFeita>, Erro> {
    let mut consulta =
        tx.prepare_cached("SELECT dia, bloco, nome, minutos FROM atividade_feita")?;
    let atividades = consulta
        .query_map([], |l| {
            Ok(AtividadeFeita {
                dia: data(l, 0)?,
                bloco: l.get(1)?,
                nome: l.get(2)?,
                minutos: l.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(atividades)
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
    let mut consulta =
        tx.prepare_cached("SELECT nome, inicio, fim FROM bloco_inicial ORDER BY posicao")?;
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

fn data_opcional(linha: &rusqlite::Row<'_>, coluna: usize) -> rusqlite::Result<Option<Date>> {
    linha
        .get::<_, Option<String>>(coluna)?
        .map(|texto| texto.parse().map_err(|_| invalido(coluna)))
        .transpose()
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

/// Parte da migração 9: o banco que já teve um plano, mesmo desfeito, ganha a categoria "Aula" (D10
/// do plano 12). No que nunca teve, a linha de `plano` não existe, e quem a cria é o Começar. Os
/// valores são fixos: `modelos::categorias` pode mudar, e a migração já entregue, não.
///
/// # Errors
/// Falha do SQLite.
pub(crate) fn por_aula(tx: &Transaction<'_>) -> Result<(), Erro> {
    tx.execute(
        "INSERT INTO categoria_de_lembrete (id, nome, icone) SELECT 1, 'Aula', 'book-open' FROM plano",
        [],
    )?;
    Ok(())
}
