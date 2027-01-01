//! O "Ficou de ontem" (decisão D4 do plano 3): as tarefas que os dias passados deixaram
//! abertas, o próximo tempo livre, o efeito de cada destino e o lote que resolve.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Agendada, Assunto, AssuntoId, Ate, Bloco, Celula, Conteudo, DiaEspecial, Fase, Linha, Materia,
    MateriaId, MudancaNaGrade, Plano, Tarefa, TipoAssunto, TipoDia, TipoFase,
};
use bosco_nucleo::modelos::dias_padrao;
use bosco_nucleo::motor;
use bosco_nucleo::ontem::{self, Destino};
use bosco_nucleo::operacoes::{self, Operacao};
use bosco_nucleo::semana::semana as ver_semana;
use jiff::civil::{Date, DateTime, Weekday, date, time};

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
                    apagada: None,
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
    p.feitas = [tarefa(SEG, 0, 101), tarefa(SEG, 2, 301)]
        .map(Into::into)
        .to_vec();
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
    p.feitas = [
        tarefa(SEG, 0, 101),
        tarefa(SEG, 1, 201),
        tarefa(SEG, 2, 301),
    ]
    .map(Into::into)
    .to_vec();
    assert_eq!(ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)), None);
}

#[test]
fn uma_aberta() -> R {
    let mut p = segunda_com_fisica_aberta();
    // o que é feito hoje não muda o que ontem deixou aberto
    p.feitas.push(tarefa(TER, 2, 302).into());
    let f = ontem::ficou_de_ontem(&p, TER.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(f.dia, SEG);
    assert_eq!(f.tempo_livre, Some((SAB, 2)));
    assert_eq!(f.blocos[0].nomes, ["Bloco 0", "Bloco 1", "Bloco 2"]);
    assert_eq!((f.blocos.len(), f.blocos[0].desde), (1, TER));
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
fn efeitos() -> R {
    let p = segunda_com_fisica_aberta();
    let fisica = tarefa(SEG, 1, 201);
    // feita, Física iria 202 ter, 203 qua, 204 qui; a fila anda: 201 ter ... 204 sex
    let e = ontem::efeito(&p, &[(fisica, Destino::FilaAnda)], TER.at(7, 0, 0, 0))?.efeitos;
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].materia, FIS);
    assert_eq!(e[0].nome, "Física");
    assert_eq!(e[0].dias, 1);
    assert_eq!(e[0].termina, Some(SEX));
    for (destino, dias, termina) in [
        // o tempo livre é no sábado, depois do fim da fila, na quinta
        (Destino::TempoLivre, 2, SAB),
        // o bloco de Matemática na quinta: tarefa a mais, a fila de Física não muda
        (Destino::Dia { dia: QUI, bloco: 0 }, 0, QUI),
    ] {
        let e = ontem::efeito(&p, &[(fisica, destino)], TER.at(7, 0, 0, 0))?.efeitos;
        assert_eq!(e.len(), 1);
        assert_eq!(
            (e[0].dias, e[0].termina),
            (dias, Some(termina)),
            "{destino:?}"
        );
    }
    Ok(())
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
        minutos: 0,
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
    // a presa antiga (minutos 0) conta o bloco em que estava (2 h); a nova grava isso
    let novo = bosco_nucleo::modelo::Agendada {
        dia: QUA,
        bloco: 1,
        minutos: 120,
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
        minutos: 120,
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
            minutos: 120,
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

/// Estuda de segunda a sexta e faz tudo; a fila de Física está vazia. No sábado ela cola
/// assuntos de Física (o lote de `Banco::colar_assuntos`). Na segunda seguinte nada ficou
/// aberto: os assuntos novos não existiam nos dias que passaram.
#[test]
fn assunto_criado_depois_nao_abre_dia_passado() -> R {
    let mut p = plano(3, 6, 0);
    p.dias_ativos.retain(|d| *d != Weekday::Saturday);
    p.filas.insert(FIS, Vec::new());
    p.dia_resolvido = Some(date(2026, 12, 13));
    for dia in [SEG, TER, QUA, QUI, SEX] {
        let agora = dia.at(7, 0, 0, 0);
        let abertas: Vec<Tarefa> = motor::hoje(&p, agora)
            .blocos
            .iter()
            .flat_map(|b| &b.tarefas)
            .filter(|t| !t.feita)
            .map(|t| Tarefa {
                dia,
                bloco: t.bloco,
                assunto: t.assunto,
                parte: t.parte,
            })
            .collect();
        assert_ne!(abertas, []);
        for t in abertas {
            let ops = operacoes::marcar_feita(&p, t, agora);
            aplicar(&mut p, &ops)?;
        }
    }
    // marcar já fechou os dias anteriores, sem nada aberto
    assert_eq!(p.dia_resolvido, Some(QUI));

    let sabado = SAB.at(10, 0, 0, 0);
    let mut ops = operacoes::assuntos_colados(&p, FIS, "F1\nF2\nF3", TipoAssunto::Aula, 1)?;
    ops.extend(ontem::dias_sem_aberta(&p, sabado));
    aplicar(&mut p, &ops)?;
    assert_eq!(p.dia_resolvido, Some(SEX));

    assert_eq!(ontem::ficou_de_ontem(&p, SEG_SEGUINTE.at(7, 0, 0, 0)), None);
    Ok(())
}

/// Semanas sem abrir o app: a janela refaz só os últimos 14 dias, não o intervalo inteiro.
#[test]
fn intervalo_refeito_tem_teto() -> R {
    let mut p = plano(3, 40, 0);
    p.dia_resolvido = Some(date(2026, 12, 13));
    let f = ontem::ficou_de_ontem(&p, date(2027, 1, 20).at(7, 0, 0, 0)).ok_or("devia abrir")?;
    assert_eq!(
        f.tarefas.first().map(|a| a.tarefa.dia),
        Some(date(2027, 1, 6))
    );
    assert_eq!(f.dia, date(2027, 1, 19));
    Ok(())
}

/// "Num dia que eu escolher" com hoje: um bloco que já acabou não serve. O núcleo diz quais
/// são (para a tela desabilitar) e recusa no `resolver` e no `efeito`.
#[test]
fn dia_de_hoje_com_bloco_que_acabou() -> R {
    let p = segunda_com_fisica_aberta();
    // blocos 06–08, 08–10 e 10–12: às 10:30 de terça os dois primeiros acabaram
    let agora = TER.at(10, 30, 0, 0);
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    assert_eq!(f.blocos_acabados, [0, 1]);
    let fisica = tarefa(SEG, 1, 201);
    let acabou = [(fisica, Destino::Dia { dia: TER, bloco: 1 })];
    assert!(matches!(
        ontem::resolver(&p, &acabou, agora),
        Err(Erro::BlocoJaAcabou(1))
    ));
    assert!(matches!(
        ontem::efeito(&p, &acabou, agora),
        Err(Erro::BlocoJaAcabou(1))
    ));
    let serve = [(fisica, Destino::Dia { dia: TER, bloco: 2 })];
    assert!(ontem::resolver(&p, &serve, agora).is_ok());
    assert_eq!(ontem::efeito(&p, &serve, agora)?.efeitos.len(), 1);
    // amanhã, o mesmo bloco serve
    let amanha = [(fisica, Destino::Dia { dia: QUA, bloco: 0 })];
    assert!(ontem::resolver(&p, &amanha, agora).is_ok());
    Ok(())
}

/// Item 4 (decisão do dono, 2026-12-22): uma semana fora, 7 blocos de 2 h todos os dias e 4 h
/// de tempo livre (os blocos 5 e 6 do domingo). Só o que cabe no tempo livre da semana vem
/// marcado "No próximo tempo livre", espalhado pelos blocos livres; o resto, "A fila anda".
#[test]
fn tempo_livre_recebe_so_o_que_cabe() -> R {
    let mut p = plano(7, 20, 240);
    p.dias_ativos.push(Weekday::Sunday);
    p.dia_resolvido = Some(date(2026, 12, 13));
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let domingo = date(2026, 12, 27);
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    assert!(f.tarefas.len() >= 40);
    assert_eq!(f.tempo_livre, Some((domingo, 5)));
    assert_eq!(f.limite, p.limite);
    let padroes: Vec<_> = f.tarefas.iter().map(|a| a.padrao).collect();
    assert_eq!(padroes[..2], [Destino::TempoLivre, Destino::TempoLivre]);
    assert!(padroes[2..].iter().all(|d| *d == Destino::FilaAnda));
    assert_eq!(f.tarefas[0].tempo_livre, Some((domingo, 5)));
    assert_eq!(f.tarefas[1].tempo_livre, Some((domingo, 6)));
    // a que não cabe, se ela escolher o tempo livre, vai para o último bloco livre da semana
    assert_eq!(f.tarefas[2].tempo_livre, Some((domingo, 6)));

    let mut escolhas: Vec<_> = f.tarefas.iter().map(|a| (a.tarefa, a.padrao)).collect();
    escolhas[2].1 = Destino::TempoLivre;
    let ops = ontem::resolver(&p, &escolhas, agora)?;
    let agendadas: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            Operacao::Agendar(a) => Some((a.assunto, a.dia, a.bloco)),
            _ => None,
        })
        .collect();
    let id = |i: usize| f.tarefas[i].tarefa.assunto;
    assert_eq!(
        agendadas,
        [
            (id(0), domingo, 5),
            (id(1), domingo, 6),
            (id(2), domingo, 6)
        ]
    );
    Ok(())
}

/// Quando a escolha faz uma matéria terminar depois da data limite, o efeito diz.
#[test]
fn efeito_avisa_quando_passa_do_limite() -> R {
    let mut p = segunda_com_fisica_aberta();
    let fisica = tarefa(SEG, 1, 201);
    let e = ontem::efeito(&p, &[(fisica, Destino::FilaAnda)], TER.at(7, 0, 0, 0))?.efeitos;
    assert!(!e[0].passa_do_limite);
    // a fila anda: Física termina na sexta, depois da quinta
    p.limite = QUI;
    let e = ontem::efeito(&p, &[(fisica, Destino::FilaAnda)], TER.at(7, 0, 0, 0))?.efeitos;
    assert_eq!(e[0].termina, Some(SEX));
    assert!(e[0].passa_do_limite);
    Ok(())
}

/// O plano do item 4: 7 blocos de 2 h todos os dias, 4 h livres (domingo 27, blocos 5 e 6),
/// uma semana sem responder.
fn semana_fora() -> Plano {
    let mut p = plano(7, 20, 240);
    p.dias_ativos.push(Weekday::Sunday);
    p.dia_resolvido = Some(date(2026, 12, 13));
    p
}

fn agendadas_do_lote(ops: &[Operacao]) -> Vec<(AssuntoId, Date, u8)> {
    ops.iter()
        .filter_map(|op| match op {
            Operacao::Agendar(a) => Some((a.assunto, a.dia, a.bloco)),
            _ => None,
        })
        .collect()
}

/// Um bloco livre que já tem tarefa presa (de fora desta janela) não recebe mais nada; e a
/// janela do dia seguinte não enche de novo os blocos que a de ontem encheu.
#[test]
fn tempo_livre_ja_ocupado_nao_recebe_de_novo() -> R {
    let domingo = date(2026, 12, 27);
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let mut p = semana_fora();
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: AssuntoId(320),
        parte: 1,
        dia: domingo,
        bloco: 5,
        minutos: 0,
    });
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    assert!(f.tarefas.iter().all(|a| a.tarefa.assunto != AssuntoId(320)));
    let padroes: Vec<_> = f.tarefas.iter().map(|a| a.padrao).collect();
    assert_eq!(padroes[0], Destino::TempoLivre);
    assert!(padroes[1..].iter().all(|d| *d == Destino::FilaAnda));
    assert_eq!(f.tarefas[0].tempo_livre, Some((domingo, 6)));

    // segunda: responde com o que veio marcado; terça, a nova janela não tem tempo livre sobrando
    let mut p = semana_fora();
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let escolhas: Vec<_> = f.tarefas.iter().map(|a| (a.tarefa, a.padrao)).collect();
    let ops = ontem::resolver(&p, &escolhas, agora)?;
    aplicar(&mut p, &ops)?;
    let terca = date(2026, 12, 22).at(7, 0, 0, 0);
    let f = ontem::ficou_de_ontem(&p, terca).ok_or("devia abrir")?;
    assert_eq!(f.dia, SEG_SEGUINTE);
    assert!(f.tarefas.iter().all(|a| a.padrao == Destino::FilaAnda));
    Ok(())
}

/// Só as escolhas "No próximo tempo livre" ocupam o tempo livre: a que cabia e passou para "A
/// fila anda" solta o lugar para a que não cabia e foi escolhida à mão.
#[test]
fn fila_anda_solta_o_lugar_no_tempo_livre() -> R {
    let domingo = date(2026, 12, 27);
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let p = semana_fora();
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let mut escolhas: Vec<_> = f.tarefas.iter().map(|a| (a.tarefa, a.padrao)).collect();
    escolhas[0].1 = Destino::FilaAnda;
    escolhas[2].1 = Destino::TempoLivre;
    let id = |i: usize| f.tarefas[i].tarefa.assunto;
    assert_eq!(
        agendadas_do_lote(&ontem::resolver(&p, &escolhas, agora)?),
        [(id(1), domingo, 5), (id(2), domingo, 6)]
    );
    Ok(())
}

/// Um bloco livre de 4 h que já tem uma tarefa presa de 2 h recebe só mais 2 h; o `resolver`
/// grava os minutos planejados da tarefa na agendada.
#[test]
fn tempo_livre_pela_metade_recebe_o_que_ainda_cabe() -> R {
    let domingo = date(2026, 12, 27);
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let mut p = semana_fora();
    // o último bloco vai até as 22:00 (4 h): sozinho ele já soma as 4 h livres da semana
    p.blocos[6].fim = time(22, 0, 0, 0);
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let livres: Vec<_> = f
        .tarefas
        .iter()
        .filter(|a| a.padrao == Destino::TempoLivre)
        .collect();
    assert_eq!(livres.len(), 2);
    assert!(
        livres
            .iter()
            .all(|a| a.minutos == 120 && a.tempo_livre == Some((domingo, 6)))
    );

    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: AssuntoId(320),
        parte: 1,
        dia: domingo,
        bloco: 6,
        minutos: 120,
    });
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let padroes: Vec<_> = f.tarefas.iter().map(|a| a.padrao).collect();
    assert_eq!(padroes[0], Destino::TempoLivre);
    assert!(padroes[1..].iter().all(|d| *d == Destino::FilaAnda));
    let escolhas: Vec<_> = f.tarefas.iter().map(|a| (a.tarefa, a.padrao)).collect();
    let ops = ontem::resolver(&p, &escolhas, agora)?;
    assert!(ops.iter().any(|op| matches!(op,
        Operacao::Agendar(a) if a.assunto == f.tarefas[0].tarefa.assunto
            && (a.dia, a.bloco, a.minutos) == (domingo, 6, 120))));
    Ok(())
}

#[test]
fn sem_tempo_livre_o_tempo_livre_volta_para_a_fila() -> R {
    let mut p = segunda_com_fisica_aberta();
    p.tempo_livre_minutos_semana = 0;
    p.dias_ativos.push(Weekday::Sunday); // estuda todo dia: nenhum tempo livre até o limite
    let agora = TER.at(7, 0, 0, 0);
    let ops = ontem::resolver(&p, &[(tarefa(SEG, 1, 201), Destino::TempoLivre)], agora)?;
    assert_eq!(ops, vec![Operacao::DefinirDiaResolvido(Some(SEG))]);
    Ok(())
}

#[test]
fn dia_no_bloco_da_propria_materia_empurra_a_fila() -> R {
    let p = segunda_com_fisica_aberta();
    let fisica = tarefa(SEG, 1, 201);
    // quinta, bloco 1 é de Física: a agendada ocupa a célula e a fila anda um bloco
    let destino = Destino::Dia { dia: QUI, bloco: 1 };
    let e = ontem::efeito(&p, &[(fisica, destino)], TER.at(7, 0, 0, 0))?.efeitos;
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].dias, 1);
    assert_eq!(e[0].termina, Some(SEX));
    Ok(())
}

#[test]
fn feita_hoje_sai_do_ficou_de_ontem_sem_mexer_no_resto() -> R {
    let mut p = plano(3, 4, 120);
    p.feitas = vec![tarefa(SEG, 0, 101).into()];
    let agora = TER.at(7, 0, 0, 0);
    let antes = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let abertas: Vec<_> = antes.tarefas.iter().map(|a| a.tarefa).collect();
    assert_eq!(abertas, vec![tarefa(SEG, 1, 201), tarefa(SEG, 2, 301)]);

    // a Física de ontem, feita hoje
    p.feitas.push(tarefa(TER, 1, 201).into());
    let depois = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let abertas: Vec<_> = depois.tarefas.iter().map(|a| a.tarefa).collect();
    assert_eq!(abertas, vec![tarefa(SEG, 2, 301)]);
    assert_eq!(depois.dia, antes.dia);
    assert_eq!(depois.tempo_livre, antes.tempo_livre);
    Ok(())
}

/// O uso do tempo livre da semana: os minutos da tarefa (70, presa) e o que já ocupa o bloco.
#[test]
fn efeito_diz_quanto_do_tempo_livre_gasta() -> R {
    let domingo = date(2026, 12, 27);
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let mut p = semana_fora();
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let t = f.tarefas[0].tarefa;
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: t.assunto,
        parte: t.parte,
        dia: t.dia,
        bloco: t.bloco,
        minutos: 70,
    });
    let uso = |p: &Plano, d| -> Result<_, Box<dyn Error>> {
        Ok(ontem::efeito(p, &[(t, d)], agora)?.tempo_livre)
    };
    // 70 de 240: sobram 170
    let esperado = |usados| {
        Some(ontem::UsoDoTempoLivre {
            escolhidos: usados,
            ja_ocupados: 0,
            total: 240,
            passa: false,
        })
    };
    assert_eq!(uso(&p, Destino::TempoLivre)?, esperado(70));
    // uma agendada de 120 min de fora da janela num bloco livre também gasta
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: AssuntoId(320),
        parte: 1,
        dia: domingo,
        bloco: 5,
        minutos: 120,
    });
    assert_eq!(
        uso(&p, Destino::TempoLivre)?,
        Some(ontem::UsoDoTempoLivre {
            escolhidos: 70,
            ja_ocupados: 120,
            total: 240,
            passa: false
        })
    );
    // sem escolha no tempo livre, nada a dizer
    assert_eq!(uso(&p, Destino::FilaAnda)?, None);
    Ok(())
}

/// O caso da cliente: duas tarefas abertas (290 e 120 min) e 290 min já presos nos blocos livres
/// da semana por uma resposta anterior. Cada minuto é contado uma vez e em separado.
#[test]
fn efeito_separa_o_que_ja_estava_marcado() -> R {
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let mut p = semana_fora();
    p.tempo_livre_minutos_semana = 360;
    let f = ontem::ficou_de_ontem(&p, agora).ok_or("devia abrir")?;
    let (dia, bloco) = f.tempo_livre.ok_or("devia haver tempo livre")?;
    let (a, b) = (f.tarefas[0].tarefa, f.tarefas[1].tarefa);
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: a.assunto,
        parte: a.parte,
        dia: a.dia,
        bloco: a.bloco,
        minutos: 290,
    });
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: AssuntoId(320),
        parte: 1,
        dia,
        bloco,
        minutos: 290,
    });
    let uso = ontem::efeito(
        &p,
        &[(a, Destino::TempoLivre), (b, Destino::TempoLivre)],
        agora,
    )?
    .tempo_livre;
    assert_eq!(
        uso,
        Some(ontem::UsoDoTempoLivre {
            escolhidos: 410,
            ja_ocupados: 290,
            total: 360,
            passa: true
        })
    );
    Ok(())
}

/// Montagem comum: 3 blocos livres de 2 h; devolve o plano, a janela e a primeira célula livre.
fn tres_livres() -> Result<(Plano, bosco_nucleo::ontem::FicouDeOntem), Box<dyn Error>> {
    let mut p = semana_fora();
    p.tempo_livre_minutos_semana = 360;
    let f = ontem::ficou_de_ontem(&p, SEG_SEGUINTE.at(7, 0, 0, 0)).ok_or("devia abrir")?;
    Ok((p, f))
}

/// (a) A soma cabe (150 de 360), mas a tarefa de 150 min não cabe em nenhum bloco de 120: passa.
#[test]
fn passa_quando_a_tarefa_nao_cabe_em_bloco_nenhum() -> R {
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let (mut p, f) = tres_livres()?;
    let t = f.tarefas[0].tarefa;
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: t.assunto,
        parte: t.parte,
        dia: t.dia,
        bloco: t.bloco,
        minutos: 150,
    });
    let uso = ontem::efeito(&p, &[(t, Destino::TempoLivre)], agora)?.tempo_livre;
    assert_eq!(
        uso,
        Some(ontem::UsoDoTempoLivre {
            escolhidos: 150,
            ja_ocupados: 0,
            total: 360,
            passa: true
        })
    );
    Ok(())
}

/// (b) Uma tarefa de 290 min presa num bloco de 120 zera só esse bloco: as duas novas cabem nos
/// outros dois, então não passa, mesmo com a soma bruta (530) acima do total.
#[test]
fn nao_passa_quando_toda_tarefa_nova_cabe_num_bloco() -> R {
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let (mut p, f) = tres_livres()?;
    let (dia, bloco) = f.tempo_livre.ok_or("devia haver tempo livre")?;
    p.agendadas.push(bosco_nucleo::modelo::Agendada {
        assunto: AssuntoId(320),
        parte: 1,
        dia,
        bloco,
        minutos: 290,
    });
    let (a, b) = (f.tarefas[0].tarefa, f.tarefas[1].tarefa);
    let uso = ontem::efeito(
        &p,
        &[(a, Destino::TempoLivre), (b, Destino::TempoLivre)],
        agora,
    )?
    .tempo_livre;
    assert_eq!(
        uso,
        Some(ontem::UsoDoTempoLivre {
            escolhidos: 240,
            ja_ocupados: 290,
            total: 360,
            passa: false
        })
    );
    Ok(())
}

/// (5) A escolha `Dia` desta janela num bloco livre é do que a pessoa escolheu agora, não "já marcada".
#[test]
fn dia_da_janela_conta_como_escolhido() -> R {
    let agora = SEG_SEGUINTE.at(7, 0, 0, 0);
    let (p, f) = tres_livres()?;
    let (dia, bloco) = f.tempo_livre.ok_or("devia haver tempo livre")?;
    let (a, b) = (f.tarefas[0].tarefa, f.tarefas[1].tarefa);
    let uso = ontem::efeito(
        &p,
        &[(a, Destino::TempoLivre), (b, Destino::Dia { dia, bloco })],
        agora,
    )?
    .tempo_livre;
    assert_eq!(uso.map(|u| (u.escolhidos, u.ja_ocupados)), Some((240, 0)));
    Ok(())
}

/// O dia livre dentro de uma fase Só simulados ou Folga nunca é próximo tempo livre (motor.md).
#[test]
fn dia_livre_de_fase_sem_conteudo_nao_vale() {
    let quarta = QUA.at(7, 0, 0, 0);
    // sem tempo livre planejado, vale o domingo, que não é dia de estudo
    let base = plano(3, 4, 0);
    assert_eq!(proximo_livre(&base, quarta), Some((DOM, 0)));
    // também fora de qualquer fase
    let mut sem_fase = base.clone();
    sem_fase.fases[0].fim = SEX;
    assert_eq!(proximo_livre(&sem_fase, quarta), Some((DOM, 0)));
    for tipo in [TipoFase::SoSimulados, TipoFase::Folga] {
        let mut p = base.clone();
        let conteudo = p.fases[0].clone();
        p.fases[0].fim = SEX;
        p.fases.push(Fase {
            nome: String::new(),
            inicio: SAB,
            fim: date(2026, 12, 27),
            tipo,
            grade: None,
        });
        p.fases.push(Fase {
            inicio: date(2026, 12, 28),
            ..conteudo
        });
        // os domingos 20 e 27 são da fase; o primeiro depois dela é 3 de janeiro
        assert_eq!(
            proximo_livre(&p, quarta),
            Some((date(2027, 1, 3), 0)),
            "{tipo:?}"
        );
    }
}

/// Plano 5, tarefa 5: o bloco de matéria que a pessoa trocou por Livre é próximo tempo livre.
/// No `plano(3, 4, 120)` o tempo livre automático é o bloco 2 de sábado, e a quinta-feira,
/// bloco 1 (08:00–10:00), é de Física.
fn trocar_por_livre(p: &mut Plano, dia: Date, bloco: u8) {
    p.mudancas.push(MudancaNaGrade::Celula {
        desde: dia,
        ate: Ate::Dia(dia),
        bloco: Linha(bloco),
        conteudo: Conteudo::Livre,
    });
}

fn proximo_livre(p: &Plano, agora: DateTime) -> Option<(Date, u8)> {
    ontem::ficou_de_ontem(p, agora).and_then(|f| f.tempo_livre)
}

#[test]
fn bloco_trocado_por_livre_e_o_proximo_tempo_livre() {
    let mut p = plano(3, 4, 120);
    let quarta = QUA.at(7, 0, 0, 0);
    assert_eq!(proximo_livre(&p, quarta), Some((SAB, 2)));
    trocar_por_livre(&mut p, QUI, 1);
    assert_eq!(proximo_livre(&p, quarta), Some((QUI, 1)));
}

#[test]
fn livre_escolhido_em_dia_de_folga_ou_simulado_nao_vale() {
    for tipo in [TipoDia::Folga, TipoDia::Simulado] {
        let mut p = plano(3, 4, 120);
        trocar_por_livre(&mut p, QUI, 1);
        p.dias_especiais = vec![DiaEspecial { dia: QUI, tipo }];
        let livre = proximo_livre(&p, QUA.at(7, 0, 0, 0));
        assert!(
            livre.is_some_and(|(dia, _)| dia > QUI),
            "{tipo:?} {livre:?}"
        );
    }
}

#[test]
fn livre_escolhido_que_ja_acabou_nao_vale() {
    let mut p = plano(3, 4, 120);
    trocar_por_livre(&mut p, QUI, 1);
    assert_eq!(proximo_livre(&p, QUI.at(9, 0, 0, 0)), Some((QUI, 1)));
    // às 10:00 o bloco acabou: sobra o primeiro bloco do domingo, dia sem estudo
    assert_eq!(proximo_livre(&p, QUI.at(10, 0, 0, 0)), Some((DOM, 0)));
}

#[test]
fn so_o_bloco_que_era_de_materia_vale() {
    for na_grade in [
        Conteudo::AtividadeFixa("Treino".into()),
        Conteudo::Revisao,
        Conteudo::Livre,
    ] {
        let mut p = plano(3, 4, 120);
        for c in p.fases[0].grade.iter_mut().flatten() {
            if c.dia_semana == Weekday::Thursday && c.bloco == 1 {
                c.conteudo = na_grade.clone();
            }
        }
        trocar_por_livre(&mut p, QUI, 1);
        assert_eq!(
            proximo_livre(&p, QUA.at(7, 0, 0, 0)),
            Some((SAB, 2)),
            "{na_grade:?}"
        );
    }
}

#[test]
fn livre_escolhido_conta_o_que_ja_esta_preso() -> R {
    let mut p = plano(3, 4, 120);
    p.blocos[1].fim = time(10, 30, 0, 0);
    trocar_por_livre(&mut p, QUI, 1);
    let quarta = QUA.at(7, 0, 0, 0);
    let livre = |p: &Plano| -> Result<_, Box<dyn Error>> {
        let f = ontem::ficou_de_ontem(p, quarta).ok_or("devia abrir")?;
        let a = &f.tarefas[0];
        Ok((a.minutos, a.padrao, a.tempo_livre))
    };
    assert_eq!(livre(&p)?, (120, Destino::TempoLivre, Some((QUI, 1))));
    p.agendadas.push(Agendada {
        assunto: AssuntoId(204),
        parte: 1,
        dia: QUI,
        bloco: 1,
        minutos: 60,
    });
    // sobram 90 min dos 150: a tarefa de 120 vai para o livre seguinte
    assert_eq!(livre(&p)?, (120, Destino::TempoLivre, Some((DOM, 0))));
    Ok(())
}

#[test]
fn livre_escolhido_vai_junto_na_troca_de_dias() {
    let mut p = plano(3, 4, 120);
    trocar_por_livre(&mut p, QUI, 1);
    p.mudancas.push(MudancaNaGrade::Troca {
        desde: QUI,
        ate: Ate::Dia(SEX),
        a: Weekday::Thursday,
        b: Weekday::Friday,
    });
    assert_eq!(proximo_livre(&p, QUA.at(7, 0, 0, 0)), Some((SEX, 1)));
}

#[test]
fn tarefa_presa_no_livre_escolhido_aparece_no_hoje_e_na_semana() -> R {
    let mut p = plano(3, 4, 120);
    trocar_por_livre(&mut p, QUI, 1);
    let quarta = QUA.at(7, 0, 0, 0);
    let f = ontem::ficou_de_ontem(&p, quarta).ok_or("devia abrir")?;
    let t = f.tarefas[0].tarefa;
    let ops = ontem::resolver(&p, &[(t, Destino::TempoLivre)], quarta)?;
    aplicar(&mut p, &ops)?;

    let quinta = QUI.at(9, 0, 0, 0);
    let no_hoje: Vec<(u8, AssuntoId)> = motor::hoje(&p, quinta)
        .blocos
        .iter()
        .flat_map(|b| &b.tarefas)
        .map(|x| (x.bloco, x.assunto))
        .collect();
    assert!(no_hoje.contains(&(1, t.assunto)), "{no_hoje:?}");

    let semana = ver_semana(&p, QUI, quinta);
    let celula = semana
        .dias
        .iter()
        .find(|d| d.dia == QUI)
        .and_then(|d| d.celulas.get(1))
        .ok_or("sem a célula")?;
    assert_eq!(celula.conteudo, Conteudo::Livre);
    assert_eq!(
        celula
            .tarefas
            .iter()
            .map(|x| (x.tarefa.assunto, x.presa))
            .collect::<Vec<_>>(),
        [(t.assunto, true)]
    );
    Ok(())
}

/// Plano 4, tarefa 2: o "No próximo tempo livre" nunca é um dia de folga ou de simulado.
mod semana {
    use std::error::Error;

    use bosco_nucleo::modelo::{Ate, DiaEspecial, MateriaId, MudancaNaGrade, Plano, TipoDia};
    use bosco_nucleo::ontem;
    use jiff::civil::{Weekday, date};

    #[test]
    fn especial_nao_e_tempo_livre() -> Result<(), Box<dyn Error>> {
        let mut plano: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
        let agora = date(2027, 1, 13).at(8, 0, 0, 0);
        // as tarefas de 12/01 ficaram abertas; o próximo dia livre é o domingo 17/01
        let livre = |p: &Plano| ontem::ficou_de_ontem(p, agora).and_then(|j| j.tempo_livre);
        assert_eq!(livre(&plano), Some((date(2027, 1, 17), 0)));
        plano.dias_especiais = vec![DiaEspecial {
            dia: date(2027, 1, 17),
            tipo: TipoDia::Folga,
        }];
        assert_eq!(livre(&plano), Some((date(2027, 1, 24), 0)));
        plano.dias_especiais.push(DiaEspecial {
            dia: date(2027, 1, 24),
            tipo: TipoDia::Simulado,
        });
        assert_eq!(livre(&plano), Some((date(2027, 1, 31), 0)));

        // com tempo livre, um sábado de simulado não vira bloco livre
        let mut com_livre: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
        com_livre.tempo_livre_minutos_semana = 600;
        com_livre.dias_especiais = vec![DiaEspecial {
            dia: date(2027, 1, 16),
            tipo: TipoDia::Simulado,
        }];
        let janela = ontem::ficou_de_ontem(&com_livre, agora).ok_or("sem janela")?;
        assert_eq!(janela.tempo_livre, Some((date(2027, 1, 14), 1)));
        Ok(())
    }

    /// Na semana da troca, o sábado encaixa na vez da quarta e leva a única parte de Física. Sem o
    /// sábado, refazer a quarta a poria nela: a pergunta ganharia uma tarefa que ninguém viu.
    #[test]
    fn apagada_nao_entra_na_pergunta() -> Result<(), Box<dyn Error>> {
        let fisica = MateriaId(2);
        let quinta = date(2027, 1, 14);
        let mut plano: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
        plano.filas.get_mut(&fisica).ok_or("sem fila")?.truncate(1);
        plano.mudancas = vec![MudancaNaGrade::Troca {
            desde: date(2027, 1, 13),
            ate: Ate::Dia(date(2027, 1, 17)),
            a: Weekday::Wednesday,
            b: Weekday::Saturday,
        }];
        let pergunta = |p: &Plano| ontem::ficou_de_ontem(p, quinta.at(8, 0, 0, 0));
        let antes = pergunta(&plano).ok_or("sem pergunta")?;
        let materias: Vec<_> = antes.tarefas.iter().map(|t| t.materia.as_str()).collect();
        assert_eq!(materias, ["Matemática"]);
        plano.materias.get_mut(&fisica).ok_or("sem Física")?.apagada = Some(quinta);
        assert_eq!(pergunta(&plano), Some(antes));
        Ok(())
    }
}
