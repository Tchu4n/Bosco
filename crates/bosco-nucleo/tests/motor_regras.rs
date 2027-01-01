//! Uma regra de `docs/sistema/motor.md` por teste, com a fixture mínima do plano.

mod comum;

use std::collections::{BTreeMap, BTreeSet};

use bosco_nucleo::modelo::{
    Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, MateriaId, Plano, Tarefa, TipoAssunto,
    TipoFase,
};
use bosco_nucleo::motor::{Aviso, Encaixe, encaixar};
use jiff::ToSpan;
use jiff::civil::{Date, Weekday, date as d, time};
use proptest::prelude::*;

const MAT: MateriaId = MateriaId(1);
const QUI: MateriaId = MateriaId(2);
const BIO: MateriaId = MateriaId(3);
const MANHA: u8 = 0;
const TARDE: u8 = 1;
const SEMANA_UTIL: [Weekday; 5] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
];

fn assunto(id: u32, materia: MateriaId, blocos: u8) -> Assunto {
    Assunto {
        id: AssuntoId(id),
        materia,
        nome: format!("assunto {id}"),
        blocos,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    }
}

fn fila(materia: MateriaId, ids: std::ops::RangeInclusive<u32>) -> Vec<Assunto> {
    ids.map(|id| assunto(id, materia, 1)).collect()
}

/// Seg–sex: Manhã = Mat, Tarde = Quí.
fn grade() -> Vec<Celula> {
    SEMANA_UTIL
        .iter()
        .flat_map(|&dia_semana| {
            [
                Celula {
                    dia_semana,
                    bloco: MANHA,
                    conteudo: Conteudo::Materia(MAT),
                },
                Celula {
                    dia_semana,
                    bloco: TARDE,
                    conteudo: Conteudo::Materia(QUI),
                },
            ]
        })
        .collect()
}

/// Plano de 2 semanas a partir de seg 2027-01-04; Mat `[A1(1), A2(2), A3(1)]`, Quí `[Q1(1), Q2(1)]`.
fn plano_base() -> Plano {
    Plano {
        inicio: d(2027, 1, 4),
        limite: d(2027, 1, 17),
        fases: vec![Fase {
            nome: String::new(),
            inicio: d(2027, 1, 4),
            fim: d(2027, 1, 17),
            tipo: TipoFase::Conteudo,
            grade: Some(grade()),
        }],
        materias: BTreeMap::new(),
        filas: BTreeMap::from([
            (
                MAT,
                vec![assunto(1, MAT, 1), assunto(2, MAT, 2), assunto(3, MAT, 1)],
            ),
            (QUI, vec![assunto(11, QUI, 1), assunto(12, QUI, 1)]),
        ]),
        feitas: Vec::new(),
        blocos: blocos_de_uma_hora(2),
        dias_ativos: SEMANA_UTIL.to_vec(),
        ..Plano::default()
    }
}

/// `n` blocos de 1 hora, para o tempo livre em minutos contar 60 por bloco.
fn blocos_de_uma_hora(n: i8) -> Vec<Bloco> {
    (0..n)
        .map(|i| Bloco {
            nome: format!("bloco {i}"),
            inicio: time(8 + i, 0, 0, 0),
            fim: time(9 + i, 0, 0, 0),
        })
        .collect()
}

/// Dia e bloco da parte de um assunto, se encaixada.
fn onde(enc: &Encaixe, assunto: u32, parte: u8) -> Option<(Date, u8)> {
    enc.tarefas
        .iter()
        .find(|t| t.assunto == AssuntoId(assunto) && t.parte == parte)
        .map(|t| (t.dia, t.bloco))
}

fn tarefas_de(enc: &Encaixe, ids: &[u32]) -> Vec<Tarefa> {
    enc.tarefas
        .iter()
        .filter(|t| ids.contains(&t.assunto.0))
        .copied()
        .collect()
}

#[test]
fn r1_so_a_fila_afetada_se_move() {
    let antes = encaixar(&plano_base(), d(2027, 1, 4));
    let mut plano = plano_base();
    plano
        .filas
        .entry(QUI)
        .or_default()
        .push(assunto(13, QUI, 1));
    let depois = encaixar(&plano, d(2027, 1, 4));
    assert_eq!(
        tarefas_de(&antes, &[1, 2, 3]),
        tarefas_de(&depois, &[1, 2, 3])
    );
    assert!(onde(&depois, 13, 1).is_some());
}

#[test]
fn r2_passado_nao_muda() {
    let mut plano = plano_base();
    plano.feitas.push(
        Tarefa {
            dia: d(2027, 1, 4),
            bloco: MANHA,
            assunto: AssuntoId(1),
            parte: 1,
        }
        .into(),
    );
    let enc = encaixar(&plano, d(2027, 1, 6));
    assert_eq!(onde(&enc, 1, 1), Some((d(2027, 1, 4), MANHA)));
    assert_eq!(tarefas_de(&enc, &[1]).len(), 1);
}

#[test]
fn r3_ordem_da_fila() {
    let enc = encaixar(&plano_base(), d(2027, 1, 4));
    let a1 = onde(&enc, 1, 1);
    let a2 = onde(&enc, 2, 1);
    let a3 = onde(&enc, 3, 1);
    assert!(a1.is_some() && a2.is_some() && a3.is_some());
    assert!(a1 < a2 && a2 < a3);
}

#[test]
fn r4_assunto_de_dois_blocos() {
    let enc = encaixar(&plano_base(), d(2027, 1, 4));
    assert_eq!(onde(&enc, 2, 1), Some((d(2027, 1, 5), MANHA)));
    assert_eq!(onde(&enc, 2, 2), Some((d(2027, 1, 6), MANHA)));
}

#[test]
fn previsao_mat() {
    let enc = encaixar(&plano_base(), d(2027, 1, 4));
    assert_eq!(enc.previsao.get(&MAT), Some(&d(2027, 1, 7)));
}

#[test]
fn r7_adiado_tres_vezes() {
    let mut plano = plano_base();
    if let Some(a3) = plano.filas.get_mut(&MAT).and_then(|f| f.get_mut(2)) {
        a3.adiamentos = 3;
    }
    let enc = encaixar(&plano, d(2027, 1, 4));
    assert!(enc.avisos.contains(&Aviso::AssuntoAdiado {
        assunto: AssuntoId(3)
    }));
    assert!(!enc.avisos.contains(&Aviso::AssuntoAdiado {
        assunto: AssuntoId(1)
    }));
}

#[test]
fn passa_do_limite_avisa_e_nao_trava() {
    let mut plano = plano_base();
    plano.limite = d(2027, 1, 6);
    let enc = encaixar(&plano, d(2027, 1, 4));
    assert_eq!(enc.previsao.get(&MAT), Some(&d(2027, 1, 7)));
    assert!(enc.avisos.contains(&Aviso::PassaDoLimite {
        materia: MAT,
        termina: Some(d(2027, 1, 7)),
    }));
    assert_eq!(onde(&enc, 3, 1), Some((d(2027, 1, 7), MANHA)));
}

#[test]
fn so_simulados_nao_recebe_assunto() {
    let mut plano = plano_base();
    plano.fases = vec![
        Fase {
            nome: String::new(),
            inicio: d(2027, 1, 4),
            fim: d(2027, 1, 10),
            tipo: TipoFase::Conteudo,
            grade: Some(grade()),
        },
        Fase {
            nome: String::new(),
            inicio: d(2027, 1, 11),
            fim: d(2027, 1, 15),
            tipo: TipoFase::SoSimulados,
            grade: None,
        },
    ];
    plano.filas.insert(MAT, fila(MAT, 21..=28));
    let enc = encaixar(&plano, d(2027, 1, 4));
    let semana_simulados = d(2027, 1, 11)..=d(2027, 1, 15);
    assert!(
        enc.tarefas
            .iter()
            .all(|t| !semana_simulados.contains(&t.dia))
    );
    // A fila não para: segue depois da fase.
    assert_eq!(onde(&enc, 26, 1), Some((d(2027, 1, 18), MANHA)));
}

#[test]
fn tempo_livre_fica_nos_ultimos_blocos() {
    let mut plano = plano_base();
    plano.tempo_livre_minutos_semana = 60;
    plano.filas.insert(MAT, fila(MAT, 21..=26));
    plano.filas.insert(QUI, fila(QUI, 31..=36));
    let enc = encaixar(&plano, d(2027, 1, 4));
    for (id, dia) in (21..=25).zip(4..=8) {
        assert_eq!(onde(&enc, id, 1), Some((d(2027, 1, dia), MANHA)));
    }
    assert!(
        !enc.tarefas
            .iter()
            .any(|t| t.dia == d(2027, 1, 8) && t.bloco == TARDE)
    );
    assert_eq!(onde(&enc, 26, 1), Some((d(2027, 1, 11), MANHA)));
}

#[test]
fn previsao_depois_do_fim() {
    let mut plano = plano_base();
    plano.filas.insert(MAT, fila(MAT, 41..=52));
    plano.filas.insert(BIO, vec![assunto(60, BIO, 1)]);
    let enc = encaixar(&plano, d(2027, 1, 4));
    // 10 manhãs no plano; as 2 que sobram repetem a grade da última fase de Conteúdo.
    assert_eq!(onde(&enc, 52, 1), Some((d(2027, 1, 19), MANHA)));
    assert_eq!(enc.previsao.get(&MAT), Some(&d(2027, 1, 19)));
    assert!(enc.avisos.contains(&Aviso::PassaDoLimite {
        materia: MAT,
        termina: Some(d(2027, 1, 19)),
    }));
    // Bio não tem bloco na grade: aviso sem data e sem previsão.
    assert!(!enc.previsao.contains_key(&BIO));
    assert!(enc.avisos.contains(&Aviso::PassaDoLimite {
        materia: BIO,
        termina: None,
    }));
    assert!(onde(&enc, 60, 1).is_none());
}

#[test]
fn hoje_no_fim_de_semana_depois_do_fim() {
    let mut plano = plano_base();
    plano.filas.insert(MAT, fila(MAT, 41..=52));
    // Sábado depois da última fase: a semana de hoje não tem bloco, mas a seguinte tem.
    let enc = encaixar(&plano, d(2027, 1, 23));
    assert_eq!(onde(&enc, 41, 1), Some((d(2027, 1, 25), MANHA)));
    assert_eq!(enc.previsao.get(&MAT), Some(&d(2027, 2, 9)));
    assert!(enc.avisos.contains(&Aviso::PassaDoLimite {
        materia: MAT,
        termina: Some(d(2027, 2, 9)),
    }));
}

#[test]
fn fixture_enem_medicina_carrega() -> Result<(), Box<dyn std::error::Error>> {
    let plano: Plano = serde_json::from_str(include_str!("fixtures/enem_medicina.json"))?;
    let assuntos: usize = plano.filas.values().map(Vec::len).sum();
    assert_eq!(plano.filas.len(), 8);
    assert!((600..=700).contains(&assuntos));
    assert_eq!(plano.inicio.checked_add((44 * 7 - 1).days())?, plano.limite); // 44 semanas
    Ok(())
}

fn plano_gerado() -> impl Strategy<Value = Plano> {
    let celula = (0i8..7, 0u8..3, 0u32..3).prop_map(|(dia, bloco, materia)| Celula {
        dia_semana: Weekday::from_monday_zero_offset(dia).unwrap_or(Weekday::Monday),
        bloco,
        conteudo: Conteudo::Materia(MateriaId(materia)),
    });
    let filas = prop::collection::vec(prop::collection::vec(1u8..=3, 0..=30), 3);
    (
        prop::collection::vec(celula, 0..=21),
        filas,
        0u8..4,
        1i64..6,
    )
        .prop_map(|(celulas, filas, tempo_livre, semanas)| {
            // Grade com 0 a 3 blocos por dia: uma célula por (dia, bloco).
            let mut vistas = BTreeSet::new();
            let grade: Vec<Celula> = celulas
                .into_iter()
                .filter(|c| vistas.insert((c.dia_semana.to_monday_zero_offset(), c.bloco)))
                .collect();
            let inicio = d(2027, 1, 4);
            let fim = inicio
                .checked_add((7 * semanas - 1).days())
                .unwrap_or(inicio);
            let mut proximo_id = 0;
            let filas = filas
                .into_iter()
                .zip(0u32..)
                .map(|(blocos, m)| {
                    let fila = blocos
                        .into_iter()
                        .map(|b| {
                            proximo_id += 1;
                            assunto(proximo_id, MateriaId(m), b)
                        })
                        .collect();
                    (MateriaId(m), fila)
                })
                .collect();
            Plano {
                inicio,
                limite: fim,
                fases: vec![Fase {
                    nome: String::new(),
                    inicio,
                    fim,
                    tipo: TipoFase::Conteudo,
                    grade: Some(grade),
                }],
                materias: BTreeMap::new(),
                filas,
                feitas: Vec::new(),
                blocos: blocos_de_uma_hora(3),
                dias_ativos: SEMANA_UTIL.to_vec(),
                tempo_livre_minutos_semana: u16::from(tempo_livre) * 60,
                ..Plano::default()
            }
        })
}

proptest! {
    #[test]
    fn encaixar_nao_perde_nem_duplica(plano in plano_gerado()) {
        let enc = encaixar(&plano, plano.inicio);
        let mut partes = BTreeSet::new();
        let mut celulas = BTreeSet::new();
        for t in &enc.tarefas {
            prop_assert!(partes.insert((t.assunto, t.parte)), "parte duplicada: {t:?}");
            prop_assert!(celulas.insert((t.dia, t.bloco)), "bloco com duas tarefas: {t:?}");
        }
        for (materia, fila) in &plano.filas {
            for a in fila {
                let feitas = (1..=a.blocos).filter(|p| partes.contains(&(a.id, *p))).count();
                let completo = feitas == usize::from(a.blocos);
                let aviso = |sem_data: bool| enc.avisos.iter().any(|av| matches!(
                    av,
                    Aviso::PassaDoLimite { materia: m, termina } if m == materia && termina.is_none() == sem_data
                ));
                // Assunto incompleto só com a fila sem fim (`termina: None`).
                prop_assert!(completo || aviso(true), "assunto perdido: {a:?}");
                if completo && enc.tarefas.iter().any(|t| t.assunto == a.id && t.dia > plano.limite) {
                    prop_assert!(aviso(false), "passou do limite sem aviso: {a:?}");
                }
            }
        }
    }
}

/// Plano 4, tarefa 2: mudanças na grade, trocas de dias e dias especiais, na fixture
/// `semana.json` (a das telas), com hoje em 11/01/2027.
mod semana {
    use std::error::Error;

    use bosco_nucleo::modelo::{
        Agendada, AssuntoId, Ate, Conteudo, DiaEspecial, Linha, MateriaId, MudancaNaGrade, Plano,
        Tarefa, TipoDia,
    };
    use bosco_nucleo::motor::{
        Aviso, Encaixe, EventoRelevante, encaixar, livres_da_semana, proximo_evento,
    };
    use jiff::civil::{Date, Weekday, date as d};

    type R = Result<(), Box<dyn Error>>;

    const MAT: MateriaId = MateriaId(1);
    const FIS: MateriaId = MateriaId(2);
    const QUI: MateriaId = MateriaId(3);
    const BIO: MateriaId = MateriaId(4);
    const HUM: MateriaId = MateriaId(5);
    const MANHA: u8 = 0;
    const TARDE: u8 = 1;
    const NOITE: u8 = 2;
    const HOJE: Date = d(2027, 1, 11);

    fn semana() -> Result<Plano, Box<dyn Error>> {
        Ok(serde_json::from_str(include_str!("fixtures/semana.json"))?)
    }

    fn com(mudancas: Vec<MudancaNaGrade>) -> Result<Plano, Box<dyn Error>> {
        let mut plano = semana()?;
        plano.mudancas = mudancas;
        Ok(plano)
    }

    fn tarde_vira_fisica(ate: Ate) -> MudancaNaGrade {
        MudancaNaGrade::Celula {
            desde: d(2027, 1, 12),
            ate,
            bloco: Linha(TARDE),
            conteudo: Conteudo::Materia(FIS),
        }
    }

    fn troca(desde: Date, ate: Ate, a: Weekday, b: Weekday) -> MudancaNaGrade {
        MudancaNaGrade::Troca { desde, ate, a, b }
    }

    fn materia(id: AssuntoId) -> MateriaId {
        MateriaId(id.0 / 1000)
    }

    fn tarefa_em(enc: &Encaixe, dia: Date, bloco: u8) -> Option<Tarefa> {
        enc.tarefas
            .iter()
            .find(|t| t.dia == dia && t.bloco == bloco)
            .copied()
    }

    fn materia_em(enc: &Encaixe, dia: Date, bloco: u8) -> Option<MateriaId> {
        tarefa_em(enc, dia, bloco).map(|t| materia(t.assunto))
    }

    /// A matéria de cada bloco do dia (Manhã, Tarde, Noite); `None` no bloco sem tarefa.
    fn materias_do_dia(enc: &Encaixe, dia: Date) -> [Option<MateriaId>; 3] {
        [MANHA, TARDE, NOITE].map(|b| materia_em(enc, dia, b))
    }

    /// (bloco, assunto, parte) das tarefas do dia.
    fn do_dia(enc: &Encaixe, dia: Date) -> Vec<(u8, AssuntoId, u8)> {
        enc.tarefas
            .iter()
            .filter(|t| t.dia == dia)
            .map(|t| (t.bloco, t.assunto, t.parte))
            .collect()
    }

    /// Quando termina a Química, em 04/01, com os 4 primeiros assuntos dela e estes presos à tarde.
    fn quimica_com_presas(presas: &[(u32, Date)]) -> Result<Option<Date>, Box<dyn Error>> {
        let mut plano = semana()?;
        plano.filas.get_mut(&QUI).ok_or("sem fila")?.truncate(4);
        plano.agendadas = presas
            .iter()
            .map(|&(assunto, dia)| Agendada {
                assunto: AssuntoId(assunto),
                parte: 1,
                dia,
                bloco: TARDE,
                minutos: 150,
            })
            .collect();
        let enc = encaixar(&plano, d(2027, 1, 4));
        Ok(enc.previsao.get(&QUI).copied())
    }

    #[test]
    fn presa_depois_do_fim_da_fila() -> R {
        let domingo = d(2027, 1, 17);
        // a fila, com 3001 e 3002, acaba na terça 12
        let termina = quimica_com_presas(&[(3003, domingo), (3004, domingo)])?;
        assert_eq!(termina, Some(domingo));
        Ok(())
    }

    #[test]
    fn presa_antes_do_fim_da_fila() -> R {
        let termina = quimica_com_presas(&[(3001, d(2027, 1, 5))])?;
        assert_eq!(termina, Some(d(2027, 1, 26)));
        Ok(())
    }

    #[test]
    fn presa_nao_da_fim_a_quem_nao_termina() -> R {
        // sem a terça à tarde, a Química não tem mais bloco nenhum
        let mut plano = com(vec![tarde_vira_fisica(Ate::Sempre)])?;
        let presa = Agendada {
            assunto: AssuntoId(3001),
            parte: 1,
            dia: d(2027, 1, 17),
            bloco: TARDE,
            minutos: 150,
        };
        plano.agendadas = vec![presa];
        let enc = encaixar(&plano, HOJE);
        let marcada = tarefa_em(&enc, presa.dia, TARDE).map(|t| t.assunto);
        assert_eq!(marcada, Some(presa.assunto));
        assert_eq!(enc.previsao.get(&QUI), None);
        Ok(())
    }

    #[test]
    fn fixture_semana() -> R {
        let plano = semana()?;
        assert_eq!(d(2027, 1, 4).weekday(), Weekday::Monday);
        assert_eq!(d(2027, 6, 30).weekday(), Weekday::Wednesday);
        assert_eq!(d(2027, 9, 1).weekday(), Weekday::Wednesday);
        assert_eq!(d(2027, 11, 7).weekday(), Weekday::Sunday);
        let enc = encaixar(&plano, HOJE);
        let quimica: Vec<&Tarefa> = enc
            .tarefas
            .iter()
            .filter(|t| materia(t.assunto) == QUI)
            .collect();
        assert_eq!(quimica.len(), 30);
        assert!(
            quimica
                .iter()
                .all(|t| t.dia.weekday() == Weekday::Tuesday && t.bloco == TARDE)
        );
        assert_eq!(quimica.first().map(|t| t.dia), Some(d(2027, 1, 12)));
        assert_eq!(enc.previsao.get(&QUI), Some(&d(2027, 8, 3)));
        Ok(())
    }

    #[test]
    fn so_esta_semana() -> R {
        let enc = encaixar(
            &com(vec![tarde_vira_fisica(Ate::Dia(d(2027, 1, 12)))])?,
            HOJE,
        );
        // segunda 11/01 à tarde tem Física 1; a terça recebe a seguinte
        assert_eq!(
            tarefa_em(&enc, d(2027, 1, 11), TARDE).map(|t| t.assunto),
            Some(AssuntoId(2001))
        );
        assert_eq!(
            tarefa_em(&enc, d(2027, 1, 12), TARDE).map(|t| t.assunto),
            Some(AssuntoId(2002))
        );
        assert_eq!(
            tarefa_em(&enc, d(2027, 1, 19), TARDE).map(|t| t.assunto),
            Some(AssuntoId(3001))
        );
        assert_eq!(enc.previsao.get(&QUI), Some(&d(2027, 8, 10)));
        Ok(())
    }

    #[test]
    fn daqui_pra_frente_e_projecao() -> R {
        let plano = com(vec![tarde_vira_fisica(Ate::Sempre)])?;
        let enc = encaixar(&plano, HOJE);
        let tercas_a_tarde: Vec<&Tarefa> = enc
            .tarefas
            .iter()
            .filter(|t| t.dia.weekday() == Weekday::Tuesday && t.bloco == TARDE)
            .collect();
        assert!(tercas_a_tarde.iter().all(|t| materia(t.assunto) == FIS));
        // a projeção depois da data limite também tem a terça à tarde com Física
        assert!(tercas_a_tarde.iter().any(|t| t.dia > plano.limite));
        assert!(!enc.tarefas.iter().any(|t| materia(t.assunto) == QUI));
        assert!(enc.avisos.contains(&Aviso::PassaDoLimite {
            materia: QUI,
            termina: None
        }));
        assert!(
            !enc.tarefas
                .iter()
                .any(|t| (d(2027, 9, 1)..=d(2027, 11, 7)).contains(&t.dia))
        );
        Ok(())
    }

    #[test]
    fn ate_o_fim_da_fase() -> R {
        let enc = encaixar(
            &com(vec![tarde_vira_fisica(Ate::FimDaFase {
                inicio: d(2027, 1, 4),
                fim: d(2027, 6, 27),
            })])?,
            HOJE,
        );
        assert_eq!(materia_em(&enc, d(2027, 6, 22), TARDE), Some(FIS));
        assert_eq!(materia_em(&enc, d(2027, 6, 29), TARDE), Some(QUI));
        Ok(())
    }

    #[test]
    fn fim_da_fase_acompanha() -> R {
        let mut plano = com(vec![tarde_vira_fisica(Ate::FimDaFase {
            inicio: d(2027, 1, 4),
            fim: d(2027, 6, 27),
        })])?;
        // mudar fase é da fatia do Planejamento: aqui o plano muda direto
        plano.fases[0].fim = d(2027, 7, 11);
        plano.fases[1].inicio = d(2027, 7, 12);
        let enc = encaixar(&plano, HOJE);
        assert_eq!(materia_em(&enc, d(2027, 6, 29), TARDE), Some(FIS));
        assert_eq!(materia_em(&enc, d(2027, 7, 6), TARDE), Some(FIS));
        assert_eq!(materia_em(&enc, d(2027, 7, 13), TARDE), Some(QUI));
        Ok(())
    }

    #[test]
    fn fase_que_sumiu() -> R {
        let mut plano = com(vec![tarde_vira_fisica(Ate::FimDaFase {
            inicio: d(2027, 1, 4),
            fim: d(2027, 6, 27),
        })])?;
        plano.fases[0].inicio = d(2027, 1, 5);
        let enc = encaixar(&plano, HOJE);
        assert_eq!(materia_em(&enc, d(2027, 6, 22), TARDE), Some(FIS));
        assert_eq!(materia_em(&enc, d(2027, 6, 29), TARDE), Some(QUI));
        Ok(())
    }

    #[test]
    fn celula_sem_grade_e_bloco_que_sumiu() -> R {
        let sexta = d(2027, 1, 15);
        let enc = encaixar(
            &com(vec![MudancaNaGrade::Celula {
                desde: sexta,
                ate: Ate::Dia(sexta),
                bloco: Linha(NOITE),
                conteudo: Conteudo::Materia(FIS),
            }])?,
            HOJE,
        );
        assert_eq!(materia_em(&enc, sexta, NOITE), Some(FIS));
        let sem = encaixar(&semana()?, HOJE);
        let bloco_5 = encaixar(
            &com(vec![MudancaNaGrade::Celula {
                desde: d(2027, 1, 12),
                ate: Ate::Sempre,
                bloco: Linha(5),
                conteudo: Conteudo::Materia(FIS),
            }])?,
            HOJE,
        );
        assert_eq!(bloco_5, sem);
        Ok(())
    }

    #[test]
    fn troca_so_esta_semana() -> R {
        let (terca, quinta) = (d(2027, 1, 12), d(2027, 1, 14));
        let sem = encaixar(&semana()?, HOJE);
        let enc = encaixar(
            &com(vec![troca(
                terca,
                Ate::Dia(quinta),
                Weekday::Tuesday,
                Weekday::Thursday,
            )])?,
            HOJE,
        );
        assert_eq!(
            materias_do_dia(&enc, terca),
            [Some(MAT), Some(BIO), Some(HUM)]
        );
        assert_eq!(do_dia(&enc, terca), do_dia(&sem, quinta));
        assert_eq!(do_dia(&enc, quinta), do_dia(&sem, terca));
        let depois = |e: &Encaixe| -> Vec<Tarefa> {
            e.tarefas
                .iter()
                .filter(|t| t.dia >= d(2027, 1, 18))
                .copied()
                .collect()
        };
        assert_eq!(depois(&enc), depois(&sem));
        Ok(())
    }

    /// Na semana arrastada, a terça é encaixada na vez da quinta: a fila acaba nela, mas a última
    /// tarefa da matéria é a de quinta.
    #[test]
    fn previsao_na_semana_da_troca_e_o_dia_mais_tarde() -> R {
        let mut plano = com(vec![troca(
            d(2027, 1, 12),
            Ate::Dia(d(2027, 1, 14)),
            Weekday::Tuesday,
            Weekday::Thursday,
        )])?;
        // segunda, quinta (na vez da terça), quarta e terça (na vez da quinta)
        plano.filas.get_mut(&MAT).ok_or("sem fila")?.truncate(4);
        let enc = encaixar(&plano, HOJE);
        assert!(tarefa_em(&enc, d(2027, 1, 12), MANHA).is_some_and(|t| t.assunto.0 == 1004));
        assert_eq!(enc.previsao.get(&MAT), Some(&d(2027, 1, 14)));
        Ok(())
    }

    #[test]
    fn troca_daqui_pra_frente_na_fase_nova() -> R {
        let enc = encaixar(
            &com(vec![troca(
                d(2027, 1, 12),
                Ate::Sempre,
                Weekday::Tuesday,
                Weekday::Wednesday,
            )])?,
            HOJE,
        );
        // a quarta da Base: Matemática · Revisão · Física
        assert_eq!(
            materias_do_dia(&enc, d(2027, 1, 19)),
            [Some(MAT), None, Some(FIS)]
        );
        // a quarta da G2: Biologia · Revisão · Humanas
        assert_eq!(
            materias_do_dia(&enc, d(2027, 6, 29)),
            [Some(BIO), None, Some(HUM)]
        );
        assert_eq!(
            materias_do_dia(&enc, d(2027, 6, 30)),
            [Some(MAT), Some(QUI), Some(BIO)]
        );
        Ok(())
    }

    #[test]
    fn troca_daqui_pra_frente_ordem_do_curso() -> R {
        let enc = encaixar(
            &com(vec![troca(
                d(2027, 1, 12),
                Ate::Sempre,
                Weekday::Tuesday,
                Weekday::Thursday,
            )])?,
            HOJE,
        );
        let matematica: Vec<u32> = [d(2027, 1, 19), d(2027, 1, 20), d(2027, 1, 21)]
            .into_iter()
            .filter_map(|dia| tarefa_em(&enc, dia, MANHA))
            .map(|t| t.assunto.0)
            .collect();
        assert_eq!(matematica.len(), 3);
        assert!(
            matematica.windows(2).all(|w| w[0] + 1 == w[1]),
            "{matematica:?}"
        );
        // na semana arrastada, em qualquer alcance, os assuntos vão junto (D4)
        let sem = encaixar(&semana()?, HOJE);
        let (terca, quinta) = (d(2027, 1, 12), d(2027, 1, 14));
        assert_eq!(do_dia(&enc, terca), do_dia(&sem, quinta));
        assert_eq!(do_dia(&enc, quinta), do_dia(&sem, terca));
        Ok(())
    }

    #[test]
    fn mudanca_depois_da_ultima_fase_nao_corta_a_projecao() -> R {
        // sem reta final, a última fase acaba em 31/08 e a data limite é 07/11: as semanas de
        // setembro em diante já são projeção. Só a Química (40 assuntos, terças à tarde) sobra lá.
        let mut plano = semana()?;
        plano.fases.pop();
        for (m, fila) in &mut plano.filas {
            if *m == QUI {
                let modelo = fila.first().cloned().ok_or("Química vazia")?;
                fila.extend((31..=40).map(|k| bosco_nucleo::modelo::Assunto {
                    id: AssuntoId(3000 + k),
                    nome: format!("Química {k}"),
                    ..modelo.clone()
                }));
            } else {
                fila.truncate(1);
            }
        }
        let sem = encaixar(&plano, HOJE);
        let termina = *sem.previsao.get(&QUI).ok_or("Química sem previsão")?;
        let terca = d(2027, 9, 7);
        assert!(termina > terca, "{termina}");
        // "só esta semana": a terça 07/09 à tarde fica livre; a semana de 06/09 não encaixa nada
        plano.mudancas = vec![MudancaNaGrade::Celula {
            desde: terca,
            ate: Ate::Dia(terca),
            bloco: Linha(TARDE),
            conteudo: Conteudo::Livre,
        }];
        let enc = encaixar(&plano, HOJE);
        assert_eq!(
            enc.previsao.get(&QUI),
            Some(&termina.checked_add(jiff::ToSpan::week(1))?)
        );
        assert!(
            !enc.avisos
                .iter()
                .any(|a| matches!(a, Aviso::PassaDoLimite { termina: None, .. })),
            "{:?}",
            enc.avisos
        );
        Ok(())
    }

    #[test]
    fn troca_na_semana_da_reta_final() -> R {
        // hoje em 31/08, para a Química (que acaba em agosto com hoje em 11/01) ainda ter assunto
        let terca = d(2027, 8, 31);
        let enc = encaixar(
            &com(vec![troca(
                d(2027, 1, 12),
                Ate::Sempre,
                Weekday::Tuesday,
                Weekday::Wednesday,
            )])?,
            terca,
        );
        assert_eq!(
            materias_do_dia(&enc, terca),
            [Some(MAT), Some(QUI), Some(BIO)]
        );
        assert_eq!(do_dia(&enc, d(2027, 9, 1)).len(), 0);
        Ok(())
    }

    #[test]
    fn a_ultima_vale() -> R {
        let enc = encaixar(
            &com(vec![
                tarde_vira_fisica(Ate::Sempre),
                troca(
                    d(2027, 1, 12),
                    Ate::Dia(d(2027, 1, 14)),
                    Weekday::Tuesday,
                    Weekday::Thursday,
                ),
            ])?,
            HOJE,
        );
        assert_eq!(materia_em(&enc, d(2027, 1, 14), TARDE), Some(FIS));
        assert_eq!(materia_em(&enc, d(2027, 1, 12), TARDE), Some(BIO));
        Ok(())
    }

    fn livres(plano: &Plano) -> Vec<(Date, u8)> {
        let mut livres = livres_da_semana(plano, HOJE);
        livres.sort_unstable();
        livres
    }

    fn sabado_como(plano: &mut Plano, tipo: TipoDia) {
        plano.dias_especiais = vec![DiaEspecial {
            dia: d(2027, 1, 16),
            tipo,
        }];
    }

    #[test]
    fn folga_gasta_o_tempo_livre() -> R {
        let (qui, sex, sab) = (d(2027, 1, 14), d(2027, 1, 15), d(2027, 1, 16));
        let mut plano = semana()?;
        plano.tempo_livre_minutos_semana = 600;
        assert_eq!(
            livres(&plano),
            [(sex, MANHA), (sex, TARDE), (sab, MANHA), (sab, TARDE)]
        );

        sabado_como(&mut plano, TipoDia::Folga);
        assert_eq!(livres(&plano), [(sex, MANHA), (sex, TARDE)]);

        // decidida às 14:05 de 16/01, com a manhã de sábado feita: contam só os 150 min da tarde
        let mut com_feita = plano.clone();
        com_feita.feitas.push(
            Tarefa {
                dia: sab,
                bloco: MANHA,
                assunto: AssuntoId(1010),
                parte: 1,
            }
            .into(),
        );
        assert_eq!(
            livres(&com_feita),
            [(qui, NOITE), (sex, MANHA), (sex, TARDE)]
        );

        sabado_como(&mut plano, TipoDia::Simulado);
        assert_eq!(
            livres(&plano),
            [(qui, TARDE), (qui, NOITE), (sex, MANHA), (sex, TARDE)]
        );

        sabado_como(&mut plano, TipoDia::Folga);
        plano.tempo_livre_minutos_semana = 240;
        assert_eq!(livres(&plano), []);
        Ok(())
    }

    #[test]
    fn livre_e_depois_folga_gasta_como_so_folga() -> R {
        let sab = d(2027, 1, 16);
        let mut so_folga = semana()?;
        so_folga.tempo_livre_minutos_semana = 600;
        sabado_como(&mut so_folga, TipoDia::Folga);
        let mut livre_e_folga = so_folga.clone();
        livre_e_folga.mudancas = vec![MudancaNaGrade::Celula {
            desde: sab,
            ate: Ate::Dia(sab),
            bloco: Linha(MANHA),
            conteudo: Conteudo::Livre,
        }];
        assert_eq!(livres(&livre_e_folga), livres(&so_folga));

        // a feita no bloco também conta igual: ele não gasta o tempo livre
        let feita = Tarefa {
            dia: sab,
            bloco: MANHA,
            assunto: AssuntoId(1010),
            parte: 1,
        };
        so_folga.feitas.push(feita.into());
        livre_e_folga.feitas.push(feita.into());
        assert_eq!(livres(&livre_e_folga), livres(&so_folga));
        Ok(())
    }

    #[test]
    fn livre_gasta_o_tempo_livre() -> R {
        let (sex, sab) = (d(2027, 1, 15), d(2027, 1, 16));
        let mut plano = com(vec![MudancaNaGrade::Celula {
            desde: sab,
            ate: Ate::Dia(sab),
            bloco: Linha(MANHA),
            conteudo: Conteudo::Livre,
        }])?;
        plano.tempo_livre_minutos_semana = 600;
        assert_eq!(livres(&plano), [(sex, MANHA), (sex, TARDE), (sab, TARDE)]);
        Ok(())
    }

    #[test]
    fn proximo_evento_reta_final_ou_limite() -> R {
        let mut plano = semana()?;
        assert_eq!(
            proximo_evento(&plano, HOJE),
            (EventoRelevante::RetaFinal, d(2027, 9, 1))
        );
        assert_eq!(
            proximo_evento(&plano, d(2027, 9, 15)),
            (EventoRelevante::DataLimite, d(2027, 11, 7))
        );
        plano.fases.pop();
        assert_eq!(
            proximo_evento(&plano, HOJE),
            (EventoRelevante::DataLimite, plano.limite)
        );
        Ok(())
    }
}

/// Matéria apagada (D1 do plano 6), na fixture `semana.json`.
mod apagada {
    use std::error::Error;

    use super::comum::{SEG, aplicar, materia_de, plano, sorteio};
    use bosco_nucleo::modelo::{
        AssuntoId, Ate, Conteudo, Linha, MateriaId, MudancaNaGrade, Plano, Tarefa, TipoFase,
    };
    use bosco_nucleo::motor::{self, Aviso, encaixar, livres_da_semana};
    use bosco_nucleo::ontem;
    use bosco_nucleo::operacoes::Operacao;
    use bosco_nucleo::semana::{CelulaDaSemana, semana};
    use jiff::ToSpan;
    use jiff::civil::{Date, date as d};
    use proptest::prelude::*;

    type R = Result<(), Box<dyn Error>>;

    const FIS: MateriaId = MateriaId(2);

    /// O lote mínimo: a matéria com a data e as presas abertas dela soltas.
    fn apagar(p: &Plano, m: MateriaId, dia: Date) -> Vec<Operacao> {
        let feita = |a: AssuntoId, parte| {
            p.feitas
                .iter()
                .any(|f| (f.tarefa.assunto, f.tarefa.parte) == (a, parte))
        };
        let presas = p
            .agendadas
            .iter()
            .filter(|a| materia_de(p, a.assunto) == Some(m) && !feita(a.assunto, a.parte));
        let mut materia = p.materias[&m].clone();
        materia.apagada = Some(dia);
        let mut ops = vec![Operacao::DefinirMateria(m, materia)];
        ops.extend(presas.map(|a| Operacao::Desagendar(*a)));
        ops
    }

    #[test]
    fn apagada_nao_gasta_tempo_livre() -> R {
        let mut p = plano(200, None)?;
        p.tempo_livre_minutos_semana = 240;
        let q = aplicar(&p, &apagar(&p, FIS, d(2027, 1, 13)))?;
        let minutos = |p: &Plano, segunda| -> u16 {
            livres_da_semana(p, segunda)
                .iter()
                .map(|(_, b)| p.blocos[usize::from(*b)].minutos())
                .sum()
        };
        // no sábado, a tarde é de Física e a manhã de Matemática
        let sabado = d(2027, 1, 23);
        assert_eq!(
            livres_da_semana(&p, d(2027, 1, 18)),
            [(sabado, 0), (sabado, 1)]
        );
        assert_eq!(livres_da_semana(&q, d(2027, 1, 18)), [(sabado, 0)]);
        assert!(minutos(&q, d(2027, 1, 18)) >= 240);
        // a semana que já tinha passado não muda
        assert_eq!(livres_da_semana(&q, SEG), livres_da_semana(&p, SEG));
        Ok(())
    }

    #[test]
    fn apagada_sai_da_previsao() -> R {
        let mut p = plano(200, None)?;
        let hoje = d(2027, 1, 13);
        p.filas.get_mut(&FIS).ok_or("sem Física")?[5].adiamentos = 3;
        p.feitas = vec![
            Tarefa {
                dia: d(2027, 1, 11),
                bloco: 1,
                assunto: AssuntoId(2001),
                parte: 1,
            }
            .into(),
        ];
        let da_fisica = |a: &Aviso| match a {
            Aviso::PassaDoLimite { materia, .. } => *materia == FIS,
            Aviso::AssuntoAdiado { assunto } => materia_de(&p, *assunto) == Some(FIS),
        };
        let antes = encaixar(&p, hoje);
        assert_eq!(antes.avisos.iter().filter(|a| da_fisica(a)).count(), 2);
        let q = aplicar(&p, &apagar(&p, FIS, hoje))?;
        let depois = encaixar(&q, hoje);
        assert!(!depois.avisos.iter().any(da_fisica));
        // sobra só o dia da última feita
        assert_eq!(depois.previsao.get(&FIS), Some(&d(2027, 1, 11)));
        let dela: Vec<_> = depois
            .tarefas
            .iter()
            .filter(|t| materia_de(&q, t.assunto) == Some(FIS))
            .collect();
        assert_eq!(dela, p.feitas.iter().map(|f| &f.tarefa).collect::<Vec<_>>());
        // as outras matérias não mudam
        for (m, dia) in antes.previsao.iter().filter(|(m, _)| **m != FIS) {
            assert_eq!(depois.previsao.get(m), Some(dia));
        }
        Ok(())
    }

    /// Apagada na quarta 20/01 e vista antes, ela ainda anda até a véspera.
    #[test]
    fn apagada_depois_de_hoje_ainda_anda() -> R {
        let p = plano(200, None)?;
        let (hoje, desde) = (d(2027, 1, 13), d(2027, 1, 20));
        let q = aplicar(&p, &apagar(&p, FIS, desde))?;
        let dela = |p: &Plano| -> Vec<Tarefa> {
            let mut tarefas = encaixar(p, hoje).tarefas;
            tarefas.retain(|t| materia_de(p, t.assunto) == Some(FIS));
            tarefas
        };
        let mut esperadas = dela(&p);
        esperadas.retain(|t| t.dia < desde);
        // quarta 13 à noite, sábado 16 e segunda 18 à tarde
        assert_eq!(esperadas.len(), 3);
        assert_eq!(dela(&q), esperadas);
        Ok(())
    }

    /// As células da semana de `segunda`, vistas na segunda: a grade inteira, sem o passado vazio.
    fn grade_da_semana(p: &Plano, segunda: Date) -> Vec<(Date, CelulaDaSemana)> {
        semana(p, segunda, segunda.at(0, 0, 0, 0))
            .dias
            .into_iter()
            .flat_map(|dia| dia.celulas.into_iter().map(move |c| (dia.dia, c)))
            .collect()
    }

    /// Mudanças com fim, por cima das do sorteio: (dias depois de hoje, bloco, conteúdo, até o
    /// fim da fase).
    fn com_fim(p: &mut Plano, hoje: Date, extra: &[(i8, u8, u8, bool)]) {
        for (dias, bloco, c, fase) in extra {
            let desde = hoje.saturating_add(dias.days());
            let f = &p.fases[0];
            assert_eq!(f.tipo, TipoFase::Conteudo);
            let ate = if *fase {
                Ate::FimDaFase {
                    inicio: f.inicio,
                    fim: f.fim,
                }
            } else {
                Ate::Dia(desde)
            };
            p.mudancas.push(MudancaNaGrade::Celula {
                desde,
                ate,
                bloco: Linha(*bloco),
                conteudo: match c {
                    0 => Conteudo::Livre,
                    4 => Conteudo::Revisao,
                    m => Conteudo::Materia(MateriaId(u32::from(*m))),
                },
            });
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(700))]

        #[test]
        fn sorteado_apagar(
            s in sorteio(),
            m in (1..4u32).prop_map(MateriaId),
            extra in prop::collection::vec((0..14i8, 0..3u8, 0..5u8, any::<bool>()), 0..4),
        ) {
            let (mut p, agora) = s.montar().map_err(|e| TestCaseError::fail(e.to_string()))?;
            let hoje = agora.date();
            com_fim(&mut p, hoje, &extra);
            let da_materia = |id| materia_de(&p, id) == Some(m);
            // com a pergunta de ontem sobre ela, apagar é recusado (D3): a tarefa 2 recusa
            let ficou = ontem::ficou_de_ontem(&p, agora);
            if ficou.is_some_and(|f| f.tarefas.iter().any(|t| da_materia(t.tarefa.assunto))) {
                return Ok(());
            }
            // `aplicar` confere que desfazer volta ao idêntico
            let q = aplicar(&p, &apagar(&p, m, hoje))
                .map_err(|e| TestCaseError::fail(format!("{e:?}")))?;
            prop_assert_eq!(&q.feitas, &p.feitas);

            let pergunta = ontem::ficou_de_ontem(&q, agora);
            prop_assert!(pergunta.is_none_or(|f| f.tarefas.iter().all(|t| !da_materia(t.tarefa.assunto))));

            // o planejado de antes da data fica igual, também na semana dela
            for segunda in SEG.series(1.week()).take_while(|d| *d < hoje) {
                let conteudos = |p: &Plano| -> Vec<(Date, u8, Conteudo)> {
                    grade_da_semana(p, segunda)
                        .into_iter()
                        .filter(|(dia, _)| *dia < hoje)
                        .map(|(dia, c)| (dia, c.bloco, c.conteudo))
                        .collect()
                };
                prop_assert_eq!(conteudos(&q), conteudos(&p));
                // só as acabadas: na semana da data, o tempo livre pode mudar de lugar até nos dias
                // que passaram (limite aceito na spec)
                if segunda.saturating_add(7.days()) <= hoje {
                    prop_assert_eq!(livres_da_semana(&q, segunda), livres_da_semana(&p, segunda));
                }
            }

            // da data em diante, nada dela além das feitas
            let e = encaixar(&q, hoje);
            prop_assert!(e.tarefas.iter().all(|t| q.esta_feita(t) || !da_materia(t.assunto)));
            prop_assert!(e.previsao.get(&m).is_none_or(|dia| *dia <= hoje));
            let avisa = |a: &Aviso| matches!(a, Aviso::PassaDoLimite { materia, .. } if *materia == m);
            prop_assert!(!e.avisos.iter().any(avisa));
            for dia in hoje.series(1.week()).take(8) {
                let s = semana(&q, dia, agora);
                prop_assert!(s.materias.iter().all(|x| x.id != m));
                let celulas = s.dias.iter().flat_map(|d| &d.celulas);
                prop_assert!(celulas.into_iter().all(|c| c.conteudo != Conteudo::Materia(m)));
            }
            // as feitas de hoje continuam no Hoje
            let no_hoje = motor::hoje(&q, agora);
            if !no_hoje.blocos.is_empty() {
                let feitas = no_hoje.blocos.iter().flat_map(|b| &b.tarefas).filter(|t| t.feita);
                prop_assert_eq!(feitas.count(), p.feitas.iter().filter(|f| f.tarefa.dia == hoje).count());
            }
        }
    }
}
