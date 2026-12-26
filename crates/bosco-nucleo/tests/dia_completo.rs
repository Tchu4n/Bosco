//! O dia completo (decisão D6 do plano 3): a marcação que fecha o dia doura, e desmarcar ou
//! desfazer tira.

use std::error::Error;

use bosco_nucleo::exemplo;
use bosco_nucleo::modelo::{AssuntoId, Feita, Plano, Tarefa};
use bosco_nucleo::motor::{self, EstadoTarefa};
use bosco_nucleo::operacoes::{self, Operacao};
use jiff::civil::{DateTime, date, datetime};

type R = Result<(), Box<dyn Error>>;

const SEG: jiff::civil::Date = date(2026, 12, 21);

fn exemplo_pronto() -> Result<Plano, Box<dyn Error>> {
    let mut estado = Plano::default();
    for op in exemplo::operacoes() {
        op.aplicar(&mut estado)?;
    }
    // o domingo 20/12 já foi resolvido: o lote de marcar não leva `DefinirDiaResolvido`
    estado.dia_resolvido = Some(date(2026, 12, 20));
    Ok(estado)
}

/// Segunda 21/12: Matemática (assunto 1) de manhã e Biologia (assunto 5) à noite.
fn manha() -> Tarefa {
    Tarefa {
        dia: SEG,
        bloco: 0,
        assunto: AssuntoId(1),
        parte: 1,
    }
}

fn noite() -> Tarefa {
    Tarefa {
        dia: SEG,
        bloco: 2,
        assunto: AssuntoId(5),
        parte: 1,
    }
}

/// A feita com os minutos do bloco para o qual foi planejada.
fn com(tarefa: Tarefa, minutos: u16) -> Feita {
    Feita { tarefa, minutos }
}

fn aplicar(plano: &mut Plano, ops: &[Operacao]) -> Result<Vec<Operacao>, Box<dyn Error>> {
    let mut inversas = Vec::new();
    for op in ops {
        inversas.push(op.inversa(plano));
        op.aplicar(plano)?;
    }
    inversas.reverse();
    Ok(inversas)
}

fn cedo() -> DateTime {
    datetime(2026, 12, 21, 7, 0, 0, 0)
}

#[test]
fn ultima_feita_doura() -> R {
    let mut p = exemplo_pronto()?;
    let primeira = operacoes::marcar_feita(&p, manha(), cedo());
    assert_eq!(primeira, vec![Operacao::MarcarFeita(com(manha(), 290))]);
    aplicar(&mut p, &primeira)?;
    assert!(!motor::hoje(&p, cedo()).dia_completo);

    let ultima = operacoes::marcar_feita(&p, noite(), cedo());
    assert_eq!(
        ultima,
        vec![
            Operacao::MarcarFeita(com(noite(), 120)),
            Operacao::MarcarDiaCompleto(SEG)
        ]
    );
    aplicar(&mut p, &ultima)?;
    assert!(motor::hoje(&p, cedo()).dia_completo);
    Ok(())
}

#[test]
fn atrasada_conta() -> R {
    let mut p = exemplo_pronto()?;
    // 15:00: a Matemática da manhã ficou aberta e aparece Atrasada na tarde
    let tarde = datetime(2026, 12, 21, 15, 0, 0, 0);
    let h = motor::hoje(&p, tarde);
    let atrasada = h
        .blocos
        .iter()
        .flat_map(|b| &b.tarefas)
        .find(|t| t.estado == EstadoTarefa::Atrasada)
        .ok_or("sem atrasada")?;
    let da_tarde = Tarefa {
        dia: SEG,
        bloco: atrasada.bloco,
        assunto: atrasada.assunto,
        parte: atrasada.parte,
    };

    let ops = operacoes::marcar_feita(&p, noite(), tarde);
    assert_eq!(ops, vec![Operacao::MarcarFeita(com(noite(), 120))]);
    aplicar(&mut p, &ops)?;

    let ops = operacoes::marcar_feita(&p, da_tarde, tarde);
    assert_eq!(
        ops,
        vec![
            Operacao::MarcarFeita(com(da_tarde, 290)),
            Operacao::MarcarDiaCompleto(SEG)
        ]
    );
    Ok(())
}

#[test]
fn desmarcar_tira() -> R {
    let mut p = exemplo_pronto()?;
    for t in [manha(), noite()] {
        let ops = operacoes::marcar_feita(&p, t, cedo());
        aplicar(&mut p, &ops)?;
    }
    assert_eq!(p.dias_completos, vec![SEG]);

    let ops = operacoes::desmarcar_feita(&p, noite(), cedo());
    assert_eq!(
        ops,
        vec![
            Operacao::DesmarcarFeita(noite().into()),
            Operacao::DesmarcarDiaCompleto(SEG)
        ]
    );
    aplicar(&mut p, &ops)?;
    assert_eq!(p.dias_completos, Vec::<jiff::civil::Date>::new());
    assert!(!motor::hoje(&p, cedo()).dia_completo);

    // sem dourado, desmarcar é só desmarcar
    let ops = operacoes::desmarcar_feita(&p, manha(), cedo());
    assert_eq!(ops, vec![Operacao::DesmarcarFeita(manha().into())]);
    Ok(())
}

#[test]
fn desfazer_tira() -> R {
    let mut p = exemplo_pronto()?;
    let ops = operacoes::marcar_feita(&p, manha(), cedo());
    aplicar(&mut p, &ops)?;
    let antes = p.clone();

    let ops = operacoes::marcar_feita(&p, noite(), cedo());
    let inversas = aplicar(&mut p, &ops)?;
    assert_eq!(p.dias_completos, vec![SEG]);

    for op in &inversas {
        op.aplicar(&mut p)?;
    }
    assert_eq!(p, antes);
    Ok(())
}

#[test]
fn domingo_nunca_doura() -> R {
    let p = exemplo_pronto()?;
    let domingo = date(2026, 12, 27);
    let t = Tarefa {
        dia: domingo,
        bloco: 0,
        assunto: AssuntoId(1),
        parte: 1,
    };
    let ops = operacoes::marcar_feita(&p, t, datetime(2026, 12, 27, 8, 0, 0, 0));
    // fora do Hoje (a fila mudou antes do clique), guarda a duração do bloco
    assert_eq!(ops, vec![Operacao::MarcarFeita(com(t, 290))]);
    Ok(())
}

#[test]
fn prender_no_bloco_agenda_e_troca_a_agendada_antiga() -> R {
    let mut p = exemplo_pronto()?;
    let ops = operacoes::prender_no_bloco(&p, manha());
    // guarda a duração do bloco de origem, a Manhã (290 min), para a qual foi planejada
    assert!(
        matches!(ops.as_slice(), [Operacao::Agendar(a)] if (a.dia, a.bloco, a.minutos) == (SEG, 0, 290))
    );
    aplicar(&mut p, &ops)?;
    // prender de novo, agora em outro bloco: a antiga sai no mesmo lote
    let mut outra = manha();
    outra.bloco = 1;
    let ops = operacoes::prender_no_bloco(&p, outra);
    assert_eq!(ops.len(), 2);
    aplicar(&mut p, &ops)?;
    assert_eq!(p.agendadas.len(), 1);
    assert_eq!(p.agendadas[0].bloco, 1);
    Ok(())
}

#[test]
fn desmarcar_tarefa_de_outro_dia_mantem_hoje_dourado() -> R {
    let mut p = exemplo_pronto()?;
    p.dias_completos = vec![SEG];
    let de_ontem = Tarefa {
        dia: date(2026, 12, 20),
        ..manha()
    };
    let ops = operacoes::desmarcar_feita(&p, de_ontem, cedo());
    assert_eq!(ops, vec![Operacao::DesmarcarFeita(de_ontem.into())]);
    Ok(())
}
