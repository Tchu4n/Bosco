//! Mudar a rotina pela Configuração (tarefa 2 do plano 6), na fixture `semana.json`: Matemática
//! toda manhã de segunda a sábado; na segunda, Física à tarde; na terça, Química à tarde; na
//! quinta, Biologia à tarde. A reta final começa em 1º de setembro, uma quarta.

mod comum;

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Agendada, Aniversario, AssuntoId, Ate, Conteudo, DiaEspecial, Linha, MateriaId, MudancaNaGrade,
    Perfil, Plano, Tarefa, TipoDia,
};
use bosco_nucleo::motor::{self, EventoRelevante, Situacao};
use bosco_nucleo::operacoes::Operacao;
use bosco_nucleo::rotina::{
    CelulaDaRotina, EfeitoNaRotina, LugarNaGrade, MateriaDaRotina, MudancaNaRotina, OQueSai,
    Rotina, TrocaQueContinua, ler, mudar, tabela,
};
use bosco_nucleo::semana::semana;
use bosco_nucleo::{mes, ontem};
use comum::{QUI, SEG, aplicar, materia_de, plano, sorteio};
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday, date};
use proptest::prelude::*;

type R = Result<(), Box<dyn Error>>;

const MAT: MateriaId = MateriaId(1);
const FIS: MateriaId = MateriaId(2);
const BIO: MateriaId = MateriaId(4);
const HUM: MateriaId = MateriaId(5);
const DOM: Date = date(2027, 1, 3);
const TER: Date = date(2027, 1, 5);
const QUARTA: Date = date(2027, 1, 6);
const QUINTA: Date = date(2027, 1, 7);

fn grade(celulas: &[(Weekday, u8)], conteudo: Conteudo) -> MudancaNaRotina {
    let celulas = celulas
        .iter()
        .map(|&(dia, bloco)| LugarNaGrade { dia, bloco })
        .collect();
    MudancaNaRotina::Grade { celulas, conteudo }
}

fn celula(desde: Date, ate: Ate, bloco: u8, materia: MateriaId) -> MudancaNaGrade {
    MudancaNaGrade::Celula {
        desde,
        ate,
        bloco: Linha(bloco),
        conteudo: Conteudo::Materia(materia),
    }
}

fn troca(a: Date, b: Date, ate: Ate) -> MudancaNaGrade {
    MudancaNaGrade::Troca {
        desde: a,
        ate,
        a: a.weekday(),
        b: b.weekday(),
    }
}

/// O dia da semana em que a mudança da quinta de manhã para Física começa.
fn quinta_de_manha(p: &Plano, agora: DateTime) -> Result<Option<Date>, Erro> {
    let quinta = grade(&[(Weekday::Thursday, 0)], Conteudo::Materia(FIS));
    let (ops, efeito) = mudar(p, &quinta, agora)?;
    aplicar(p, &ops)?;
    Ok(efeito.desde)
}

/// O que a grade dá ao bloco de `dia`, sem o passado vazio.
fn no_dia(p: &Plano, dia: Date, bloco: u8) -> Conteudo {
    semana(p, dia, dia.at(0, 0, 0, 0))
        .dias
        .into_iter()
        .filter(|d| d.dia == dia)
        .flat_map(|d| d.celulas)
        .find(|c| c.bloco == bloco)
        .map_or(Conteudo::Livre, |c| c.conteudo)
}

fn na_tabela(p: &Plano, dia: Weekday, bloco: u8) -> Option<Conteudo> {
    tabela(p)
        .into_iter()
        .find(|(d, b, _)| (*d, *b) == (dia, bloco))
        .map(|(_, _, conteudo)| conteudo)
}

/// Quando termina cada matéria ativa com assunto aberto; `None` na que não termina.
fn terminam(p: &Plano, hoje: Date) -> BTreeMap<MateriaId, Option<Date>> {
    let previsao = motor::encaixar(p, hoje).previsao;
    let feita = |id, parte| {
        p.feitas
            .iter()
            .any(|f| (f.tarefa.assunto, f.tarefa.parte) == (id, parte))
    };
    p.materias_ativas()
        .map(|(m, _)| m)
        .filter(|m| {
            let mut fila = p.filas.get(m).into_iter().flatten();
            fila.any(|a| (1..=a.blocos).any(|parte| !feita(a.id, parte)))
        })
        .map(|m| (m, previsao.get(&m).copied()))
        .collect()
}

/// O efeito mostrado é o do plano gravado; devolve o que não bate.
fn efeito_errado(p: &Plano, q: &Plano, e: &EfeitoNaRotina, hoje: Date) -> Option<String> {
    let (antes, depois) = (terminam(p, hoje), terminam(q, hoje));
    let ultima = |t: &BTreeMap<_, Option<Date>>| t.values().flatten().max().copied();
    if (e.termina_antes, e.termina) != (ultima(&antes), ultima(&depois)) {
        return Some(format!("termina: {e:?}\n{antes:?}\n{depois:?}"));
    }
    let data = |t: &BTreeMap<_, Option<Date>>, m| t.get(&m).copied().flatten();
    for (m, _) in q.materias_ativas() {
        let mostrado = e.efeitos.iter().find(|x| x.materia == m);
        let certo = match mostrado {
            Some(x) => (x.antes, x.termina) == (data(&antes, m), data(&depois, m)),
            None => data(&antes, m) == data(&depois, m),
        };
        if !certo {
            return Some(format!("{m:?}: {mostrado:?}\n{antes:?}\n{depois:?}"));
        }
    }
    e.efeitos
        .iter()
        .find(|x| {
            q.materias
                .get(&x.materia)
                .is_none_or(|m| m.apagada.is_some())
        })
        .map(|x| format!("efeito de matéria apagada: {x:?}"))
}

// ---------- apagar ----------

#[test]
fn apagar_guarda_o_feito() -> R {
    let mut p = plano(5, Some(SEG))?;
    // Física: a de segunda no bloco dela e uma adiantada, na manhã de hoje
    p.feitas = [
        Tarefa {
            dia: SEG,
            bloco: 1,
            assunto: AssuntoId(2001),
            parte: 1,
        },
        Tarefa {
            dia: TER,
            bloco: 0,
            assunto: AssuntoId(2002),
            parte: 1,
        },
    ]
    .map(Into::into)
    .to_vec();
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(2003),
        parte: 1,
        dia: QUINTA,
        bloco: 2,
        minutos: 60,
    }];
    let agora = TER.at(10, 0, 0, 0);
    let (ops, efeito) = mudar(&p, &MudancaNaRotina::ApagarMateria { id: FIS }, agora)?;
    assert_eq!(
        efeito.saem,
        Some(OQueSai {
            assuntos: 3,
            blocos: 2,
            feitas: 2
        })
    );
    let q = aplicar(&p, &ops)?;
    assert_eq!(efeito_errado(&p, &q, &efeito, TER), None);
    assert_eq!(q.materias[&FIS].apagada, Some(TER));
    assert_eq!(q.feitas, p.feitas);
    assert_eq!(q.filas, p.filas);

    let janeiro = mes::mes(&q, 2027, 1, TER);
    for dia in [SEG, TER] {
        let d = janeiro.dias.iter().find(|d| d.dia == dia).ok_or("dia")?;
        assert!(d.cores.contains(&"materia/fis".to_owned()), "{d:?}");
    }
    let hoje = motor::hoje(&q, agora);
    let feita = hoje
        .blocos
        .iter()
        .flat_map(|b| &b.tarefas)
        .find(|t| t.assunto == AssuntoId(2002))
        .ok_or("a feita sumiu do Hoje")?;
    assert!(feita.feita);
    assert_eq!(
        (feita.nome.as_str(), feita.materia.as_str()),
        ("Física 2", "Física")
    );
    // a presa sai junto, e nada aberto dela sobra
    let tarefas = motor::encaixar(&q, TER).tarefas;
    let abertas = tarefas.iter().filter(|t| !q.esta_feita(t));
    assert_eq!(
        abertas
            .filter(|t| materia_de(&q, t.assunto) == Some(FIS))
            .count(),
        0
    );
    assert!(tabela(&q).iter().all(|c| c.2 != Conteudo::Materia(FIS)));
    Ok(())
}

/// Às 10h, com a de Física aberta na Manhã: ela sai, e não volta presa.
#[test]
fn apagar_tira_a_tarefa_em_andamento() -> R {
    let mut p = plano(5, Some(SEG))?;
    p.mudancas = vec![celula(TER, Ate::Sempre, 0, FIS)];
    let agora = TER.at(10, 0, 0, 0);
    let (ops, _) = mudar(&p, &MudancaNaRotina::ApagarMateria { id: FIS }, agora)?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(q.agendadas, []);
    assert_eq!(motor::hoje(&q, agora).blocos[0].tarefas, []);
    Ok(())
}

/// Às 15h de segunda, com Física 1 feita na Tarde: apagar Física e desmarcar a feita, também se ela
/// já estava presa. Nada de Física volta aberto; na véspera da data, a presa fica como era.
#[test]
fn desmarcar_a_feita_da_apagada() -> R {
    let agora = SEG.at(15, 0, 0, 0);
    let fisica_1 = Tarefa {
        dia: SEG,
        bloco: 1,
        assunto: AssuntoId(2001),
        parte: 1,
    };
    let presa = Agendada {
        assunto: AssuntoId(2001),
        parte: 1,
        dia: SEG,
        bloco: 1,
        minutos: 150,
    };
    for agendadas in [vec![], vec![presa]] {
        let mut p = plano(5, Some(DOM))?;
        p.feitas = vec![fisica_1.into()];
        p.agendadas.clone_from(&agendadas);
        let (ops, _) = mudar(&p, &MudancaNaRotina::ApagarMateria { id: FIS }, agora)?;
        let q = aplicar(&p, &ops)?;
        let mut q = aplicar(&q, &[Operacao::DesmarcarFeita(fisica_1.into())])?;
        let de_fisica = |p: &Plano| {
            let hoje = no_hoje(p, agora);
            hoje.iter().any(|t| t.3 == "Física")
        };
        assert!(!de_fisica(&q));
        assert!(!motor::encaixar(&q, SEG).previsao.contains_key(&FIS));
        q.materias.get_mut(&FIS).ok_or("Física")?.apagada = Some(TER);
        assert!(de_fisica(&q));
        assert!(q.agendadas.starts_with(&agendadas));
    }
    Ok(())
}

#[test]
fn apagar_a_ultima() -> R {
    let mut p = plano(5, Some(DOM))?;
    let agora = SEG.at(5, 0, 0, 0);
    let apagar = |p: &Plano, id| mudar(p, &MudancaNaRotina::ApagarMateria { id }, agora);
    for (id, m) in &mut p.materias {
        m.apagada = (*id != MAT).then_some(SEG);
    }
    assert!(matches!(apagar(&p, MAT), Err(Erro::UltimaMateria)));
    for id in [FIS, MateriaId(9)] {
        assert!(matches!(
            apagar(&p, id),
            Err(Erro::MateriaInexistente(x)) if x == id
        ));
    }
    Ok(())
}

#[test]
fn apagar_com_ontem_pendente() -> R {
    // a segunda deixou Matemática e Física abertas
    let p = plano(5, Some(DOM))?;
    let agora = TER.at(5, 0, 0, 0);
    let perguntas = |p: &Plano| ontem::ficou_de_ontem(p, agora);
    assert!(perguntas(&p).is_some());
    let apagar = |id| mudar(&p, &MudancaNaRotina::ApagarMateria { id }, agora);
    assert!(matches!(apagar(FIS), Err(Erro::OntemSemResposta)));
    let q = aplicar(&p, &apagar(QUI)?.0)?;
    let tarefas = |p: &Plano| perguntas(p).map(|f| f.tarefas);
    assert_eq!(tarefas(&q), tarefas(&p));
    Ok(())
}

/// Sem Física, o tempo livre da semana recua até a manhã de sexta e tiraria Matemática da pergunta.
#[test]
fn apagar_nao_tira_a_pergunta_de_outra_materia() -> R {
    let sexta = date(2027, 1, 15);
    let mut p = plano(60, Some(sexta.yesterday()?))?;
    p.tempo_livre_minutos_semana = 480;
    let agora = date(2027, 1, 16).at(5, 0, 0, 0);
    let perguntas: Vec<_> = perguntas(&p, agora)
        .iter()
        .map(|t| (t.dia, t.bloco, materia_de(&p, t.assunto)))
        .collect();
    assert_eq!(perguntas, [(sexta, 0, Some(MAT))]);
    assert!(matches!(
        mudar(&p, &MudancaNaRotina::ApagarMateria { id: FIS }, agora),
        Err(Erro::OntemSemResposta)
    ));
    Ok(())
}

// ---------- perfil, criar e editar ----------

#[test]
fn perfil_criar_e_editar() -> R {
    let p = plano(5, None)?;
    let agora = SEG.at(5, 0, 0, 0);
    let perfil = |nome: &str| {
        MudancaNaRotina::Perfil(Perfil {
            nome: nome.into(),
            aniversario: Some(Aniversario { dia: 29, mes: 2 }),
        })
    };
    let (ops, _) = mudar(&p, &perfil(" Ana "), agora)?;
    // sem o dia resolvido: o perfil não mexe no plano
    assert_eq!(ops.len(), 1);
    let q = aplicar(&p, &ops)?;
    assert_eq!(q.perfil.nome, "Ana");
    assert!(matches!(
        mudar(&q, &perfil("Ana"), agora),
        Err(Erro::LoteVazio)
    ));

    let criar = |nome: &str| MudancaNaRotina::CriarMateria {
        nome: nome.into(),
        icone: "pen".into(),
        cor: "materia/lin".into(),
    };
    let (ops, efeito) = mudar(&p, &criar(" Redação "), agora)?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(q.materias[&MateriaId(6)].nome, "Redação");
    assert_eq!(q.dia_resolvido, Some(DOM));
    assert_eq!(efeito.efeitos, []);
    assert!(efeito.termina.is_some() && efeito.termina == efeito.termina_antes);
    assert!(matches!(
        mudar(&p, &criar("FÍSICA"), agora),
        Err(Erro::NomeDeMateriaRepetido(_))
    ));

    let editar = |id, nome: &str| MudancaNaRotina::EditarMateria {
        id,
        nome: nome.into(),
        icone: "atom".into(),
        cor: "materia/fis".into(),
    };
    assert!(matches!(
        mudar(&p, &editar(FIS, " Física "), agora),
        Err(Erro::LoteVazio)
    ));
    let (ops, efeito) = mudar(&p, &editar(FIS, "Física 2"), agora)?;
    assert_eq!(aplicar(&p, &ops)?.materias[&FIS].nome, "Física 2");
    assert_eq!(efeito.efeitos, []);
    let mut apagada = p.clone();
    apagada.materias.get_mut(&FIS).ok_or("Física")?.apagada = Some(SEG);
    for (p, id) in [(&apagada, FIS), (&p, MateriaId(9))] {
        assert!(matches!(
            mudar(p, &editar(id, "Outra"), agora),
            Err(Erro::MateriaInexistente(x)) if x == id
        ));
    }
    Ok(())
}

/// O plano antigo tem a fila sem a matéria: a nova não herda essa fila.
#[test]
fn criar_nao_reusa_o_numero_de_uma_fila() -> R {
    let mut p = plano(5, Some(DOM))?;
    p.materias.retain(|id, _| *id == MAT);
    let redacao = MudancaNaRotina::CriarMateria {
        nome: "Redação".into(),
        icone: String::new(),
        cor: String::new(),
    };
    let q = aplicar(&p, &mudar(&p, &redacao, SEG.at(5, 0, 0, 0))?.0)?;
    assert!(q.materias.contains_key(&MateriaId(6)));
    Ok(())
}

// ---------- a grade ----------

#[test]
fn grade_na_quinta_as_10h() -> R {
    let seguinte = QUINTA.checked_add(1.week())?;
    let quinta = plano(60, Some(QUARTA))?;
    assert_eq!(
        quinta_de_manha(&quinta, QUINTA.at(10, 0, 0, 0))?,
        Some(seguinte)
    );
    // antes de a Manhã começar, ainda vale hoje
    assert_eq!(
        quinta_de_manha(&quinta, QUINTA.at(5, 0, 0, 0))?,
        Some(QUINTA)
    );
    let quarta = plano(60, Some(TER))?;
    assert_eq!(
        quinta_de_manha(&quarta, QUARTA.at(10, 0, 0, 0))?,
        Some(QUINTA)
    );
    Ok(())
}

#[test]
fn grade_com_hoje_trocado() -> R {
    let seguinte = QUINTA.checked_add(1.week())?;
    // na terça a grade de hoje é a da quinta; na quarta, a da quinta já passou, na terça
    for (ontem, hoje) in [(SEG, TER), (TER, QUARTA)] {
        let mut p = plano(60, Some(ontem))?;
        p.mudancas = vec![troca(TER, QUINTA, Ate::Dia(QUINTA))];
        assert_eq!(
            quinta_de_manha(&p, hoje.at(10, 0, 0, 0))?,
            Some(seguinte),
            "{hoje}"
        );
    }
    Ok(())
}

/// Achado pelo sorteio. Sexta e sábado trocados nesta semana, e a manhã de hoje já feita com a parte
/// que era de amanhã: com a grade nova, a proteção põe essa feita em outro bloco, e a manhã
/// ganharia outra tarefa.
#[test]
fn grade_nao_abre_vaga_na_manha_feita() -> R {
    let [sexta, sabado] = [15, 16].map(|dia| date(2027, 1, dia));
    let feita = |dia, assunto| Tarefa {
        dia,
        bloco: 0,
        assunto: AssuntoId(assunto),
        parte: 1,
    };
    let mut p = plano(6, Some(sexta.yesterday()?))?;
    p.filas.get_mut(&MAT).ok_or("Matemática")?[5].blocos = 2;
    p.feitas = [
        feita(date(2027, 1, 11), 1001),
        feita(date(2027, 1, 12), 1002),
        feita(date(2027, 1, 13), 1003),
        feita(date(2027, 1, 14), 1004),
        feita(sexta, 1006),
    ]
    .map(Into::into)
    .to_vec();
    p.mudancas = vec![
        celula(sexta, Ate::Dia(sexta), 1, MAT),
        troca(sexta, sabado, Ate::Dia(sabado)),
    ];
    let agora = sexta.at(6, 0, 0, 0);
    let mudanca = grade(&[(Weekday::Friday, 0)], Conteudo::Materia(FIS));
    let (ops, efeito) = mudar(&p, &mudanca, agora)?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(no_hoje(&q, agora)[0], no_hoje(&p, agora)[0]);
    assert_eq!(abertas(&q, sexta), abertas(&p, sexta));
    assert_eq!(efeito.desde, Some(date(2027, 1, 22)));
    Ok(())
}

#[test]
fn grade_vence_a_sem_fim_e_respeita_a_com_fim() -> R {
    let mut p = plano(60, Some(DOM))?;
    let semana_3 = date(2027, 1, 21);
    p.mudancas = vec![
        celula(QUINTA, Ate::Sempre, 1, QUI),
        celula(semana_3, Ate::Dia(semana_3), 1, BIO),
    ];
    let fisica = Conteudo::Materia(FIS);
    let mudanca = grade(&[(Weekday::Thursday, 1)], fisica.clone());
    let (ops, efeito) = mudar(&p, &mudanca, SEG.at(5, 0, 0, 0))?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(na_tabela(&q, Weekday::Thursday, 1), Some(fisica.clone()));
    assert_eq!(no_dia(&q, date(2027, 1, 14), 1), fisica);
    assert_eq!(no_dia(&q, semana_3, 1), Conteudo::Materia(BIO));
    assert_eq!(
        efeito.continuam,
        [TrocaQueContinua {
            conteudo: Conteudo::Materia(BIO),
            materia: Some("Biologia".into()),
            ate: Ate::Dia(semana_3),
            desde: semana_3,
        }]
    );
    // escolher o que já está lá não grava
    assert!(matches!(
        mudar(&q, &mudanca, SEG.at(5, 0, 0, 0)),
        Err(Erro::LoteVazio)
    ));
    Ok(())
}

/// Na quinta à tarde, Química só em 21/1, Biologia só em 25/2 e Humanas sem fim a partir de 11/2,
/// criadas em qualquer ordem: Física vale em todas as quintas, menos onde uma com fim já aparecia.
#[test]
fn com_fim_antes_de_uma_sem_fim_futura() -> R {
    let [so_21, so_25] = [date(2027, 1, 21), date(2027, 2, 25)];
    let mudancas = [
        celula(so_21, Ate::Dia(so_21), 1, QUI),
        celula(date(2027, 2, 11), Ate::Sempre, 1, HUM),
        celula(so_25, Ate::Dia(so_25), 1, BIO),
    ];
    let fisica = Conteudo::Materia(FIS);
    let mudanca = grade(&[(Weekday::Thursday, 1)], fisica.clone());
    for ordem in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut p = plano(60, Some(DOM))?;
        p.mudancas = ordem.map(|i| mudancas[i].clone()).to_vec();
        let (ops, efeito) = mudar(&p, &mudanca, SEG.at(5, 0, 0, 0))?;
        let q = aplicar(&p, &ops)?;
        let mut continuam = Vec::new();
        for dia in QUINTA.series(1.week()).take(12) {
            let era = no_dia(&p, dia, 1);
            let com_fim = (dia == so_21 && era == Conteudo::Materia(QUI))
                || (dia == so_25 && era == Conteudo::Materia(BIO));
            let certo = if com_fim {
                continuam.push(dia);
                era
            } else {
                fisica.clone()
            };
            assert_eq!(no_dia(&q, dia, 1), certo, "{ordem:?} {dia}");
        }
        assert!(continuam.contains(&so_21));
        assert_eq!(na_tabela(&q, Weekday::Thursday, 1), Some(fisica.clone()));
        assert_eq!(efeito.desde, Some(QUINTA));
        let mostradas: Vec<_> = efeito.continuam.iter().map(|t| t.desde).collect();
        assert_eq!(mostradas, continuam, "{ordem:?}");
    }
    Ok(())
}

/// Física já começa em fevereiro e Humanas em março: escolher Física não grava outra Física igual à
/// de fevereiro.
#[test]
fn nao_repete_a_que_ja_e_igual() -> R {
    let mut p = plano(60, Some(DOM))?;
    p.mudancas = vec![
        celula(date(2027, 2, 11), Ate::Sempre, 1, FIS),
        celula(date(2027, 3, 11), Ate::Sempre, 1, HUM),
    ];
    let mudanca = grade(&[(Weekday::Thursday, 1)], Conteudo::Materia(FIS));
    let (ops, _) = mudar(&p, &mudanca, SEG.at(5, 0, 0, 0))?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(q.mudancas.len(), 4);
    let mut dias = QUINTA.series(1.week()).take(12);
    assert!(dias.all(|dia| no_dia(&q, dia, 1) == Conteudo::Materia(FIS)));
    Ok(())
}

/// Com Humanas a partir de fevereiro, cada escolha grava duas: a de já e a de fevereiro. As que
/// ficaram por baixo não ganham outra, senão a lista dobraria a cada escolha.
#[test]
fn escolher_de_novo_nao_dobra_a_lista() -> R {
    let mut p = plano(60, Some(DOM))?;
    p.mudancas = vec![celula(date(2027, 2, 11), Ate::Sempre, 1, HUM)];
    for (n, m) in [FIS, MAT, FIS, MAT, FIS, MAT].into_iter().enumerate() {
        let mudanca = grade(&[(Weekday::Thursday, 1)], Conteudo::Materia(m));
        let (ops, _) = mudar(&p, &mudanca, SEG.at(5, 0, 0, 0))?;
        p = aplicar(&p, &ops)?;
        assert_eq!(p.mudancas.len(), 1 + 2 * (n + 1));
        let mut dias = QUINTA.series(1.week()).take(12);
        assert!(dias.all(|dia| no_dia(&p, dia, 1) == Conteudo::Materia(m)));
    }
    Ok(())
}

/// Biologia só na terça 12/1, e terça e quinta trocadas naquela semana: ela aparece na quinta.
#[test]
fn continua_no_dia_para_onde_foi() -> R {
    let mut p = plano(60, Some(DOM))?;
    let [terca, quinta] = [12, 14].map(|dia| date(2027, 1, dia));
    p.mudancas = vec![
        celula(terca, Ate::Dia(terca), 1, BIO),
        troca(terca, quinta, Ate::Dia(quinta)),
    ];
    let mudanca = grade(&[(Weekday::Tuesday, 1)], Conteudo::Materia(FIS));
    let (ops, efeito) = mudar(&p, &mudanca, SEG.at(5, 0, 0, 0))?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(no_dia(&q, quinta, 1), Conteudo::Materia(BIO));
    let datas: Vec<_> = efeito.continuam.iter().map(|t| t.desde).collect();
    assert_eq!(datas, [quinta]);
    Ok(())
}

/// Às 20h, com a Noite de Treinamento em andamento: o bloco não muda hoje.
#[test]
fn bloco_em_andamento_nao_muda() -> R {
    let p = plano(60, Some(DOM))?;
    let mudanca = grade(&[(Weekday::Monday, 2)], Conteudo::Materia(FIS));
    let (_, efeito) = mudar(&p, &mudanca, SEG.at(20, 0, 0, 0))?;
    assert_eq!(efeito.desde, Some(date(2027, 1, 11)));
    Ok(())
}

/// Às 15h de sábado, a presa da Manhã foi feita e marcada na Tarde, e o tempo livre cobre as duas.
/// Uma matéria à noite tiraria a Manhã do tempo livre, e ela ganharia outra tarefa.
#[test]
fn manha_vazia_que_ja_teve_tarefa_nao_ganha_outra() -> R {
    let sabado = date(2027, 1, 16);
    let mut p = plano(60, Some(sabado.yesterday()?))?;
    p.tempo_livre_minutos_semana = 270;
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(2001),
        parte: 1,
        dia: sabado,
        bloco: 0,
        minutos: 290,
    }];
    p.feitas = vec![
        Tarefa {
            dia: sabado,
            bloco: 1,
            assunto: AssuntoId(2001),
            parte: 1,
        }
        .into(),
    ];
    let agora = sabado.at(15, 0, 0, 0);
    assert_eq!(abertas(&p, sabado), BTreeSet::new());
    let mudanca = grade(&[(Weekday::Saturday, 2)], Conteudo::Materia(FIS));
    let (ops, efeito) = mudar(&p, &mudanca, agora)?;
    assert_eq!(abertas(&aplicar(&p, &ops)?, sabado), BTreeSet::new());
    assert_eq!(efeito.desde, Some(date(2027, 1, 23)));
    Ok(())
}

/// Segunda e sábado trocados: o tempo livre da semana cai na Manhã de hoje, trocada só hoje, e a
/// mudança na terça a soltaria. Às 11:00 ela já acabou e vira Livre; às 8:00 ainda pode receber, e a
/// troca continua. (Caso achado pelo sorteio em 2026-12-27.)
#[test]
fn troca_de_hoje_so_sai_do_bloco_que_acabou() -> R {
    let sabado = date(2027, 1, 9);
    for (hora, acabou) in [(8, false), (11, true)] {
        let agora = SEG.at(hora, 0, 0, 0);
        let mut soltas = 0;
        for livre in (120..=300).step_by(20) {
            let mut p = plano(60, Some(DOM))?;
            p.tempo_livre_minutos_semana = livre;
            p.mudancas = vec![
                troca(SEG, sabado, Ate::Dia(sabado)),
                celula(SEG, Ate::Dia(SEG), 0, MAT),
            ];
            let mudanca = grade(&[(Weekday::Tuesday, 0)], Conteudo::Livre);
            let (ops, _) = mudar(&p, &mudanca, agora)?;
            let na_manha = |p: &Plano| {
                motor::encaixar(p, SEG)
                    .tarefas
                    .iter()
                    .any(|t| (t.dia, t.bloco) == (SEG, 0))
            };
            let mut sem_protecao = p.clone();
            for op in ops
                .iter()
                .filter(|op| matches!(op, Operacao::InserirMudancaNaGrade { .. }))
            {
                op.aplicar(&mut sem_protecao)?;
            }
            let solta = !na_manha(&p) && na_manha(&sem_protecao);
            soltas += usize::from(solta);
            let [antes, fica] = onde_aparece(&p, 1, &ops, SEG).ok_or("a troca tem fim")?;
            assert_eq!(antes, [SEG]);
            assert_eq!(
                fica.is_empty(),
                solta && acabou,
                "{livre} às {hora}h: {ops:?}"
            );
            assert_eq!(
                na_manha(&aplicar(&p, &ops)?),
                na_manha(&p) || (solta && !acabou)
            );
        }
        assert!(soltas > 0, "às {hora}h nenhum caso soltou a Manhã");
    }
    Ok(())
}

/// Terça e domingo trocados sem fim só a partir de fevereiro: o domingo só recebe algo dali em
/// diante.
#[test]
fn comeca_em_dia_de_estudo() -> R {
    let mut p = plano(60, Some(DOM))?;
    let domingo = date(2027, 2, 7);
    p.mudancas = vec![troca(date(2027, 2, 2), domingo, Ate::Sempre)];
    let mudanca = grade(&[(Weekday::Sunday, 0)], Conteudo::Materia(FIS));
    let (_, efeito) = mudar(&p, &mudanca, SEG.at(5, 0, 0, 0))?;
    assert_eq!(efeito.desde, Some(domingo));
    Ok(())
}

/// Só continua a que ainda manda em algum dia, com outro conteúdo.
#[test]
fn continuam_so_as_que_mandam() -> R {
    let mut p = plano(60, Some(DOM))?;
    let [na_2, na_3, na_4] = [14, 21, 28].map(|dia| date(2027, 1, dia));
    p.mudancas = vec![
        celula(na_2, Ate::Dia(na_2), 1, BIO),
        // por cima da de cima
        celula(na_2, Ate::Dia(na_2), 1, QUI),
        // o mesmo que a escolha
        celula(na_3, Ate::Dia(na_3), 1, FIS),
        // de outra célula
        celula(na_4, Ate::Dia(na_4), 0, BIO),
    ];
    let fisica = Conteudo::Materia(FIS);
    let (_, efeito) = mudar(
        &p,
        &grade(&[(Weekday::Thursday, 1)], fisica.clone()),
        SEG.at(5, 0, 0, 0),
    )?;
    let datas: Vec<_> = efeito
        .continuam
        .iter()
        .map(|t| (t.desde, t.conteudo.clone()))
        .collect();
    assert_eq!(datas, [(na_2, Conteudo::Materia(QUI))]);

    // a de matéria apagada aparece como Livre
    p.materias.get_mut(&QUI).ok_or("Química")?.apagada = Some(SEG);
    let (_, efeito) = mudar(
        &p,
        &grade(&[(Weekday::Thursday, 1)], fisica),
        SEG.at(5, 0, 0, 0),
    )?;
    assert_eq!(efeito.continuam.len(), 1);
    assert_eq!(
        (&efeito.continuam[0].conteudo, &efeito.continuam[0].materia),
        (&Conteudo::Livre, &None)
    );
    Ok(())
}

#[test]
fn plano_que_nao_comecou() -> R {
    let mut p = plano(60, None)?;
    p.inicio = QUARTA;
    p.fases[0].inicio = QUARTA;
    let agora = date(2027, 1, 1).at(10, 0, 0, 0);
    let mudanca = grade(&[(Weekday::Tuesday, 0)], Conteudo::Materia(FIS));
    let (ops, efeito) = mudar(&p, &mudanca, agora)?;
    aplicar(&p, &ops)?;
    assert_eq!(efeito.desde, Some(date(2027, 1, 12)));
    assert_eq!(quinta_de_manha(&p, agora)?, Some(QUINTA));
    Ok(())
}

#[test]
fn ultima_semana_antes_da_reta_final() -> R {
    let quinta = date(2027, 8, 26);
    let sexta = date(2027, 8, 27);
    let mut p = plano(60, Some(quinta.yesterday()?))?;
    let agora = quinta.at(10, 0, 0, 0);
    assert!(matches!(quinta_de_manha(&p, agora), Err(Erro::LoteVazio)));
    let na_sexta = grade(&[(Weekday::Friday, 0)], Conteudo::Materia(FIS));
    assert_eq!(mudar(&p, &na_sexta, agora)?.1.desde, Some(sexta));

    // o Calendário nunca mostraria: outra troca manda até o fim da fase, ou o dia é de folga
    p.mudancas = vec![celula(
        sexta,
        Ate::FimDaFase {
            inicio: p.fases[1].inicio,
            fim: p.fases[1].fim,
        },
        0,
        BIO,
    )];
    assert!(matches!(mudar(&p, &na_sexta, agora), Err(Erro::LoteVazio)));
    p.mudancas.clear();
    p.dias_especiais = vec![DiaEspecial {
        dia: sexta,
        tipo: TipoDia::Folga,
    }];
    assert!(matches!(mudar(&p, &na_sexta, agora), Err(Erro::LoteVazio)));
    Ok(())
}

#[test]
fn atividade_em_tres_dias() -> R {
    let p = plano(60, Some(DOM))?;
    let agora = SEG.at(5, 0, 0, 0);
    let dias = [Weekday::Tuesday, Weekday::Wednesday, Weekday::Friday];
    // um lugar repetido conta uma vez
    let celulas: Vec<_> = dias.iter().chain(&dias[..1]).map(|d| (*d, 2)).collect();
    let atividade = |nome: &str| grade(&celulas, Conteudo::AtividadeFixa(nome.into()));
    let (ops, efeito) = mudar(&p, &atividade(" Treino "), agora)?;
    assert_eq!(ops.len(), 3);
    assert!(
        ops.iter()
            .all(|op| matches!(op, Operacao::InserirMudancaNaGrade { .. }))
    );
    assert_eq!(efeito.desde, Some(TER));
    // `aplicar` confere que desfazer volta ao idêntico
    let q = aplicar(&p, &ops)?;
    for dia in dias {
        let treino = Conteudo::AtividadeFixa("Treino".into());
        assert_eq!(na_tabela(&q, dia, 2), Some(treino));
    }
    for nome in ["  ", &"a".repeat(25)] {
        assert!(matches!(
            mudar(&p, &atividade(nome), agora),
            Err(Erro::NomeDeAtividadeInvalido(_))
        ));
    }
    Ok(())
}

/// O assistente grava atividades com mais de 24 letras, e o menu da célula as oferece.
#[test]
fn a_atividade_comprida_que_o_plano_ja_tem_vale_em_outra_celula() -> R {
    let mut p = plano(60, None)?;
    let agora = SEG.at(5, 0, 0, 0);
    let longa = Conteudo::AtividadeFixa("Provas isoladas de Matemática".into());
    p.mudancas = vec![MudancaNaGrade::Celula {
        desde: TER,
        ate: Ate::Sempre,
        bloco: Linha(0),
        conteudo: longa.clone(),
    }];
    let (ops, _) = mudar(&p, &grade(&[(Weekday::Wednesday, 1)], longa.clone()), agora)?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(na_tabela(&q, Weekday::Wednesday, 1), Some(longa));
    Ok(())
}

#[test]
fn celulas_e_conteudos_recusados() -> R {
    let mut p = plano(60, Some(DOM))?;
    let agora = SEG.at(5, 0, 0, 0);
    let fisica = Conteudo::Materia(FIS);
    let em = |p: &Plano, dia, bloco| mudar(p, &grade(&[(dia, bloco)], fisica.clone()), agora);
    assert!(matches!(
        em(&p, Weekday::Tuesday, 3),
        Err(Erro::BlocoInexistente(3))
    ));
    assert!(matches!(
        em(&p, Weekday::Sunday, 0),
        Err(Erro::DiaNaoTrocavel(_))
    ));
    // o domingo que virou terça, sem fim, é dia de estudo, e a terça não
    p.mudancas = vec![troca(TER, date(2027, 1, 10), Ate::Sempre)];
    assert!(matches!(
        em(&p, Weekday::Tuesday, 0),
        Err(Erro::DiaNaoTrocavel(_))
    ));
    let q = aplicar(&p, &em(&p, Weekday::Sunday, 0)?.0)?;
    assert_eq!(na_tabela(&q, Weekday::Sunday, 0), Some(fisica.clone()));

    p.materias.get_mut(&FIS).ok_or("Física")?.apagada = Some(SEG);
    for id in [FIS, MateriaId(9)] {
        let mudanca = grade(&[(Weekday::Thursday, 0)], Conteudo::Materia(id));
        assert!(matches!(
            mudar(&p, &mudanca, agora),
            Err(Erro::MateriaInexistente(x)) if x == id
        ));
    }
    assert!(matches!(
        mudar(&p, &grade(&[], Conteudo::Livre), agora),
        Err(Erro::LoteVazio)
    ));
    Ok(())
}

// ---------- o que a tela lê ----------

fn lido(p: &Plano, agora: DateTime) -> Result<Rotina, &'static str> {
    ler(p, agora).ok_or("sem rotina")
}

fn da_materia(r: &Rotina, id: MateriaId) -> Result<&MateriaDaRotina, &'static str> {
    r.materias.iter().find(|m| m.id == id).ok_or("matéria")
}

fn do_dia(r: &Rotina, dia: Weekday) -> Vec<&CelulaDaRotina> {
    r.celulas.iter().filter(|c| c.dia == dia).collect()
}

/// Cinco assuntos em cada fila, e `n` na de Química.
fn com_quimica(n: u32) -> Result<Plano, Box<dyn Error>> {
    let mut p = plano(5, None)?;
    let fila = p.filas.get_mut(&QUI).ok_or("Química")?;
    let modelo = fila.first().ok_or("fila vazia")?.clone();
    *fila = (1..=n)
        .map(|i| {
            let mut a = modelo.clone();
            a.id = AssuntoId(3000 + i);
            a
        })
        .collect();
    Ok(p)
}

#[test]
fn termina_antes_e_depois() -> R {
    let agora = SEG.at(5, 0, 0, 0);
    let vespera = date(2027, 8, 31);
    let r = lido(&com_quimica(5)?, agora)?;
    assert_eq!(r.fim.evento, EventoRelevante::RetaFinal);
    assert_eq!(r.fim.ultimo_dia, vespera);
    assert_eq!(r.fim.termina, Some(date(2027, 2, 2)));
    assert_eq!(r.fim.dias, -210);
    assert_eq!(r.fim.passam, Vec::<String>::new());
    assert!(!da_materia(&r, QUI)?.passa);
    assert!(!r.nada_abre);

    let r = lido(&com_quimica(200)?, agora)?;
    let quimica = da_materia(&r, QUI)?;
    assert!(quimica.passa && quimica.termina > Some(vespera));
    assert_eq!(r.fim.termina, quimica.termina);
    assert!(r.fim.dias > 0);
    assert_eq!(r.fim.passam, ["Química"]);
    assert_eq!(r.fim.nao_terminam, Vec::<String>::new());
    Ok(())
}

/// Química com 4 assuntos: a fila acaba antes do dia das presas, e vale o dia delas.
#[test]
fn grade_mostra_a_presa() -> R {
    let com_presas = |ids: &[u32], dia| -> Result<Rotina, Box<dyn Error>> {
        let mut p = com_quimica(4)?;
        p.agendadas = ids
            .iter()
            .map(|&id| Agendada {
                assunto: AssuntoId(id),
                parte: 1,
                dia,
                bloco: 1,
                minutos: 150,
            })
            .collect();
        Ok(lido(&p, SEG.at(5, 0, 0, 0))?)
    };
    let domingo = date(2027, 1, 17);
    let r = com_presas(&[3003, 3004], domingo)?;
    let quimica = da_materia(&r, QUI)?;
    assert_eq!((quimica.termina, quimica.passa), (Some(domingo), false));

    let na_reta_final = date(2027, 9, 5);
    let r = com_presas(&[3004], na_reta_final)?;
    let quimica = da_materia(&r, QUI)?;
    assert_eq!(
        (quimica.termina, quimica.passa),
        (Some(na_reta_final), true)
    );
    assert_eq!(r.fim.termina, Some(na_reta_final));
    assert_eq!(r.fim.passam, ["Química"]);
    Ok(())
}

#[test]
fn sem_bloco_nao_termina() -> R {
    let mut p = com_quimica(200)?;
    for grade in p.fases.iter_mut().filter_map(|f| f.grade.as_mut()) {
        grade.retain(|c| c.conteudo != Conteudo::Materia(QUI));
    }
    let r = lido(&p, SEG.at(5, 0, 0, 0))?;
    let quimica = da_materia(&r, QUI)?;
    assert_eq!(
        (quimica.blocos_por_semana, quimica.termina, quimica.passa),
        (0, None, false)
    );
    assert!(!quimica.sem_assuntos);
    // a tabela é a da última fase de Conteúdo, em que a quarta de manhã é Biologia
    assert_eq!(da_materia(&r, MAT)?.blocos_por_semana, 5);
    assert_eq!(r.fim.nao_terminam, ["Química"]);
    assert_eq!(r.fim.passam, Vec::<String>::new());
    assert!(r.fim.termina.is_some() && r.fim.dias < 0);
    Ok(())
}

/// Física apagada com uma feita e outra aberta, e mais nada a fazer: o dia da feita não é quando o
/// plano termina.
#[test]
fn apagada_nao_diz_quando_termina() -> R {
    let mut p = plano(2, Some(DOM))?;
    p.filas.retain(|m, _| *m == FIS);
    p.feitas = vec![
        Tarefa {
            dia: SEG,
            bloco: 1,
            assunto: AssuntoId(2001),
            parte: 1,
        }
        .into(),
    ];
    let agora = SEG.at(20, 0, 0, 0);
    assert!(lido(&p, agora)?.fim.termina.is_some());
    p.materias.get_mut(&FIS).ok_or("Física")?.apagada = Some(SEG);
    assert_eq!(lido(&p, agora)?.fim.termina, None);
    Ok(())
}

#[test]
fn fila_vazia_nao_conta() -> R {
    let mut p = com_quimica(0)?;
    let agora = SEG.at(5, 0, 0, 0);
    let r = lido(&p, agora)?;
    let quimica = da_materia(&r, QUI)?;
    assert!(quimica.sem_assuntos && quimica.pode_apagar);
    assert_eq!(quimica.termina, None);
    assert_eq!(r.fim.nao_terminam, Vec::<String>::new());

    // a última ativa não se apaga, e a apagada não aparece
    for (id, m) in &mut p.materias {
        m.apagada = (*id != QUI).then_some(SEG);
    }
    let r = lido(&p, agora)?;
    assert_eq!(r.materias.len(), 1);
    assert!(!da_materia(&r, QUI)?.pode_apagar);
    assert_eq!((r.fim.termina, r.fim.dias), (None, 0));
    p.fases.clear();
    assert_eq!(ler(&p, agora), None);
    Ok(())
}

#[test]
fn sem_reta_final_vale_a_data_limite() -> R {
    let mut p = plano(5, None)?;
    p.fases.pop();
    let r = lido(&p, SEG.at(5, 0, 0, 0))?;
    assert_eq!(r.fim.evento, EventoRelevante::DataLimite);
    assert_eq!(r.fim.ultimo_dia, p.limite);
    Ok(())
}

#[test]
fn domingo_trocado_sem_fim() -> R {
    let mut p = plano(5, None)?;
    let agora = SEG.at(5, 0, 0, 0);
    let r = lido(&p, agora)?;
    assert_eq!(r.blocos, ["Manhã", "Tarde", "Noite"]);
    assert_eq!(r.celulas.len(), 21);
    assert!(
        do_dia(&r, Weekday::Sunday)
            .iter()
            .all(|c| !c.de_estudo && !c.abre)
    );
    p.mudancas = vec![troca(TER, date(2027, 1, 10), Ate::Sempre)];
    let r = lido(&p, agora)?;
    assert!(
        do_dia(&r, Weekday::Sunday)
            .iter()
            .all(|c| c.de_estudo && c.abre)
    );
    assert!(
        do_dia(&r, Weekday::Tuesday)
            .iter()
            .all(|c| !c.de_estudo && !c.abre)
    );
    Ok(())
}

#[test]
fn na_reta_final() -> R {
    let p = plano(5, None)?;
    let r = lido(&p, date(2027, 9, 1).at(5, 0, 0, 0))?;
    assert!(r.celulas.iter().all(|c| !c.abre));
    assert!(r.nada_abre);
    Ok(())
}

#[test]
fn na_ultima_tarde_so_a_noite_de_hoje_abre() -> R {
    let p = plano(5, None)?;
    let r = lido(&p, date(2027, 8, 31).at(15, 0, 0, 0))?;
    let abrem: Vec<_> = r.celulas.iter().filter(|c| c.abre).collect();
    let abrem: Vec<_> = abrem.iter().map(|c| (c.dia, c.bloco)).collect();
    assert_eq!(abrem, [(Weekday::Tuesday, 2)]);
    assert!(!r.nada_abre);
    Ok(())
}

#[test]
fn terminar_no_ultimo_dia_nao_passa() -> R {
    // Química termina em 2 de fevereiro, o último dia da fase e do plano
    let mut p = com_quimica(5)?;
    let fim = date(2027, 2, 2);
    p.fases.truncate(1);
    for fase in &mut p.fases {
        fase.fim = fim;
    }
    p.limite = fim;
    let r = lido(&p, SEG.at(5, 0, 0, 0))?;
    assert_eq!((r.fim.ultimo_dia, r.fim.termina), (fim, Some(fim)));
    assert_eq!(r.fim.dias, 0);
    assert_eq!(r.fim.passam, Vec::<String>::new());
    Ok(())
}

#[test]
fn sem_blocos_gravados_nada_abre_nem_avisa() -> R {
    // o banco do Plano 1: `mudar` recusa qualquer célula, e não é por causa do fim do plano
    let mut p = plano(5, None)?;
    p.blocos.clear();
    let r = lido(&p, SEG.at(5, 0, 0, 0))?;
    assert_eq!(r.celulas.len(), 21);
    assert!(r.celulas.iter().all(|c| !c.abre));
    assert!(!r.nada_abre);
    Ok(())
}

#[test]
fn atividade_some_quando_sai_de_tudo() -> R {
    let mut p = plano(5, Some(DOM))?;
    let cedo = SEG.at(5, 0, 0, 0);
    let atividades = |p: &Plano, agora| lido(p, agora).map(|r| r.atividades);
    assert_eq!(atividades(&p, cedo)?, ["Treinamento"]);

    // uma exceção com fim: fora da tabela, no menu até passar
    let sexta = date(2027, 1, 8);
    p.mudancas = vec![MudancaNaGrade::Celula {
        desde: sexta,
        ate: Ate::Dia(sexta),
        bloco: Linha(2),
        conteudo: Conteudo::AtividadeFixa("Treino".into()),
    }];
    assert_eq!(atividades(&p, cedo)?, ["Treinamento", "Treino"]);
    let depois = SEG.checked_add(1.week())?.at(5, 0, 0, 0);
    assert_eq!(atividades(&p, depois)?, ["Treinamento"]);

    let livre = grade(&[(Weekday::Monday, 2)], Conteudo::Livre);
    let q = aplicar(&p, &mudar(&p, &livre, cedo)?.0)?;
    assert_eq!(atividades(&q, cedo)?, ["Treino"]);
    // com a Noite de hoje começada, a de hoje ainda vale
    let noite = SEG.at(20, 0, 0, 0);
    let q = aplicar(&p, &mudar(&p, &livre, noite)?.0)?;
    assert_eq!(na_tabela(&q, Weekday::Monday, 2), Some(Conteudo::Livre));
    assert_eq!(atividades(&q, noite)?, ["Treinamento", "Treino"]);
    assert_eq!(atividades(&q, TER.at(5, 0, 0, 0))?, ["Treino"]);
    Ok(())
}

// ---------- o efeito ----------

#[test]
fn efeito_e_o_gravado() -> R {
    // Química só na terça à tarde: 5 assuntos terminam em 2 de fevereiro, e o plano com ela
    let p = plano(5, Some(DOM))?;
    let agora = SEG.at(5, 0, 0, 0);
    let ver = |m: &MudancaNaRotina| -> Result<EfeitoNaRotina, Erro> {
        let (ops, efeito) = mudar(&p, m, agora)?;
        let q = aplicar(&p, &ops)?;
        assert_eq!(efeito_errado(&p, &q, &efeito, SEG), None);
        Ok(efeito)
    };
    let datas = |e: &EfeitoNaRotina| -> Vec<_> {
        let datas = e.efeitos.iter();
        datas
            .map(|x| (x.materia, x.antes, x.termina, x.vermelho))
            .collect()
    };
    let era = Some(date(2027, 2, 2));

    // mais um bloco, na quinta à tarde, que era de Biologia
    let mais = ver(&grade(&[(Weekday::Thursday, 1)], Conteudo::Materia(QUI)))?;
    assert_eq!(
        datas(&mais),
        [
            (QUI, era, Some(date(2027, 1, 19)), false),
            (BIO, Some(date(2027, 1, 19)), era, false)
        ]
    );
    assert_eq!((mais.termina_antes, mais.termina), (era, era));

    // sem o único bloco dela, não termina, e a data do plano é a das outras
    let nunca = ver(&grade(&[(Weekday::Tuesday, 1)], Conteudo::Livre))?;
    assert_eq!(datas(&nunca), [(QUI, era, None, true)]);
    assert_eq!(
        (nunca.termina_antes, nunca.termina),
        (era, Some(date(2027, 1, 21)))
    );

    let apaga = ver(&MudancaNaRotina::ApagarMateria { id: QUI })?;
    assert_eq!(datas(&apaga), []);
    assert_eq!(
        (apaga.termina_antes, apaga.termina),
        (era, Some(date(2027, 1, 21)))
    );
    Ok(())
}

// ---------- sorteio ----------

/// Dias depois de hoje, bloco, conteúdo e até quando: o dia, o fim da fase ou sempre.
type Extra = (i8, u8, u8, u8);

fn extras() -> impl Strategy<Value = Vec<Extra>> {
    prop::collection::vec((0..14i8, 0..3u8, 0..5u8, 0..3u8), 0..5)
}

fn conteudo(c: u8) -> Conteudo {
    match c {
        0 => Conteudo::Livre,
        4 => Conteudo::Revisao,
        5 => Conteudo::AtividadeFixa("Treino".into()),
        m => Conteudo::Materia(MateriaId(u32::from(m))),
    }
}

/// Mais mudanças de célula, no fim e no começo da lista.
fn por_extras(p: &mut Plano, hoje: Date, extras: &[Extra]) {
    for (i, (dias, bloco, c, fim)) in extras.iter().enumerate() {
        let desde = hoje.saturating_add(dias.days());
        let ate = match fim {
            0 => Ate::Dia(desde),
            1 => Ate::FimDaFase {
                inicio: p.fases[0].inicio,
                fim: p.fases[0].fim,
            },
            _ => Ate::Sempre,
        };
        let onde = if i % 2 == 0 { p.mudancas.len() } else { 0 };
        p.mudancas.insert(
            onde,
            MudancaNaGrade::Celula {
                desde,
                ate,
                bloco: Linha(*bloco),
                conteudo: conteudo(*c),
            },
        );
    }
}

/// O que a grade dá a cada bloco, da segunda de `segunda` até a véspera de `fim`, sem o passado
/// vazio.
fn grade_ate(p: &Plano, segunda: Date, fim: Date) -> Vec<(Date, u8, Conteudo)> {
    // a grade não olha as filas, e sem elas a conta é rápida
    let mut p = p.clone();
    p.filas.clear();
    segunda
        .series(1.week())
        .take_while(|dia| *dia < fim)
        .flat_map(|dia| semana(&p, dia, dia.at(0, 0, 0, 0)).dias)
        .filter(|d| d.dia < fim)
        .flat_map(|d| {
            let celulas = d.celulas.into_iter();
            celulas.map(move |c| (d.dia, c.bloco, c.conteudo))
        })
        .collect()
}

type Parte = (AssuntoId, u8);

/// As tarefas do Hoje: a parte, se está num bloco que já começou, se está feita e a matéria.
fn no_hoje(p: &Plano, agora: DateTime) -> Vec<(Parte, bool, bool, String)> {
    let blocos = motor::hoje(p, agora).blocos.into_iter();
    blocos
        .flat_map(|b| {
            let comecou = b.inicio <= agora.time();
            let tarefas = b.tarefas.into_iter();
            tarefas.map(move |t| ((t.assunto, t.parte), comecou, t.feita, t.materia))
        })
        .collect()
}

/// Os blocos de hoje que já começaram e tinham tarefa, planejada no começo do dia ou de agora.
fn comecados_com_tarefa(p: &Plano, agora: DateTime) -> BTreeSet<u8> {
    let hoje = agora.date();
    let mut comeco = p.clone();
    comeco.feitas.retain(|f| f.tarefa.dia < hoje);
    let abertas = motor::encaixar(p, hoje).tarefas.into_iter();
    motor::encaixar(&comeco, hoje)
        .tarefas
        .into_iter()
        .chain(abertas.filter(|t| !p.esta_feita(t)))
        .filter(|t| t.dia == hoje && p.blocos[usize::from(t.bloco)].inicio <= agora.time())
        .map(|t| t.bloco)
        .collect()
}

/// As abertas de hoje, no bloco para o qual o motor as planejou.
fn abertas(p: &Plano, hoje: Date) -> BTreeSet<(u8, Parte)> {
    let tarefas = motor::encaixar(p, hoje).tarefas.into_iter();
    tarefas
        .filter(|t| t.dia == hoje && !p.esta_feita(t))
        .map(|t| (t.bloco, (t.assunto, t.parte)))
        .collect()
}

fn perguntas(p: &Plano, agora: DateTime) -> Vec<Tarefa> {
    ontem::ficou_de_ontem(p, agora)
        .map_or_else(Vec::new, |f| f.tarefas.iter().map(|a| a.tarefa).collect())
}

/// Os dias, de hoje em diante, em que aparece a mudança `i` de `p`, se é de célula e tem fim,
/// antes e depois de `ops`. `None` se ela está por baixo de uma troca de dias sem fim (o caso raro
/// da spec) ou não é uma dessas.
fn onde_aparece(p: &Plano, i: usize, ops: &[Operacao], hoje: Date) -> Option<[Vec<Date>; 2]> {
    let marca = Conteudo::AtividadeFixa("marca".into());
    let mut p = p.clone();
    let sem_fim =
        |m: &MudancaNaGrade| matches!(m, MudancaNaGrade::Troca { ate, .. } if *ate == Ate::Sempre);
    if p.mudancas[i..].iter().any(sem_fim) {
        return None;
    }
    match &mut p.mudancas[i] {
        MudancaNaGrade::Celula { ate, conteudo, .. } if *ate != Ate::Sempre => {
            *conteudo = marca.clone();
        }
        _ => return None,
    }
    let mut q = p.clone();
    for op in ops {
        op.aplicar(&mut q).ok()?;
    }
    Some([p, q].map(|mut p| {
        p.dias_especiais.clear();
        grade_ate(&p, SEG, SEG.saturating_add(5.weeks()))
            .into_iter()
            .filter(|(dia, _, c)| *dia >= hoje && *c == marca)
            .map(|(dia, ..)| dia)
            .collect()
    }))
}

/// O bloco de `m` já acabou hoje e o lote o deixou Livre, só hoje, para não ganhar tarefa: ali a
/// troca com fim deixa de aparecer (decisão do dono em 2026-12-26, posterior a este sorteio).
fn virou_livre_hoje(p: &Plano, m: &MudancaNaGrade, ops: &[Operacao], agora: DateTime) -> bool {
    let MudancaNaGrade::Celula { bloco, .. } = m else {
        return false;
    };
    let hoje = agora.date();
    let blocos = motor::hoje(p, agora).blocos;
    let acabou = blocos
        .get(usize::from(bloco.0))
        .is_some_and(|b| b.fim <= agora.time());
    acabou
        && ops.contains(&Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: hoje,
            ate: Ate::Dia(hoje),
            bloco: *bloco,
            conteudo: Conteudo::Livre,
        }))
}

fn sem_fim(p: &Plano) -> Plano {
    let mut p = p.clone();
    p.mudancas.retain(|m| {
        let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
        *ate == Ate::Sempre
    });
    p.dias_especiais.clear();
    p
}

fn falha(e: impl std::fmt::Debug) -> TestCaseError {
    TestCaseError::fail(format!("{e:?}"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(700))]

    /// A prova de D4, com uma a três células num lote.
    #[test]
    fn sorteado_grade(
        s in sorteio(),
        lugares in prop::collection::vec((0..6i8, 0..3u8), 1..=3),
        c in 0..6u8,
        extra in extras(),
    ) {
        let (mut p, agora) = s.montar().map_err(|e| falha(e.to_string()))?;
        let hoje = agora.date();
        por_extras(&mut p, hoje, &extra);
        let novo = conteudo(c);
        let lugares: Vec<(Weekday, u8)> = lugares
            .iter()
            .map(|(dia, bloco)| (SEG.saturating_add(dia.days()).weekday(), *bloco))
            .collect();
        let era = tabela(&p);
        let (ops, efeito) = match mudar(&p, &grade(&lugares, novo.clone()), agora) {
            Err(Erro::LoteVazio) => {
                let igual = |l: &(Weekday, u8)| na_tabela(&p, l.0, l.1).as_ref() == Some(&novo);
                prop_assert!(lugares.iter().all(igual), "recusou o que mudaria");
                return Ok(());
            }
            Err(Erro::OntemSemResposta) => {
                prop_assert!(!perguntas(&p, agora).is_empty(), "recusou sem ter o que perguntar");
                return Ok(());
            }
            r => r.map_err(falha)?,
        };
        // `aplicar` confere que desfazer volta ao idêntico
        let q = aplicar(&p, &ops).map_err(falha)?;

        // o passado e a pergunta de ontem não mudam
        prop_assert_eq!(&q.feitas, &p.feitas);
        prop_assert_eq!(grade_ate(&q, SEG, hoje), grade_ate(&p, SEG, hoje));
        prop_assert_eq!(perguntas(&q, agora), perguntas(&p, agora));

        // a tabela mostra a escolha, e as outras células ficam
        for ((dia, bloco, fica), (_, _, antes)) in tabela(&q).iter().zip(&era) {
            let certo = if lugares.contains(&(*dia, *bloco)) { &novo } else { antes };
            prop_assert_eq!(fica, certo, "{:?} {}", dia, bloco);
        }

        // cada célula vale do dia dela em diante, por cima das sem fim, e começa em até 2 semanas
        let (antes, fica) = (sem_fim(&p), sem_fim(&q));
        let fim = SEG.saturating_add(8.weeks());
        let [antes, fica] = [antes, fica].map(|p| grade_ate(&p, SEG, fim));
        // a mudança de uma célula pode vir em várias inserções: a primeira diz quando começa
        let mut inicios: Vec<(Date, u8)> = Vec::new();
        for op in &ops {
            let Operacao::InserirMudancaNaGrade {
                mudanca: MudancaNaGrade::Celula { desde, bloco: Linha(bloco), .. }, ..
            } = op else { continue };
            if inicios.iter().any(|i| (i.0.weekday(), i.1) == (desde.weekday(), *bloco)) {
                continue;
            }
            prop_assert!((hoje..hoje.saturating_add(14.days())).contains(desde));
            inicios.push((*desde, *bloco));
            for (era, fica) in antes.iter().zip(&fica) {
                if (fica.0.weekday(), fica.1) == (desde.weekday(), *bloco) {
                    let certo = if fica.0 >= *desde { &novo } else { &era.2 };
                    prop_assert_eq!(&fica.2, certo, "{}", fica.0);
                }
            }
        }
        prop_assert_eq!(efeito.desde, inicios.iter().map(|i| i.0).min());

        // o bloco de hoje que já começou: nada sai, e o que tinha tarefa não ganha outra
        let (antes, fica) = (no_hoje(&p, agora), no_hoje(&q, agora));
        for t in antes.iter().filter(|t| t.1 || t.2) {
            prop_assert!(fica.iter().any(|x| (x.0, x.2) == (t.0, t.2)), "{:?} sumiu\n{:?}", t, fica);
        }
        let cheios = comecados_com_tarefa(&p, agora);
        for t in abertas(&q, hoje).difference(&abertas(&p, hoje)) {
            prop_assert!(!cheios.contains(&t.0), "{:?} apareceu com {:?}", t, ops);
        }

        prop_assert_eq!(efeito_errado(&p, &q, &efeito, hoje), None);
        // as com fim continuam onde apareciam, e o aviso diz um dia em que uma aparece
        for i in 0..p.mudancas.len() {
            if let Some([mut antes, fica]) = onde_aparece(&p, i, &ops, hoje) {
                if virou_livre_hoje(&p, &p.mudancas[i], &ops, agora) {
                    antes.retain(|dia| *dia != hoje);
                }
                prop_assert_eq!(fica, antes, "{:?} com {:?}", p.mudancas[i], ops);
            }
        }
        let mut normal = q.clone();
        normal.dias_especiais.clear();
        for (i, t) in efeito.continuam.iter().enumerate() {
            let mut mostrados = lugares.iter().map(|l| no_dia(&normal, t.desde, l.1));
            prop_assert!(mostrados.any(|m| m == t.conteudo), "{:?} não continua", t);
            prop_assert!(lugares.len() > 1 || !efeito.continuam[..i].contains(t), "{:?} repetida", t);
        }
    }

    #[test]
    fn sorteado_apagar(s in sorteio(), m in (1..4u32).prop_map(MateriaId), extra in extras()) {
        let (mut p, agora) = s.montar().map_err(|e| falha(e.to_string()))?;
        let hoje = agora.date();
        por_extras(&mut p, hoje, &extra);
        let dela = |id| materia_de(&p, id) == Some(m);
        let pendentes = perguntas(&p, agora);
        let recusa = pendentes.iter().any(|t| dela(t.assunto));
        let (ops, efeito) = match mudar(&p, &MudancaNaRotina::ApagarMateria { id: m }, agora) {
            // a de outra matéria também recusa, se o tempo livre da semana a tiraria da pergunta
            Err(Erro::OntemSemResposta) if !pendentes.is_empty() => return Ok(()),
            r => r.map_err(falha)?,
        };
        prop_assert!(!recusa, "apagou com a pergunta de ontem sobre ela");
        let q = aplicar(&p, &ops).map_err(falha)?;
        prop_assert_eq!(&q.feitas, &p.feitas);
        prop_assert_eq!(grade_ate(&q, SEG, hoje), grade_ate(&p, SEG, hoje));
        prop_assert_eq!(perguntas(&q, agora), pendentes);
        prop_assert!(tabela(&q).iter().all(|c| c.2 != Conteudo::Materia(m)));
        let tarefas = motor::encaixar(&q, hoje).tarefas;
        prop_assert!(tarefas.iter().all(|t| q.esta_feita(t) || !dela(t.assunto)));

        // o dia em andamento: só o que é dela sai (as feitas ficam), e nenhum bloco ganha tarefa
        let (antes, fica) = (no_hoje(&p, agora), no_hoje(&q, agora));
        // o dia que só mostrava os blocos com presas volta a ser um dia livre, sem blocos
        let livre = motor::hoje(&q, agora).situacao == Situacao::DiaLivre;
        for t in antes.iter().filter(|t| t.2 && !livre || t.1 && !t.2 && !dela(t.0.0)) {
            prop_assert!(fica.iter().any(|x| (x.0, x.2, &x.3) == (t.0, t.2, &t.3)), "{:?} sumiu", t);
        }
        let mut cheios = comecados_com_tarefa(&p, agora);
        for (bloco, parte) in abertas(&p, hoje) {
            if dela(parte.0) {
                cheios.remove(&bloco);
            }
        }
        for t in abertas(&q, hoje).difference(&abertas(&p, hoje)) {
            prop_assert!(!cheios.contains(&t.0), "{:?} apareceu com {:?}", t, ops);
        }
        prop_assert_eq!(efeito_errado(&p, &q, &efeito, hoje), None);
        let sai = efeito.saem.ok_or_else(|| falha("sem o que sai"))?;
        let feitas = p.feitas.iter().filter(|f| dela(f.tarefa.assunto)).count();
        prop_assert_eq!(usize::try_from(sai.feitas).map_err(falha)?, feitas);
    }
}
