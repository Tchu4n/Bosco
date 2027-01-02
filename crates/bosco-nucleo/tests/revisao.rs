//! Revisão (Plano 13): a conta de um assunto, as respostas, os intervalos e o que o Hoje sugere. O
//! plano é o de `semana.json`, de segunda, 2027-01-04, em diante: Matemática todo dia de manhã,
//! Física na segunda e na quarta à Tarde (14:00–16:30), Humanas na sexta à Tarde e Revisão na sexta
//! à Noite (19:00–21:00). A reta final começa em 2027-09-01.

mod comum;

use std::collections::BTreeSet;
use std::error::Error;
use std::time::{Duration, Instant};

use bosco_nucleo::banco::Erro;
use bosco_nucleo::configuracao::configuracao;
use bosco_nucleo::lembretes;
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, Celula, Conteudo, DiaEspecial, Lembrete, LembreteFeito, LembreteId,
    MateriaId, MudancaNaGrade, Plano, RespostaDaRevisao, RevisaoRespondida, Tarefa, TipoDeLembrete,
    TipoDia, TipoFase,
};
use bosco_nucleo::operacoes::{self, Operacao};
use bosco_nucleo::revisao::{self, LinhaDeRevisao, SituacaoDaRevisao};
use bosco_nucleo::semana::{self, MudancaNaSemana};
use bosco_nucleo::{dia_livre, motor, ontem};
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday, date};
use proptest::prelude::*;

use RespostaDaRevisao::{Dispensou, Revisou, VaiRever};
use SituacaoDaRevisao::{Aberta, DeNovo, Nenhuma, Respondida};
use comum::{aplicar, materia_de};

type R = Result<(), Box<dyn Error>>;

const MAT: MateriaId = MateriaId(1);
const FIS: MateriaId = MateriaId(2);
/// Os primeiros de Física, de Química e de Biologia.
const F1: u32 = 2001;
const F2: u32 = 2002;
const F3: u32 = 2003;
const F4: u32 = 2004;
const Q1: u32 = 3001;
const Q2: u32 = 3002;
const B1: u32 = 4001;

/// Um dia de janeiro de 2027: 4, 11, 18 e 25 são segundas.
const fn jan(dia: i8) -> Date {
    date(2027, 1, dia)
}

const fn fev(dia: i8) -> Date {
    date(2027, 2, dia)
}

fn meio_dia(dia: Date) -> DateTime {
    dia.at(12, 0, 0, 0)
}

/// O conteúdo da célula em todas as fases com grade; `None` a tira.
fn celula(p: &mut Plano, dia_semana: Weekday, bloco: u8, conteudo: Option<&Conteudo>) {
    for grade in p.fases.iter_mut().filter_map(|f| f.grade.as_mut()) {
        grade.retain(|c| (c.dia_semana, c.bloco) != (dia_semana, bloco));
        grade.extend(conteudo.map(|conteudo| Celula {
            dia_semana,
            bloco,
            conteudo: conteudo.clone(),
        }));
    }
}

fn plano() -> Result<Plano, Box<dyn Error>> {
    let mut p = comum::plano(8, None)?;
    celula(&mut p, Weekday::Wednesday, 1, Some(&Conteudo::Materia(FIS)));
    celula(&mut p, Weekday::Wednesday, 2, None);
    celula(&mut p, Weekday::Friday, 2, Some(&Conteudo::Revisao));
    celula(&mut p, Weekday::Saturday, 1, None);
    Ok(p)
}

fn fazer(p: &mut Plano, assunto: u32, parte: u8, dia: Date) {
    let tarefa = Tarefa {
        dia,
        bloco: 1,
        assunto: AssuntoId(assunto),
        parte,
    };
    p.feitas.push(tarefa.into());
    p.feitas.sort_unstable();
}

/// O plano com estes assuntos, de uma parte, feitos nestes dias.
fn com(feitos: &[(u32, Date)]) -> Result<Plano, Box<dyn Error>> {
    let mut p = plano()?;
    for (assunto, dia) in feitos {
        fazer(&mut p, *assunto, 1, *dia);
    }
    Ok(p)
}

/// O clique, com a tela aberta em `visto`.
fn clicar(p: &mut Plano, assunto: u32, r: RespostaDaRevisao, visto: Date, hoje: Date) -> R {
    *p = aplicar(
        p,
        &revisao::responder(p, AssuntoId(assunto), r, visto, hoje)?,
    )?;
    Ok(())
}

fn responder(p: &mut Plano, assunto: u32, r: RespostaDaRevisao, hoje: Date) -> R {
    clicar(p, assunto, r, hoje, hoje)
}

fn recusa(p: &Plano, assunto: u32, r: RespostaDaRevisao, visto: Date, hoje: Date) -> bool {
    matches!(
        revisao::responder(p, AssuntoId(assunto), r, visto, hoje),
        Err(Erro::RevisaoMudou)
    )
}

fn situacao(p: &Plano, assunto: u32, dia: Date) -> SituacaoDaRevisao {
    revisao::situacao(p, AssuntoId(assunto), dia)
}

/// A situação é `espera` em todos os dias de `de` a `ate`.
#[track_caller]
fn confere(p: &Plano, assunto: u32, de: Date, ate: Date, espera: SituacaoDaRevisao) {
    for dia in de.series(1.day()).take_while(|d| *d <= ate) {
        assert_eq!(situacao(p, assunto, dia), espera, "{assunto} em {dia}");
    }
}

fn respostas(p: &Plano) -> Vec<(u32, Date, RespostaDaRevisao)> {
    let todas = p.revisoes.iter();
    todas.map(|r| (r.assunto.0, r.dia, r.resposta)).collect()
}

// ---- a conta

#[test]
fn volta_7_e_30_dias_depois_por_7_dias() -> R {
    let p = com(&[(F1, jan(4))])?;
    confere(&p, F1, jan(1), jan(10), Nenhuma);
    confere(&p, F1, jan(11), jan(17), Aberta { ate: jan(17) });
    confere(&p, F1, jan(18), fev(2), Nenhuma);
    confere(&p, F1, fev(3), fev(9), Aberta { ate: fev(9) });
    confere(&p, F1, fev(10), date(2027, 12, 31), Nenhuma);
    // o que não foi feito, e o que não existe
    confere(&p, F2, jan(1), fev(28), Nenhuma);
    confere(&p, 9999, jan(1), fev(28), Nenhuma);
    Ok(())
}

#[test]
fn rever_de_novo_volta_na_segunda_e_nao_vence() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    responder(&mut p, F1, VaiRever, jan(13))?;
    assert_eq!(situacao(&p, F1, jan(13)), Respondida);
    confere(&p, F1, jan(14), jan(17), Nenhuma);
    // também quando a de 30 dias abriria
    confere(&p, F1, jan(18), date(2027, 6, 30), DeNovo);
    responder(&mut p, F1, Revisou, fev(4))?;
    assert_eq!(situacao(&p, F1, fev(4)), Respondida);
    confere(&p, F1, fev(5), date(2027, 12, 31), Nenhuma);
    Ok(())
}

/// O relógio do computador voltou: a linha apareceria, e todo clique nela seria recusado.
#[test]
fn resposta_de_um_dia_que_ainda_nao_chegou() -> R {
    for resposta in [Revisou, VaiRever, Dispensou] {
        let mut p = com(&[(F1, jan(4))])?;
        responder(&mut p, F1, resposta, jan(13))?;
        confere(&p, F1, jan(11), jan(12), Nenhuma);
        assert_eq!(no_hoje(&p, meio_dia(jan(11))), []);
        assert!(recusa(&p, F1, Revisou, jan(11), jan(11)));
    }
    Ok(())
}

#[test]
fn rever_de_novo_pode_repetir_ou_ser_dispensado() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    responder(&mut p, F1, VaiRever, jan(13))?;
    responder(&mut p, F1, VaiRever, jan(20))?;
    confere(&p, F1, jan(21), jan(24), Nenhuma);
    confere(&p, F1, jan(25), jan(26), DeNovo);
    responder(&mut p, F1, Dispensou, jan(27))?;
    confere(&p, F1, jan(28), fev(2), Nenhuma);
    // a próxima do mesmo assunto continua valendo
    confere(&p, F1, fev(3), fev(9), Aberta { ate: fev(9) });
    Ok(())
}

#[test]
fn a_resposta_vale_para_as_que_ja_abriram() -> R {
    for resposta in [Revisou, Dispensou] {
        let mut p = com(&[(F1, jan(4))])?;
        responder(&mut p, F1, resposta, jan(11))?;
        assert_eq!(situacao(&p, F1, jan(11)), Respondida);
        confere(&p, F1, jan(12), fev(2), Nenhuma);
        confere(&p, F1, fev(3), fev(9), Aberta { ate: fev(9) });
    }
    Ok(())
}

#[test]
fn meia_noite() -> R {
    let base = com(&[(F1, jan(4))])?;
    let (domingo, segunda) = (jan(17), jan(18));

    let mut p = base.clone();
    clicar(&mut p, F1, Revisou, domingo, segunda)?;
    assert_eq!(respostas(&p), [(F1, domingo, Revisou)]);
    assert!(
        recusa(&p, F1, Revisou, domingo, segunda),
        "o mesmo visto outra vez"
    );
    assert!(recusa(&p, F1, VaiRever, domingo, segunda));

    let mut p = base.clone();
    clicar(&mut p, F1, VaiRever, domingo, segunda)?;
    assert_eq!(respostas(&p), [(F1, segunda, VaiRever)]);
    assert_eq!(situacao(&p, F1, segunda), Respondida);
    confere(&p, F1, jan(19), jan(24), Nenhuma);
    assert_eq!(situacao(&p, F1, jan(25)), DeNovo);
    assert!(
        recusa(&p, F1, Revisou, domingo, segunda),
        "respondida depois"
    );

    // a de 14 dias abre à meia-noite, e o clique na de 7 não a gasta
    for resposta in [Revisou, Dispensou] {
        let mut p = base.clone();
        p.intervalos = Some(vec![7, 14]);
        clicar(&mut p, F1, resposta, domingo, segunda)?;
        assert_eq!(respostas(&p), [(F1, domingo, resposta)]);
        assert_eq!(situacao(&p, F1, segunda), Aberta { ate: jan(24) });
        responder(&mut p, F1, resposta, segunda)?;
    }

    for (visto, hoje) in [(domingo, jan(19)), (domingo, jan(16)), (segunda, segunda)] {
        assert!(recusa(&base, F1, Revisou, visto, hoje), "{visto} em {hoje}");
    }
    Ok(())
}

/// O "Rever de novo" que voltou, respondido na virada.
#[test]
fn meia_noite_no_que_voltou() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    responder(&mut p, F1, VaiRever, jan(13))?;
    let mut de_novo = p.clone();
    clicar(&mut de_novo, F1, VaiRever, jan(24), jan(25))?;
    confere(&de_novo, F1, jan(26), jan(31), Nenhuma);
    assert_eq!(situacao(&de_novo, F1, fev(1)), DeNovo);
    clicar(&mut p, F1, Revisou, jan(24), jan(25))?;
    confere(&p, F1, jan(25), fev(2), Nenhuma);
    Ok(())
}

#[test]
fn partes_fora_de_ordem_e_a_mais() -> R {
    let mut p = plano()?;
    p.filas.get_mut(&FIS).ok_or("sem Física")?[0].blocos = 2;
    fazer(&mut p, F1, 2, jan(4));
    confere(&p, F1, jan(1), fev(28), Nenhuma);
    fazer(&mut p, F1, 1, jan(6));
    confere(&p, F1, jan(1), jan(12), Nenhuma);
    confere(&p, F1, jan(13), jan(19), Aberta { ate: jan(19) });
    // uma parte a mais: o assunto ficou incompleto, e a conta recomeça na última
    p.filas.get_mut(&FIS).ok_or("sem Física")?[0].blocos = 3;
    confere(&p, F1, jan(1), fev(28), Nenhuma);
    fazer(&mut p, F1, 3, jan(14));
    confere(&p, F1, jan(1), jan(20), Nenhuma);
    confere(&p, F1, jan(21), jan(27), Aberta { ate: jan(27) });
    Ok(())
}

#[test]
fn desmarcar_e_marcar_recomeca_a_conta() -> R {
    let refeito = |p: &Plano, dia| -> Result<Plano, Box<dyn Error>> {
        let mut p = p.clone();
        p.feitas.clear();
        confere(&p, F1, jan(1), fev(28), Nenhuma);
        fazer(&mut p, F1, 1, dia);
        Ok(p)
    };
    let base = com(&[(F1, jan(4))])?;
    let mut p = base.clone();
    responder(&mut p, F1, Revisou, jan(13))?;
    let p = refeito(&p, jan(20))?;
    confere(&p, F1, jan(1), jan(26), Nenhuma);
    confere(&p, F1, jan(27), fev(2), Aberta { ate: fev(2) });

    let mut p = base;
    responder(&mut p, F1, VaiRever, jan(13))?;
    let p = refeito(&p, jan(14))?;
    confere(&p, F1, jan(1), jan(20), Nenhuma);
    confere(&p, F1, jan(21), jan(27), Aberta { ate: jan(27) });
    Ok(())
}

#[test]
fn outros_intervalos() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    p.intervalos = Some(vec![7, 10]);
    assert_eq!(situacao(&p, F1, jan(13)), Aberta { ate: jan(17) });
    confere(&p, F1, jan(14), jan(20), Aberta { ate: jan(20) });
    assert_eq!(situacao(&p, F1, jan(21)), Nenhuma);

    // nenhum: só o "Rever de novo"
    p.intervalos = None;
    responder(&mut p, F1, VaiRever, jan(13))?;
    p.intervalos = Some(Vec::new());
    confere(&p, F1, jan(14), jan(17), Nenhuma);
    confere(&p, F1, jan(18), fev(28), DeNovo);
    p.revisoes.clear();
    confere(&p, F1, jan(1), fev(28), Nenhuma);

    // trocar com uma resposta no meio
    p.intervalos = None;
    responder(&mut p, F1, Revisou, jan(11))?;
    p = aplicar(&p, &revisao::definir_intervalos(&p, vec![10])?)?;
    confere(&p, F1, jan(12), jan(13), Nenhuma);
    confere(&p, F1, jan(14), jan(20), Aberta { ate: jan(20) });
    Ok(())
}

/// O banco pode trazer intervalos que o app não grava, e a conta vai até a ponta do calendário.
#[test]
fn intervalos_estranhos_e_datas_longe() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    p.intervalos = Some(vec![0]);
    confere(&p, F1, jan(1), fev(28), Nenhuma);
    p.intervalos = Some(vec![30, 0, 7, 7, u16::MAX]);
    confere(&p, F1, jan(4), jan(10), Nenhuma);
    confere(&p, F1, jan(11), jan(17), Aberta { ate: jan(17) });
    confere(&p, F1, fev(3), fev(9), Aberta { ate: fev(9) });

    let fim = date(2150, 12, 25);
    for (visto, hoje) in [(fim, date(2150, 12, 31)), (Date::MAX, Date::MAX)] {
        let mut p = com(&[(F1, visto)])?;
        p.limite = hoje;
        for intervalos in [None, Some(vec![1, u16::MAX])] {
            p.intervalos = intervalos;
            for dia in [visto, hoje, Date::MAX, Date::MIN] {
                let _ = situacao(&p, F1, dia);
                let _ = lembretes::ler(&p, meio_dia(dia));
                for r in [Revisou, VaiRever, Dispensou] {
                    let _ = revisao::responder(&p, AssuntoId(F1), r, dia, hoje);
                }
            }
        }
    }
    let mut p = com(&[(F1, fim)])?;
    p.intervalos = Some(vec![u16::MAX]);
    assert_eq!(situacao(&p, F1, date(2200, 1, 1)), Nenhuma);
    p.intervalos = Some(vec![3]);
    assert_eq!(
        situacao(&p, F1, date(2150, 12, 31)),
        Aberta {
            ate: date(2151, 1, 3)
        }
    );
    Ok(())
}

// ---- os lotes

#[test]
fn responder_recusa_o_que_a_tela_nao_mostrava() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    for r in [Revisou, VaiRever, Dispensou] {
        assert!(recusa(&p, F1, r, jan(10), jan(10)), "ainda não abriu");
        assert!(recusa(&p, F1, r, jan(18), jan(18)), "já passou");
        assert!(recusa(&p, F2, r, jan(11), jan(11)), "não foi visto");
        assert!(recusa(&p, 9999, r, jan(11), jan(11)), "não existe");
    }
    assert!(recusa(&p, F1, Revisou, jan(12), jan(11)), "de amanhã");
    responder(&mut p, F1, Revisou, jan(12))?;
    assert!(recusa(&p, F1, Dispensou, jan(12), jan(12)), "respondida");
    assert!(recusa(&p, F1, Dispensou, jan(13), jan(13)));
    // a tela de ontem, com a resposta de hoje dada noutra janela
    assert!(recusa(&p, F1, Dispensou, jan(11), jan(12)));
    Ok(())
}

#[test]
fn desmarcar_a_de_hoje_e_a_de_ontem() -> R {
    let antes = com(&[(F1, jan(4))])?;
    let mut p = antes.clone();
    responder(&mut p, F1, VaiRever, jan(13))?;
    let desmarcar = |p: &Plano, id, dia, hoje| revisao::desmarcar(p, AssuntoId(id), dia, hoje);
    for hoje in [jan(13), jan(14)] {
        assert_eq!(aplicar(&p, &desmarcar(&p, F1, jan(13), hoje)?)?, antes);
    }
    for (id, dia, hoje) in [
        (F1, jan(13), jan(15)),
        (F1, jan(13), jan(12)),
        (F1, jan(12), jan(13)),
        (F2, jan(13), jan(13)),
    ] {
        let r = desmarcar(&p, id, dia, hoje);
        assert!(matches!(r, Err(Erro::RevisaoMudou)), "{id} {dia} {hoje}");
    }
    Ok(())
}

#[test]
fn definir_intervalos() -> R {
    let p = plano()?;
    let valem = |p: &Plano| configuracao(p, None, meio_dia(jan(4))).map(|c| c.intervalos);
    assert_eq!(valem(&p), Some(vec![7, 30]));
    let definir = |p: &Plano, dias: &[u16]| revisao::definir_intervalos(p, dias.to_vec());
    assert!(matches!(definir(&p, &[7, 30]), Err(Erro::LoteVazio)));
    let ops = definir(&p, &[1, 7, 15, 30])?;
    assert_eq!(ops, [Operacao::DefinirIntervalos(Some(vec![1, 7, 15, 30]))]);
    let q = aplicar(&p, &ops)?;
    assert_eq!(valem(&q), Some(vec![1, 7, 15, 30]));
    assert!(matches!(definir(&q, &[1, 7, 15, 30]), Err(Erro::LoteVazio)));
    let nenhum = aplicar(&q, &definir(&q, &[])?)?;
    assert_eq!(valem(&nenhum), Some(vec![]));
    assert!(matches!(definir(&nenhum, &[]), Err(Erro::LoteVazio)));
    for dias in [&[0][..], &[366], &[7, 7], &[30, 7], &[1, 2, 3, 4, 5, 6, 7]] {
        let r = definir(&p, dias);
        assert!(matches!(r, Err(Erro::IntervalosInvalidos)), "{dias:?}");
    }
    Ok(())
}

#[test]
fn ficou_de_ontem_nao_atrapalha() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    let agora = meio_dia(jan(13));
    let pergunta = ontem::ficou_de_ontem(&p, agora);
    assert!(pergunta.is_some());
    for resposta in [Revisou, VaiRever, Dispensou] {
        responder(&mut p, F1, resposta, jan(13))?;
        assert_eq!(ontem::ficou_de_ontem(&p, agora), pergunta);
        p = aplicar(
            &p,
            &revisao::desmarcar(&p, AssuntoId(F1), jan(13), jan(13))?,
        )?;
    }
    p = aplicar(&p, &revisao::definir_intervalos(&p, vec![9])?)?;
    assert_eq!(ontem::ficou_de_ontem(&p, agora), pergunta);
    Ok(())
}

// ---- no Hoje

/// Um bloco: a posição, as abertas e as respondidas.
type Mostra = (u8, Vec<u32>, Vec<u32>);

fn no_hoje(p: &Plano, agora: DateTime) -> Vec<Mostra> {
    let ids = |linhas: &[LinhaDeRevisao]| linhas.iter().map(|l| l.assunto.0).collect();
    let blocos = lembretes::ler(p, agora).revisoes;
    let blocos = blocos.iter();
    blocos
        .map(|b| (b.bloco, ids(&b.abertas), ids(&b.respondidas)))
        .collect()
}

/// Questões de Matemática que já podem voltar.
fn questoes(p: &mut Plano, quantas: u32) {
    let questao = Lembrete {
        texto: "Q".into(),
        referencia: String::new(),
        materia: Some(MAT),
        criado: jan(4),
        tipo: TipoDeLembrete::Questao,
        apagado: None,
    };
    p.lembretes = (1..=quantas)
        .map(|id| (LembreteId(id), questao.clone()))
        .collect();
}

fn feita_na(dia: Date) -> impl Fn(u32) -> LembreteFeito {
    move |id| LembreteFeito {
        lembrete: LembreteId(id),
        vez: dia,
        dia,
        errou: false,
    }
}

#[test]
fn no_bloco_da_materia_ou_no_de_revisao() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    for (dia, espera) in [
        (jan(4), vec![]),
        (jan(11), vec![(1, vec![F1], vec![])]),
        (jan(12), vec![]),
        (jan(13), vec![(1, vec![F1], vec![])]),
        (jan(14), vec![]),
        (jan(15), vec![(2, vec![F1], vec![])]),
        (jan(16), vec![]),
        (jan(18), vec![]),
    ] {
        assert_eq!(no_hoje(&p, meio_dia(dia)), espera, "{dia}");
    }
    responder(&mut p, F1, Revisou, jan(13))?;
    assert_eq!(no_hoje(&p, meio_dia(jan(13))), [(1, vec![], vec![F1])]);
    assert_eq!(no_hoje(&p, meio_dia(jan(15))), []);
    Ok(())
}

#[test]
fn o_que_a_linha_leva() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    let linha = |p: &Plano, dia| {
        let blocos = lembretes::ler(p, meio_dia(dia)).revisoes;
        let linhas = blocos.into_iter().flat_map(|b| [b.abertas, b.respondidas]);
        linhas.flatten().next().ok_or("sem linha")
    };
    let l = linha(&p, jan(13))?;
    assert_eq!((l.nome.as_str(), l.vista_ha), ("Física 1", 9));
    assert_eq!((l.materia.id, l.materia.nome.as_str()), (FIS, "Física"));
    assert_eq!((l.de_novo, l.resposta), (false, None));
    responder(&mut p, F1, VaiRever, jan(13))?;
    let dada = RevisaoRespondida {
        assunto: AssuntoId(F1),
        dia: jan(13),
        resposta: VaiRever,
    };
    let l = linha(&p, jan(13))?;
    assert_eq!((l.de_novo, l.resposta), (false, Some(dada)));
    let l = linha(&p, jan(18))?;
    assert_eq!((l.de_novo, l.vista_ha, l.resposta), (true, 14, None));
    // a que voltou, respondida, ainda diz que era de novo
    responder(&mut p, F1, Dispensou, jan(18))?;
    let l = linha(&p, jan(18))?;
    assert!(l.de_novo && l.resposta.is_some());
    Ok(())
}

#[test]
fn a_ordem() -> R {
    let mut p = com(&[
        (F1, jan(4)),
        (F2, jan(15)),
        (F3, jan(14)),
        (F4, jan(14)),
        (Q1, jan(4)),
        (Q2, jan(9)),
        (B1, jan(14)),
    ])?;
    // a fila não está na ordem dos números
    p.filas.get_mut(&FIS).ok_or("sem Física")?.swap(2, 3);
    responder(&mut p, F1, VaiRever, jan(14))?;
    responder(&mut p, Q1, VaiRever, jan(12))?;
    let sexta = meio_dia(jan(22));
    assert_eq!(no_hoje(&p, sexta), [(2, vec![Q1, F1, Q2, F4, F3], vec![])]);
    // cada resposta traz a seguinte
    responder(&mut p, Q1, Revisou, jan(22))?;
    assert_eq!(
        no_hoje(&p, sexta),
        [(2, vec![F1, Q2, F4, F3, B1], vec![Q1])]
    );
    responder(&mut p, Q2, Revisou, jan(22))?;
    assert_eq!(
        no_hoje(&p, sexta),
        [(2, vec![F1, F4, F3, B1, F2], vec![Q1, Q2])]
    );
    Ok(())
}

#[test]
fn dois_por_bloco_de_materia() -> R {
    let mut p = com(&[(F1, jan(4)), (F2, jan(5)), (F3, jan(6))])?;
    // com bloco de Revisão no mesmo dia: o terceiro não vai para ele
    celula(&mut p, Weekday::Wednesday, 2, Some(&Conteudo::Revisao));
    let quarta = meio_dia(jan(13));
    assert_eq!(no_hoje(&p, quarta), [(1, vec![F1, F2], vec![])]);
    responder(&mut p, F2, Dispensou, jan(13))?;
    assert_eq!(no_hoje(&p, quarta), [(1, vec![F1, F3], vec![F2])]);
    Ok(())
}

#[test]
fn a_mesma_materia_em_dois_blocos() -> R {
    let mut p = com(&[(F1, jan(4)), (F2, jan(5))])?;
    celula(&mut p, Weekday::Wednesday, 2, Some(&Conteudo::Materia(FIS)));
    responder(&mut p, F2, Revisou, jan(13))?;
    // Tarde 14:00–16:30, Noite 19:00–21:00
    for (hora, minuto, bloco) in [
        (7, 0, 1),
        (14, 0, 1),
        (16, 29, 1),
        (16, 30, 2),
        (20, 0, 2),
        (22, 0, 2),
    ] {
        let agora = jan(13).at(hora, minuto, 0, 0);
        assert_eq!(
            no_hoje(&p, agora),
            [(bloco, vec![F1], vec![F2])],
            "{hora}:{minuto}"
        );
    }
    Ok(())
}

#[test]
fn no_bloco_de_revisao_as_questoes_vem_antes() -> R {
    let vistos = [F1, F2, Q1, Q2, B1].map(|id| (id, jan(8)));
    let mut p = com(&vistos)?;
    // de Matemática, que tem bloco na sexta
    fazer(&mut p, 1001, 1, jan(4));
    let sexta = jan(15);
    let (de_manha, tarde) = (meio_dia(sexta), sexta.at(17, 0, 0, 0));
    for (quantas, cabem) in [(0, 5), (3, 2), (4, 1), (5, 0), (9, 0)] {
        questoes(&mut p, quantas);
        let mut espera = vec![(0, vec![1001], vec![])];
        if cabem > 0 {
            let linhas = [F1, F2, Q1, Q2, B1][..cabem].to_vec();
            espera.push((2, linhas, vec![]));
        }
        assert_eq!(no_hoje(&p, de_manha), espera, "{quantas} questões");
    }

    // a questão respondida hoje deixa a vaga para um assunto
    questoes(&mut p, 5);
    let mut respondida = p.clone();
    respondida.lembretes_feitos = [1, 2].map(feita_na(sexta)).into();
    let espera = [(0, vec![1001], vec![]), (2, vec![F1, F2], vec![])];
    assert_eq!(no_hoje(&respondida, de_manha), espera);

    // dois blocos de Revisão: uma lista só, no bloco das questões
    questoes(&mut p, 3);
    let mut dois = p.clone();
    celula(&mut dois, Weekday::Friday, 1, Some(&Conteudo::Revisao));
    for (agora, bloco) in [(de_manha, 1), (tarde, 2)] {
        let lido = lembretes::ler(&dois, agora);
        assert_eq!(lido.no_hoje.map(|q| q.bloco), Some(bloco));
        let espera = [(0, vec![1001], vec![]), (bloco, vec![F1, F2], vec![])];
        assert_eq!(no_hoje(&dois, agora), espera);
    }

    celula(&mut p, Weekday::Friday, 2, None);
    assert_eq!(no_hoje(&p, de_manha), [(0, vec![1001], vec![])]);
    Ok(())
}

/// D7: o último bloco de matéria da semana fica sem assunto, e a matéria conta como sem ele.
#[test]
fn bloco_que_o_tempo_livre_esvaziou() -> R {
    let mut p = com(&[(F1, jan(6))])?;
    celula(&mut p, Weekday::Saturday, 1, Some(&Conteudo::Materia(FIS)));
    let sabado = meio_dia(jan(16));
    assert_eq!(no_hoje(&p, sabado), [(1, vec![F1], vec![])]);
    p.tempo_livre_minutos_semana = 150;
    assert_eq!(motor::livres_da_semana(&p, jan(11)), [(jan(16), 1)]);
    assert_eq!(no_hoje(&p, sabado), []);
    celula(&mut p, Weekday::Saturday, 2, Some(&Conteudo::Revisao));
    assert_eq!(no_hoje(&p, sabado), [(2, vec![F1], vec![])]);
    Ok(())
}

#[test]
fn vale_a_materia_da_grade() -> R {
    // com a fila terminada, o bloco continua a receber
    let mut p = com(&[(F1, jan(4)), (Q1, jan(4))])?;
    p.filas.get_mut(&FIS).ok_or("sem Física")?.truncate(1);
    let quarta = jan(13).at(5, 0, 0, 0);
    assert_eq!(no_hoje(&p, quarta), [(1, vec![F1], vec![])]);
    // uma tarefa de Química no bloco de Física
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(Q2),
        parte: 1,
        dia: jan(13),
        bloco: 1,
        minutos: 60,
    }];
    let hoje = motor::hoje(&p, quarta);
    let tarefas: Vec<_> = hoje.blocos[1].tarefas.iter().map(|t| t.assunto.0).collect();
    assert_eq!(tarefas, [Q2]);
    assert_eq!(no_hoje(&p, quarta), [(1, vec![F1], vec![])]);
    Ok(())
}

#[test]
fn so_em_dia_de_estudo() -> R {
    let mut p = com(&[(F1, jan(4))])?;
    // não vence: estaria em toda quarta
    responder(&mut p, F1, VaiRever, jan(13))?;
    let quarta = jan(20);
    let sim = vec![(1, vec![F1], vec![])];
    assert_eq!(no_hoje(&p, meio_dia(quarta)), sim);
    for tipo in [TipoDia::Folga, TipoDia::Simulado] {
        let mut q = p.clone();
        q.dias_especiais = vec![DiaEspecial { dia: quarta, tipo }];
        assert_eq!(no_hoje(&q, meio_dia(quarta)), [], "{tipo:?}");
        // o "Rever de novo" espera
        assert_eq!(no_hoje(&q, meio_dia(jan(25))), sim);
    }
    let mut livre = p.clone();
    livre.dias_ativos.retain(|d| *d != Weekday::Wednesday);
    assert_eq!(no_hoje(&livre, meio_dia(quarta)), []);
    // "Estudar neste dia"
    livre.agendadas = vec![Agendada {
        assunto: AssuntoId(F2),
        parte: 1,
        dia: quarta,
        bloco: 1,
        minutos: 60,
    }];
    let hoje = motor::hoje(&livre, meio_dia(quarta));
    assert_eq!(hoje.situacao, motor::Situacao::DiaDeEstudo);
    assert_eq!(no_hoje(&livre, meio_dia(quarta)), []);
    // reta final e depois da data limite
    assert_eq!(no_hoje(&p, meio_dia(date(2027, 8, 25))), sim);
    for dia in [date(2027, 9, 8), date(2027, 11, 10)] {
        assert_eq!(no_hoje(&p, meio_dia(dia)), [], "{dia}");
    }
    let mut antes = p.clone();
    antes.inicio = jan(25);
    antes.fases[0].inicio = jan(25);
    assert_eq!(no_hoje(&antes, meio_dia(quarta)), []);
    assert_eq!(no_hoje(&antes, meio_dia(jan(25))), sim);

    // a quarta trocada com o domingo, que é livre
    let domingo = jan(24);
    assert_eq!(no_hoje(&p, meio_dia(domingo)), []);
    p.mudancas = vec![MudancaNaGrade::Troca {
        desde: quarta,
        ate: Ate::Dia(domingo),
        a: Weekday::Wednesday,
        b: Weekday::Sunday,
    }];
    assert_eq!(no_hoje(&p, meio_dia(domingo)), sim);
    assert_eq!(no_hoje(&p, meio_dia(quarta)), []);
    assert_eq!(no_hoje(&Plano::default(), meio_dia(quarta)), []);
    Ok(())
}

#[test]
fn materia_apagada_esconde() -> R {
    let p = com(&[(F1, jan(4))])?;
    let mut apagada = p.materias[&FIS].clone();
    apagada.apagada = Some(jan(12));
    let ops = [Operacao::DefinirMateria(FIS, apagada)];
    let sem = aplicar(&p, &ops)?;
    for dia in [13, 15] {
        assert_eq!(no_hoje(&p, meio_dia(jan(dia))).len(), 1);
        assert_eq!(no_hoje(&sem, meio_dia(jan(dia))), []);
    }
    assert!(recusa(&sem, F1, Revisou, jan(13), jan(13)));
    let mut respondida = p.clone();
    responder(&mut respondida, F1, Revisou, jan(13))?;
    let respondida = aplicar(&respondida, &ops)?;
    let desmarcar = revisao::desmarcar(&respondida, AssuntoId(F1), jan(13), jan(13));
    assert!(matches!(desmarcar, Err(Erro::RevisaoMudou)));
    let volta = aplicar(&sem, &[ops[0].inversa(&p)])?;
    assert_eq!(no_hoje(&volta, meio_dia(jan(13))), [(1, vec![F1], vec![])]);
    Ok(())
}

// ---- o modelo inteiro

/// Os 642 assuntos, feitos no dia em que o motor os põe, e 2.000 respostas.
#[test]
fn modelo_inteiro() -> R {
    let mut p: Plano = include_str!("fixtures/enem_medicina.json").parse()?;
    // sem reta final e com folga, para o Hoje mostrar revisões também depois do último assunto
    p.fases.retain(|f| f.tipo == TipoFase::Conteudo);
    p.limite = date(2030, 12, 31);
    p.fases[0].fim = p.limite;
    let feitas = motor::encaixar(&p, p.inicio).tarefas;
    assert_eq!(feitas.len(), 642);
    let ultimo = feitas.iter().map(|t| t.dia).max().ok_or("sem tarefa")?;
    p.feitas = feitas.iter().map(|t| (*t).into()).collect();
    let respostas = feitas.iter().enumerate().flat_map(|(i, t)| {
        [7, 10, 20, 28]
            .into_iter()
            .enumerate()
            .map(move |(k, depois)| RevisaoRespondida {
                assunto: t.assunto,
                dia: t.dia.saturating_add(depois.days()),
                resposta: [Revisou, VaiRever, Dispensou][(i + k) % 3],
            })
    });
    p.revisoes = respostas.take(2_000).collect();
    assert_eq!(p.revisoes.len(), 2_000);

    let mut cheio = p.inicio;
    for dia in p.inicio.series(1.day()).take_while(|d| *d <= ultimo) {
        for b in lembretes::ler(&p, meio_dia(dia)).revisoes {
            cheio = dia;
            // o único bloco de Revisão do modelo é o sábado à Noite
            let de_revisao = (dia.weekday(), b.bloco) == (Weekday::Saturday, 2);
            let cabem = if de_revisao { 5 } else { 2 };
            assert!(b.abertas.len() <= cabem, "{dia}: {b:?}");
        }
    }

    // a melhor de três: a máquina pode estar ocupada
    let levou = (0..3).map(|_| {
        let comeco = Instant::now();
        let lido = lembretes::ler(&p, meio_dia(cheio));
        let levou = comeco.elapsed();
        assert_ne!(lido.revisoes, []);
        levou
    });
    let levou = levou.min();
    println!("ler em {cheio}, com o último em {ultimo}: {levou:?}");
    assert!(levou < Some(Duration::from_millis(100)));

    // parando de estudar por 37 dias
    let depois = ultimo.saturating_add(37.days());
    let mut de_novo = 0;
    for a in p.filas.values().flatten() {
        let mut dele = p.revisoes.iter().filter(|r| r.assunto == a.id);
        let volta = dele.next_back().is_some_and(|r| r.resposta == VaiRever);
        let espera = if volta { DeNovo } else { Nenhuma };
        assert_eq!(revisao::situacao(&p, a.id, depois), espera, "{}", a.nome);
        de_novo += u32::from(volta);
    }
    assert!(de_novo > 100);
    let semana = depois.series(1.day()).take(7);
    let linhas: Vec<_> = semana.flat_map(|dia| abertas(&p, meio_dia(dia))).collect();
    assert!(linhas.len() > 7 && linhas.iter().all(|l| l.de_novo));
    Ok(())
}

// ---- o dia de revisão

/// O sábado 16 fora dos dias de estudo e marcado como dia de revisão.
fn com_dia_de_revisao(feitos: &[(u32, Date)]) -> Result<Plano, Box<dyn Error>> {
    let mut p = com(feitos)?;
    p.dias_ativos.retain(|d| *d != Weekday::Saturday);
    let mudanca = MudancaNaSemana::TipoDoDia {
        dia: jan(16),
        tipo: TipoDia::Revisao,
    };
    let ops = semana::operacoes(&p, &mudanca, meio_dia(jan(11)))?;
    Ok(aplicar(&p, &ops)?)
}

#[test]
fn no_dia_de_revisao_todos_os_blocos_sao_de_revisao() -> R {
    let p = com_dia_de_revisao(&[])?;
    let hoje = motor::hoje(&p, meio_dia(jan(16)));
    assert_eq!(hoje.situacao, motor::Situacao::Revisao);
    let blocos: Vec<_> = hoje
        .blocos
        .iter()
        .map(|b| (b.nome.as_str(), b.revisao))
        .collect();
    assert_eq!(blocos, [("Manhã", true), ("Tarde", true), ("Noite", true)]);
    for b in &hoje.blocos {
        assert!(b.tarefas.is_empty() && b.sem_assuntos.is_empty() && b.atividade.is_none());
    }
    // sem nada a revisar, nenhuma linha
    let lido = lembretes::ler(&p, meio_dia(jan(16)));
    assert!(lido.no_hoje.is_none() && lido.revisoes.is_empty());

    // a tarefa que o "Ficou de ontem" mandou para o dia aparece no bloco dela
    let mut com_presa = p.clone();
    com_presa.agendadas = vec![Agendada {
        assunto: AssuntoId(F1),
        parte: 1,
        dia: jan(16),
        bloco: 1,
        minutos: 60,
    }];
    let blocos = motor::hoje(&com_presa, meio_dia(jan(16))).blocos;
    let tarefas: Vec<_> = blocos.iter().map(|b| b.tarefas.len()).collect();
    assert_eq!(tarefas, [0, 1, 0]);
    assert!(blocos.iter().all(|b| b.revisao));
    Ok(())
}

#[test]
fn no_dia_de_revisao_entram_todas_as_materias() -> R {
    let sabado = jan(16);
    let mut p = com_dia_de_revisao(&[(1001, jan(9)), (F1, jan(8)), (Q1, jan(7)), (B1, jan(7))])?;
    questoes(&mut p, 2);
    // a lista é uma só, no bloco em andamento, no próximo ou no último
    for (hora, bloco) in [(5, 0), (8, 0), (12, 1), (15, 1), (18, 2), (23, 2)] {
        let agora = sabado.at(hora, 0, 0, 0);
        let lido = lembretes::ler(&p, agora);
        let questoes = lido.no_hoje.ok_or("sem questões")?;
        assert_eq!((questoes.bloco, questoes.abertas.len()), (bloco, 2));
        // 5 linhas: duas questões e três assuntos, os que vencem antes
        let espera = [(bloco, vec![Q1, B1, F1], vec![])];
        assert_eq!(no_hoje(&p, agora), espera, "{hora}h");
    }
    // respondida, a próxima entra; e desmarcar devolve
    responder(&mut p, Q1, Revisou, sabado)?;
    let depois = [(1, vec![B1, F1, 1001], vec![Q1])];
    assert_eq!(no_hoje(&p, meio_dia(sabado)), depois);
    responder(&mut p, B1, VaiRever, sabado)?;
    responder(&mut p, F1, Dispensou, sabado)?;
    assert_eq!(no_hoje(&p, meio_dia(sabado))[0].1, [1001]);
    let ops = revisao::desmarcar(&p, AssuntoId(Q1), sabado, sabado)?;
    p = aplicar(&p, &ops)?;
    assert_eq!(no_hoje(&p, meio_dia(sabado))[0].1, [Q1, 1001]);
    Ok(())
}

#[test]
fn a_questao_volta_no_dia_de_revisao() -> R {
    let mut p = com_dia_de_revisao(&[])?;
    celula(&mut p, Weekday::Friday, 2, None);
    let volta = lembretes::volta(&p, jan(5)).ok_or("não volta")?;
    assert_eq!((volta.dia, volta.bloco.as_str()), (jan(16), "Manhã"));
    assert_eq!(lembretes::volta(&p, jan(11)), None, "só naquela data");

    // o sino espera o dia de revisão
    questoes(&mut p, 2);
    let sino = |p: &Plano, dia| lembretes::ler(p, meio_dia(dia)).sino.questoes;
    assert_eq!((sino(&p, jan(13)), sino(&p, jan(16))), (0, 2));
    p.dias_especiais.clear();
    assert_eq!(sino(&p, jan(13)), 2);
    Ok(())
}

/// O dia de revisão não recebe o que ficou aberto.
#[test]
fn o_dia_de_revisao_nao_e_tempo_livre() -> R {
    let mut p = com_dia_de_revisao(&[])?;
    p.dia_resolvido = Some(jan(12));
    let agora = meio_dia(jan(14));
    let tempo_livre = |p: &Plano| ontem::ficou_de_ontem(p, agora).and_then(|f| f.tempo_livre);
    assert_eq!(tempo_livre(&p), Some((jan(17), 0)));
    let erro = dia_livre::ler(&p, jan(16), &[], agora).err();
    assert_eq!(
        format!("{erro:?}"),
        format!("{:?}", Some(Erro::DiaNaoTrocavel(jan(16))))
    );
    let marcado = p.clone();
    p.dias_especiais.clear();
    assert_eq!(tempo_livre(&p), Some((jan(16), 0)));

    // nem quando era o tempo livre que o deixava vazio
    let mut esvaziado = marcado;
    esvaziado.dias_ativos.push(Weekday::Saturday);
    esvaziado.tempo_livre_minutos_semana = 290;
    assert_eq!(tempo_livre(&esvaziado), Some((jan(17), 0)));
    esvaziado.dias_especiais.clear();
    assert_eq!(tempo_livre(&esvaziado), Some((jan(16), 0)));
    Ok(())
}

// ---- sorteio

fn falha(e: impl std::fmt::Debug) -> TestCaseError {
    TestCaseError::fail(format!("{e:?}"))
}

/// Um passo de uma história: o que fazer, com qual linha ou tarefa, e quantos dias passam antes.
type Passo = (u8, usize, i32);

fn abertas(p: &Plano, agora: DateTime) -> Vec<LinhaDeRevisao> {
    let blocos = lembretes::ler(p, agora).revisoes;
    blocos.into_iter().flat_map(|b| b.abertas).collect()
}

/// O lote que a pessoa faria na revisão; `None` se não há o que clicar.
fn responder_sorteado(
    p: &Plano,
    (acao, qual, _): Passo,
    agora: DateTime,
) -> Option<Result<Vec<Operacao>, Erro>> {
    let hoje = agora.date();
    let respostas = [Revisou, VaiRever, Dispensou];
    Some(match acao {
        0..=3 => {
            let linhas = abertas(p, agora);
            let l = linhas.get(qual % linhas.len().max(1))?;
            revisao::responder(p, l.assunto, respostas[qual % 3], hoje, hoje)
        }
        // a tela de ontem, aberta na virada do dia
        4 => {
            let ontem = hoje.saturating_sub(1.day());
            let linhas = abertas(p, ontem.to_datetime(agora.time()));
            let mexido = |l: &&LinhaDeRevisao| {
                let mut dele = p.revisoes.iter().filter(|r| r.assunto == l.assunto);
                !dele.any(|r| r.dia == hoje)
            };
            let linhas: Vec<_> = linhas.iter().filter(mexido).collect();
            let l = linhas.get(qual % linhas.len().max(1))?;
            revisao::responder(p, l.assunto, respostas[qual % 3], ontem, hoje)
        }
        5 => {
            let ontem = hoje.saturating_sub(1.day());
            let recentes: Vec<_> = p.revisoes.iter().filter(|r| r.dia >= ontem).collect();
            let r = recentes.get(qual % recentes.len().max(1))?;
            revisao::desmarcar(p, r.assunto, r.dia, hoje)
        }
        _ => {
            let opcoes: [&[u16]; 5] = [&[], &[1], &[7, 14], &[1, 2, 3, 5, 8, 13], &[7, 30]];
            revisao::definir_intervalos(p, opcoes[qual % opcoes.len()].to_vec())
        }
    })
}

/// Os limites de cada bloco, e cada assunto num lugar só.
fn conferir_blocos(p: &Plano, agora: DateTime) -> Result<(), TestCaseError> {
    let lido = lembretes::ler(p, agora);
    let hoje = motor::hoje(p, agora);
    let questoes = lido.no_hoje.as_ref();
    let a_vista = questoes.map_or(0, |q| q.abertas.len());
    let mut vistos = BTreeSet::new();
    let mut anterior = None;
    for b in &lido.revisoes {
        prop_assert!(anterior < Some(b.bloco), "fora de ordem");
        anterior = Some(b.bloco);
        prop_assert!(!b.abertas.is_empty() || !b.respondidas.is_empty());
        if hoje.blocos[usize::from(b.bloco)].revisao {
            prop_assert!(b.abertas.len() + a_vista <= 5 || b.abertas.is_empty());
            prop_assert!(questoes.is_none_or(|q| q.bloco == b.bloco));
        } else {
            prop_assert!(b.abertas.len() <= 2);
        }
        for l in b.abertas.iter().chain(&b.respondidas) {
            prop_assert!(vistos.insert(l.assunto), "em dois lugares");
            prop_assert_eq!(materia_de(p, l.assunto), Some(l.materia.id));
            let situacao = revisao::situacao(p, l.assunto, agora.date());
            prop_assert_eq!(situacao == Respondida, l.resposta.is_some());
            prop_assert_ne!(situacao, Nenhuma);
        }
    }
    Ok(())
}

proptest! {
    // `HISTORIAS=1000` roda mais; cada processo sorteia as suas
    #![proptest_config(ProptestConfig::with_cases(
        std::env::var("HISTORIAS").ok().and_then(|n| n.parse().ok()).unwrap_or(100)
    ))]

    /// Regra 9 da spec: nada daqui mexe no plano, nem é recusado.
    #[test]
    fn nao_mexe_no_plano(
        s in comum::sorteio(),
        quantas in 0..8u32,
        revisao_na_sexta in any::<bool>(),
        dia_de_revisao in prop::option::of(0..12i32),
        passos in prop::collection::vec((0..10u8, 0..30usize, 0..5i32), 1..24),
    ) {
        let (mut antes, comeco) = s.montar().map_err(|e| falha(e.to_string()))?;
        questoes(&mut antes, quantas);
        if revisao_na_sexta {
            celula(&mut antes, Weekday::Friday, 2, Some(&Conteudo::Revisao));
        }
        if let Some(dias) = dia_de_revisao {
            let dia = comeco.date().saturating_add(dias.days());
            antes.dias_especiais.retain(|e| e.dia != dia);
            antes.dias_especiais.push(DiaEspecial { dia, tipo: TipoDia::Revisao });
            antes.dias_especiais.sort_by_key(|e| e.dia);
        }
        let mut p = antes.clone();
        let mut agora = comeco;
        let mut desfazer: Vec<Operacao> = Vec::new();
        for passo in passos {
            agora = agora.saturating_add(passo.2.days());
            let hoje = agora.date();
            match passo.0 {
                // estudar: nos dois planos, com o mesmo lote
                7 | 8 => {
                    let abertas = motor::hoje(&p, agora).blocos.into_iter().flat_map(|b| b.tarefas);
                    for t in abertas.filter(|t| !t.feita).take(passo.1 % 4) {
                        let t = Tarefa { dia: hoje, bloco: t.bloco, assunto: t.assunto, parte: t.parte };
                        let ops = operacoes::marcar_feita(&p, t, agora);
                        prop_assert_eq!(&ops, &operacoes::marcar_feita(&antes, t, agora));
                        p = aplicar(&p, &ops).map_err(falha)?;
                        antes = aplicar(&antes, &ops).map_err(falha)?;
                    }
                }
                9 => if let Some(op) = desfazer.pop() {
                    p = aplicar(&p, &[op]).map_err(falha)?;
                },
                _ => match responder_sorteado(&p, passo, agora) {
                    None | Some(Err(Erro::LoteVazio)) => {}
                    Some(ops) => {
                        let ops = ops.map_err(falha)?;
                        prop_assert_eq!(ops.len(), 1);
                        desfazer.push(ops[0].inversa(&p));
                        p = aplicar(&p, &ops).map_err(falha)?;
                    }
                },
            }
            conferir_blocos(&p, agora)?;
            prop_assert_eq!(motor::encaixar(&p, hoje), motor::encaixar(&antes, hoje));
            prop_assert_eq!(motor::hoje(&p, agora), motor::hoje(&antes, agora));
            prop_assert_eq!(ontem::ficou_de_ontem(&p, agora), ontem::ficou_de_ontem(&antes, agora));
            prop_assert_eq!(lembretes::ler(&p, agora).sino, lembretes::ler(&antes, agora).sino);
        }
        // tirar o que sobrou, do último para o primeiro, volta ao começo
        while let Some(op) = desfazer.pop() {
            p = aplicar(&p, &[op]).map_err(falha)?;
        }
        // com os dias dourados e o dia respondido
        prop_assert_eq!(p, antes);
    }

    /// Onde o núcleo deixa, marcar o dia de revisão não muda fila, grade nem previsão.
    #[test]
    fn dia_de_revisao_nao_mexe_na_fila(s in comum::sorteio(), livre in 0..900u16, domingo in any::<bool>()) {
        let (mut p, agora) = s.montar().map_err(|e| falha(e.to_string()))?;
        p.tempo_livre_minutos_semana = livre;
        if domingo {
            p.dias_ativos.push(Weekday::Sunday);
            celula(&mut p, Weekday::Sunday, 2, Some(&Conteudo::Materia(FIS)));
        }
        let hoje = agora.date();
        for d in semana::semana(&p, hoje, agora).dias {
            let mudanca = MudancaNaSemana::TipoDoDia { dia: d.dia, tipo: TipoDia::Revisao };
            let ops = semana::operacoes(&p, &mudanca, agora);
            prop_assert_eq!(ops.is_ok(), d.pode_revisar, "{} {:?}", d.dia, ops);
            let Ok(ops) = ops else { continue };
            // a folga que vira revisão muda como ao voltar a normal: compara com ele normal
            let mut normal = p.clone();
            normal.dias_especiais.retain(|e| e.dia != d.dia);
            let marcado = aplicar(&p, &ops).map_err(falha)?;
            prop_assert_eq!(motor::encaixar(&normal, hoje), motor::encaixar(&marcado, hoje));
        }
    }
}
