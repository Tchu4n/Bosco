//! O dia de hoje com blocos e estados (`motor::hoje`): a situação do dia e, em cada bloco,
//! as tarefas e a que está em curso.

use std::collections::BTreeMap;
use std::error::Error;

use bosco_nucleo::exemplo;
use bosco_nucleo::modelo::{
    Celula, Conteudo, Estado, Fase, Materia, MateriaId, Plano, Tarefa, TipoAssunto, TipoFase,
};
use bosco_nucleo::modelos::{blocos_padrao, dias_padrao};
use bosco_nucleo::motor::{self, EstadoTarefa, Situacao};
use bosco_nucleo::operacoes::Operacao;
use jiff::civil::{Weekday, date, datetime};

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
                },
            ),
            (
                MateriaId(2),
                Materia {
                    nome: "Redação".into(),
                    icone: "pen".into(),
                    cor: "materia/lin".into(),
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
}

#[test]
fn dia_de_estudo_com_atual() -> R {
    let plano = exemplo_pronto()?;
    // segunda-feira às 07:00: dentro da Manhã
    let h = motor::hoje(&plano, datetime(2026, 12, 14, 7, 0, 0, 0));
    assert_eq!(h.situacao, Situacao::DiaDeEstudo);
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
    Operacao::MarcarFeita(Tarefa {
        dia: date(2026, 12, 14),
        bloco: t.bloco,
        assunto: t.assunto,
        parte: t.parte,
    })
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
