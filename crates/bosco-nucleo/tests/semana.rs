//! A Semana no núcleo (tarefa 3 do plano 4), na fixture `semana.json`.

use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, AtividadeFeita, Conteudo, DiaEspecial, Feita, Linha, Materia,
    MateriaId, MudancaNaGrade, Plano, Tarefa, TipoDia,
};
use bosco_nucleo::motor::{self, EstadoTarefa, EventoRelevante};
use bosco_nucleo::ontem;
use bosco_nucleo::operacoes::Operacao;
use bosco_nucleo::semana::{
    Alcance, CelulaDaSemana, DiaDaSemana, Estudar, MudancaNaSemana, Troca, alcances, efeito, mudar,
    operacoes, semana,
};
use jiff::civil::{Date, DateTime, Weekday, date, time};

type R = Result<(), Box<dyn Error>>;

fn plano() -> Result<Plano, Box<dyn Error>> {
    Ok(serde_json::from_str(include_str!("fixtures/semana.json"))?)
}

/// Segunda 11/01/2027, 08:00.
fn agora() -> DateTime {
    date(2027, 1, 11).at(8, 0, 0, 0)
}

fn dia(s: &bosco_nucleo::semana::Semana, d: Date) -> Result<&DiaDaSemana, Box<dyn Error>> {
    s.dias
        .iter()
        .find(|x| x.dia == d)
        .ok_or_else(|| "dia fora da semana".into())
}

fn nomes(c: &CelulaDaSemana) -> Vec<&str> {
    c.tarefas.iter().map(|t| t.nome.as_str()).collect()
}

fn cel(d: &DiaDaSemana, bloco: u8) -> Result<&CelulaDaSemana, Box<dyn Error>> {
    d.celulas
        .iter()
        .find(|c| c.bloco == bloco)
        .ok_or_else(|| "bloco sem célula".into())
}

#[test]
fn pilulas() -> R {
    let p = plano()?;
    let s = semana(&p, date(2027, 1, 13), agora());
    assert_eq!(s.segunda, date(2027, 1, 11));
    assert_eq!(s.evento, EventoRelevante::RetaFinal);
    assert_eq!((s.numero, s.total, s.semanas_ate_evento), (2, 34, 33));
    assert!(!dia(&s, date(2027, 1, 17))?.de_estudo);
    assert!(dia(&s, date(2027, 1, 16))?.de_estudo);
    let blocos: Vec<_> = dia(&s, date(2027, 1, 13))?
        .blocos
        .iter()
        .map(|b| (b.nome.as_str(), b.inicio))
        .collect();
    // o horário de início vai junto: a tela tira dele o selo do bloco, como no Hoje
    assert_eq!(
        blocos,
        [
            ("Manhã", time(6, 0, 0, 0)),
            ("Tarde", time(14, 0, 0, 0)),
            ("Noite", time(19, 0, 0, 0))
        ]
    );
    assert_eq!(s.atividades_fixas, ["Treinamento"]);

    let s = semana(&p, date(2027, 8, 23), agora());
    assert_eq!(s.evento, EventoRelevante::RetaFinal);
    assert_eq!((s.numero, s.total, s.semanas_ate_evento), (34, 34, 1));

    let s = semana(&p, date(2027, 8, 30), agora());
    assert_eq!(s.evento, EventoRelevante::DataLimite);
    assert_eq!((s.numero, s.total, s.semanas_ate_evento), (35, 44, 9));
    // a reta final começa na quarta 1º set
    for d in &s.dias[..2] {
        assert!(!d.reta_final && d.trocavel, "{}", d.dia);
    }
    for d in &s.dias[2..] {
        assert!(d.reta_final && !d.trocavel && !d.muda_tipo, "{}", d.dia);
        assert!(d.celulas.iter().all(|c| !c.editavel), "{}", d.dia);
    }

    let s = semana(&p, date(2027, 9, 13), agora());
    assert_eq!(s.evento, EventoRelevante::DataLimite);
    assert_eq!((s.numero, s.total, s.semanas_ate_evento), (37, 44, 7));
    assert!(s.dias.iter().all(|d| d.reta_final));
    Ok(())
}

#[test]
fn celulas_do_dia() -> R {
    let mut p = plano()?;
    let s = semana(&p, date(2027, 1, 11), agora());
    let terca = dia(&s, date(2027, 1, 12))?;
    assert_eq!(terca.celulas.len(), 3);
    assert_eq!(nomes(cel(terca, 1)?), ["Química 1"]);
    assert_eq!(
        cel(terca, 1)?.tarefas.first().map(|t| t.materia.as_str()),
        Some("Química")
    );
    let quarta = dia(&s, date(2027, 1, 13))?;
    assert_eq!(cel(quarta, 1)?.conteudo, Conteudo::Revisao);
    assert_eq!(nomes(cel(quarta, 1)?), [] as [&str; 0]);
    assert_eq!(
        cel(dia(&s, date(2027, 1, 15))?, 2)?.conteudo,
        Conteudo::Livre
    );
    let sex_manha = cel(dia(&s, date(2027, 1, 15))?, 0)?;
    assert_eq!(sex_manha.tarefas.len(), 1);

    p.tempo_livre_minutos_semana = 600;
    let s = semana(&p, date(2027, 1, 11), agora());
    assert_eq!(nomes(cel(dia(&s, date(2027, 1, 15))?, 0)?), [] as [&str; 0]);
    Ok(())
}

#[test]
fn passado_so_feitas() -> R {
    let mut p = plano()?;
    p.feitas = [
        Tarefa {
            dia: date(2027, 1, 11),
            bloco: 0,
            assunto: AssuntoId(1001),
            parte: 1,
        },
        Tarefa {
            dia: date(2027, 1, 12),
            bloco: 1,
            assunto: AssuntoId(3001),
            parte: 1,
        },
    ]
    .map(Into::into)
    .to_vec();
    // presa aberta que ficou na terça: não aparece no passado
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(1050),
        parte: 1,
        dia: date(2027, 1, 12),
        bloco: 0,
        minutos: 150,
    }];
    let s = semana(&p, date(2027, 1, 11), date(2027, 1, 13).at(8, 0, 0, 0));
    for (d, esperado) in [(date(2027, 1, 11), 1), (date(2027, 1, 12), 1)] {
        let x = dia(&s, d)?;
        assert!(x.passado && !x.hoje && !x.trocavel);
        assert!(x.celulas.iter().all(|c| !c.editavel));
        let todas: Vec<_> = x.celulas.iter().flat_map(|c| &c.tarefas).collect();
        assert_eq!(todas.len(), esperado);
        assert!(todas.iter().all(|t| t.feita));
    }
    let quarta = dia(&s, date(2027, 1, 13))?;
    assert!(quarta.hoje && !quarta.passado);
    Ok(())
}

/// D2: o dia que passou mostra só o que foi feito: a Revisão, a atividade fixa e o simulado
/// de um bloco não aparecem nele (chegam como Livre).
#[test]
fn passado_sem_conteudo() -> R {
    let p = plano()?;
    // quinta 14: a segunda (Treinamento à noite) e a quarta (Revisão à tarde) já passaram
    let s = semana(&p, date(2027, 1, 11), date(2027, 1, 14).at(8, 0, 0, 0));
    assert_eq!(
        cel(dia(&s, date(2027, 1, 11))?, 2)?.conteudo,
        Conteudo::Livre
    );
    assert_eq!(
        cel(dia(&s, date(2027, 1, 13))?, 1)?.conteudo,
        Conteudo::Livre
    );
    let passado = dia(&s, date(2027, 1, 12))?;
    assert!(
        passado
            .celulas
            .iter()
            .all(|c| c.conteudo == Conteudo::Livre)
    );
    // hoje e os dias seguintes continuam com o conteúdo da grade
    let s = semana(&p, date(2027, 1, 11), date(2027, 1, 13).at(8, 0, 0, 0));
    assert_eq!(
        cel(dia(&s, date(2027, 1, 13))?, 1)?.conteudo,
        Conteudo::Revisao
    );
    let s = semana(&p, date(2027, 1, 18), agora());
    assert_eq!(
        cel(dia(&s, date(2027, 1, 18))?, 2)?.conteudo,
        Conteudo::AtividadeFixa("Treinamento".into())
    );
    Ok(())
}

#[test]
fn hoje_bloco_comecado() -> R {
    let p = plano()?;
    let s = semana(&p, date(2027, 1, 11), date(2027, 1, 11).at(14, 5, 0, 0));
    let hoje = dia(&s, date(2027, 1, 11))?;
    assert!(hoje.hoje);
    let editaveis: Vec<bool> = hoje.celulas.iter().map(|c| c.editavel).collect();
    assert_eq!(editaveis, [false, false, true]);
    assert!(hoje.muda_tipo);
    assert!(!hoje.trocavel);
    let amanha = dia(&s, date(2027, 1, 12))?;
    assert!(amanha.celulas.iter().all(|c| c.editavel));
    Ok(())
}

#[test]
fn trocavel() -> R {
    let p = plano()?;
    let s = semana(&p, date(2027, 1, 11), agora());
    let flags: Vec<bool> = s.dias.iter().map(|d| d.trocavel).collect();
    // segunda é hoje; terça a domingo (o livre inclusive) trocam
    assert_eq!(flags, [false, true, true, true, true, true, true]);
    assert_eq!(
        dia(&s, date(2027, 1, 12))?
            .fase
            .as_ref()
            .map(|f| (f.nome.as_str(), f.fim)),
        Some(("Base", date(2027, 6, 27)))
    );
    let s = semana(&p, date(2027, 9, 6), agora());
    assert!(s.dias.iter().all(|d| !d.trocavel && !d.muda_tipo));
    Ok(())
}

#[test]
fn presa_aparece() -> R {
    let mut p = plano()?;
    let sabado = date(2027, 1, 16);
    p.dias_especiais = vec![DiaEspecial {
        dia: sabado,
        tipo: TipoDia::Folga,
    }];
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(1050),
        parte: 1,
        dia: sabado,
        bloco: 1,
        minutos: 150,
    }];
    let s = semana(&p, date(2027, 1, 11), agora());
    let x = dia(&s, sabado)?;
    assert_eq!(x.tipo, TipoDia::Folga);
    let c = cel(x, 1)?;
    assert_eq!(nomes(c), ["Matemática 50"]);
    assert!(c.tarefas.iter().all(|t| t.presa && !t.feita));
    Ok(())
}

/// Num dia livre a grade não vale, como no Hoje: a célula vem Livre, e só a tarefa presa aparece.
#[test]
fn grade_do_dia_livre_nao_vale() -> R {
    let mut p = plano()?;
    let (sab, dom) = (date(2027, 1, 16), date(2027, 1, 17));
    let atividade = Conteudo::AtividadeFixa("Treino".into());
    for (bloco, conteudo) in [(0, Conteudo::Revisao), (2, atividade.clone())] {
        p.mudancas.push(MudancaNaGrade::Celula {
            desde: dom,
            ate: Ate::Sempre,
            bloco: Linha(bloco),
            conteudo,
        });
    }
    p.agendadas = vec![preso(1050, dom, 1, 150)];
    let conteudos = |p: &Plano, d: Date| -> Result<Vec<Conteudo>, Box<dyn Error>> {
        let s = semana(p, d, agora());
        Ok(dia(&s, d)?
            .celulas
            .iter()
            .map(|c| c.conteudo.clone())
            .collect())
    };
    assert_eq!(conteudos(&p, dom)?, [const { Conteudo::Livre }; 3]);
    let s = semana(&p, dom, agora());
    let domingo = dia(&s, dom)?;
    let tarefas: Vec<_> = domingo.celulas.iter().map(nomes).collect();
    assert_eq!(tarefas, [vec![], vec!["Matemática 50"], vec![]]);
    assert!(domingo.celulas.iter().all(|c| !c.editavel));
    // a atividade continua no menu das outras células
    assert!(s.atividades_fixas.contains(&"Treino".into()));

    // trocado com o sábado, a grade do domingo volta a valer, no dia em que foi parar
    let ops = operacoes(&p, &dias(sab, dom, Alcance::SoEstaSemana), agora())?;
    aplicar(&mut p, &ops)?;
    assert_eq!(
        conteudos(&p, sab)?,
        [const { Conteudo::Livre }; 3],
        "o sábado ficou livre"
    );
    assert_eq!(conteudos(&p, dom)?[0], Conteudo::Materia(MateriaId(1)));
    Ok(())
}

#[test]
fn limites() -> R {
    let p = plano()?;
    let primeira = semana(&p, date(2027, 1, 4), agora());
    assert!(!primeira.anterior && primeira.seguinte);
    let ultima = semana(&p, date(2027, 11, 7), agora());
    assert!(ultima.anterior && !ultima.seguinte);

    // um dia fora do plano (uma seta clicada durante a leitura) traz a semana da ponta
    let antes = semana(&p, date(2026, 12, 20), agora());
    assert_eq!(antes.segunda, primeira.segunda);
    assert_eq!((antes.numero, antes.anterior), (1, false));
    let depois = semana(&p, date(2027, 12, 1), agora());
    assert_eq!(depois.segunda, ultima.segunda);
    assert!(!depois.seguinte);
    for s in [&antes, &depois] {
        assert!(s.numero <= s.total, "{} de {}", s.numero, s.total);
    }
    Ok(())
}

#[test]
fn materias_do_plano() -> R {
    let mut p = plano()?;
    p.materias.insert(
        MateriaId(6),
        Materia {
            nome: "Redação".into(),
            icone: "pen".into(),
            cor: "materia/lin".into(),
            apagada: None,
        },
    );
    let s = semana(&p, date(2027, 1, 11), agora());
    let ids: Vec<u32> = s.materias.iter().map(|m| m.id.0).collect();
    // o menu da célula oferece todas as matérias do plano, mesmo fora da grade da semana
    assert_eq!(ids, [1, 2, 3, 4, 5, 6]);
    Ok(())
}

#[test]
fn atividade_fixa_em_dia_especial() -> R {
    let mut p = plano()?;
    // o Treinamento só existe na segunda; com a segunda de folga ele continua no menu
    p.dias_especiais = vec![DiaEspecial {
        dia: date(2027, 1, 11),
        tipo: TipoDia::Folga,
    }];
    let s = semana(&p, date(2027, 1, 11), agora());
    assert_eq!(s.atividades_fixas, ["Treinamento"]);
    p.dias_especiais[0].tipo = TipoDia::Simulado;
    let s = semana(&p, date(2027, 1, 11), agora());
    assert_eq!(s.atividades_fixas, ["Treinamento"]);
    Ok(())
}

// ---- tarefa 4: as operações da Semana e as recusas ----

const SEG: Date = date(2027, 1, 11);
const TER: Date = date(2027, 1, 12);
const QUA: Date = date(2027, 1, 13);
const QUI: Date = date(2027, 1, 14);
const SEX: Date = date(2027, 1, 15);
const SAB: Date = date(2027, 1, 16);
const FIS: Conteudo = Conteudo::Materia(MateriaId(2));
const QUI_MATERIA: Conteudo = Conteudo::Materia(MateriaId(3));

fn celula(dia: Date, bloco: u8, conteudo: Conteudo, alcance: Alcance) -> MudancaNaSemana {
    MudancaNaSemana::Troca {
        troca: Troca::Celula {
            dia,
            bloco,
            conteudo,
        },
        alcance,
    }
}

fn dias(a: Date, b: Date, alcance: Alcance) -> MudancaNaSemana {
    MudancaNaSemana::Troca {
        troca: Troca::Dias { a, b },
        alcance,
    }
}

fn tipo(dia: Date, tipo: TipoDia) -> MudancaNaSemana {
    MudancaNaSemana::TipoDoDia { dia, tipo }
}

/// Aplica como o `Banco`: valida, guarda a inversa e aplica. Devolve as inversas na ordem de
/// desfazer.
fn aplicar(p: &mut Plano, ops: &[Operacao]) -> Result<Vec<Operacao>, Box<dyn Error>> {
    let mut inversas = Vec::new();
    for op in ops {
        op.validar(p)?;
        inversas.push(op.inversa(p));
        op.aplicar(p)?;
    }
    inversas.reverse();
    Ok(inversas)
}

fn desfazer(p: &mut Plano, inversas: &[Operacao]) -> R {
    for op in inversas {
        op.aplicar(p)?;
    }
    Ok(())
}

#[test]
fn forma_das_operacoes() -> R {
    let p = plano()?;
    let ops = operacoes(&p, &dias(TER, QUI, Alcance::DaquiPraFrente), agora())?;
    assert_eq!(
        ops,
        [Operacao::MudarGrade(MudancaNaGrade::Troca {
            desde: TER,
            ate: Ate::Sempre,
            a: Weekday::Tuesday,
            b: Weekday::Thursday,
        })]
    );
    let ops = operacoes(&p, &celula(TER, 1, FIS, Alcance::AteOFimDaFase), agora())?;
    assert_eq!(
        ops,
        [Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: TER,
            ate: Ate::FimDaFase {
                inicio: date(2027, 1, 4),
                fim: date(2027, 6, 27),
            },
            bloco: Linha(1),
            conteudo: FIS,
        })]
    );
    // só esta semana: o próprio dia, ou o mais tarde dos dois
    let ops = operacoes(&p, &dias(QUI, TER, Alcance::SoEstaSemana), agora())?;
    assert_eq!(
        ops,
        [Operacao::MudarGrade(MudancaNaGrade::Troca {
            desde: TER,
            ate: Ate::Dia(QUI),
            a: Weekday::Thursday,
            b: Weekday::Tuesday,
        })]
    );
    let ops = operacoes(&p, &celula(TER, 1, FIS, Alcance::SoEstaSemana), agora())?;
    assert_eq!(
        ops,
        [Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: TER,
            ate: Ate::Dia(TER),
            bloco: Linha(1),
            conteudo: FIS,
        })]
    );
    Ok(())
}

#[test]
fn passado_recusado() -> R {
    let p = plano()?;
    let agora = QUA.at(14, 5, 0, 0);
    let so = Alcance::SoEstaSemana;
    assert!(matches!(
        operacoes(&p, &celula(SEG, 0, Conteudo::Simulado, so), agora),
        Err(Erro::DiaPassado(d)) if d == SEG
    ));
    assert!(matches!(
        operacoes(&p, &tipo(SEG, TipoDia::Folga), agora),
        Err(Erro::DiaPassado(_))
    ));
    assert!(matches!(
        operacoes(&p, &dias(SEG, SEX, so), agora),
        Err(Erro::DiaPassado(_))
    ));
    assert!(matches!(
        operacoes(&p, &celula(QUA, 1, Conteudo::Simulado, so), agora),
        Err(Erro::BlocoJaComecou(1))
    ));
    // a noite de hoje ainda não começou
    assert!(operacoes(&p, &celula(QUA, 2, Conteudo::Simulado, so), agora).is_ok());
    // a terça 31/08 é de Conteúdo; a quarta 1º/09 já é reta final
    assert!(matches!(
        operacoes(&p, &dias(date(2027, 8, 31), date(2027, 9, 1), so), agora),
        Err(Erro::DiaNaoTrocavel(_))
    ));
    assert!(matches!(
        operacoes(&p, &dias(QUA, QUI, so), agora),
        Err(Erro::DiaNaoTrocavel(_))
    ));
    // só dentro da mesma semana
    assert!(matches!(
        operacoes(&p, &dias(QUI, date(2027, 1, 19), so), agora),
        Err(Erro::DiaNaoTrocavel(_))
    ));

    // até o fim da fase, sem fase em comum aos dois dias
    let mut fases_no_meio = p.clone();
    fases_no_meio.fases[0].fim = date(2027, 6, 23);
    fases_no_meio.fases[1].inicio = date(2027, 6, 24);
    let (terca, quinta) = (date(2027, 6, 22), date(2027, 6, 24));
    assert!(matches!(
        operacoes(
            &fases_no_meio,
            &dias(terca, quinta, Alcance::AteOFimDaFase),
            agora
        ),
        Err(Erro::DiaNaoTrocavel(_))
    ));
    assert!(operacoes(&fases_no_meio, &dias(terca, quinta, so), agora).is_ok());

    // as recusas concordam com as marcas da leitura
    for segunda in [SEG, date(2027, 8, 30)] {
        let s = semana(&p, segunda, agora);
        for d in &s.dias {
            for c in &d.celulas {
                let ok =
                    operacoes(&p, &celula(d.dia, c.bloco, Conteudo::Simulado, so), agora).is_ok();
                assert_eq!(ok, c.editavel, "{} bloco {}", d.dia, c.bloco);
            }
            let ok = operacoes(&p, &tipo(d.dia, TipoDia::Simulado), agora).is_ok();
            assert_eq!(ok, d.muda_tipo, "{}", d.dia);
            for e in s.dias.iter().filter(|e| e.dia != d.dia) {
                let ok = operacoes(&p, &dias(d.dia, e.dia, so), agora).is_ok();
                assert_eq!(ok, d.trocavel && e.trocavel, "{} ⇄ {}", d.dia, e.dia);
            }
        }
    }
    Ok(())
}

#[test]
fn folga_solta_presa() -> R {
    let mut p = plano()?;
    let aberta = Agendada {
        assunto: AssuntoId(1050),
        parte: 1,
        dia: SEG,
        bloco: 1,
        minutos: 150,
    };
    let feita = Agendada {
        assunto: AssuntoId(1051),
        parte: 1,
        dia: SEG,
        bloco: 0,
        minutos: 290,
    };
    p.agendadas = vec![aberta, feita];
    p.feitas = vec![
        Tarefa {
            dia: SEG,
            bloco: 0,
            assunto: AssuntoId(1051),
            parte: 1,
        }
        .into(),
    ];
    let antes = p.clone();
    let ops = operacoes(&p, &tipo(SEG, TipoDia::Folga), SEG.at(12, 0, 0, 0))?;
    assert_eq!(
        ops,
        [
            Operacao::DefinirTipoDia {
                dia: SEG,
                tipo: TipoDia::Folga
            },
            Operacao::Desagendar(aberta),
        ]
    );
    let inversas = aplicar(&mut p, &ops)?;
    assert_eq!(p.agendadas, [feita]);
    desfazer(&mut p, &inversas)?;
    assert_eq!(p, antes);
    Ok(())
}

#[test]
fn folga_hoje_mantem_feitas() -> R {
    let mut p = plano()?;
    let agora = TER.at(14, 5, 0, 0);
    let s = semana(&p, TER, agora);
    let terca = dia(&s, TER)?;
    let manha = cel(terca, 0)?
        .tarefas
        .first()
        .ok_or("manhã sem tarefa")?
        .tarefa;
    let mut tarde_e_noite = Vec::new();
    for b in [1, 2] {
        tarde_e_noite.extend(cel(terca, b)?.tarefas.iter().map(|t| t.tarefa.assunto));
    }
    assert_eq!(tarde_e_noite.len(), 2);
    p.feitas = vec![manha.into()];

    let ops = operacoes(&p, &tipo(TER, TipoDia::Folga), agora)?;
    aplicar(&mut p, &ops)?;
    assert_eq!(p.feitas, [manha.into()]);
    let s = semana(&p, TER, agora);
    let terca = dia(&s, TER)?;
    let todas: Vec<Tarefa> = terca
        .celulas
        .iter()
        .flat_map(|c| c.tarefas.iter().map(|t| t.tarefa))
        .collect();
    assert_eq!(todas, [manha]);
    // a tarde e a noite voltaram às filas: encaixadas depois de hoje
    let encaixe = motor::encaixar(&p, TER);
    for a in tarde_e_noite {
        assert!(
            encaixe
                .tarefas
                .iter()
                .any(|t| t.assunto == a && t.dia > TER),
            "{a:?}"
        );
    }
    Ok(())
}

#[test]
fn troca_leva_presa_e_tipo() -> R {
    let mut p = plano()?;
    let presa = Agendada {
        assunto: AssuntoId(3010),
        parte: 1,
        dia: TER,
        bloco: 1,
        minutos: 150,
    };
    let outra = Agendada {
        assunto: AssuntoId(3011),
        parte: 1,
        dia: date(2027, 1, 19),
        bloco: 1,
        minutos: 150,
    };
    p.agendadas = vec![presa, outra];
    p.dias_especiais = vec![DiaEspecial {
        dia: SAB,
        tipo: TipoDia::Simulado,
    }];
    let antes = p.clone();
    let ops = operacoes(&p, &dias(TER, SAB, Alcance::DaquiPraFrente), agora())?;
    let inversas = aplicar(&mut p, &ops)?;
    assert_eq!(p.agendadas, [Agendada { dia: SAB, ..presa }, outra]);
    // 16/01 volta a Normal: o dia normal não é gravado
    assert_eq!(
        p.dias_especiais,
        [DiaEspecial {
            dia: TER,
            tipo: TipoDia::Simulado
        }]
    );
    desfazer(&mut p, &inversas)?;
    assert_eq!(p, antes);
    Ok(())
}

#[test]
fn desfazer_um_de_cada_vez() -> R {
    let mut p = plano()?;
    let mudancas = [
        celula(TER, 1, FIS, Alcance::DaquiPraFrente),
        dias(TER, QUI, Alcance::SoEstaSemana),
        celula(
            TER,
            1,
            Conteudo::Materia(MateriaId(5)),
            Alcance::SoEstaSemana,
        ),
    ];
    let mut estados = vec![p.clone()];
    let mut lotes = Vec::new();
    for m in &mudancas {
        let ops = operacoes(&p, m, agora())?;
        let inversas = aplicar(&mut p, &ops)?;
        lotes.push((ops, inversas));
        estados.push(p.clone());
    }
    assert_eq!(p.mudancas.len(), 3);
    for (i, (_, inversas)) in lotes.iter().enumerate().rev() {
        desfazer(&mut p, inversas)?;
        assert_eq!(p, estados[i], "desfazer o lote {}", i + 1);
    }
    for (i, (ops, _)) in lotes.iter().enumerate() {
        for op in ops {
            op.aplicar(&mut p)?;
        }
        assert_eq!(p, estados[i + 1], "refazer o lote {}", i + 1);
    }
    Ok(())
}

#[test]
fn desfazer_depois_da_meia_noite() -> R {
    let mut p = plano()?;
    let ops = operacoes(
        &p,
        &dias(QUI, SEX, Alcance::SoEstaSemana),
        QUA.at(8, 0, 0, 0),
    )?;
    let inversas = aplicar(&mut p, &ops)?;
    // na quinta a pessoa fez o dia trocado e respondeu o "Ficou de ontem"
    let s = semana(&p, QUI, QUI.at(8, 0, 0, 0));
    for c in &dia(&s, QUI)?.celulas {
        p.feitas
            .extend(c.tarefas.iter().map(|t| Feita::from(t.tarefa)));
    }
    p.feitas.sort();
    p.dia_resolvido = Some(QUI);
    let feitas = p.feitas.clone();
    assert_ne!(feitas, []);
    let sexta = SEX.at(8, 0, 0, 0);
    assert!(ontem::ficou_de_ontem(&p, sexta).is_none());

    desfazer(&mut p, &inversas)?;
    assert_eq!(p.mudancas, []);
    assert_eq!(p.feitas, feitas);
    assert_eq!(p.dia_resolvido, Some(QUI));
    assert!(ontem::ficou_de_ontem(&p, sexta).is_none());
    Ok(())
}

// ---- fix round 1 da tarefa 4 ----

#[test]
fn tipo_sem_mudanca_nao_grava() -> R {
    let mut p = plano()?;
    assert!(matches!(
        operacoes(&p, &tipo(QUI, TipoDia::Normal), agora()),
        Err(Erro::LoteVazio)
    ));
    // folga de novo num dia de folga: só solta a presa aberta que chegou depois
    p.dias_especiais = vec![DiaEspecial {
        dia: QUI,
        tipo: TipoDia::Folga,
    }];
    let presa = Agendada {
        assunto: AssuntoId(1050),
        parte: 1,
        dia: QUI,
        bloco: 1,
        minutos: 150,
    };
    p.agendadas = vec![presa];
    assert_eq!(
        operacoes(&p, &tipo(QUI, TipoDia::Folga), agora())?,
        [Operacao::Desagendar(presa)]
    );
    Ok(())
}

/// O menu do Calendário aberto enquanto a IA apaga a matéria: o bloco não vira Livre calado.
#[test]
fn materia_apagada_recusada() -> R {
    let mut p = plano()?;
    let fisica = p.materias.get_mut(&FISICA).ok_or("sem Física")?;
    fisica.apagada = Some(agora().date());
    let m = celula(TER, 1, FIS, Alcance::SoEstaSemana);
    assert!(matches!(
        operacoes(&p, &m, agora()),
        Err(Erro::MateriaInexistente(FISICA))
    ));
    Ok(())
}

#[test]
fn materia_inexistente_recusada() -> R {
    let p = plano()?;
    let m = celula(
        TER,
        1,
        Conteudo::Materia(MateriaId(99)),
        Alcance::SoEstaSemana,
    );
    assert!(matches!(
        operacoes(&p, &m, agora()),
        Err(Erro::MateriaInexistente(MateriaId(99)))
    ));
    Ok(())
}

#[test]
fn fase_de_folga_manda() -> R {
    let mut p = plano()?;
    p.fases[1].tipo = bosco_nucleo::modelo::TipoFase::Folga;
    let julho = date(2027, 7, 6);
    for t in [TipoDia::Folga, TipoDia::Simulado] {
        assert!(matches!(
            operacoes(&p, &tipo(julho, t), agora()),
            Err(Erro::DiaNaoTrocavel(_))
        ));
    }
    let s = semana(&p, julho, agora());
    assert!(s.dias.iter().all(|d| !d.muda_tipo));
    Ok(())
}

// ---- tarefa 5: o efeito e os alcances ----

const QUIMICA: MateriaId = MateriaId(3);
const FISICA: MateriaId = MateriaId(2);
const TER_TARDE: Troca = Troca::Celula {
    dia: TER,
    bloco: 1,
    conteudo: FIS,
};

fn de(efeitos: &[ontem::Efeito], m: MateriaId) -> Result<&ontem::Efeito, Box<dyn Error>> {
    efeitos
        .iter()
        .find(|e| e.materia == m)
        .ok_or_else(|| format!("{m:?} fora do efeito").into())
}

fn na_celula(alcance: Alcance) -> MudancaNaSemana {
    MudancaNaSemana::Troca {
        troca: TER_TARDE,
        alcance,
    }
}

#[test]
fn adiada_uma_semana() -> R {
    let p = plano()?;
    let e = efeito(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    let q = de(&e, QUIMICA)?;
    assert_eq!(
        (q.dias, q.blocos, q.termina, q.passa_do_evento, q.apertada),
        (7, 0, Some(date(2027, 8, 10)), false, false)
    );
    assert_eq!(de(&e, FISICA)?.blocos, 1);
    // só quem mudou: Matemática, Biologia e Humanas ficam de fora
    assert_eq!(e.len(), 2);
    Ok(())
}

/// A apagada fica fora do efeito, também se o relógio voltou para antes do dia em que ela saiu: ali
/// a fila dela ainda anda.
#[test]
fn apagada_fora_do_efeito() -> R {
    let mut p = plano()?;
    let quimica = p.materias.get_mut(&QUIMICA).ok_or("sem Química")?;
    quimica.apagada = Some(date(2027, 2, 2));
    let e = efeito(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    let materias: Vec<_> = e.iter().map(|e| e.materia).collect();
    assert_eq!(materias, [FISICA]);
    Ok(())
}

#[test]
fn passa_do_evento() -> R {
    let p = plano()?;
    let e = efeito(&p, &na_celula(Alcance::DaquiPraFrente), agora())?;
    let q = de(&e, QUIMICA)?;
    assert_eq!((q.termina, q.blocos, q.passa_do_evento), (None, -30, true));
    let e = efeito(&p, &na_celula(Alcance::AteOFimDaFase), agora())?;
    let q = de(&e, QUIMICA)?;
    assert_eq!(
        (q.termina, q.blocos, q.passa_do_evento),
        (Some(date(2028, 3, 21)), -20, true)
    );
    Ok(())
}

#[test]
fn apertada() -> R {
    let mut p = plano()?;
    let fila = p.filas.get_mut(&QUIMICA).ok_or("sem Química")?;
    let modelo = fila.first().cloned().ok_or("fila vazia")?;
    for i in 31..=33 {
        fila.push(bosco_nucleo::modelo::Assunto {
            id: AssuntoId(3000 + i),
            nome: format!("Química {i}"),
            ..modelo.clone()
        });
    }
    assert_eq!(
        motor::encaixar(&p, SEG).previsao.get(&QUIMICA),
        Some(&date(2027, 8, 24))
    );
    let e = efeito(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    let q = de(&e, QUIMICA)?;
    assert_eq!(
        (q.termina, q.apertada, q.passa_do_evento),
        (Some(date(2027, 8, 31)), true, false)
    );
    // com 32 assuntos, termina em 24/08: sobram 7 dias exatos, não é apertada
    p.filas.get_mut(&QUIMICA).ok_or("sem Química")?.pop();
    let e = efeito(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    let q = de(&e, QUIMICA)?;
    assert_eq!((q.termina, q.apertada), (Some(date(2027, 8, 24)), false));
    Ok(())
}

#[test]
fn perde() -> R {
    let p = plano()?;
    let e = efeito(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    assert!(de(&e, QUIMICA)?.perde);
    assert!(!de(&e, FISICA)?.perde);

    // Química termina na projeção, depois da data limite; uma mudança que só vale depois do
    // plano tira dela a terça: deixa de terminar com `dias` e `blocos` em 0
    let mut antes = p.clone();
    let fila = antes.filas.get_mut(&QUIMICA).ok_or("sem Química")?;
    let modelo = fila.first().cloned().ok_or("fila vazia")?;
    for i in 31..=40 {
        fila.push(bosco_nucleo::modelo::Assunto {
            id: AssuntoId(3000 + i),
            nome: format!("Química {i}"),
            ..modelo.clone()
        });
    }
    let mut depois = antes.clone();
    depois.mudancas.push(MudancaNaGrade::Celula {
        desde: date(2027, 11, 9),
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: FIS,
    });
    let so_quimica = [QUIMICA].into_iter().collect();
    let e = ontem::comparar_previsoes(&antes, &depois, SEG, &so_quimica);
    let q = de(&e, QUIMICA)?;
    assert_eq!((q.dias, q.blocos, q.termina, q.perde), (0, 0, None, true));
    Ok(())
}

#[test]
fn evento_de_hoje() -> R {
    let p = plano()?;
    // a reta final começa na quarta 1º/09: a semana mostrada já mede pela data limite, o efeito
    // mede pelo evento de hoje
    let segunda = date(2027, 8, 30).at(8, 0, 0, 0);
    assert_eq!(
        semana(&p, segunda.date(), segunda).evento,
        EventoRelevante::DataLimite
    );
    let terca = Troca::Celula {
        dia: date(2027, 8, 31),
        bloco: 1,
        conteudo: FIS,
    };
    let ops = alcances(&p, &terca, segunda)?;
    assert_eq!(ops.len(), 3);
    assert!(ops.iter().all(|o| o.evento == EventoRelevante::RetaFinal));
    Ok(())
}

#[test]
fn corte_sem_reta_final() -> R {
    let mut p = plano()?;
    // sem reta final: o evento é a data limite, numa terça em que Química termina
    p.fases.truncate(2);
    p.limite = date(2027, 8, 10);
    p.fases[1].fim = p.limite;
    let e = efeito(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    let q = de(&e, QUIMICA)?;
    assert_eq!(
        (q.termina, q.blocos, q.passa_do_evento),
        (Some(p.limite), 0, false)
    );
    Ok(())
}

#[test]
fn tres_alcances() -> R {
    let p = plano()?;
    let ops = alcances(&p, &TER_TARDE, agora())?;
    let resumo: Vec<_> = ops
        .iter()
        .map(|o| (o.alcance, o.ate, o.fase.as_deref()))
        .collect();
    assert_eq!(
        resumo,
        [
            (Alcance::SoEstaSemana, TER, None),
            (Alcance::AteOFimDaFase, date(2027, 6, 27), Some("Base")),
            (Alcance::DaquiPraFrente, date(2027, 11, 7), None),
        ]
    );
    // cada opção traz o efeito que `efeito` daria
    for o in &ops {
        assert_eq!(o.efeitos, efeito(&p, &na_celula(o.alcance), agora())?);
    }

    let mut longa = p.clone();
    longa.fases[0].fim = date(2027, 7, 11);
    longa.fases[1].inicio = date(2027, 7, 12);
    let ops = alcances(&longa, &TER_TARDE, agora())?;
    let fase = ops
        .iter()
        .find(|o| o.alcance == Alcance::AteOFimDaFase)
        .ok_or("sem a opção da fase")?;
    assert_eq!(fase.ate, date(2027, 7, 11));

    let junho = date(2027, 6, 1).at(8, 0, 0, 0);
    assert!(matches!(
        alcances(
            &p,
            &Troca::Dias {
                a: date(2027, 6, 25),
                b: date(2027, 6, 28)
            },
            junho
        ),
        Err(Erro::DiaNaoTrocavel(_))
    ));

    let mut curta = p.clone();
    curta.fases[0].fim = date(2027, 6, 23);
    curta.fases[1].inicio = date(2027, 6, 24);
    let ops = alcances(
        &curta,
        &Troca::Dias {
            a: date(2027, 6, 22),
            b: date(2027, 6, 24),
        },
        junho,
    )?;
    let quais: Vec<_> = ops.iter().map(|o| o.alcance).collect();
    assert_eq!(quais, [Alcance::SoEstaSemana, Alcance::DaquiPraFrente]);
    assert_eq!(ops[0].ate, date(2027, 6, 24));
    Ok(())
}

#[test]
fn efeito_igual_ao_aplicado() -> R {
    let p = plano()?;
    let mudancas = [
        na_celula(Alcance::SoEstaSemana),
        na_celula(Alcance::AteOFimDaFase),
        na_celula(Alcance::DaquiPraFrente),
        tipo(SAB, TipoDia::Folga),
        tipo(QUI, TipoDia::Simulado),
        dias(TER, QUI, Alcance::SoEstaSemana),
    ];
    let antes = motor::encaixar(&p, SEG).previsao;
    for m in &mudancas {
        let e = efeito(&p, m, agora())?;
        let mut q = p.clone();
        aplicar(&mut q, &operacoes(&p, m, agora())?)?;
        let depois = motor::encaixar(&q, SEG).previsao;
        for x in &e {
            assert_eq!(depois.get(&x.materia).copied(), x.termina, "{m:?} {x:?}");
        }
        for id in p
            .materias
            .keys()
            .filter(|id| e.iter().all(|x| x.materia != **id))
        {
            assert_eq!(depois.get(id), antes.get(id), "{m:?} {id:?}");
        }
    }
    Ok(())
}

#[test]
fn ontem_traz_quem_nao_muda() -> R {
    let p = plano()?;
    let aberta = Tarefa {
        dia: TER,
        bloco: 1,
        assunto: AssuntoId(3001),
        parte: 1,
    };
    let quarta = QUA.at(8, 0, 0, 0);
    let escolha = [(aberta, ontem::Destino::TempoLivre)];
    // vai para o domingo 17/01
    assert!(
        ontem::resolver(&p, &escolha, quarta)?
            .iter()
            .any(|op| matches!(op, Operacao::Agendar(x) if x.dia == date(2027, 1, 17)))
    );
    let livre = ontem::efeito(&p, &escolha, quarta)?;
    assert_eq!(de(&livre.efeitos, QUIMICA)?.dias, 0);
    let fila = ontem::efeito(&p, &[(aberta, ontem::Destino::FilaAnda)], quarta)?;
    assert_eq!(de(&fila.efeitos, QUIMICA)?.dias, 7);
    Ok(())
}

// ---- fix round 1 da tarefa 9 ----

#[test]
fn celula_de_tempo_livre() -> R {
    let mut p = plano()?;
    // 600 minutos: sábado (tarde e manhã) e sexta (tarde e manhã) ficam livres
    p.tempo_livre_minutos_semana = 600;
    // a fila de Química acabou: a terça à tarde fica sem tarefa, mas não é tempo livre
    p.filas.insert(QUIMICA, Vec::new());
    let livre = |p: &Plano, agora, d, bloco| -> Result<bool, Box<dyn Error>> {
        Ok(cel(dia(&semana(p, SEG, agora), d)?, bloco)?.tempo_livre)
    };
    assert!(livre(&p, agora(), SEX, 0)?);
    assert!(livre(&p, agora(), SAB, 1)?);
    let s = semana(&p, SEG, agora());
    assert_eq!(nomes(cel(dia(&s, TER)?, 1)?), [] as [&str; 0]);
    assert!(!livre(&p, agora(), TER, 1)?);
    assert!(!livre(&p, agora(), QUA, 1)?, "Revisão");
    assert!(!livre(&p, SAB.at(8, 0, 0, 0), SEX, 0)?, "passado");
    p.dias_especiais = vec![DiaEspecial {
        dia: SAB,
        tipo: TipoDia::Folga,
    }];
    assert!(!livre(&p, agora(), SAB, 1)?, "folga");
    Ok(())
}

const ALCANCES: [Alcance; 3] = [
    Alcance::SoEstaSemana,
    Alcance::AteOFimDaFase,
    Alcance::DaquiPraFrente,
];

/// Quais alcances gravam a célula em `p`; os outros dão `LoteVazio`, em `operacoes`, `efeito` e
/// `mudar`. `alcances` traz as três opções, com o `efeito` das que gravam e vazio nas outras.
fn gravam(p: &Plano, dia: Date, bloco: u8, conteudo: &Conteudo) -> Result<Vec<Alcance>, Erro> {
    let troca = Troca::Celula {
        dia,
        bloco,
        conteudo: conteudo.clone(),
    };
    let opcoes = alcances(p, &troca, agora())?;
    let quais: Vec<_> = opcoes.iter().map(|o| o.alcance).collect();
    assert_eq!(quais, ALCANCES);
    let mut gravam = Vec::new();
    for o in opcoes {
        let m = celula(dia, bloco, conteudo.clone(), o.alcance);
        match operacoes(p, &m, agora()) {
            Ok(_) => {
                assert_eq!(o.efeitos, efeito(p, &m, agora())?);
                gravam.push(o.alcance);
            }
            Err(Erro::LoteVazio) => {
                assert!(matches!(efeito(p, &m, agora()), Err(Erro::LoteVazio)));
                assert!(matches!(mudar(p, &m, agora()), Err(Erro::LoteVazio)));
                assert_eq!(o.efeitos, []);
            }
            Err(e) => return Err(e),
        }
    }
    Ok(gravam)
}

#[test]
fn celula_sem_mudanca_nao_grava() -> R {
    let mut p = plano()?;
    let quimica = Conteudo::Materia(QUIMICA);
    // a terça à tarde já é Química nas duas fases; a sexta à noite não tem célula
    assert_eq!(gravam(&p, TER, 1, &quimica)?, []);
    assert_eq!(gravam(&p, SEX, 2, &Conteudo::Livre)?, []);
    assert_eq!(gravam(&p, SAB, 2, &Conteudo::Livre)?, []);
    assert_eq!(gravam(&p, TER, 1, &FIS)?, ALCANCES);

    // "só esta semana vira Física", gravada: Física de novo só amplia
    let ops = operacoes(&p, &na_celula(Alcance::SoEstaSemana), agora())?;
    aplicar(&mut p, &ops)?;
    assert_eq!(
        gravam(&p, TER, 1, &FIS)?,
        [Alcance::AteOFimDaFase, Alcance::DaquiPraFrente]
    );
    // e voltar para Química só muda esta semana, em qualquer alcance
    assert_eq!(gravam(&p, TER, 1, &quimica)?, ALCANCES);
    Ok(())
}

#[test]
fn celula_igual_so_nesta_fase() -> R {
    // a quarta à noite é Física na Base e Humanas no 2º semestre
    let p = plano()?;
    assert_eq!(gravam(&p, QUA, 2, &FIS)?, [Alcance::DaquiPraFrente]);
    Ok(())
}

#[test]
fn celula_igual_ate_o_fim_do_plano_muda_a_projecao() -> R {
    let mut p = plano()?;
    // Física na terça à tarde até o fim da última fase de Conteúdo; na projeção volta Química
    for (d, a) in [
        (TER, Alcance::AteOFimDaFase),
        (date(2027, 6, 29), Alcance::AteOFimDaFase),
    ] {
        let ops = operacoes(&p, &celula(d, 1, FIS, a), agora())?;
        aplicar(&mut p, &ops)?;
    }
    assert_eq!(gravam(&p, TER, 1, &FIS)?, [Alcance::DaquiPraFrente]);
    Ok(())
}

#[test]
fn recusa_vem_antes_de_nada_a_fazer() -> R {
    let p = plano()?;
    let tarde = TER.at(15, 0, 0, 0);
    let quimica = |d| celula(d, 1, Conteudo::Materia(QUIMICA), Alcance::SoEstaSemana);
    assert!(matches!(
        operacoes(&p, &quimica(TER), tarde),
        Err(Erro::BlocoJaComecou(1))
    ));
    assert!(matches!(
        operacoes(&p, &quimica(TER), QUA.at(8, 0, 0, 0)),
        Err(Erro::DiaPassado(_))
    ));
    Ok(())
}

// ---- revisão final da fatia 3 ----

const DOM: Date = date(2027, 1, 17);

/// Na segunda, o sábado vira Simulado: o tempo livre passa para a sexta, que fica sem tarefa.
/// Tudo respondido até a quinta.
fn sexta_vazia() -> Result<Plano, Box<dyn Error>> {
    let mut p = plano()?;
    p.tempo_livre_minutos_semana = 240;
    let (ops, _) = mudar(&p, &tipo(SAB, TipoDia::Simulado), agora())?;
    aplicar(&mut p, &ops)?;
    p.dia_resolvido = Some(QUI);
    let s = semana(&p, SEX, SEX.at(8, 0, 0, 0));
    assert!(dia(&s, SEX)?.celulas.iter().all(|c| c.tarefas.is_empty()));
    Ok(p)
}

#[test]
fn mudanca_nao_abre_tarefa_no_dia_que_passou() -> R {
    let sabado = SAB.at(8, 0, 0, 0);
    for t in [TipoDia::Folga, TipoDia::Normal] {
        let mut p = sexta_vazia()?;
        let antes = p.clone();
        let (ops, _) = mudar(&p, &tipo(SAB, t), sabado)?;
        let inversas = aplicar(&mut p, &ops)?;
        assert_eq!(
            ontem::ficou_de_ontem(&p, DOM.at(8, 0, 0, 0)),
            None,
            "{t:?}: a sexta nunca teve tarefa"
        );
        desfazer(&mut p, &inversas)?;
        assert_eq!(p, antes, "{t:?}");
    }
    Ok(())
}

#[test]
fn mudanca_com_dia_aberto_nao_cala_a_pergunta() -> R {
    let mut p = plano()?;
    p.dia_resolvido = Some(QUI);
    let sabado = SAB.at(8, 0, 0, 0);
    assert!(ontem::ficou_de_ontem(&p, sabado).is_some());
    let (ops, _) = mudar(&p, &tipo(SAB, TipoDia::Folga), sabado)?;
    aplicar(&mut p, &ops)?;
    assert_eq!(p.dia_resolvido, Some(QUI));
    let ficou = ontem::ficou_de_ontem(&p, sabado).ok_or("a sexta ficou aberta")?;
    assert_eq!(ficou.dia, SEX);
    Ok(())
}

/// A data limite na quarta 20/01, com fila sobrando.
fn limite_na_quarta() -> Result<Plano, Box<dyn Error>> {
    let mut p = plano()?;
    p.fases.truncate(1);
    p.fases[0].fim = date(2027, 1, 20);
    p.limite = date(2027, 1, 20);
    Ok(p)
}

#[test]
fn semana_do_limite_para_na_data_limite() -> R {
    let mut p = limite_na_quarta()?;
    p.tempo_livre_minutos_semana = 240;
    let s = semana(&p, p.limite, agora());
    for d in &s.dias[..3] {
        assert!(d.celulas.iter().any(|c| !c.tarefas.is_empty()), "{}", d.dia);
    }
    for d in &s.dias[3..] {
        for c in &d.celulas {
            assert_eq!(c.conteudo, Conteudo::Livre, "{}", d.dia);
            assert_eq!(c.tarefas, [], "{}", d.dia);
            assert!(!c.tempo_livre, "{}", d.dia);
        }
    }
    // a feita depois do limite continua à vista
    let sexta = date(2027, 1, 22);
    p.feitas = vec![
        Tarefa {
            dia: sexta,
            bloco: 0,
            assunto: AssuntoId(1001),
            parte: 1,
        }
        .into(),
    ];
    let s = semana(&p, p.limite, sexta.at(12, 0, 0, 0));
    assert_eq!(nomes(cel(dia(&s, sexta)?, 0)?), ["Matemática 1"]);
    Ok(())
}

// ---- I2: a mudança não tira do Hoje a tarefa de um bloco que já começou ----

/// O que o Hoje mostra em `agora`: (bloco, assunto, estado), só as abertas.
fn abertas_no_hoje(p: &Plano, agora: DateTime) -> Vec<(u8, AssuntoId, EstadoTarefa)> {
    motor::hoje(p, agora)
        .blocos
        .iter()
        .flat_map(|b| &b.tarefas)
        .filter(|t| !t.feita)
        .map(|t| (t.bloco, t.assunto, t.estado))
        .collect()
}

fn atual(p: &Plano, agora: DateTime) -> Option<(u8, AssuntoId)> {
    abertas_no_hoje(p, agora)
        .into_iter()
        .find(|t| t.2 == EstadoTarefa::Atual)
        .map(|(b, a, _)| (b, a))
}

#[test]
fn atual_fica_no_bloco_quando_o_tempo_livre_muda_de_lugar() -> R {
    let agora = SEX.at(14, 40, 0, 0);
    for livre in [120, 240, 440] {
        let mut p = plano()?;
        p.tempo_livre_minutos_semana = livre;
        // a manhã está feita: a Tarde só tem a Atual
        p.feitas = vec![
            Tarefa {
                dia: SEX,
                bloco: 0,
                assunto: AssuntoId(1001),
                parte: 1,
            }
            .into(),
        ];
        assert_eq!(atual(&p, agora), Some((1, AssuntoId(5001))), "{livre}");
        let antes = p.clone();
        let (ops, _) = mudar(&p, &tipo(SAB, TipoDia::Simulado), agora)?;
        assert!(
            ops.contains(&Operacao::Agendar(Agendada {
                assunto: AssuntoId(5001),
                parte: 1,
                dia: SEX,
                bloco: 1,
                minutos: 150,
            })),
            "{livre}: {ops:?}"
        );
        let inversas = aplicar(&mut p, &ops)?;
        assert_eq!(atual(&p, agora), Some((1, AssuntoId(5001))), "{livre}");
        desfazer(&mut p, &inversas)?;
        assert_eq!(p, antes, "{livre}");
    }
    Ok(())
}

/// Depois de `m` a Atual é a mesma e cada aberta de `agora` continua no Hoje (a Atrasada, no bloco
/// de onde veio); o efeito é o do plano gravado e o Desfazer volta ao idêntico. Devolve o que
/// ficou preso.
fn mantem(
    p: &Plano,
    m: &MudancaNaSemana,
    agora: DateTime,
) -> Result<Vec<Agendada>, Box<dyn Error>> {
    let mut q = p.clone();
    let (ops, efeitos) = mudar(p, m, agora)?;
    let inversas = aplicar(&mut q, &ops)?;
    assert_eq!(atual(&q, agora), atual(p, agora));
    let depois = abertas_no_hoje(&q, agora);
    for (_, assunto, _) in abertas_no_hoje(p, agora) {
        assert!(
            depois.iter().any(|t| t.1 == assunto),
            "{assunto:?} saiu do Hoje: {depois:?}"
        );
    }
    assert_eq!(efeitos, efeito(p, m, agora)?);
    let previsao = motor::encaixar(&q, agora.date()).previsao;
    for e in &efeitos {
        assert_eq!(previsao.get(&e.materia).copied(), e.termina);
    }
    desfazer(&mut q, &inversas)?;
    assert_eq!(&q, p);
    Ok(ops
        .iter()
        .filter_map(|op| match op {
            Operacao::Agendar(a) => Some(*a),
            _ => None,
        })
        .collect())
}

fn preso(assunto: u32, dia: Date, bloco: u8, minutos: u16) -> Agendada {
    Agendada {
        assunto: AssuntoId(assunto),
        parte: 1,
        dia,
        bloco,
        minutos,
    }
}

#[test]
fn atrasada_fica_no_bloco_de_onde_veio_e_a_atual_nao_troca() -> R {
    let agora = SEX.at(14, 40, 0, 0);
    let simulado = tipo(SAB, TipoDia::Simulado);
    for livre in [240, 440] {
        let mut p = plano()?;
        p.tempo_livre_minutos_semana = livre;
        assert_eq!(
            abertas_no_hoje(&p, agora),
            [
                (1, AssuntoId(1001), EstadoTarefa::Atrasada),
                (1, AssuntoId(5001), EstadoTarefa::Atual)
            ]
        );
        assert_eq!(
            mantem(&p, &simulado, agora)?,
            [preso(1001, SEX, 0, 290), preso(5001, SEX, 1, 150)],
            "{livre}"
        );
        let ops = operacoes(&p, &simulado, agora)?;
        aplicar(&mut p, &ops)?;
        assert_eq!(
            abertas_no_hoje(&p, agora),
            [
                (0, AssuntoId(1001), EstadoTarefa::Pendente),
                (1, AssuntoId(5001), EstadoTarefa::Atual)
            ],
            "{livre}"
        );
    }
    Ok(())
}

/// O banco do Plano 1 não tem blocos gravados e o `Agendar` os exige: nada fica preso.
#[test]
fn plano_sem_blocos_gravados_muda_sem_prender() -> R {
    let mut p = plano()?;
    p.tempo_livre_minutos_semana = 240;
    p.blocos = Vec::new();
    let agora = SEX.at(14, 40, 0, 0);
    assert_ne!(abertas_no_hoje(&p, agora), []);
    assert_eq!(
        operacoes(&p, &tipo(SAB, TipoDia::Simulado), agora)?,
        [Operacao::DefinirTipoDia {
            dia: SAB,
            tipo: TipoDia::Simulado
        }]
    );
    Ok(())
}

#[test]
fn troca_de_celula_mantem_no_bloco_e_o_efeito_mostrado() -> R {
    let mut p = plano()?;
    p.tempo_livre_minutos_semana = 440;
    let agora = SEX.at(14, 40, 0, 0);
    let m = celula(SAB, 1, Conteudo::Revisao, Alcance::SoEstaSemana);
    assert_eq!(mantem(&p, &m, agora)?, [preso(5001, SEX, 1, 150)]);
    let MudancaNaSemana::Troca { troca, .. } = &m else {
        return Err("não é troca".into());
    };
    let opcoes = alcances(&p, troca, agora)?;
    assert_eq!(opcoes[0].efeitos, mudar(&p, &m, agora)?.1);
    Ok(())
}

/// Prender uma tarefa tira da célula a seguinte da mesma matéria: ela também fica.
#[test]
fn presa_nao_tira_outra_do_bloco() -> R {
    let mut p = plano()?;
    for c in p
        .fases
        .iter_mut()
        .flat_map(|f| f.grade.iter_mut().flatten())
    {
        if matches!(c.conteudo, Conteudo::Materia(_)) {
            c.conteudo = Conteudo::Materia(MateriaId(1));
        }
    }
    let ops = operacoes(&p, &dias(QUA, SEX, Alcance::SoEstaSemana), agora())?;
    aplicar(&mut p, &ops)?;
    let agora = QUA.at(15, 0, 0, 0);
    let m = celula(QUI, 0, Conteudo::Livre, Alcance::SoEstaSemana);
    assert_eq!(
        mantem(&p, &m, agora)?,
        [preso(1007, QUA, 1, 150), preso(1006, QUA, 0, 290)]
    );
    Ok(())
}

/// A folga de quinta não traz tarefa para hoje: nem para a Manhã, que já acabou, nem para a Tarde,
/// que tem uma feita. A Atrasada fica presa no bloco de onde veio.
#[test]
fn folga_de_amanha_nao_traz_outra_atrasada() -> R {
    let mut p = plano()?;
    // a quarta recebe o sábado, com Matemática na Manhã e na Tarde, e encaixa depois da sexta
    p.mudancas = vec![
        MudancaNaGrade::Celula {
            desde: SAB,
            ate: Ate::Sempre,
            bloco: Linha(1),
            conteudo: Conteudo::Materia(MateriaId(1)),
        },
        MudancaNaGrade::Troca {
            desde: QUA,
            ate: Ate::Dia(SAB),
            a: Weekday::Wednesday,
            b: Weekday::Saturday,
        },
    ];
    p.feitas = vec![
        Tarefa {
            dia: QUA,
            bloco: 1,
            assunto: AssuntoId(1005),
            parte: 1,
        }
        .into(),
    ];
    let agora = QUA.at(15, 52, 0, 0);
    let na_tarde = |p: &Plano| -> Vec<_> {
        abertas_no_hoje(p, agora)
            .into_iter()
            .filter(|t| t.0 == 1)
            .collect()
    };
    assert_eq!(na_tarde(&p), [(1, AssuntoId(1004), EstadoTarefa::Atrasada)]);
    let ops = operacoes(&p, &tipo(QUI, TipoDia::Folga), agora)?;
    aplicar(&mut p, &ops)?;
    assert_eq!(
        abertas_no_hoje(&p, agora),
        [(0, AssuntoId(1004), EstadoTarefa::Pendente)]
    );
    Ok(())
}

#[test]
fn nao_prende_bloco_que_nao_comecou_nem_hoje_que_vira_folga() -> R {
    let mut p = plano()?;
    p.tempo_livre_minutos_semana = 440;
    let simulado = tipo(SAB, TipoDia::Simulado);
    // às 11:00 a Matemática da manhã já aparece na Tarde, que ainda não começou
    for agora in [SEX.at(5, 0, 0, 0), SEX.at(11, 0, 0, 0)] {
        assert_eq!(
            operacoes(&p, &simulado, agora)?,
            [Operacao::DefinirTipoDia {
                dia: SAB,
                tipo: TipoDia::Simulado
            }]
        );
    }
    let agora = SEX.at(14, 40, 0, 0);
    assert_eq!(
        operacoes(&p, &tipo(SEX, TipoDia::Folga), agora)?,
        [Operacao::DefinirTipoDia {
            dia: SEX,
            tipo: TipoDia::Folga
        }]
    );
    Ok(())
}

/// O bloco de hoje que já acabou não ganha tarefa quando o tempo livre sai dele (decisão do dono em
/// 2026-12-26): a Revisão de quarta vira Química, que é tempo livre, e libera um bloco da terça.
#[test]
fn acabado_nao_recebe_na_semana() -> R {
    let agora = TER.at(23, 0, 0, 0);
    let mut seguros = 0;
    for livre in (0..=2000).step_by(60) {
        let mut p = plano()?;
        p.tempo_livre_minutos_semana = livre;
        let m = celula(QUA, 1, Conteudo::Materia(QUIMICA), Alcance::SoEstaSemana);
        let ops = operacoes(&p, &m, agora)?;
        let mut q = p.clone();
        for op in &ops {
            op.aplicar(&mut q)?;
        }
        assert_eq!(
            abertas_no_hoje(&q, agora),
            abertas_no_hoje(&p, agora),
            "{livre}"
        );
        let de_hoje = |op: &&Operacao| {
            matches!(op, Operacao::MudarGrade(MudancaNaGrade::Celula { ate, conteudo, .. })
                if *ate == Ate::Dia(TER) && *conteudo == Conteudo::Livre)
        };
        seguros += ops.iter().filter(de_hoje).count();
    }
    assert!(seguros > 0);
    Ok(())
}

/// O mesmo dia trocado, às 11:00, entre a Manhã e a Tarde: a folga de quinta poria outra tarefa na
/// Manhã, que já acabou. A Atrasada que a Tarde mostrava não pode sair de hoje.
#[test]
fn atrasada_fica_quando_o_bloco_dela_e_segurado() -> R {
    let mut p = plano()?;
    p.mudancas = vec![
        MudancaNaGrade::Celula {
            desde: SAB,
            ate: Ate::Sempre,
            bloco: Linha(1),
            conteudo: Conteudo::Materia(MateriaId(1)),
        },
        MudancaNaGrade::Troca {
            desde: QUA,
            ate: Ate::Dia(SAB),
            a: Weekday::Wednesday,
            b: Weekday::Saturday,
        },
    ];
    let agora = QUA.at(11, 0, 0, 0);
    let era = abertas_no_hoje(&p, agora);
    assert!(era.iter().any(|t| t.2 == EstadoTarefa::Atrasada));
    let ops = operacoes(&p, &tipo(QUI, TipoDia::Folga), agora)?;
    aplicar(&mut p, &ops)?;
    let fica = abertas_no_hoje(&p, agora);
    for (_, assunto, estado) in era {
        assert!(
            estado != EstadoTarefa::Atrasada || fica.iter().any(|t| t.1 == assunto),
            "{assunto:?} saiu de hoje: {fica:?}"
        );
    }
    Ok(())
}

/// Plano 8: o dia que a tela deixa abrir em "Estudar neste dia".
#[test]
fn dia_que_recebe_estudo() -> R {
    let mut p = plano()?;
    let (seg, sab, dom) = (date(2027, 1, 11), date(2027, 1, 16), date(2027, 1, 17));
    let estudar = |p: &Plano, d: Date, agora: DateTime| -> Result<Estudar, Box<dyn Error>> {
        Ok(dia(&semana(p, d, agora), d)?.estudar)
    };
    // o último bloco do dia acaba às 21:00
    assert_eq!(estudar(&p, dom, dom.at(20, 59, 0, 0))?, Estudar::Sim);
    assert_eq!(estudar(&p, dom, dom.at(21, 0, 0, 0))?, Estudar::JaAcabou);
    // o que ainda não chegou abre a qualquer hora
    assert_eq!(estudar(&p, dom, seg.at(22, 0, 0, 0))?, Estudar::Sim);
    assert_eq!(estudar(&p, seg, agora())?, Estudar::Nao);
    assert_eq!(estudar(&p, date(2027, 1, 10), agora())?, Estudar::Nao);

    // o dia que ficou livre por uma troca de dias abre; o que recebeu o estudo, não
    let mut trocado = p.clone();
    let troca = dias(sab, dom, Alcance::SoEstaSemana);
    let ops = operacoes(&trocado, &troca, agora())?;
    aplicar(&mut trocado, &ops)?;
    assert_eq!(estudar(&trocado, sab, agora())?, Estudar::Sim);
    assert_eq!(estudar(&trocado, dom, agora())?, Estudar::Nao);

    // folga ou simulado por cima: não abre, nem hoje à noite
    for tipo in [TipoDia::Folga, TipoDia::Simulado] {
        p.dias_especiais = vec![DiaEspecial { dia: dom, tipo }];
        assert_eq!(estudar(&p, dom, dom.at(20, 59, 0, 0))?, Estudar::Nao);
        assert_eq!(estudar(&p, dom, dom.at(21, 0, 0, 0))?, Estudar::Nao);
    }
    Ok(())
}

// ---- o dia de revisão (Plano 13, D14 e D15)

/// O plano com o sábado fora dos dias de estudo.
fn sabado_livre() -> Result<Plano, Box<dyn Error>> {
    let mut p = plano()?;
    p.dias_ativos.retain(|d| *d != Weekday::Saturday);
    Ok(p)
}

fn pode_revisar(p: &Plano, d: Date, agora: DateTime) -> Result<bool, Box<dyn Error>> {
    let marca = dia(&semana(p, d, agora), d)?.pode_revisar;
    // a gravação usa a mesma regra
    let grava = operacoes(p, &tipo(d, TipoDia::Revisao), agora);
    assert_eq!(grava.is_ok(), marca, "{d}: {grava:?}");
    Ok(marca)
}

fn com_tipo(p: &Plano, dia: Date, tipo: TipoDia) -> Plano {
    let mut p = p.clone();
    p.dias_especiais = vec![DiaEspecial { dia, tipo }];
    p
}

/// Os três blocos do dia com este conteúdo, só nele.
fn com_os_blocos(p: &Plano, dia: Date, conteudos: [Conteudo; 3]) -> Plano {
    let mut p = p.clone();
    p.mudancas = (0..)
        .zip(conteudos)
        .map(|(bloco, conteudo)| MudancaNaGrade::Celula {
            desde: dia,
            ate: Ate::Dia(dia),
            bloco: Linha(bloco),
            conteudo,
        })
        .collect();
    p
}

#[test]
fn dia_livre_pode_virar_revisao() -> R {
    let p = sabado_livre()?;
    assert!(pode_revisar(&p, SAB, agora())?);
    assert!(pode_revisar(&p, SAB, SAB.at(23, 0, 0, 0))?, "hoje");
    assert!(!pode_revisar(&p, SAB, DOM.at(0, 1, 0, 0))?, "passado");
    assert!(matches!(
        operacoes(&p, &tipo(SAB, TipoDia::Revisao), DOM.at(0, 1, 0, 0)),
        Err(Erro::DiaPassado(SAB))
    ));
    // a reta final começa em 1º de setembro, e a data limite é 7 de novembro
    assert!(pode_revisar(&p, date(2027, 8, 28), agora())?);
    for d in [date(2027, 9, 4), date(2027, 11, 6)] {
        assert!(!pode_revisar(&p, d, agora())?, "{d}");
    }
    assert!(operacoes(&p, &tipo(date(2027, 11, 13), TipoDia::Revisao), agora()).is_err());

    let mut com_presa = p.clone();
    com_presa.agendadas = vec![preso(2001, SAB, 1, 150)];
    assert!(!pode_revisar(&com_presa, SAB, agora())?, "tarefa presa");
    com_presa.feitas = vec![Feita::from(Tarefa {
        dia: SAB,
        bloco: 1,
        assunto: AssuntoId(2001),
        parte: 1,
    })];
    assert!(!pode_revisar(&com_presa, SAB, agora())?, "tarefa feita");

    let mut com_atividade = p.clone();
    com_atividade.atividades_feitas.insert(AtividadeFeita {
        dia: SAB,
        bloco: 0,
        nome: "Treino".into(),
        minutos: 60,
    });
    assert!(
        !pode_revisar(&com_atividade, SAB, agora())?,
        "atividade feita"
    );
    Ok(())
}

#[test]
fn dia_de_estudo_vazio_pode_virar_revisao() -> R {
    const LIVRES: [Conteudo; 3] = [Conteudo::Livre, Conteudo::Livre, Conteudo::Livre];
    let p = plano()?;
    for d in [SEG, TER, QUA, SEX, SAB] {
        assert!(!pode_revisar(&p, d, agora())?, "{d} tem matéria");
    }
    assert!(pode_revisar(&com_os_blocos(&p, TER, LIVRES), TER, agora())?);
    for conteudo in [
        FIS,
        Conteudo::AtividadeFixa("Treino".into()),
        Conteudo::Revisao,
        Conteudo::Simulado,
    ] {
        let mut blocos = LIVRES;
        blocos[2] = conteudo.clone();
        let p = com_os_blocos(&p, TER, blocos);
        assert!(!pode_revisar(&p, TER, agora())?, "{conteudo:?}");
    }

    // o tempo livre deixa vazia a tarde do sábado (150 min) e, com mais, a manhã (290)
    for (minutos, pode) in [(150, false), (151, true), (600, true)] {
        let mut p = p.clone();
        p.tempo_livre_minutos_semana = minutos;
        assert_eq!(pode_revisar(&p, SAB, agora())?, pode, "{minutos} min");
    }

    // a matéria cuja fila acabou não põe nada no dia
    let mut acabou = com_os_blocos(&p, TER, [Conteudo::Livre, QUI_MATERIA, Conteudo::Livre]);
    assert!(!pode_revisar(&acabou, TER, agora())?);
    acabou.filas.insert(QUIMICA, Vec::new());
    assert!(pode_revisar(&acabou, TER, agora())?);
    Ok(())
}

/// Num dia já marcado, vale o que ele teria sem a marca; o simulado é alguma coisa.
#[test]
fn folga_num_dia_vazio_pode_virar_revisao() -> R {
    let (livre, de_estudo) = (sabado_livre()?, plano()?);
    for (p, tipo, pode) in [
        (&livre, TipoDia::Folga, true),
        (&livre, TipoDia::Simulado, false),
        (&de_estudo, TipoDia::Folga, false),
        (&de_estudo, TipoDia::Simulado, false),
    ] {
        assert_eq!(
            pode_revisar(&com_tipo(p, SAB, tipo), SAB, agora())?,
            pode,
            "{tipo:?}"
        );
    }
    Ok(())
}

#[test]
fn dia_de_revisao_sempre_volta() -> R {
    let mut p = com_tipo(&sabado_livre()?, SAB, TipoDia::Revisao);
    let marcado = semana(&p, SAB, agora());
    let sabado = dia(&marcado, SAB)?;
    assert_eq!(sabado.tipo, TipoDia::Revisao);
    assert!(sabado.pode_revisar && sabado.muda_tipo);
    assert_eq!(sabado.estudar, Estudar::Nao);
    assert!(sabado.celulas.iter().all(|c| !c.editavel));

    // o sábado volta a ser de estudo, com matéria
    p.dias_ativos.push(Weekday::Saturday);
    let depois = semana(&p, SAB, agora());
    let sabado = dia(&depois, SAB)?;
    assert!(!sabado.pode_revisar && sabado.muda_tipo);
    assert!(sabado.celulas.iter().all(|c| c.tarefas.is_empty()));
    for t in [TipoDia::Normal, TipoDia::Folga] {
        assert_eq!(
            operacoes(&p, &tipo(SAB, t), agora())?[0],
            Operacao::DefinirTipoDia { dia: SAB, tipo: t }
        );
    }
    // escolher o que ele já é só fecha o menu
    assert!(matches!(
        operacoes(&p, &tipo(SAB, TipoDia::Revisao), agora()),
        Err(Erro::LoteVazio)
    ));
    Ok(())
}

#[test]
fn troca_leva_o_dia_de_revisao() -> R {
    let mut p = com_tipo(&sabado_livre()?, SAB, TipoDia::Revisao);
    let ops = operacoes(&p, &dias(QUA, SAB, Alcance::SoEstaSemana), agora())?;
    aplicar(&mut p, &ops)?;
    let s = semana(&p, SAB, agora());
    assert_eq!(dia(&s, QUA)?.tipo, TipoDia::Revisao);
    assert_eq!(dia(&s, SAB)?.tipo, TipoDia::Normal);
    Ok(())
}

/// A fila, as previsões e o tempo livre dos outros dias ficam como estavam.
#[test]
fn dia_de_revisao_nao_muda_a_fila() -> R {
    let com_livre = |p: Plano, minutos| Plano {
        tempo_livre_minutos_semana: minutos,
        ..p
    };
    // o domingo só com a Noite (120 min), menor que a manhã do sábado: se o sábado gastasse os
    // minutos dele inteiros, o domingo receberia assunto
    let mut com_domingo = com_livre(plano()?, 300);
    com_domingo.dias_ativos.push(Weekday::Sunday);
    com_domingo.mudancas = vec![MudancaNaGrade::Celula {
        desde: DOM,
        ate: Ate::Sempre,
        bloco: Linha(2),
        conteudo: FIS,
    }];
    // a terça só com a matéria cuja fila acabou: ela não está no tempo livre
    let mut sem_fila = com_os_blocos(
        &com_livre(plano()?, 600),
        TER,
        [Conteudo::Livre, QUI_MATERIA, Conteudo::Livre],
    );
    sem_fila.filas.insert(QUIMICA, Vec::new());
    for (nome, p, d) in [
        ("sábado livre", sabado_livre()?, SAB),
        ("com tempo livre", com_livre(sabado_livre()?, 300), SAB),
        ("esvaziado", com_livre(plano()?, 440), SAB),
        ("esvaziado, e a sexta", com_livre(plano()?, 600), SAB),
        ("blocos de tamanhos diferentes", com_domingo, SAB),
        ("fila que acabou", sem_fila, TER),
    ] {
        assert!(pode_revisar(&p, d, agora())?, "{nome}");
        let (ops, efeitos) = mudar(&p, &tipo(d, TipoDia::Revisao), agora())?;
        assert_eq!(efeitos, [], "{nome}");
        let mut depois = p.clone();
        let inversas = aplicar(&mut depois, &ops)?;
        for hoje in [SEG, d, SEG.saturating_add(jiff::Span::new().weeks(1))] {
            assert_eq!(
                motor::encaixar(&p, hoje),
                motor::encaixar(&depois, hoje),
                "{nome}, em {hoje}"
            );
        }
        let mut livres = motor::livres_da_semana(&p, SEG);
        livres.retain(|(dia, _)| *dia != d);
        assert_eq!(motor::livres_da_semana(&depois, SEG), livres, "{nome}");
        desfazer(&mut depois, &inversas)?;
        assert_eq!(depois, p, "{nome}");
    }
    Ok(())
}
