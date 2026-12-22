//! O "Ficou de ontem" (decisão D4 do plano 3): as tarefas que os dias passados deixaram
//! abertas, o próximo tempo livre, o efeito de cada destino e o lote que resolve.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use bosco_nucleo::modelo::{
    Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, Materia, MateriaId, Plano, Tarefa,
    TipoAssunto, TipoFase,
};
use bosco_nucleo::modelos::dias_padrao;
use bosco_nucleo::ontem::{self, Destino};
use bosco_nucleo::operacoes::Operacao;
use jiff::civil::{Date, Weekday, date, time};

type R = Result<(), Box<dyn Error>>;

const FIS: MateriaId = MateriaId(2);

const SEG: Date = date(2026, 12, 14);
const TER: Date = date(2026, 12, 15);
const QUA: Date = date(2026, 12, 16);
const QUI: Date = date(2026, 12, 17);
const SEX: Date = date(2026, 12, 18);
const SAB: Date = date(2026, 12, 19);
const DOM: Date = date(2026, 12, 20);
const SEG_SEGUINTE: Date = date(2026, 12, 21);

/// `n` blocos de 2 h a partir das 06:00; o bloco `b` é da matéria `b % 3 + 1` todos os dias;
/// estuda de segunda a sábado; cada matéria com `por_materia` assuntos de 1 bloco, com id
/// `materia * 100 + k`; o tempo livre semanal de `livre` minutos.
fn plano(n: u8, por_materia: u32, livre: u16) -> Plano {
    let dias = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];
    let grade = dias
        .iter()
        .flat_map(|d| {
            (0..n).map(|bloco| Celula {
                dia_semana: *d,
                bloco,
                conteudo: Conteudo::Materia(MateriaId(u32::from(bloco % 3) + 1)),
            })
        })
        .collect();
    let blocos = (0..n)
        .zip((6i8..).step_by(2))
        .map(|(b, hora)| Bloco {
            nome: format!("Bloco {b}"),
            inicio: time(hora, 0, 0, 0),
            fim: time(hora + 2, 0, 0, 0),
        })
        .collect();
    let nomes = ["Matemática", "Física", "Biologia"];
    let materias = (1..=3)
        .map(|m| {
            (
                MateriaId(m),
                Materia {
                    nome: nomes[m as usize - 1].into(),
                    icone: String::new(),
                    cor: format!("materia/{m}"),
                },
            )
        })
        .collect();
    let filas = (1..=3)
        .map(|m| {
            let fila = (1..=por_materia)
                .map(|k| Assunto {
                    id: AssuntoId(m * 100 + k),
                    materia: MateriaId(m),
                    nome: format!("Assunto {m}.{k}"),
                    blocos: 1,
                    adiamentos: 0,
                    tipo: TipoAssunto::Aula,
                })
                .collect();
            (MateriaId(m), fila)
        })
        .collect::<BTreeMap<_, _>>();
    Plano {
        nome: "Ontem".into(),
        blocos,
        dias_ativos: dias_padrao(),
        inicio: SEG,
        limite: date(2027, 8, 8),
        fases: vec![Fase {
            nome: String::new(),
            inicio: SEG,
            fim: date(2027, 8, 8),
            tipo: TipoFase::Conteudo,
            grade: Some(grade),
        }],
        materias,
        filas,
        tempo_livre_minutos_semana: livre,
        ..Plano::default()
    }
}

fn tarefa(dia: Date, bloco: u8, assunto: u32) -> Tarefa {
    Tarefa {
        dia,
        bloco,
        assunto: AssuntoId(assunto),
        parte: 1,
    }
}

/// 3 blocos, 4 assuntos por matéria, 2 h de tempo livre (o bloco 2 de sábado fica livre).
/// Na segunda, Matemática (101) e Biologia (301) feitas; Física (201) ficou aberta.
fn segunda_com_fisica_aberta() -> Plano {
    let mut p = plano(3, 4, 120);
    p.feitas = vec![tarefa(SEG, 0, 101), tarefa(SEG, 2, 301)];
    p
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

#[test]
fn tudo_feito_nao_abre() {
    let mut p = plano(3, 4, 120);
    p.feitas = vec![
        tarefa(SEG, 0, 101),
        tarefa(SEG, 1, 201),
        tarefa(SEG, 2, 301),
    ];
    assert_eq!(ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)), None);
}

#[test]
fn uma_aberta() -> R {
    let mut p = segunda_com_fisica_aberta();
    // o que é feito hoje não muda o que ontem deixou aberto
    p.feitas.push(tarefa(TER, 2, 302));
    let f = ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(f.dia, SEG);
    assert_eq!(f.tempo_livre, Some((SAB, 2)));
    assert_eq!(f.blocos, vec!["Bloco 0", "Bloco 1", "Bloco 2"]);
    assert_eq!(f.tarefas.len(), 1);
    let a = &f.tarefas[0];
    assert_eq!(a.tarefa, tarefa(SEG, 1, 201));
    assert_eq!(a.nome, "Assunto 2.1");
    assert_eq!(a.materia, "Física");
    assert_eq!(a.materia_cor, "materia/2");
    assert_eq!(a.minutos, 120);
    assert_eq!(a.padrao, Destino::TempoLivre);
    Ok(())
}

#[test]
fn sem_tempo_livre() -> R {
    // tempo livre 0, mas domingo não é dia de estudo: vale o primeiro bloco dele
    let mut p = segunda_com_fisica_aberta();
    p.tempo_livre_minutos_semana = 0;
    let f = ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(f.tempo_livre, Some((DOM, 0)));

    // e estudando todos os dias até a data limite, não há tempo livre nenhum
    p.dias_ativos.push(Weekday::Sunday);
    let f = ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(f.tempo_livre, None);
    assert_eq!(f.tarefas[0].padrao, Destino::FilaAnda);
    Ok(())
}

#[test]
fn efeitos() {
    let p = segunda_com_fisica_aberta();
    let fisica = tarefa(SEG, 1, 201);
    // feita, Física iria 202 ter, 203 qua, 204 qui; a fila anda: 201 ter ... 204 sex
    let e = ontem::efeito(&p, &[(fisica, Destino::FilaAnda)], TER.at(7, 0, 0, 0));
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].materia, FIS);
    assert_eq!(e[0].nome, "Física");
    assert_eq!(e[0].dias, 1);
    assert_eq!(e[0].termina, Some(SEX));
    for destino in [
        Destino::TempoLivre,
        // o bloco de Matemática na quinta: tarefa a mais, a fila de Física não muda
        Destino::Dia { dia: QUI, bloco: 0 },
    ] {
        let e = ontem::efeito(&p, &[(fisica, destino)], TER.at(7, 0, 0, 0));
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].dias, 0, "{destino:?}");
        assert_eq!(e[0].termina, Some(QUI));
    }
}

#[test]
fn varios_dias() -> R {
    let mut p = plano(3, 4, 120);
    p.dia_resolvido = Some(SEX);
    let f = ontem::ficou_de_ontem(&p, SEG_SEGUINTE.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    // sábado: Matemática e Física (o bloco 2 é tempo livre); domingo é livre; sexta já foi
    assert_eq!(f.dia, SAB);
    let onde: Vec<_> = f
        .tarefas
        .iter()
        .map(|a| (a.tarefa.dia, a.tarefa.bloco))
        .collect();
    assert_eq!(onde, [(SAB, 0), (SAB, 1)]);
    Ok(())
}

#[test]
fn sete_dias_quarenta_tarefas() -> R {
    // 7 blocos de 2 h, seg a sáb = 42 células; 4 h de tempo livre tiram as 2 últimas de sábado
    let mut p = plano(7, 20, 240);
    p.dia_resolvido = Some(date(2026, 12, 13));
    let f = ontem::ficou_de_ontem(&p, SEG_SEGUINTE.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(f.tarefas.len(), 40);
    assert_eq!(f.dia, SAB);
    let ordem: Vec<_> = f.tarefas.iter().map(|a| a.tarefa).collect();
    let mut ordenada = ordem.clone();
    ordenada.sort();
    assert_eq!(ordem, ordenada);
    // cada parte uma vez só: a aberta de segunda não reaparece na terça
    let partes: BTreeSet<_> = ordem.iter().map(|t| (t.assunto, t.parte)).collect();
    assert_eq!(partes.len(), 40);
    assert_eq!(f.tempo_livre, Some((date(2026, 12, 26), 5)));

    let escolhas: Vec<_> = ordem.iter().map(|t| (*t, Destino::TempoLivre)).collect();
    let ops = ontem::resolver(&p, &escolhas, SEG_SEGUINTE.at(7, 0, 0, 0))?;
    assert_eq!(ops.len(), 41);
    assert_eq!(ops.last(), Some(&Operacao::DefinirDiaResolvido(Some(DOM))));
    let mut depois = p.clone();
    aplicar(&mut depois, &ops)?;
    assert_eq!(depois.agendadas.len(), 40);
    assert_eq!(
        ontem::ficou_de_ontem(&depois, SEG_SEGUINTE.at(7, 0, 0, 0)),
        None
    );
    Ok(())
}

#[test]
fn dia_escolhido_cheio() {
    let p = segunda_com_fisica_aberta();
    assert!(ontem::bloco_cheio(&p, QUA, 0));
    assert!(!ontem::bloco_cheio(&p, SAB, 2));
}

#[test]
fn fechar_no_x_e_desfazer() -> R {
    let p = segunda_com_fisica_aberta();
    let antes = ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0));
    assert!(antes.is_some());
    let ops = ontem::resolver(
        &p,
        &[(tarefa(SEG, 1, 201), Destino::FilaAnda)],
        TER.at(7, 0, 0, 0),
    )?;
    assert_eq!(ops, [Operacao::DefinirDiaResolvido(Some(SEG))]);
    let mut depois = p.clone();
    let inversas = aplicar(&mut depois, &ops)?;
    assert_eq!(ontem::ficou_de_ontem(&depois, TER.at(7, 0, 0, 0)), None);
    aplicar(&mut depois, &inversas)?;
    assert_eq!(depois, p);
    assert_eq!(ontem::ficou_de_ontem(&depois, TER.at(7, 0, 0, 0)), antes);
    Ok(())
}

#[test]
fn aberta_agendada_sai_da_agenda() -> R {
    // a aberta que já era agendada (o Desfazer do arrasto) sai da agenda antes de ir ao destino
    let mut p = segunda_com_fisica_aberta();
    let presa = bosco_nucleo::modelo::Agendada {
        assunto: AssuntoId(202),
        parte: 1,
        dia: SEG,
        bloco: 2,
    };
    p.agendadas.push(presa);
    let f = ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(f.tarefas.len(), 2);
    let t = tarefa(SEG, 2, 202);
    let ops = ontem::resolver(
        &p,
        &[(t, Destino::Dia { dia: QUA, bloco: 1 })],
        TER.at(7, 0, 0, 0),
    )?;
    let novo = bosco_nucleo::modelo::Agendada {
        dia: QUA,
        bloco: 1,
        ..presa
    };
    assert_eq!(
        ops,
        [
            Operacao::Desagendar(presa),
            Operacao::Agendar(novo),
            Operacao::DefinirDiaResolvido(Some(SEG)),
        ]
    );
    // no tempo livre (sábado, bloco 2) e com a fila andando; desfeito, a agendada volta igual
    let no_sabado = bosco_nucleo::modelo::Agendada {
        dia: SAB,
        bloco: 2,
        ..presa
    };
    for (destino, esperado) in [
        (Destino::TempoLivre, vec![no_sabado]),
        (Destino::FilaAnda, vec![]),
    ] {
        let ops = ontem::resolver(&p, &[(t, destino)], TER.at(7, 0, 0, 0))?;
        assert_eq!(ops[0], Operacao::Desagendar(presa));
        let mut depois = p.clone();
        let inversas = aplicar(&mut depois, &ops)?;
        assert_eq!(depois.agendadas, esperado, "{destino:?}");
        aplicar(&mut depois, &inversas)?;
        assert_eq!(depois, p);
        assert_eq!(depois.agendadas, [presa]);
    }
    Ok(())
}

#[test]
fn tempo_livre_de_hoje_que_acabou() -> R {
    // estudando todos os dias, o tempo livre é o bloco 2 (10:00–12:00) de domingo
    let mut p = plano(3, 4, 120);
    p.dias_ativos.push(Weekday::Sunday);
    p.dia_resolvido = Some(SEX);
    let cedo = ontem::ficou_de_ontem(&p, DOM.at(9, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(cedo.tempo_livre, Some((DOM, 2)));
    // às 20:00 ele já acabou: vale o do domingo seguinte, e o lote agenda lá
    let noite = DOM.at(20, 0, 0, 0);
    let tarde = ontem::ficou_de_ontem(&p, noite).ok_or("devia abrir")?;
    let seguinte = date(2026, 12, 27);
    assert_eq!(tarde.tempo_livre, Some((seguinte, 2)));
    let t = tarde.tarefas[0].tarefa;
    let ops = ontem::resolver(&p, &[(t, Destino::TempoLivre)], noite)?;
    assert_eq!(
        ops[0],
        Operacao::Agendar(bosco_nucleo::modelo::Agendada {
            assunto: t.assunto,
            parte: t.parte,
            dia: seguinte,
            bloco: 2,
        })
    );
    Ok(())
}

#[test]
fn dia_fora_do_plano() -> R {
    let p = segunda_com_fisica_aberta();
    let t = tarefa(SEG, 1, 201);
    for dia in [SEG, date(2027, 8, 9)] {
        let r = ontem::resolver(
            &p,
            &[(t, Destino::Dia { dia, bloco: 0 })],
            TER.at(7, 0, 0, 0),
        );
        assert!(r.is_err(), "{dia}");
    }
    let ops = ontem::resolver(
        &p,
        &[(t, Destino::Dia { dia: TER, bloco: 2 })],
        TER.at(7, 0, 0, 0),
    )?;
    assert_eq!(ops.len(), 2);
    Ok(())
}
