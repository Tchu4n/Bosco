//! O dia de hoje com blocos e estados (`motor::hoje`): a situação do dia e, em cada bloco,
//! as tarefas e a que está em curso.

use std::collections::BTreeMap;
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::exemplo;
use bosco_nucleo::modelo::{
    Agendada, Assunto, AssuntoId, Ate, Celula, Conteudo, Estado, Fase, Linha, Materia, MateriaId,
    MudancaNaGrade, Plano, Tarefa, TipoAssunto, TipoDia, TipoFase,
};
use bosco_nucleo::modelos::{self, Modelo, UsoDoPeriodo, blocos_padrao, dias_padrao};
use bosco_nucleo::motor::{self, Arrasto, AtividadeDeHoje, BlocoDoDia, EstadoTarefa, Situacao};
use bosco_nucleo::ontem;
use bosco_nucleo::operacoes::{self, Operacao};
use jiff::civil::{Date, DateTime, Weekday, date, datetime, time};

fn exemplo_pronto() -> Result<Estado, Box<dyn Error>> {
    let mut estado = Plano::default();
    for op in exemplo::operacoes() {
        op.aplicar(&mut estado)?;
    }
    Ok(estado)
}

type R = Result<(), Box<dyn Error>>;

/// Um plano do zero: duas matérias na grade de segunda (Manhã e Tarde), sem assunto nenhum.
fn plano_sem_assuntos() -> Plano {
    let grade = [(MateriaId(1), 0), (MateriaId(2), 1)]
        .into_iter()
        .map(|(m, bloco)| Celula {
            dia_semana: Weekday::Monday,
            bloco,
            conteudo: Conteudo::Materia(m),
        })
        .collect();
    Plano {
        nome: "Do zero".into(),
        blocos: blocos_padrao(),
        dias_ativos: dias_padrao(),
        inicio: date(2026, 12, 14),
        limite: date(2027, 8, 8),
        fases: vec![Fase {
            nome: String::new(),
            inicio: date(2026, 12, 14),
            fim: date(2027, 8, 8),
            tipo: TipoFase::Conteudo,
            grade: Some(grade),
        }],
        materias: BTreeMap::from([
            (
                MateriaId(1),
                Materia {
                    nome: "Cálculo".into(),
                    icone: "sigma".into(),
                    cor: "materia/mat".into(),
                    apagada: None,
                },
            ),
            (
                MateriaId(2),
                Materia {
                    nome: "Redação".into(),
                    icone: "pen".into(),
                    cor: "materia/lin".into(),
                    apagada: None,
                },
            ),
        ]),
        ..Plano::default()
    }
}

#[test]
fn sem_plano() {
    let h = motor::hoje(&Plano::default(), datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::SemPlano);
    assert_eq!(h.blocos.len(), 0);
    assert_eq!(h.inicio_do_plano, None);
    assert_eq!(h.nome, "");
}

#[test]
fn dia_de_estudo_com_atual() -> R {
    let plano = exemplo_pronto()?;
    // segunda-feira às 07:00: dentro da Manhã
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaDeEstudo);
    assert_eq!(h.nome, plano.perfil.nome);
    let nomes: Vec<_> = h.blocos.iter().map(|b| b.nome.as_str()).collect();
    assert_eq!(nomes, ["Manhã", "Tarde", "Noite"]);
    let manha = &h.blocos[0];
    assert!(manha.agora);
    assert!(!h.blocos[1].agora && !h.blocos[2].agora);
    assert_eq!(manha.tarefas.len(), 1);
    let t = &manha.tarefas[0];
    assert_eq!(t.estado, EstadoTarefa::Atual);
    assert_eq!(t.materia, "Matemática");
    assert_eq!(t.materia_cor, "materia/mat");
    assert_eq!(t.materia_icone, "sigma");
    assert_eq!(t.tipo, TipoAssunto::Aula);
    // as outras tarefas do dia ficam pendentes
    assert!(
        h.blocos[1..]
            .iter()
            .flat_map(|b| &b.tarefas)
            .all(|t| t.estado == EstadoTarefa::Pendente)
    );
    // Física não tem assunto: o bloco da Tarde diz isso
    assert_eq!(h.blocos[1].sem_assuntos.len(), 1);
    assert_eq!(h.blocos[1].sem_assuntos[0].nome, "Física");
    assert_eq!(manha.sem_assuntos.len(), 0);

    // 12:00, entre a Manhã e a Tarde: ninguém é Atual
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 12, 0, 0, 0));
    assert!(h.blocos.iter().all(|b| !b.agora));
    assert!(
        h.blocos
            .iter()
            .flat_map(|b| &b.tarefas)
            .all(|t| t.estado != EstadoTarefa::Atual)
    );
    Ok(())
}

#[test]
fn fim_do_bloco_nao_conta() -> R {
    // [início, fim): às 10:50 a Manhã já acabou
    let h = motor::hoje(&exemplo_pronto()?, datetime(2026, 12, 14, 10, 50, 0, 0));
    assert!(h.blocos.iter().all(|b| !b.agora));
    Ok(())
}

#[test]
fn feita_fica_feita() -> R {
    let mut plano = exemplo_pronto()?;
    let antes = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    let t = &antes.blocos[0].tarefas[0];
    Operacao::MarcarFeita(
        Tarefa {
            dia: date(2026, 12, 14),
            bloco: t.bloco,
            assunto: t.assunto,
            parte: t.parte,
        }
        .into(),
    )
    .aplicar(&mut plano)?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    let manha = &h.blocos[0];
    assert!(manha.agora);
    assert_eq!(manha.tarefas.len(), 1);
    assert_eq!(manha.tarefas[0].estado, EstadoTarefa::Feita);
    assert!(manha.tarefas[0].feita);
    Ok(())
}

#[test]
fn domingo_livre() -> R {
    // 2026-12-20 é domingo; os dias padrão são segunda a sábado
    let h = motor::hoje(&exemplo_pronto()?, datetime(2026, 12, 20, 9, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaLivre);
    assert!(h.blocos.iter().all(|b| b.tarefas.is_empty() && !b.agora));
    Ok(())
}

#[test]
fn folga_e_dia_livre() -> R {
    let mut plano = exemplo_pronto()?;
    plano.fases[0].tipo = TipoFase::Folga;
    let h = motor::hoje(&plano, datetime(2026, 12, 15, 9, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaLivre);
    assert!(h.blocos.iter().all(|b| b.tarefas.is_empty()));
    Ok(())
}

#[test]
fn so_simulados_tem_situacao_propria_sem_tarefas() -> R {
    let mut plano = exemplo_pronto()?;
    plano.fases[0].tipo = TipoFase::SoSimulados;
    let h = motor::hoje(&plano, datetime(2026, 12, 15, 9, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::SoSimulados);
    assert_eq!(h.blocos.len(), 0);
    Ok(())
}

#[test]
fn plano_sem_blocos_gravados_usa_os_padrao() -> R {
    // banco migrado do Plano 1: o JSON antigo não tinha `blocos`
    let mut plano = exemplo_pronto()?;
    plano.blocos.clear();
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaDeEstudo);
    let nomes: Vec<_> = h.blocos.iter().map(|b| b.nome.as_str()).collect();
    assert_eq!(nomes, ["Manhã", "Tarde", "Noite"]);
    assert_eq!(h.blocos[0].tarefas.len(), 1);
    Ok(())
}

#[test]
fn antes_do_inicio() -> R {
    let h = motor::hoje(&exemplo_pronto()?, datetime(2026, 12, 10, 9, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::AntesDoInicio);
    assert!(h.blocos.iter().all(|b| b.tarefas.is_empty()));
    Ok(())
}

#[test]
fn antes_do_inicio_informa_quando_o_plano_comeca() {
    let plano = Plano {
        inicio: date(2027, 1, 4),
        ..plano_sem_assuntos()
    };
    let h = motor::hoje(&plano, datetime(2027, 1, 3, 9, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::AntesDoInicio);
    assert_eq!(h.inicio_do_plano, Some(date(2027, 1, 4)));
}

#[test]
fn depois_do_limite() -> R {
    let h = motor::hoje(&exemplo_pronto()?, datetime(2027, 8, 10, 9, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DepoisDoLimite);
    assert!(h.blocos.iter().all(|b| b.tarefas.is_empty()));
    Ok(())
}

/// O exemplo com um assunto de Física, para a Tarde de segunda (2026-12-14) ter tarefa:
/// Manhã = assunto 1 (Matemática), Tarde = assunto 6 (Física), Noite = assunto 5 (Biologia).
fn exemplo_com_tarde() -> Result<Estado, Box<dyn Error>> {
    let mut plano = exemplo_pronto()?;
    Operacao::CriarAssunto(Assunto {
        id: AssuntoId(6),
        materia: MateriaId(2),
        nome: "Fundamentos da termologia".into(),
        blocos: 1,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    })
    .aplicar(&mut plano)?;
    Ok(plano)
}

const MANHA: u8 = 0;
const TARDE: u8 = 1;

fn marcar(plano: &mut Plano, bloco: u8, assunto: u32) -> R {
    Operacao::MarcarFeita(
        Tarefa {
            dia: date(2026, 12, 14),
            bloco,
            assunto: AssuntoId(assunto),
            parte: 1,
        }
        .into(),
    )
    .aplicar(plano)?;
    Ok(())
}

fn assuntos(b: &BlocoDoDia) -> Vec<u32> {
    b.tarefas.iter().map(|t| t.assunto.0).collect()
}

#[test]
fn agendada_sai_da_fila() -> R {
    let mut plano = exemplo_pronto()?;
    // Matemática na Manhã: 1 na seg 14, 2 na ter 15, 3 na qua 16, 4 na qui 17
    Operacao::Agendar(Agendada {
        assunto: AssuntoId(3),
        parte: 1,
        dia: date(2026, 12, 19),
        bloco: TARDE,
        minutos: 0,
    })
    .aplicar(&mut plano)?;
    let enc = motor::encaixar(&plano, date(2026, 12, 14));
    let onde = |id: u32| {
        enc.tarefas
            .iter()
            .filter(|t| t.assunto == AssuntoId(id))
            .map(|t| (t.dia, t.bloco))
            .collect::<Vec<_>>()
    };
    assert_eq!(onde(3), [(date(2026, 12, 19), TARDE)]);
    assert_eq!(onde(4), [(date(2026, 12, 16), MANHA)]);
    // sábado à tarde ela aparece lá (depois da Atrasada da manhã), e a Física sem assunto
    // continua avisada
    let h = motor::hoje(&plano, datetime(2026, 12, 19, 14, 30, 0, 0));
    assert_eq!(assuntos(&h.blocos[1]), [1, 3]);
    assert_eq!(h.blocos[1].tarefas[1].estado, EstadoTarefa::Atual);
    assert_eq!(h.blocos[1].sem_assuntos.len(), 1);
    Ok(())
}

#[test]
fn agendada_de_assunto_removido_e_ignorada() -> R {
    let mut plano = exemplo_pronto()?;
    plano.agendadas.push(Agendada {
        assunto: AssuntoId(99),
        parte: 1,
        dia: date(2026, 12, 14),
        bloco: TARDE,
        minutos: 0,
    });
    let enc = motor::encaixar(&plano, date(2026, 12, 14));
    assert!(enc.tarefas.iter().all(|t| t.assunto != AssuntoId(99)));
    Ok(())
}

#[test]
fn atrasada_vai_para_o_proximo_bloco() -> R {
    let plano = exemplo_com_tarde()?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 14, 5, 0, 0));
    let (manha, tarde) = (&h.blocos[0], &h.blocos[1]);
    assert_eq!(manha.tarefas, []);
    assert_eq!(assuntos(tarde), [1, 6]);
    let atrasada = &tarde.tarefas[0];
    assert_eq!(atrasada.estado, EstadoTarefa::Atrasada);
    assert_eq!(atrasada.origem.as_deref(), Some("Manhã"));
    assert_eq!(atrasada.bloco, TARDE);
    assert_eq!(tarde.tarefas[1].estado, EstadoTarefa::Atual);
    assert_eq!(tarde.tarefas[1].origem, None);
    assert_eq!(tarde.cronometro_desde, Some(time(14, 0, 0, 0)));
    assert_eq!(
        h.arrastadas,
        [Arrasto {
            tarefa: Tarefa {
                dia: date(2026, 12, 14),
                bloco: MANHA,
                assunto: AssuntoId(1),
                parte: 1,
            },
            nome: "Razão e proporção — aulas 1 a 4".into(),
            de: "Manhã".into(),
            para: "Tarde".into(),
        }]
    );
    Ok(())
}

#[test]
fn ultimo_bloco_nao_arrasta() -> R {
    let plano = exemplo_com_tarde()?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 22, 0, 0, 0));
    let noite = &h.blocos[2];
    let bio = noite.tarefas.iter().find(|t| t.assunto == AssuntoId(5));
    assert_eq!(bio.map(|t| t.estado), Some(EstadoTarefa::Pendente));
    assert_eq!(bio.and_then(|t| t.origem.clone()), None);
    assert!(
        h.arrastadas
            .iter()
            .all(|a| a.tarefa.assunto != AssuntoId(5))
    );
    // as abertas da Manhã e da Tarde também terminam na Noite
    assert_eq!(assuntos(noite), [1, 6, 5]);
    Ok(())
}

#[test]
fn presa_nao_arrasta() -> R {
    let mut plano = exemplo_com_tarde()?;
    Operacao::Agendar(Agendada {
        assunto: AssuntoId(1),
        parte: 1,
        dia: date(2026, 12, 14),
        bloco: MANHA,
        minutos: 0,
    })
    .aplicar(&mut plano)?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 11, 0, 0, 0));
    assert_eq!(assuntos(&h.blocos[0]), [1]);
    assert_eq!(h.blocos[0].tarefas[0].estado, EstadoTarefa::Pendente);
    assert_eq!(assuntos(&h.blocos[1]), [6]);
    assert_eq!(h.arrastadas, []);
    Ok(())
}

#[test]
fn atrasada_feita_fica_na_tarde() -> R {
    let mut plano = exemplo_com_tarde()?;
    marcar(&mut plano, TARDE, 1)?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 14, 5, 0, 0));
    let (manha, tarde) = (&h.blocos[0], &h.blocos[1]);
    assert_eq!(manha.tarefas, []);
    assert_eq!(manha.minutos_planejados, 0);
    assert_eq!(assuntos(tarde), [1, 6]);
    assert_eq!(tarde.tarefas[0].estado, EstadoTarefa::Feita);
    assert_eq!(tarde.tarefas[1].estado, EstadoTarefa::Atual);
    assert_eq!(h.arrastadas, []);
    // marcar não muda a conta: ela segue com a duração da Manhã, para a qual foi planejada
    assert_eq!(tarde.tarefas[0].minutos, 290);
    assert_eq!(tarde.minutos_planejados, 290 + 240);
    assert_eq!(tarde.minutos_feitos, 290);
    // e não é posta de novo em lugar nenhum: o 2 de Matemática fica na terça
    let enc = motor::encaixar(&plano, date(2026, 12, 14));
    assert_eq!(
        enc.tarefas
            .iter()
            .filter(|t| t.assunto == AssuntoId(1))
            .count(),
        1
    );
    assert!(
        enc.tarefas
            .iter()
            .any(|t| t.assunto == AssuntoId(2) && t.dia == date(2026, 12, 15))
    );
    Ok(())
}

#[test]
fn rodape_estoura() -> R {
    let plano = exemplo_com_tarde()?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 14, 5, 0, 0));
    let tarde = &h.blocos[1];
    assert_eq!(tarde.minutos_planejados, 290 + 240);
    assert_eq!(tarde.minutos_feitos, 0);
    assert_eq!(tarde.tarefas[0].minutos, 290);
    assert_eq!(tarde.tarefas[1].minutos, 240);
    Ok(())
}

#[test]
fn cronometro_so_com_atual() -> R {
    let mut plano = exemplo_com_tarde()?;
    // entre blocos
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 12, 0, 0, 0));
    assert!(h.blocos.iter().all(|b| b.cronometro_desde.is_none()));
    // bloco todo feito
    marcar(&mut plano, TARDE, 1)?;
    marcar(&mut plano, TARDE, 6)?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 15, 0, 0, 0));
    let tarde = &h.blocos[1];
    assert!(tarde.agora);
    assert_eq!(tarde.cronometro_desde, None);
    assert_eq!(tarde.minutos_feitos, tarde.minutos_planejados);
    Ok(())
}

#[test]
fn materia_sem_assuntos() {
    // segunda às 07:00, plano do zero: nada a encaixar, e a tela diz de quem
    let h = motor::hoje(&plano_sem_assuntos(), datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaDeEstudo);
    assert!(h.blocos.iter().all(|b| b.tarefas.is_empty()));
    let quem = |i: usize| {
        h.blocos[i]
            .sem_assuntos
            .iter()
            .map(|m| (m.id, m.nome.as_str()))
            .collect::<Vec<_>>()
    };
    assert_eq!(quem(0), [(MateriaId(1), "Cálculo")]);
    assert_eq!(quem(1), [(MateriaId(2), "Redação")]);
    assert_eq!(h.blocos[2].sem_assuntos.len(), 0);
    assert!(h.blocos[0].agora);
}

#[test]
fn agendada_em_dia_livre_aparece() -> R {
    let mut plano = exemplo_pronto()?;
    // domingo não é dia de estudo; o "Ficou de ontem" pôs o assunto 3 na tarde dele
    Operacao::Agendar(Agendada {
        assunto: AssuntoId(3),
        parte: 1,
        dia: date(2026, 12, 20),
        bloco: TARDE,
        minutos: 0,
    })
    .aplicar(&mut plano)?;
    let h = motor::hoje(&plano, datetime(2026, 12, 20, 15, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaDeEstudo);
    assert_eq!(h.blocos.len(), 1);
    let tarde = &h.blocos[0];
    assert_eq!(tarde.nome, "Tarde");
    assert_eq!(assuntos(tarde), [3]);
    assert_eq!(tarde.tarefas[0].bloco, TARDE);
    assert_eq!(tarde.tarefas[0].estado, EstadoTarefa::Atual);
    assert_eq!(tarde.sem_assuntos.len(), 0);
    // o domingo seguinte, sem agendada, continua livre e vazio
    let h = motor::hoje(&plano, datetime(2026, 12, 27, 15, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaLivre);
    assert_eq!(h.blocos.len(), 0);
    Ok(())
}

/// Matemática na Manhã e na Tarde de segunda: assunto 1 na Manhã, 2 na Tarde. Às 14:05 o 1 é
/// Atrasada na Tarde; marcado ali (grava com a Tarde, R3), ele devolve a Manhã para a qual foi
/// planejado, e o 2 segue Atual da Tarde: nada é arrastado de novo.
#[test]
fn atrasada_feita_com_dois_blocos_da_materia_nao_arrasta_a_seguinte() -> R {
    let mut plano = exemplo_pronto()?;
    if let Some(grade) = plano.fases[0].grade.as_mut() {
        for c in grade
            .iter_mut()
            .filter(|c| c.dia_semana == Weekday::Monday && c.bloco == TARDE)
        {
            c.conteudo = Conteudo::Materia(MateriaId(1));
        }
    }
    let agora = datetime(2026, 12, 14, 14, 5, 0, 0);
    let h = motor::hoje(&plano, agora);
    assert_eq!(assuntos(&h.blocos[1]), [1, 2]);
    assert_eq!(h.blocos[1].tarefas[0].estado, EstadoTarefa::Atrasada);

    marcar(&mut plano, TARDE, 1)?;
    let h = motor::hoje(&plano, agora);
    let (manha, tarde) = (&h.blocos[0], &h.blocos[1]);
    assert_eq!(manha.tarefas, []);
    assert_eq!(assuntos(tarde), [1, 2]);
    assert_eq!(tarde.tarefas[0].estado, EstadoTarefa::Feita);
    assert_eq!(tarde.tarefas[1].estado, EstadoTarefa::Atual);
    assert_eq!(tarde.tarefas[1].origem, None);
    assert_eq!(tarde.cronometro_desde, Some(time(14, 0, 0, 0)));
    assert_eq!(h.arrastadas, []);
    // a feita conta a Manhã, para a qual foi planejada
    assert_eq!(tarde.tarefas[0].minutos, 290);
    Ok(())
}

/// Matemática na Manhã (1) e na Tarde (2). Às 10:00 ela marca o 2 adiantado, na Tarde: ele fica
/// com a Tarde e o 1 continua o Atual da Manhã, com o cronômetro.
#[test]
fn marcar_adiantada_nao_tira_a_atual_do_bloco() -> R {
    let mut plano = exemplo_pronto()?;
    if let Some(grade) = plano.fases[0].grade.as_mut() {
        for c in grade
            .iter_mut()
            .filter(|c| c.dia_semana == Weekday::Monday && c.bloco == TARDE)
        {
            c.conteudo = Conteudo::Materia(MateriaId(1));
        }
    }
    marcar(&mut plano, TARDE, 2)?;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 10, 0, 0, 0));
    let (manha, tarde) = (&h.blocos[0], &h.blocos[1]);
    assert_eq!(assuntos(manha), [1]);
    assert_eq!(manha.tarefas[0].estado, EstadoTarefa::Atual);
    assert_eq!(manha.cronometro_desde, Some(time(6, 0, 0, 0)));
    assert_eq!(assuntos(tarde), [2]);
    assert_eq!(tarde.tarefas[0].estado, EstadoTarefa::Feita);
    assert_eq!(tarde.tarefas[0].minutos, 240);
    assert_eq!(h.arrastadas, []);
    Ok(())
}

/// Duas tarefas de 70 min presas na Tarde de 4 h: o rodapé soma 2h20, não 8h. A agendada antiga
/// (minutos 0) vale a duração do bloco.
#[test]
fn presas_contam_os_minutos_planejados() -> R {
    let mut plano = exemplo_pronto()?;
    for (assunto, minutos) in [(3, 70), (4, 70)] {
        Operacao::Agendar(Agendada {
            assunto: AssuntoId(assunto),
            parte: 1,
            dia: date(2026, 12, 14),
            bloco: TARDE,
            minutos,
        })
        .aplicar(&mut plano)?;
    }
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    let tarde = &h.blocos[1];
    assert_eq!(assuntos(tarde), [3, 4]);
    assert!(tarde.tarefas.iter().all(|t| t.minutos == 70));
    assert_eq!(tarde.minutos_planejados, 140);

    plano.agendadas[1].minutos = 0;
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.blocos[1].minutos_planejados, 70 + 240);
    Ok(())
}

fn com_nome(mut plano: Plano, nome: &str) -> Plano {
    plano.perfil.nome = nome.into();
    plano
}

#[test]
fn saudacao_muda_com_a_hora_e_leva_o_nome() {
    let plano = com_nome(plano_sem_assuntos(), "Fulana");
    let saudacao = |h, m| motor::hoje(&plano, datetime(2026, 12, 14, h, m, 0, 0)).saudacao;
    assert_eq!(saudacao(0, 0), "Bom dia, Fulana");
    assert_eq!(saudacao(11, 59), "Bom dia, Fulana");
    assert_eq!(saudacao(12, 0), "Boa tarde, Fulana");
    assert_eq!(saudacao(17, 59), "Boa tarde, Fulana");
    assert_eq!(saudacao(18, 0), "Boa noite, Fulana");
    assert_eq!(saudacao(23, 59), "Boa noite, Fulana");
}

#[test]
fn saudacao_sem_nome_nao_tem_virgula() {
    let h = motor::hoje(&Plano::default(), datetime(2026, 12, 14, 19, 0, 0, 0));
    assert_eq!(h.saudacao, "Boa noite");
    let plano = com_nome(plano_sem_assuntos(), "");
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.saudacao, "Bom dia");
}

#[test]
fn mensagem_com_bloco_em_andamento() -> R {
    let h = motor::hoje(&exemplo_pronto()?, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.mensagem, "— Manhã já começou.");
    Ok(())
}

#[test]
fn mensagem_com_arrasto() -> R {
    let h = motor::hoje(&exemplo_com_tarde()?, datetime(2026, 12, 14, 14, 5, 0, 0));
    assert_eq!(
        h.mensagem,
        "— Manhã não fechou: Razão e proporção — aulas 1 a 4 foi para Tarde."
    );
    Ok(())
}

#[test]
fn mensagem_depois_do_ultimo_bloco() {
    let h = motor::hoje(&plano_sem_assuntos(), datetime(2026, 12, 14, 22, 0, 0, 0));
    assert_eq!(h.mensagem, "— os blocos de hoje já fecharam.");
}

#[test]
fn mensagem_vazia_entre_blocos_e_fora_de_dia_de_estudo() -> R {
    // 12:00, entre a Manhã e a Tarde, sem nada aberto
    let h = motor::hoje(&plano_sem_assuntos(), datetime(2026, 12, 14, 12, 0, 0, 0));
    assert_eq!(h.mensagem, "");
    // dia livre, antes do início e sem plano: a tela usa as frases próprias
    let plano = com_nome(exemplo_pronto()?, "Fulana");
    for dia in [date(2026, 12, 13), date(2026, 12, 1), date(2028, 1, 1)] {
        let h = motor::hoje(&plano, dia.at(7, 0, 0, 0));
        assert_eq!(h.mensagem, "");
        assert_eq!(h.saudacao, "Bom dia, Fulana");
    }
    assert_eq!(
        motor::hoje(&Plano::default(), datetime(2026, 12, 14, 7, 0, 0, 0)).mensagem,
        ""
    );
    Ok(())
}

#[test]
fn mensagem_usa_os_nomes_como_escritos() -> R {
    let mut plano = exemplo_com_tarde()?;
    plano.blocos[0].nome = "Bloco 1".into();
    plano.blocos[1].nome = "CS50".into();
    for fila in plano.filas.values_mut() {
        for a in fila.iter_mut().filter(|a| a.id == AssuntoId(1)) {
            a.nome = "Álgebra linear".into();
        }
    }
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 14, 5, 0, 0));
    assert_eq!(
        h.mensagem,
        "— Bloco 1 não fechou: Álgebra linear foi para CS50."
    );
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.mensagem, "— Bloco 1 já começou.");
    Ok(())
}

/// Plano 4, tarefa 2: o Hoje com dias trocados e dias especiais, na fixture `semana.json`.
mod semana {
    use std::error::Error;

    use bosco_nucleo::modelo::{
        Agendada, AssuntoId, Ate, DiaEspecial, MateriaId, MudancaNaGrade, Plano, Tarefa, TipoDia,
    };
    use bosco_nucleo::motor::{self, Situacao};
    use bosco_nucleo::ontem;
    use bosco_nucleo::operacoes::Operacao;
    use jiff::civil::{Date, Weekday, date, time};

    type R = Result<(), Box<dyn Error>>;

    const SABADO: Date = date(2027, 1, 16);

    fn semana() -> Result<Plano, Box<dyn Error>> {
        Ok(serde_json::from_str(include_str!("fixtures/semana.json"))?)
    }

    fn especial(plano: &mut Plano, dia: Date, tipo: TipoDia) -> R {
        Operacao::DefinirTipoDia { dia, tipo }.aplicar(plano)?;
        Ok(())
    }

    /// As matérias das tarefas de cada bloco do dia, pelo nome do bloco.
    fn materias(hoje: &motor::Hoje) -> Vec<(String, Vec<String>)> {
        hoje.blocos
            .iter()
            .map(|b| {
                (
                    b.nome.clone(),
                    b.tarefas.iter().map(|t| t.materia.clone()).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn troca_com_dia_livre() -> R {
        let mut plano = semana()?;
        plano.mudancas = vec![MudancaNaGrade::Troca {
            desde: date(2027, 1, 13),
            ate: Ate::Dia(date(2027, 1, 17)),
            a: Weekday::Wednesday,
            b: Weekday::Sunday,
        }];
        let quarta = motor::hoje(&plano, date(2027, 1, 13).at(8, 0, 0, 0));
        assert_eq!(quarta.situacao, Situacao::DiaLivre);
        assert_eq!(quarta.blocos.len(), 0);
        let domingo = motor::hoje(&plano, date(2027, 1, 17).at(8, 0, 0, 0));
        assert_eq!(domingo.situacao, Situacao::DiaDeEstudo);
        assert_eq!(
            materias(&domingo),
            [
                ("Manhã".to_string(), vec!["Matemática".to_string()]),
                ("Tarde".to_string(), vec![]),
                ("Noite".to_string(), vec!["Física".to_string()]),
            ]
        );
        // com as tarefas de 12/01 abertas, o próximo tempo livre é a quarta, que virou dia livre
        let janela = ontem::ficou_de_ontem(&plano, date(2027, 1, 13).at(8, 0, 0, 0));
        assert_eq!(
            janela.and_then(|j| j.tempo_livre),
            Some((date(2027, 1, 13), 0))
        );
        Ok(())
    }

    #[test]
    fn feita_no_dia_trocado() -> R {
        let terca = date(2027, 1, 12);
        let mut plano = semana()?;
        // gravada em 11/01
        Operacao::MudarGrade(MudancaNaGrade::Troca {
            desde: terca,
            ate: Ate::Dia(date(2027, 1, 14)),
            a: Weekday::Tuesday,
            b: Weekday::Thursday,
        })
        .aplicar(&mut plano)?;
        let agora = terca.at(7, 0, 0, 0);
        let manha = motor::hoje(&plano, agora)
            .blocos
            .first()
            .and_then(|b| b.tarefas.first())
            .map(|t| (t.assunto, t.parte))
            .ok_or("sem tarefa na manhã")?;
        let marcar = |plano: &mut Plano, bloco: u8, (assunto, parte): (AssuntoId, u8)| {
            Operacao::MarcarFeita(
                Tarefa {
                    dia: terca,
                    bloco,
                    assunto,
                    parte,
                }
                .into(),
            )
            .aplicar(plano)
        };
        marcar(&mut plano, 0, manha)?;
        let hoje = motor::hoje(&plano, agora);
        let tarefas = &hoje.blocos.first().ok_or("sem manhã")?.tarefas;
        assert_eq!(tarefas.len(), 1, "{tarefas:?}");
        assert!(tarefas.iter().all(|t| t.feita));
        for bloco in [1, 2] {
            let t = motor::hoje(&plano, agora)
                .blocos
                .get(usize::from(bloco))
                .and_then(|b| b.tarefas.first())
                .map(|t| (t.assunto, t.parte))
                .ok_or("bloco sem tarefa")?;
            marcar(&mut plano, bloco, t)?;
        }
        let hoje = motor::hoje(&plano, agora);
        assert!(hoje.blocos.iter().all(|b| b.tarefas.len() == 1), "{hoje:?}");
        assert!(hoje.tudo_feito());
        assert_eq!(
            ontem::ficou_de_ontem(&plano, date(2027, 1, 13).at(8, 0, 0, 0)),
            None
        );
        Ok(())
    }

    /// Física da Tarde (150 min) feita na Noite (120 min): apagar a matéria no mesmo dia não muda
    /// a duração dela no Hoje.
    #[test]
    fn feita_de_materia_apagada_hoje_guarda_os_minutos() -> R {
        let segunda = date(2027, 1, 11);
        let mut plano = semana()?;
        let agora = segunda.at(20, 0, 0, 0);
        let fisica = plano.filas[&MateriaId(2)][0].id;
        plano.feitas = vec![
            Tarefa {
                dia: segunda,
                bloco: 2,
                assunto: fisica,
                parte: 1,
            }
            .into(),
        ];
        let minutos = |p: &Plano| -> Vec<u16> {
            let hoje = motor::hoje(p, agora);
            let tarefas = hoje.blocos.iter().flat_map(|b| &b.tarefas);
            let dela = tarefas.filter(|t| t.assunto == fisica);
            dela.map(|t| t.minutos).collect()
        };
        assert_eq!(minutos(&plano), [150]);
        let materia = plano.materias.get_mut(&MateriaId(2));
        materia.ok_or("sem Física")?.apagada = Some(segunda);
        assert_eq!(minutos(&plano), [150]);
        Ok(())
    }

    #[test]
    fn folga_sem_assunto() -> R {
        let segunda = date(2027, 1, 18);
        let hoje = date(2027, 1, 11);
        let sem = motor::encaixar(&semana()?, hoje);
        let mut plano = semana()?;
        especial(&mut plano, SABADO, TipoDia::Folga)?;
        let presa = Agendada {
            assunto: AssuntoId(2100),
            parte: 1,
            dia: SABADO,
            bloco: 1,
            minutos: 150,
        };
        plano.agendadas.push(presa);
        let enc = motor::encaixar(&plano, hoje);
        let no_sabado: Vec<&Tarefa> = enc.tarefas.iter().filter(|t| t.dia == SABADO).collect();
        assert_eq!(
            no_sabado,
            [&Tarefa {
                dia: SABADO,
                bloco: 1,
                assunto: AssuntoId(2100),
                parte: 1
            }]
        );
        // a Matemática do sábado vai para a manhã de segunda
        let manha = |e: &motor::Encaixe, dia: Date| {
            e.tarefas
                .iter()
                .find(|t| t.dia == dia && t.bloco == 0)
                .map(|t| t.assunto)
        };
        assert_eq!(manha(&enc, segunda), manha(&sem, SABADO));

        let dia = motor::hoje(&plano, SABADO.at(8, 0, 0, 0));
        assert_eq!(dia.situacao, Situacao::Folga);
        assert_eq!(
            dia.blocos
                .iter()
                .map(|b| (
                    b.nome.as_str(),
                    b.tarefas.iter().map(|t| t.assunto).collect()
                ))
                .collect::<Vec<(&str, Vec<AssuntoId>)>>(),
            [("Tarde", vec![AssuntoId(2100)])]
        );
        Ok(())
    }

    #[test]
    fn presa_em_dia_especial_aparece() -> R {
        let mut plano = semana()?;
        plano.dias_especiais = vec![DiaEspecial {
            dia: SABADO,
            tipo: TipoDia::Simulado,
        }];
        plano.agendadas.push(Agendada {
            assunto: AssuntoId(1050),
            parte: 1,
            dia: SABADO,
            bloco: 0,
            minutos: 290,
        });
        let dia = motor::hoje(&plano, SABADO.at(8, 0, 0, 0));
        assert_eq!(dia.situacao, Situacao::Simulado);
        assert_eq!(dia.blocos.len(), 1);
        assert_eq!(
            dia.blocos
                .first()
                .map(|b| b.tarefas.iter().map(|t| t.assunto).collect::<Vec<_>>()),
            Some(vec![AssuntoId(1050)])
        );
        Ok(())
    }

    #[test]
    fn folga_hoje_com_feitas() -> R {
        let mut plano = semana()?;
        let manha = motor::hoje(&plano, SABADO.at(7, 0, 0, 0))
            .blocos
            .first()
            .and_then(|b| b.tarefas.first())
            .map(|t| (t.assunto, t.parte))
            .ok_or("sem tarefa na manhã")?;
        Operacao::MarcarFeita(
            Tarefa {
                dia: SABADO,
                bloco: 0,
                assunto: manha.0,
                parte: manha.1,
            }
            .into(),
        )
        .aplicar(&mut plano)?;
        especial(&mut plano, SABADO, TipoDia::Folga)?;
        let dia = motor::hoje(&plano, SABADO.to_datetime(time(14, 5, 0, 0)));
        assert_eq!(dia.situacao, Situacao::Folga);
        assert_eq!(dia.blocos.len(), 1);
        let bloco = dia.blocos.first().ok_or("sem bloco")?;
        assert_eq!(bloco.nome, "Manhã");
        assert_eq!(bloco.tarefas.len(), 1);
        assert!(
            bloco
                .tarefas
                .iter()
                .all(|t| t.feita && t.assunto == manha.0)
        );
        Ok(())
    }
}

// A atividade fixa no Hoje (plano 6, D11).

const NOITE: u8 = 2;

/// `plano_sem_assuntos` com "Treino" no `bloco` de segunda e um assunto em cada matéria.
fn com_treino(bloco: u8) -> Plano {
    let mut p = plano_sem_assuntos();
    let grade = p.fases[0].grade.get_or_insert_default();
    grade.retain(|c| c.bloco != bloco);
    grade.push(Celula {
        dia_semana: Weekday::Monday,
        bloco,
        conteudo: Conteudo::AtividadeFixa("Treino".into()),
    });
    for n in [1u8, 2] {
        let materia = MateriaId(n.into());
        p.filas.insert(
            materia,
            vec![Assunto {
                id: AssuntoId(n.into()),
                materia,
                nome: format!("Assunto {n}"),
                blocos: 1,
                adiamentos: 0,
                tipo: TipoAssunto::Aula,
            }],
        );
    }
    p
}

const SEG: Date = date(2026, 12, 14);

fn as_9h() -> DateTime {
    SEG.at(9, 0, 0, 0)
}

fn treino(feita: bool, minutos: u16) -> AtividadeDeHoje {
    AtividadeDeHoje {
        bloco: NOITE,
        nome: "Treino".into(),
        minutos,
        feita,
    }
}

fn minutos_da_noite() -> u16 {
    blocos_padrao()[usize::from(NOITE)].minutos()
}

fn aplicar(p: &mut Plano, ops: &[Operacao]) -> R {
    for op in ops {
        op.aplicar(p)?;
    }
    Ok(())
}

fn marcar_treino(p: &mut Plano) -> R {
    let ops = operacoes::marcar_atividade(p, SEG, NOITE, as_9h())?;
    aplicar(p, &ops)
}

#[test]
fn hoje_mostra_a_atividade() {
    let h = motor::hoje(&com_treino(NOITE), as_9h());
    let noite = &h.blocos[usize::from(NOITE)];
    assert_eq!(noite.atividade, Some(treino(false, minutos_da_noite())));
    assert_eq!(noite.tarefas, []);
    assert_eq!(noite.sem_assuntos, []);
    assert_eq!(h.blocos.iter().filter(|b| b.atividade.is_some()).count(), 1);
}

#[test]
fn atividade_nao_atrasa() -> R {
    let mut p = com_treino(MANHA);
    let h = motor::hoje(&p, SEG.at(15, 0, 0, 0));
    assert_eq!(h.arrastadas, []);
    let manha = &h.blocos[usize::from(MANHA)];
    assert!(manha.atividade.as_ref().is_some_and(|a| !a.feita));
    assert_eq!(manha.tarefas, []);
    assert_eq!(manha.cronometro_desde, None);
    // no dia seguinte, com a tarefa da tarde feita, não sobra pergunta nenhuma
    marcar(&mut p, TARDE, 2)?;
    let terca = date(2026, 12, 15).at(9, 0, 0, 0);
    assert_eq!(ontem::ficou_de_ontem(&p, terca), None);
    Ok(())
}

#[test]
fn atividade_e_o_dourado() -> R {
    // tudo feito menos o Treino: dourado
    let mut p = com_treino(NOITE);
    for (bloco, assunto) in [(MANHA, 1), (TARDE, 2)] {
        let tarefa = Tarefa {
            dia: SEG,
            bloco,
            assunto: AssuntoId(assunto),
            parte: 1,
        };
        let ops = operacoes::marcar_feita(&p, tarefa, as_9h());
        aplicar(&mut p, &ops)?;
    }
    assert!(p.dias_completos.contains(&SEG));
    // marcada depois, o dia continua como estava
    marcar_treino(&mut p)?;
    assert!(motor::hoje(&p, as_9h()).dia_completo);

    // só o Treino no dia: marcado, não doura
    let mut p = com_treino(NOITE);
    p.filas.clear();
    let ops = operacoes::marcar_atividade(&p, SEG, NOITE, as_9h())?;
    assert!(
        matches!(ops.as_slice(), [Operacao::MarcarAtividade(_)]),
        "{ops:?}"
    );
    aplicar(&mut p, &ops)?;
    let h = motor::hoje(&p, as_9h());
    assert!(!h.tudo_feito() && !h.dia_completo);
    Ok(())
}

#[test]
fn atividade_marcada_sobrevive() -> R {
    let mut marcada = com_treino(NOITE);
    marcar_treino(&mut marcada)?;
    let feito = Some(treino(true, minutos_da_noite()));

    // a célula virou matéria: a atividade feita e a tarefa da matéria, juntas
    let mut p = marcada.clone();
    let fila = p.filas.get_mut(&MateriaId(1)).ok_or("sem fila")?;
    fila[0].blocos = 2;
    Operacao::MudarGrade(MudancaNaGrade::Celula {
        desde: SEG,
        ate: Ate::Sempre,
        bloco: Linha(NOITE),
        conteudo: Conteudo::Materia(MateriaId(1)),
    })
    .aplicar(&mut p)?;
    // o horário mudou depois: vale a duração do dia em que foi feita
    p.blocos[usize::from(NOITE)].fim = time(23, 0, 0, 0);
    let noite = &motor::hoje(&p, as_9h()).blocos[usize::from(NOITE)];
    assert_eq!(noite.atividade, feito);
    let tarefas: Vec<_> = noite.tarefas.iter().map(|t| (t.assunto, t.parte)).collect();
    assert_eq!(tarefas, [(AssuntoId(1), 2)]);

    // a célula virou Livre, ou outra atividade: continua o Treino feito, até desmarcar
    for (conteudo, depois) in [
        (Conteudo::Livre, None),
        (Conteudo::AtividadeFixa("Yoga".into()), Some("Yoga")),
    ] {
        let mut p = marcada.clone();
        Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: SEG,
            ate: Ate::Sempre,
            bloco: Linha(NOITE),
            conteudo,
        })
        .aplicar(&mut p)?;
        let na_noite = |p: &Plano| {
            let mut blocos = motor::hoje(p, as_9h()).blocos;
            blocos.swap_remove(usize::from(NOITE)).atividade
        };
        assert_eq!(na_noite(&p), feito);
        let ops = operacoes::desmarcar_atividade(&p, SEG, NOITE, as_9h())?;
        aplicar(&mut p, &ops)?;
        let ficou = na_noite(&p);
        assert_eq!(ficou.as_ref().map(|a| a.nome.as_str()), depois);
        assert!(ficou.is_none_or(|a| !a.feita));
    }

    // o dia virou folga: só o bloco da marcada
    let mut p = marcada.clone();
    Operacao::DefinirTipoDia {
        dia: SEG,
        tipo: TipoDia::Folga,
    }
    .aplicar(&mut p)?;
    let h = motor::hoje(&p, as_9h());
    assert_eq!(h.situacao, Situacao::Folga);
    assert_eq!(h.blocos.len(), 1);
    assert_eq!(h.blocos[0].atividade, feito);

    // e num dia que deixou de ser de estudo
    let mut p = marcada;
    p.dias_ativos.retain(|d| *d != Weekday::Monday);
    let h = motor::hoje(&p, as_9h());
    assert_eq!(h.blocos.len(), 1);
    assert_eq!(h.blocos[0].atividade, feito);
    // com ela, o dia livre aparece como de estudo, e as frases são as do bloco dela
    let de_noite = &blocos_padrao()[usize::from(NOITE)];
    let em = |hora| motor::hoje(&p, SEG.to_datetime(hora));
    for (hora, mensagem) in [
        (time(9, 0, 0, 0), ""),
        (de_noite.inicio, "— Noite já começou."),
        (de_noite.fim, "— os blocos de hoje já fecharam."),
    ] {
        let h = em(hora);
        assert_eq!(h.situacao, Situacao::DiaDeEstudo);
        assert_eq!(h.mensagem, mensagem);
    }
    let ops = operacoes::desmarcar_atividade(&p, SEG, NOITE, as_9h())?;
    aplicar(&mut p, &ops)?;
    let h = motor::hoje(&p, as_9h());
    assert_eq!((h.situacao, h.blocos.len()), (Situacao::DiaLivre, 0));
    Ok(())
}

#[test]
fn desmarcar_a_atividade() -> R {
    let mut p = com_treino(NOITE);
    let antes = p.clone();
    let ops = operacoes::desmarcar_atividade(&p, SEG, NOITE, as_9h())?;
    assert!(matches!(
        aplicar(&mut p, &ops),
        Err(e) if e.to_string() == Erro::AtividadeNaoFeita.to_string()
    ));
    marcar_treino(&mut p)?;
    let ops = operacoes::desmarcar_atividade(&p, SEG, NOITE, as_9h())?;
    aplicar(&mut p, &ops)?;
    assert_eq!(p, antes);
    Ok(())
}

#[test]
fn atividade_de_ontem_e_recusada() {
    let p = com_treino(NOITE);
    let terca = date(2026, 12, 15).at(9, 0, 0, 0);
    for lote in [
        operacoes::marcar_atividade(&p, SEG, NOITE, terca),
        operacoes::desmarcar_atividade(&p, SEG, NOITE, terca),
    ] {
        assert!(matches!(lote, Err(Erro::DiaPassado(d)) if d == SEG));
    }
}

#[test]
fn bloco_sem_atividade_e_recusado() -> R {
    let p = com_treino(NOITE);
    let mut folga = p.clone();
    Operacao::DefinirTipoDia {
        dia: SEG,
        tipo: TipoDia::Folga,
    }
    .aplicar(&mut folga)?;
    // um bloco de matéria, um que não existe e o Treino sem marcar num dia de folga
    for (plano, bloco) in [(&p, MANHA), (&p, 9), (&folga, NOITE)] {
        assert!(matches!(
            operacoes::marcar_atividade(plano, SEG, bloco, as_9h()),
            Err(Erro::AtividadeInexistente)
        ));
        assert!(matches!(
            operacoes::desmarcar_atividade(plano, SEG, bloco, as_9h()),
            Err(Erro::AtividadeInexistente)
        ));
    }
    assert_eq!(motor::hoje(&folga, as_9h()).blocos, []);
    Ok(())
}

/// A Revisão de um bloco (D6 do plano 12): a da grade do dia de estudo, com ou sem tarefa presa; um
/// dia livre ou de folga não tem, mesmo com tarefa presa ali.
#[test]
fn bloco_de_revisao() -> R {
    let mut plano = plano_sem_assuntos();
    let (seg, dom) = (date(2026, 12, 14), date(2026, 12, 20));
    if let Some(grade) = plano.fases[0].grade.as_mut() {
        for dia_semana in [Weekday::Monday, Weekday::Sunday] {
            grade.push(Celula {
                dia_semana,
                bloco: 2,
                conteudo: Conteudo::Revisao,
            });
        }
    }
    let assunto = Assunto {
        id: AssuntoId(1),
        materia: MateriaId(2),
        nome: "Tese".into(),
        blocos: 2,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    };
    plano.filas.insert(MateriaId(2), vec![assunto]);
    for (parte, dia) in [(1, seg), (2, dom)] {
        plano.agendadas.push(Agendada {
            assunto: AssuntoId(1),
            parte,
            dia,
            bloco: 2,
            minutos: 60,
        });
    }
    let revisoes = |plano: &Plano, dia: Date| -> Vec<(String, bool)> {
        let blocos = motor::hoje(plano, dia.at(7, 0, 0, 0)).blocos;
        blocos.into_iter().map(|b| (b.nome, b.revisao)).collect()
    };
    let noite = |revisao| ("Noite".to_owned(), revisao);
    assert_eq!(
        revisoes(&plano, seg),
        [
            ("Manhã".into(), false),
            ("Tarde".into(), false),
            noite(true)
        ]
    );
    assert_eq!(revisoes(&plano, dom), [noite(false)]);
    let presa = &motor::hoje(&plano, seg.at(7, 0, 0, 0)).blocos[2].tarefas[0];
    assert_eq!(presa.materia_id, MateriaId(2));

    let mut folga = plano.clone();
    Operacao::DefinirTipoDia {
        dia: seg,
        tipo: TipoDia::Folga,
    }
    .aplicar(&mut folga)?;
    assert_eq!(revisoes(&folga, seg), [noite(false)]);

    // a segunda trocada com a terça leva a Revisão
    plano.agendadas.clear();
    plano.mudancas = vec![MudancaNaGrade::Troca {
        desde: seg,
        ate: Ate::Dia(date(2026, 12, 15)),
        a: Weekday::Monday,
        b: Weekday::Tuesday,
    }];
    assert_eq!(revisoes(&plano, seg)[2], noite(false));
    assert_eq!(revisoes(&plano, date(2026, 12, 15))[2], noite(true));
    Ok(())
}

/// O bloco de Simulado: o que a grade do dia de estudo marca assim, depois das trocas. No sábado do
/// modelo ENEM são a Manhã e a Tarde.
#[test]
fn bloco_de_simulado() -> R {
    let (sex, sab, dom) = (date(2026, 12, 18), date(2026, 12, 19), date(2026, 12, 20));
    let mut plano = plano_sem_assuntos();
    let materias = [Some(MateriaId(1)), Some(MateriaId(2))];
    let (blocos, dias) = (blocos_padrao(), dias_padrao());
    let uso = UsoDoPeriodo::Variado;
    plano.fases[0].grade = Some(modelos::grade(Modelo::Enem, &materias, &blocos, &dias, uso));
    let assunto = Assunto {
        id: AssuntoId(1),
        materia: MateriaId(2),
        nome: "Tese".into(),
        blocos: 3,
        adiamentos: 0,
        tipo: TipoAssunto::Aula,
    };
    plano.filas.insert(MateriaId(2), vec![assunto]);
    let simulados = |plano: &Plano, dia: Date| -> Vec<(String, bool)> {
        let blocos = motor::hoje(plano, dia.at(7, 0, 0, 0)).blocos;
        blocos.into_iter().map(|b| (b.nome, b.simulado)).collect()
    };
    let dia = |manha, tarde| {
        vec![
            ("Manhã".to_owned(), manha),
            ("Tarde".into(), tarde),
            ("Noite".into(), false),
        ]
    };
    assert_eq!(simulados(&plano, sab), dia(true, true));
    assert_eq!(simulados(&plano, sex), dia(false, false));

    // a sexta trocada com o sábado leva o Simulado
    let mut trocado = plano.clone();
    trocado.mudancas = vec![MudancaNaGrade::Troca {
        desde: sex,
        ate: Ate::Dia(sab),
        a: Weekday::Friday,
        b: Weekday::Saturday,
    }];
    assert_eq!(simulados(&trocado, sex), dia(true, true));
    assert_eq!(simulados(&trocado, sab), dia(false, false));

    // com tarefa presa na Manhã: a grade não vale na folga, no dia marcado nem no dia livre
    let preso_em = |dia: Date| {
        let mut p = plano.clone();
        p.agendadas = vec![Agendada {
            assunto: AssuntoId(1),
            parte: 1,
            dia,
            bloco: 0,
            minutos: 60,
        }];
        p
    };
    let manha = [("Manhã".to_owned(), false)];
    for tipo in [TipoDia::Folga, TipoDia::Simulado] {
        let mut marcado = preso_em(sab);
        Operacao::DefinirTipoDia { dia: sab, tipo }.aplicar(&mut marcado)?;
        assert_eq!(simulados(&marcado, sab), manha);
    }
    let mut revisao = plano.clone();
    Operacao::DefinirTipoDia {
        dia: sab,
        tipo: TipoDia::Revisao,
    }
    .aplicar(&mut revisao)?;
    assert_eq!(simulados(&revisao, sab), dia(false, false));
    let mut livre = preso_em(dom);
    if let Some(grade) = livre.fases[0].grade.as_mut() {
        grade.push(Celula {
            dia_semana: Weekday::Sunday,
            bloco: 0,
            conteudo: Conteudo::Simulado,
        });
    }
    assert_eq!(simulados(&livre, dom), manha);
    // e no dia de estudo a presa não tira o Simulado
    assert_eq!(simulados(&preso_em(sab), sab), dia(true, true));

    let mut reta_final = plano.clone();
    reta_final.fases[0].tipo = TipoFase::SoSimulados;
    assert_eq!(simulados(&reta_final, sab), []);
    Ok(())
}
