//! O nome e as datas do plano (Plano 7), no plano da fixture `semana.json`: Base de 4 jan a 27 jun,
//! 2º semestre até 31 ago e reta final de 1 set a 7 nov de 2027.

#[path = "comum/aula.rs"]
mod aula;

use std::error::Error;

use aula::com_aula;
use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::configuracao::configuracao;
use bosco_nucleo::datas::{DadosDoPlano, EfeitoNoPlano, MudancaNoPlano, Reta, ler, mudar};
use bosco_nucleo::historico::Impedimento;
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, Conteudo, DiaEspecial, Fase, Feita, Linha, MateriaId, MudancaNaGrade,
    Plano, Tarefa, TipoDia, TipoFase,
};
use bosco_nucleo::motor::{self, EventoRelevante};
use bosco_nucleo::ontem;
use bosco_nucleo::operacoes::{Autor, Operacao, importar};
use bosco_nucleo::rotina;
use bosco_nucleo::semana::{self, Alcance, DiaDaSemana, MudancaNaSemana, Troca};
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, date};

type R = Result<(), Box<dyn Error>>;

const SEG: Date = date(2027, 1, 4);
const QUA: Date = date(2027, 1, 6);
const LIMITE: Date = date(2027, 11, 7);
const RETA: Date = date(2027, 9, 1);
const MAT: MateriaId = MateriaId(1);
const FIS: Conteudo = Conteudo::Materia(MateriaId(2));
const QUIMICA: Conteudo = Conteudo::Materia(MateriaId(3));

/// Com `por_materia` assuntos em cada fila e os dias até `resolvido` já respondidos.
fn plano(por_materia: usize, resolvido: Option<Date>) -> Result<Plano, Box<dyn Error>> {
    let mut p: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
    for fila in p.filas.values_mut() {
        fila.truncate(por_materia);
    }
    p.dia_resolvido = resolvido;
    Ok(p)
}

/// O plano com o lote, montado como `Banco::aplicar_montando`, e o que o desfaz; confere que
/// desfazer volta ao idêntico.
fn aplicar_e_guardar(p: &Plano, ops: &[Operacao]) -> Result<(Plano, Vec<Operacao>), Erro> {
    let mut q = p.clone();
    let mut inversas = Vec::new();
    for op in ops {
        op.validar(&q)?;
        inversas.push(op.inversa(&q));
        op.aplicar(&mut q)?;
    }
    inversas.reverse();
    let mut volta = q.clone();
    for op in &inversas {
        op.aplicar(&mut volta)?;
    }
    assert_eq!(&volta, p, "desfazer");
    Ok((q, inversas))
}

fn aplicar(p: &Plano, ops: &[Operacao]) -> Result<Plano, Erro> {
    Ok(aplicar_e_guardar(p, ops)?.0)
}

/// 30 assuntos por matéria, com os dias até a véspera de `hoje` respondidos.
fn em(hoje: Date) -> Result<Plano, Box<dyn Error>> {
    plano(30, Some(hoje.yesterday()?))
}

fn as_8(dia: Date) -> DateTime {
    dia.at(8, 0, 0, 0)
}

/// Só a data limite e a reta final.
fn para(p: &Plano, limite: Date, reta_final: Reta) -> MudancaNoPlano {
    MudancaNoPlano::Datas {
        inicio: p.inicio,
        limite,
        reta_final,
    }
}

/// O plano com a mudança (`aplicar` confere que desfazer volta ao idêntico) e o efeito.
fn mudado(p: &Plano, m: &MudancaNoPlano, agora: DateTime) -> Result<(Plano, EfeitoNoPlano), Erro> {
    let (ops, efeito) = mudar(p, m, agora)?;
    Ok((aplicar(p, &ops)?, efeito))
}

/// O código do erro; vazio se a mudança passou.
fn recusa(p: &Plano, m: &MudancaNoPlano, agora: DateTime) -> &'static str {
    mudar(p, m, agora).err().map_or("", |e| e.tipo())
}

fn fases(p: &Plano) -> Vec<(&str, Date, Date)> {
    let fases = p.fases.iter();
    fases.map(|f| (f.nome.as_str(), f.inicio, f.fim)).collect()
}

/// O dia na Semana, vista em `agora`.
fn dia(p: &Plano, d: Date, agora: DateTime) -> Result<DiaDaSemana, Box<dyn Error>> {
    let mut dias = semana::semana(p, d, agora).dias.into_iter();
    Ok(dias.find(|x| x.dia == d).ok_or("sem o dia")?)
}

/// O que o bloco de um dia que ainda não passou recebe.
fn conteudo(p: &Plano, d: Date, bloco: usize) -> Result<Conteudo, Box<dyn Error>> {
    Ok(dia(p, d, p.inicio.at(0, 0, 0, 0))?.celulas[bloco]
        .conteudo
        .clone())
}

fn trocar(p: &Plano, troca: Troca, alcance: Alcance, agora: DateTime) -> Result<Plano, Erro> {
    let m = MudancaNaSemana::Troca { troca, alcance };
    aplicar(p, &semana::mudar(p, &m, agora)?.0)
}

fn celula(dia: Date, bloco: u8, conteudo: Conteudo) -> Troca {
    Troca::Celula {
        dia,
        bloco,
        conteudo,
    }
}

fn ate(p: &Plano) -> Vec<Ate> {
    let mudancas = p.mudancas.iter();
    mudancas
        .map(|m| {
            let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
            ate.clone()
        })
        .collect()
}

fn foi_feita(p: &Plano, t: &Tarefa) -> bool {
    p.feitas.iter().any(|f| f.tarefa == *t)
}

/// As tarefas abertas de `dia`, com o bloco.
fn abertas(p: &Plano, dia: Date) -> Vec<(u8, AssuntoId)> {
    let tarefas = motor::encaixar(p, dia).tarefas.into_iter();
    tarefas
        .filter(|t| t.dia == dia && !foi_feita(p, t))
        .map(|t| (t.bloco, t.assunto))
        .collect()
}

#[test]
fn adiar_leva_a_reta_junto() -> R {
    let p = em(SEG)?;
    let (depois, efeito) = mudado(&p, &para(&p, date(2027, 11, 21), Reta::Junto), as_8(SEG))?;
    assert_eq!(
        fases(&depois),
        [
            ("Base", SEG, date(2027, 6, 27)),
            ("2º semestre", date(2027, 6, 28), date(2027, 9, 14)),
            ("Reta final", date(2027, 9, 15), date(2027, 11, 21)),
        ]
    );
    assert_eq!(depois.limite, date(2027, 11, 21));
    assert_eq!(efeito.reta_antes, Some(RETA));
    assert_eq!(efeito.reta, Some(date(2027, 9, 15)));
    assert_eq!(efeito.ultimo_dia, Some(date(2027, 9, 14)));
    assert_eq!(efeito.termina, efeito.termina_antes);
    assert_eq!((efeito.soltas, efeito.dias_que_saem), (0, 0));
    assert!(efeito.fases_que_saem.is_empty() && efeito.efeitos.is_empty());
    assert!(!efeito.so_reta_final && efeito.semanas.is_none());
    let dados = ler(&depois, as_8(SEG)).ok_or("sem plano")?;
    assert_eq!(dados.reta_final, Some(date(2027, 9, 15)));
    // as datas de agora não mudam nada
    for reta in [Reta::Junto, Reta::Em(RETA)] {
        assert_eq!(recusa(&p, &para(&p, LIMITE, reta), as_8(SEG)), "lote_vazio");
    }
    // menos de 4 semanas: avisa
    let (_, efeito) = mudado(&p, &para(&p, date(2027, 1, 30), Reta::Sem), as_8(SEG))?;
    assert_eq!(efeito.semanas, Some(3));
    Ok(())
}

#[test]
fn sem_tempo_antes_da_reta() -> R {
    // a reta final vem 67 dias antes da data limite
    let p = em(SEG)?;
    let hoje = date(2027, 3, 10);
    let junto = |reta: Date| -> Result<MudancaNoPlano, Box<dyn Error>> {
        Ok(para(&p, reta.checked_add(67.days())?, Reta::Junto))
    };
    let respondido = em(hoje)?;
    let sem_tempo = "sem_tempo_antes_da_reta_final";
    assert_eq!(recusa(&respondido, &junto(hoje)?, as_8(hoje)), sem_tempo);
    assert_eq!(
        recusa(&respondido, &junto(hoje.tomorrow()?)?, as_8(hoje)),
        ""
    );
    let antes_do_plano = as_8(date(2026, 12, 1));
    assert_eq!(recusa(&p, &junto(SEG)?, antes_do_plano), sem_tempo);
    assert_eq!(recusa(&p, &junto(SEG.tomorrow()?)?, antes_do_plano), "");
    let limite = hoje.checked_add(67.days())?;
    for reta in [Reta::Sem, Reta::Em(date(2027, 5, 1))] {
        assert_eq!(
            recusa(&respondido, &para(&p, limite, reta), as_8(hoje)),
            "",
            "{reta:?}"
        );
    }
    // a escolhida: de amanhã até a véspera da data limite, depois do início
    for (reta, agora, erro) in [
        (hoje, hoje, "reta_final_invalida"),
        (hoje.tomorrow()?, hoje, ""),
        (LIMITE.yesterday()?, hoje, ""),
        (LIMITE, hoje, "reta_final_invalida"),
        (SEG, date(2026, 12, 1), "reta_final_invalida"),
    ] {
        let m = para(&p, LIMITE, Reta::Em(reta));
        assert_eq!(recusa(&respondido, &m, as_8(agora)), erro, "{reta}");
    }
    Ok(())
}

#[test]
fn adiar_durante_a_reta() -> R {
    let hoje = date(2027, 9, 10);
    let agora = as_8(hoje);
    let p = plano(200, Some(hoje.yesterday()?))?;
    let limite = date(2027, 11, 21);

    let (esticado, efeito) = mudado(&p, &para(&p, limite, Reta::Junto), agora)?;
    assert_eq!(fases(&esticado)[2], ("Reta final", RETA, limite));
    assert_eq!(fases(&esticado)[..2], fases(&p)[..2]);
    assert!(efeito.so_reta_final);
    assert_eq!((efeito.reta, efeito.ultimo_dia), (Some(RETA), None));

    let nova = date(2027, 10, 20);
    let (depois, efeito) = mudado(&p, &para(&p, limite, Reta::Em(nova)), agora)?;
    assert_eq!(
        fases(&depois)[2..],
        [
            ("Reta final", RETA, hoje),
            ("2º semestre", hoje.tomorrow()?, nova.yesterday()?),
            ("Reta final", nova, limite),
        ]
    );
    assert_eq!(depois.fases[3].tipo, TipoFase::Conteudo);
    assert_eq!(depois.fases[3].grade, None);
    assert!(!efeito.so_reta_final);
    assert_eq!((efeito.reta_antes, efeito.reta), (Some(RETA), Some(nova)));
    assert_eq!(efeito.ultimo_dia, Some(nova.yesterday()?));
    // os assuntos voltam a entrar amanhã, com a grade do 2º semestre
    assert_eq!(abertas(&p, hoje.tomorrow()?), []);
    let amanha: Vec<_> = motor::encaixar(&depois, hoje)
        .tarefas
        .into_iter()
        .filter(|t| t.dia == hoje.tomorrow().unwrap_or(hoje))
        .collect();
    assert_ne!(amanha, []);
    for d in RETA.series(1.day()).take_while(|d| *d <= hoje) {
        assert!(dia(&depois, d, agora)?.reta_final, "{d}");
    }

    let (sem, efeito) = mudado(&p, &para(&p, limite, Reta::Sem), agora)?;
    assert_eq!(
        fases(&sem)[2..],
        [
            ("Reta final", RETA, hoje),
            ("2º semestre", hoje.tomorrow()?, limite)
        ]
    );
    assert_eq!((efeito.reta, efeito.ultimo_dia), (None, Some(limite)));
    // a de amanhã é a mesma, que continua
    let amanha = Reta::Em(hoje.tomorrow()?);
    let (colada, _) = mudado(&p, &para(&p, limite, amanha), agora)?;
    assert_eq!(colada, esticado);
    assert_eq!(recusa(&p, &para(&p, LIMITE, amanha), agora), "lote_vazio");
    // o trecho aberto hoje sai, mas o 2º semestre de verdade continua no plano
    let (_, efeito) = mudado(&depois, &para(&depois, limite, amanha), agora)?;
    assert_eq!(efeito.fases_que_saem, [""; 0]);
    // no último dia, "Sem" não abre nada
    let fim = as_8(LIMITE);
    let respondido = plano(200, Some(LIMITE.yesterday()?))?;
    assert_eq!(
        recusa(&respondido, &para(&p, LIMITE, Reta::Sem), fim),
        "lote_vazio"
    );
    Ok(())
}

#[test]
fn fase_some_e_volta() -> R {
    let p = em(SEG)?;
    let segunda_grade = p.fases[1].grade.clone();
    let (curto, efeito) = mudado(&p, &para(&p, date(2027, 8, 20), Reta::Junto), as_8(SEG))?;
    assert_eq!(
        fases(&curto),
        [
            ("Base", SEG, date(2027, 6, 13)),
            ("Reta final", date(2027, 6, 14), date(2027, 8, 20)),
        ]
    );
    assert_eq!(efeito.fases_que_saem, ["2º semestre"]);
    assert_eq!(curto.fases[0].grade, p.fases[0].grade);
    assert_eq!(curto.fases[1].grade, segunda_grade);
    let (de_volta, efeito) = mudado(&curto, &para(&curto, LIMITE, Reta::Junto), as_8(SEG))?;
    assert_eq!(
        fases(&de_volta),
        [
            ("Base", SEG, date(2027, 8, 31)),
            ("Reta final", RETA, LIMITE)
        ]
    );
    assert_eq!(efeito.fases_que_saem, [""; 0]);

    // tirar e pôr a reta final
    let (sem, _) = mudado(&p, &para(&p, LIMITE, Reta::Sem), as_8(SEG))?;
    assert_eq!(
        fases(&sem)[1..],
        [("2º semestre", date(2027, 6, 28), LIMITE)]
    );
    let (com, _) = mudado(&sem, &para(&sem, LIMITE, Reta::Em(RETA)), as_8(SEG))?;
    assert_eq!(com, p);
    Ok(())
}

#[test]
fn avisa_quem_nao_cabe() -> R {
    // Matemática termina em fevereiro, com ou sem a mudança
    let mut p = em(SEG)?;
    p.filas.retain(|m, _| *m == MAT);
    let (p, _) = mudado(&p, &para(&p, LIMITE, Reta::Sem), as_8(SEG))?;
    let termina = motor::encaixar(&p, SEG).previsao[&MAT];
    let limite = termina.checked_sub(3.days())?;
    let (_, efeito) = mudado(&p, &para(&p, limite, Reta::Sem), as_8(SEG))?;
    let [mat] = efeito.efeitos.as_slice() else {
        return Err(format!("{:?}", efeito.efeitos).into());
    };
    assert_eq!((mat.materia, mat.vermelho), (MAT, true));
    assert_eq!((mat.antes, mat.termina), (Some(termina), Some(termina)));
    assert_eq!(mat.evento, EventoRelevante::DataLimite);
    // no próprio dia ainda cabe
    let (_, efeito) = mudado(&p, &para(&p, termina, Reta::Sem), as_8(SEG))?;
    assert_eq!(efeito.efeitos, []);
    // a reta final nova é o evento
    let com_reta = para(&p, LIMITE, Reta::Em(termina));
    let (_, efeito) = mudado(&p, &com_reta, as_8(SEG))?;
    assert_eq!(efeito.efeitos[0].evento, EventoRelevante::RetaFinal);
    assert!(efeito.efeitos[0].vermelho);
    Ok(())
}

#[test]
fn ate_o_fim_da_fase_segue() -> R {
    // a Tarde das segundas, no 2º semestre
    let segunda = date(2027, 7, 5);
    let troca = celula(segunda, 1, QUIMICA);
    let p = trocar(&em(SEG)?, troca, Alcance::AteOFimDaFase, as_8(SEG))?;
    let set_6 = date(2027, 9, 6);
    let (depois, _) = mudado(&p, &para(&p, date(2027, 11, 21), Reta::Junto), as_8(SEG))?;
    assert_eq!(conteudo(&depois, set_6, 1)?, QUIMICA);
    assert_eq!(ate(&depois), ate(&p));
    let (curto, _) = mudado(
        &p,
        &para(&p, LIMITE, Reta::Em(date(2027, 8, 10))),
        as_8(SEG),
    )?;
    assert_eq!(ate(&curto)[0].ultimo_dia(&curto), Some(date(2027, 8, 9)));

    // o início novo da Base
    let antes = as_8(date(2026, 12, 28));
    let troca = celula(date(2027, 1, 18), 1, QUIMICA);
    let p = trocar(&em(SEG)?, troca, Alcance::AteOFimDaFase, antes)?;
    let inicio = date(2027, 1, 11);
    let m = MudancaNoPlano::Datas {
        inicio,
        limite: LIMITE,
        reta_final: Reta::Junto,
    };
    let (depois, _) = mudado(&p, &m, antes)?;
    let fim = date(2027, 6, 27);
    assert_eq!(ate(&depois), [Ate::FimDaFase { inicio, fim }]);
    assert_eq!(ate(&depois)[0].ultimo_dia(&depois), Some(fim));
    Ok(())
}

/// D14, com a reta final começando no mesmo dia em que a fase que saiu começava: a troca não passa a
/// seguir a reta final.
#[test]
fn fase_que_sai_deixa_o_fim() -> R {
    let p = trocar(
        &em(SEG)?,
        celula(date(2027, 7, 5), 1, QUIMICA),
        Alcance::AteOFimDaFase,
        as_8(SEG),
    )?;
    let (longo, _) = mudado(&p, &para(&p, date(2027, 11, 21), Reta::Junto), as_8(SEG))?;
    for reta in [date(2027, 6, 28), date(2027, 6, 14)] {
        let sem_a_fase = para(&longo, date(2027, 11, 21), Reta::Em(reta));
        let (curto, efeito) = mudado(&longo, &sem_a_fase, as_8(SEG))?;
        assert_eq!(efeito.fases_que_saem, ["2º semestre"]);
        // a reta final passa pelo dia em que a fase começava, e vai embora
        let meio = para(&curto, date(2027, 11, 21), Reta::Em(date(2027, 6, 28)));
        let curto = match mudado(&curto, &meio, as_8(SEG)) {
            Ok((p, _)) => p,
            Err(Erro::LoteVazio) => curto,
            Err(e) => return Err(e.into()),
        };
        let (depois, _) = mudado(
            &curto,
            &para(&curto, date(2027, 11, 21), Reta::Sem),
            as_8(SEG),
        )?;
        assert_eq!(
            ate(&depois)[0].ultimo_dia(&depois),
            Some(date(2027, 9, 14)),
            "{reta}"
        );
        assert_eq!(conteudo(&depois, date(2027, 9, 13), 1)?, QUIMICA);
        assert_eq!(conteudo(&depois, date(2027, 9, 20), 1)?, FIS);
    }
    Ok(())
}

/// D15: hoje, trocado com um dia da mesma semana, volta à grade dele; o bloco que já começou fica.
#[test]
fn troca_e_reta_na_mesma_semana() -> R {
    let (qui, sex, sab) = (date(2027, 1, 7), date(2027, 1, 8), date(2027, 1, 9));
    // a Tarde de quarta com o que era da sexta (Humanas, no lugar da Revisão), e a de quinta com o
    // que era do sábado (Física, no lugar de Biologia)
    for (hoje, outro) in [(QUA, sex), (qui, sab)] {
        let p = trocar(
            &em(SEG)?,
            Troca::Dias { a: hoje, b: outro },
            Alcance::SoEstaSemana,
            as_8(SEG),
        )?;
        let mut p = p;
        p.dia_resolvido = Some(hoje.yesterday()?);
        let agora = hoje.at(15, 0, 0, 0);
        let tarefas = abertas(&p, hoje);
        assert!(tarefas.iter().any(|(b, _)| *b == 1));
        let m = para(&p, LIMITE, Reta::Em(hoje.tomorrow()?));
        let (depois, efeito) = mudado(&p, &m, agora)?;
        assert_eq!(efeito.trocas_que_param, [(hoje, outro)]);
        let comecadas = |p: &Plano| -> Vec<_> {
            let mut t = abertas(p, hoje);
            t.retain(|(b, _)| *b < 2);
            t
        };
        assert_eq!(comecadas(&depois), comecadas(&p), "{hoje}");
        assert_eq!(
            dia(&depois, hoje, agora)?.celulas[1].conteudo,
            dia(&p, hoje, agora)?.celulas[1].conteudo
        );
    }
    Ok(())
}

/// A reta final que entra no meio de outra semana, entre os dois dias trocados: o efeito avisa.
#[test]
fn troca_que_para_numa_semana_mais_adiante() -> R {
    let (qua, sex) = (date(2027, 9, 15), date(2027, 9, 17));
    let sem = mudado(&em(SEG)?, &para(&em(SEG)?, LIMITE, Reta::Sem), as_8(SEG))?.0;
    let troca = Troca::Dias { a: qua, b: sex };
    let p = trocar(&sem, troca.clone(), Alcance::SoEstaSemana, as_8(SEG))?;
    let m = para(&p, LIMITE, Reta::Em(date(2027, 9, 16)));
    assert_eq!(mudado(&p, &m, as_8(SEG))?.1.trocas_que_param, [(qua, sex)]);
    // na semana seguinte, a troca não é atingida
    let m = para(&p, LIMITE, Reta::Em(date(2027, 9, 20)));
    assert_eq!(mudado(&p, &m, as_8(SEG))?.1.trocas_que_param, []);
    // sem reta final, a data limite encurta a fase: para a troca que vai até o fim dela, e não a de
    // uma semana só, porque depois do plano a grade se repete
    let m = para(&p, date(2027, 9, 16), Reta::Sem);
    assert_eq!(mudado(&p, &m, as_8(SEG))?.1.trocas_que_param, []);
    let p = trocar(&sem, troca, Alcance::AteOFimDaFase, as_8(SEG))?;
    assert_eq!(mudado(&p, &m, as_8(SEG))?.1.trocas_que_param, [(qua, sex)]);
    Ok(())
}

/// Quem estica é a fase de Conteúdo: a Folga de antes da reta final (plano importado) fica como é.
#[test]
fn folga_antes_da_reta_nao_estica() -> R {
    let mut p = em(SEG)?;
    let (de, fim) = (date(2027, 8, 25), date(2027, 8, 31));
    p.fases[1].fim = de.yesterday()?;
    p.fases.insert(
        2,
        Fase {
            nome: "Descanso".into(),
            inicio: de,
            fim,
            tipo: TipoFase::Folga,
            grade: None,
        },
    );
    let m = para(&p, date(2027, 11, 21), Reta::Junto);
    let (depois, efeito) = mudado(&p, &m, as_8(SEG))?;
    assert_eq!(
        fases(&depois)[2..4],
        [
            ("Descanso", de, fim),
            (
                "2º semestre",
                fim.tomorrow()?,
                efeito.ultimo_dia.ok_or("sem último dia")?
            ),
        ]
    );
    assert_eq!(depois.fases[3].tipo, TipoFase::Conteudo);
    Ok(())
}

/// O plano com uma fase Só simulados em março.
fn com_simulados_no_meio() -> Result<Plano, Box<dyn Error>> {
    let mut p = em(SEG)?;
    let fase = |nome: &str, inicio, fim, tipo| Fase {
        nome: nome.into(),
        inicio,
        fim,
        tipo,
        grade: None,
    };
    p.fases[0].fim = date(2027, 2, 28);
    p.fases.insert(
        1,
        fase(
            "Simulados",
            date(2027, 3, 1),
            date(2027, 3, 14),
            TipoFase::SoSimulados,
        ),
    );
    p.fases.insert(
        2,
        fase(
            "Volta",
            date(2027, 3, 15),
            date(2027, 6, 27),
            TipoFase::Conteudo,
        ),
    );
    Ok(p)
}

#[test]
fn so_simulados_no_meio() -> R {
    let p = com_simulados_no_meio()?;
    let (depois, efeito) = mudado(&p, &para(&p, date(2027, 11, 21), Reta::Junto), as_8(SEG))?;
    assert_eq!(fases(&depois)[..3], fases(&p)[..3]);
    assert_eq!(efeito.reta_antes, Some(RETA));
    assert_eq!(efeito.ultimo_dia, Some(date(2027, 9, 14)));
    let topo = configuracao(&p, None, as_8(SEG)).ok_or("sem plano")?;
    assert_eq!(topo.reta_final, Some(RETA));
    // sem reta final, a do meio não vira uma
    let (sem, _) = mudado(&p, &para(&p, LIMITE, Reta::Sem), as_8(SEG))?;
    assert_eq!(fases(&sem)[1], fases(&p)[1]);
    assert_eq!(ler(&sem, as_8(SEG)).ok_or("sem plano")?.reta_final, None);
    let topo = configuracao(&sem, None, as_8(SEG)).ok_or("sem plano")?;
    assert_eq!(topo.reta_final, None);
    Ok(())
}

/// D16: a Só simulados do meio que fica por última passa a ser a reta final, e o que estava preso
/// nela sai.
#[test]
fn limite_dentro_da_so_simulados_do_meio() -> R {
    let mut p = com_simulados_no_meio()?;
    let presa = |assunto, dia| Agendada {
        assunto: AssuntoId(assunto),
        parte: 1,
        dia,
        bloco: 1,
        minutos: 60,
    };
    let fica = presa(1010, date(2027, 2, 26));
    p.agendadas = vec![fica, presa(1011, date(2027, 3, 3))];
    p.dias_especiais = vec![DiaEspecial {
        dia: date(2027, 3, 4),
        tipo: TipoDia::Simulado,
    }];
    let limite = date(2027, 3, 10);
    let (depois, efeito) = mudado(&p, &para(&p, limite, Reta::Sem), as_8(SEG))?;
    assert_eq!(
        fases(&depois),
        [
            ("Base", SEG, date(2027, 2, 28)),
            ("Simulados", date(2027, 3, 1), limite),
        ]
    );
    assert_eq!(efeito.reta, Some(date(2027, 3, 1)));
    assert_eq!(efeito.ultimo_dia, Some(date(2027, 2, 28)));
    assert_eq!((efeito.soltas, efeito.dias_que_saem), (1, 1));
    assert_eq!(depois.agendadas, [fica]);
    assert_eq!(depois.dias_especiais, []);
    // já começada, o que está nela fica
    p.dia_resolvido = Some(date(2027, 3, 1));
    let agora = as_8(date(2027, 3, 2));
    let (depois, efeito) = mudado(&p, &para(&p, limite, Reta::Sem), agora)?;
    assert_eq!((efeito.soltas, efeito.dias_que_saem), (0, 0));
    assert_eq!(depois.agendadas, p.agendadas);
    Ok(())
}

/// Duas Só simulados seguidas no fim, e a última sai: a que fica não estica até a data limite.
#[test]
fn so_simulados_do_meio_nao_estica() -> R {
    let mut p = com_simulados_no_meio()?;
    p.fases.truncate(2);
    let (abre, fim) = (date(2027, 3, 15), date(2027, 3, 28));
    p.fases.push(Fase {
        nome: "Reta final".into(),
        inicio: abre,
        fim,
        tipo: TipoFase::SoSimulados,
        grade: None,
    });
    p.limite = fim;
    let (depois, efeito) = mudado(&p, &para(&p, fim, Reta::Sem), as_8(SEG))?;
    assert_eq!(fases(&depois)[..2], fases(&p)[..2]);
    assert_eq!(fases(&depois)[2..], [("Base", abre, fim)]);
    assert_eq!(depois.fases[2].tipo, TipoFase::Conteudo);
    assert_eq!((efeito.reta, efeito.ultimo_dia), (None, Some(fim)));
    assert_eq!(conteudo(&depois, abre, 0)?, Conteudo::Materia(MAT));
    // e com a reta final mais longe
    let reta = date(2027, 4, 12);
    let m = para(&p, date(2027, 4, 25), Reta::Em(reta));
    let (depois, _) = mudado(&p, &m, as_8(SEG))?;
    assert_eq!(fases(&depois)[1], fases(&p)[1]);
    assert_eq!(fases(&depois)[2], ("Base", abre, reta.yesterday()?));
    Ok(())
}

/// Sexta 15 jan, 6h50, a véspera da reta final: o tempo livre da semana é a sexta inteira.
fn vespera_da_reta() -> Result<(Plano, DateTime), Box<dyn Error>> {
    let hoje = date(2027, 1, 15);
    let mut p = em(hoje)?;
    p.fases.remove(1);
    p.fases[0].fim = hoje;
    p.fases[1].inicio = hoje.tomorrow()?;
    p.tempo_livre_minutos_semana = 400;
    assert_eq!(abertas(&p, hoje), []);
    Ok((p, hoje.at(6, 50, 0, 0)))
}

/// As tarefas de hoje como o Hoje as mostra: bloco, assunto, feita e minutos.
fn no_hoje(p: &Plano, agora: DateTime) -> Vec<(u8, AssuntoId, bool, u16)> {
    let tarefas = motor::hoje(p, agora).blocos.into_iter();
    tarefas
        .flat_map(|b| b.tarefas)
        .map(|t| (t.bloco, t.assunto, t.feita, t.minutos))
        .collect()
}

/// A semente 187 do sorteio: sem a reta final, o sábado volta e o tempo livre sai da sexta. A Manhã,
/// que já começou com duas presas, não ganha a Matemática da grade.
#[test]
fn tempo_livre_nao_sai_do_bloco_comecado_com_presa() -> R {
    let (mut p, agora) = vespera_da_reta()?;
    let hoje = agora.date();
    let m = para(&p, date(2027, 3, 25), Reta::Sem);
    // vazia, ela recebe
    let (vazia, _) = mudado(&p, &m, agora)?;
    assert_eq!(vazia.mudancas, []);
    assert!(abertas(&vazia, hoje).iter().any(|(b, _)| *b == 0));

    p.agendadas = [4001, 5001]
        .map(|assunto| Agendada {
            assunto: AssuntoId(assunto),
            parte: 1,
            dia: hoje,
            bloco: 0,
            minutos: 60,
        })
        .to_vec();
    let (depois, _) = mudado(&p, &m, agora)?;
    let mut na_manha = no_hoje(&depois, agora);
    na_manha.retain(|t| t.0 == 0);
    assert_eq!(na_manha, no_hoje(&p, agora));
    assert_eq!(depois.agendadas, p.agendadas);
    assert_eq!(
        depois.mudancas,
        [MudancaNaGrade::Celula {
            desde: hoje,
            ate: Ate::Dia(hoje),
            bloco: Linha(0),
            conteudo: Conteudo::Livre,
        }]
    );
    // a Tarde, que não começou, recebe; na outra sexta, a Manhã é de Matemática
    assert_eq!(abertas(&depois, hoje).last(), Some(&(1, AssuntoId(5002))));
    let sexta = date(2027, 1, 22);
    assert_eq!(conteudo(&depois, sexta, 0)?, Conteudo::Materia(MAT));
    Ok(())
}

/// A semente 8506: a reta final solta a presa de Biologia, que volta à fila. A Noite de hoje, da
/// Biologia e já começada só com uma feita de outra matéria, não a recebe.
#[test]
fn presa_que_volta_a_fila_nao_entra_no_bloco_comecado() -> R {
    let hoje = date(2027, 1, 5);
    let agora = hoje.at(19, 30, 0, 0);
    let mut p = em(hoje)?;
    if let Some(fila) = p.filas.get_mut(&MateriaId(4)) {
        fila.truncate(1);
    }
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(4001),
        parte: 1,
        dia: date(2027, 8, 25),
        bloco: 1,
        minutos: 60,
    }];
    let m = para(&p, LIMITE, Reta::Em(date(2027, 8, 20)));
    // vazia, ela recebe
    let (vazia, _) = mudado(&p, &m, agora)?;
    assert!(abertas(&vazia, hoje).contains(&(2, AssuntoId(4001))));
    p.feitas = vec![Feita::from(Tarefa {
        dia: hoje,
        bloco: 2,
        assunto: AssuntoId(5001),
        parte: 1,
    })];
    let (depois, efeito) = mudado(&p, &m, agora)?;
    assert_eq!(efeito.soltas, 1);
    assert_eq!(no_hoje(&depois, agora), no_hoje(&p, agora));
    // a feita que era de uma presa da reta final guarda os minutos da presa
    p.agendadas.push(Agendada {
        assunto: AssuntoId(5001),
        parte: 1,
        dia: date(2027, 8, 26),
        bloco: 1,
        minutos: 60,
    });
    let (depois, efeito) = mudado(&p, &m, agora)?;
    assert_eq!(efeito.soltas, 1);
    assert!(no_hoje(&p, agora).contains(&(2, AssuntoId(5001), true, 60)));
    assert_eq!(no_hoje(&depois, agora), no_hoje(&p, agora));
    Ok(())
}

/// Com Humanas feita adiantada na Manhã: ela não toma a vez da próxima na Tarde, e guarda os minutos.
#[test]
fn tempo_livre_nao_sai_do_bloco_comecado_com_feita() -> R {
    let (mut p, agora) = vespera_da_reta()?;
    let hoje = agora.date();
    p.feitas = vec![Feita::from(Tarefa {
        dia: hoje,
        bloco: 0,
        assunto: AssuntoId(5001),
        parte: 1,
    })];
    let antes = no_hoje(&p, agora);
    assert_eq!(antes, [(0, AssuntoId(5001), true, 290)]);
    let (depois, _) = mudado(&p, &para(&p, date(2027, 3, 25), Reta::Sem), agora)?;
    assert_eq!(depois.feitas, p.feitas);
    assert_eq!(
        no_hoje(&depois, agora),
        [antes[0], (1, AssuntoId(5002), false, 150)]
    );
    Ok(())
}

/// D12: a reta final entra nesta semana e o tempo livre passa para um dia que já foi, ou o contrário.
#[test]
fn ontem_nao_ganha_tarefa() -> R {
    let hoje = date(2027, 1, 7);
    let mut p = em(SEG)?;
    p.tempo_livre_minutos_semana = 12 * 60;
    let m = para(&p, LIMITE, Reta::Em(date(2027, 1, 8)));
    // a semana sem sexta e sábado: o tempo livre chega à terça e à quarta
    for t in motor::encaixar(&p, SEG).tarefas {
        if t.dia < hoje {
            p.feitas.push(t.into());
        }
    }
    assert!(ontem::ficou_de_ontem(&p, as_8(hoje)).is_none());
    let (depois, _) = mudado(&p, &m, as_8(hoje))?;
    assert_eq!(depois.dia_resolvido, Some(QUA));
    assert!(ontem::ficou_de_ontem(&depois, as_8(hoje)).is_none());
    // e de volta: os dias que passaram ganhariam tarefa
    let mut curto = depois.clone();
    curto.feitas.clear();
    curto.dia_resolvido = Some(SEG.yesterday()?);
    for t in motor::encaixar(&curto, SEG).tarefas {
        if t.dia < hoje {
            curto.feitas.push(t.into());
        }
    }
    curto.feitas.sort_unstable();
    let volta = para(&curto, LIMITE, Reta::Em(RETA));
    let (longo, _) = mudado(&curto, &volta, as_8(hoje))?;
    assert!(ontem::ficou_de_ontem(&longo, as_8(hoje)).is_none());
    // com pendência que mudaria, espera a resposta
    p.feitas.clear();
    assert!(ontem::ficou_de_ontem(&p, as_8(hoje)).is_some());
    assert_eq!(recusa(&p, &m, as_8(hoje)), "ontem_sem_resposta");
    Ok(())
}

#[test]
fn presas_e_folgas_saem() -> R {
    let mut p = em(SEG)?;
    let presa = |assunto, dia| Agendada {
        assunto: AssuntoId(assunto),
        parte: 1,
        dia,
        bloco: 1,
        minutos: 60,
    };
    let fica = presa(1010, date(2027, 7, 30));
    // a segunda já foi feita, adiantada: sai sem contar
    p.agendadas = vec![
        presa(1005, date(2027, 8, 25)),
        presa(1006, date(2027, 8, 26)),
        fica,
    ];
    p.feitas = vec![Feita::from(Tarefa {
        dia: SEG,
        bloco: 0,
        assunto: AssuntoId(1006),
        parte: 1,
    })];
    p.dias_especiais = [(30, TipoDia::Folga), (31, TipoDia::Simulado)]
        .map(|(d, tipo)| DiaEspecial {
            dia: date(2027, 8, d),
            tipo,
        })
        .to_vec();
    p.dias_especiais.insert(
        0,
        DiaEspecial {
            dia: date(2027, 7, 1),
            tipo: TipoDia::Folga,
        },
    );
    let reta = para(&p, LIMITE, Reta::Em(date(2027, 8, 20)));
    let limite = para(&p, date(2027, 8, 20), Reta::Sem);
    for m in [reta, limite] {
        let (depois, efeito) = mudado(&p, &m, as_8(SEG))?;
        assert_eq!((efeito.soltas, efeito.dias_que_saem), (1, 2), "{m:?}");
        assert_eq!(
            depois
                .agendadas
                .iter()
                .filter(|a| a.dia != SEG)
                .collect::<Vec<_>>(),
            [&fica]
        );
        assert_eq!(depois.dias_especiais, p.dias_especiais[..1]);
    }
    Ok(())
}

/// O início adiantado para hoje, com blocos já começados: o dia fica como o de um plano que já
/// começava hoje.
#[test]
fn comecar_hoje_com_o_dia_andando() -> R {
    let p = em(SEG)?;
    let datas = |inicio| MudancaNoPlano::Datas {
        inicio,
        limite: LIMITE,
        reta_final: Reta::Junto,
    };
    let (depois_do_dia_11, _) = mudado(&p, &datas(date(2027, 1, 11)), as_8(SEG.yesterday()?))?;
    for hora in [9, 15, 20] {
        let agora = SEG.at(hora, 0, 0, 0);
        let (hoje, _) = mudado(&depois_do_dia_11, &datas(SEG), agora)?;
        assert_eq!(no_hoje(&hoje, agora), no_hoje(&p, agora), "{hora}h");
        assert_ne!(no_hoje(&hoje, agora), []);
    }
    Ok(())
}

#[test]
fn inicio_so_antes_de_comecar() -> R {
    let p = em(SEG)?;
    let para = |inicio, limite, reta_final| MudancaNoPlano::Datas {
        inicio,
        limite,
        reta_final,
    };
    let hoje = date(2026, 12, 28);
    for (inicio, limite, reta, erro) in [
        (date(2027, 1, 11), LIMITE, Reta::Junto, ""),
        (hoje, LIMITE, Reta::Junto, ""),
        (date(2026, 12, 27), LIMITE, Reta::Junto, "dia_passado"),
        (RETA, LIMITE, Reta::Junto, "sem_tempo_antes_da_reta_final"),
        (RETA, LIMITE, Reta::Em(RETA), "reta_final_invalida"),
        (RETA, LIMITE, Reta::Sem, ""),
        (LIMITE, LIMITE, Reta::Sem, "limite_antes_do_inicio"),
        (LIMITE, date(2150, 12, 31), Reta::Sem, ""),
        (LIMITE, date(2151, 1, 1), Reta::Sem, "limite_longe_demais"),
    ] {
        let m = para(inicio, limite, reta);
        assert_eq!(recusa(&p, &m, as_8(hoje)), erro, "{m:?}");
    }
    let m = para(date(2027, 1, 11), LIMITE, Reta::Junto);
    assert_eq!(recusa(&p, &m, as_8(SEG)), "plano_ja_comecou");
    let abre = |agora| ler(&p, as_8(agora)).is_some_and(|d| d.inicio_abre);
    assert!(abre(SEG.yesterday()?) && !abre(SEG));

    // a Base acaba antes do novo início: sai, e o 2º semestre, sem grade própria, herda a dela
    let mut herda = p.clone();
    herda.fases[1].grade = None;
    let m = para(date(2027, 7, 12), LIMITE, Reta::Junto);
    let (depois, efeito) = mudado(&herda, &m, as_8(hoje))?;
    assert_eq!(efeito.fases_que_saem, ["Base"]);
    assert_eq!(
        fases(&depois)[0],
        ("2º semestre", date(2027, 7, 12), date(2027, 8, 31))
    );
    assert_eq!(depois.fases[0].grade, p.fases[0].grade);

    // o plano inteiro noutro período: fica a fase mais próxima
    for (inicio, limite, nome) in [
        (date(2027, 11, 29), date(2028, 2, 20), "2º semestre"),
        (hoje, date(2027, 1, 3), "Base"),
    ] {
        let (depois, efeito) = mudado(&p, &para(inicio, limite, Reta::Sem), as_8(hoje))?;
        assert_eq!(fases(&depois), [(nome, inicio, limite)]);
        assert_eq!(efeito.fases_que_saem.len(), 1);
        assert!(depois.fases[0].grade.is_some());
    }
    Ok(())
}

#[test]
fn limite_ate_o_dia_dela() -> R {
    let p = em(LIMITE)?;
    let depois = date(2027, 11, 21);
    assert_eq!(recusa(&p, &para(&p, depois, Reta::Junto), as_8(LIMITE)), "");
    let nov_8 = LIMITE.tomorrow()?;
    let m = para(&p, depois, Reta::Junto);
    assert_eq!(recusa(&p, &m, as_8(nov_8)), "dia_passado");
    let abre = |dia| ler(&p, as_8(dia)).map(|d| (d.limite_abre, d.reta_abre));
    assert_eq!(abre(LIMITE.yesterday()?), Some((true, true)));
    assert_eq!(abre(LIMITE), Some((true, false)));
    assert_eq!(abre(nov_8), Some((false, false)));
    // de hoje em diante
    let hoje = date(2027, 3, 10);
    let p = em(hoje)?;
    let sem = |limite| recusa(&p, &para(&p, limite, Reta::Sem), as_8(hoje));
    assert_eq!(sem(hoje.yesterday()?), "dia_passado");
    assert_eq!(sem(hoje), "");
    // o nome muda também depois do fim
    let nome = MudancaNoPlano::Nome("Outro".into());
    assert_eq!(recusa(&p, &nome, as_8(nov_8)), "");
    assert_eq!(ler(&Plano::default(), as_8(hoje)), None);
    assert_ne!(recusa(&Plano::default(), &nome, as_8(hoje)), "");
    Ok(())
}

fn nome(texto: &str) -> MudancaNoPlano {
    MudancaNoPlano::Nome(texto.into())
}

#[test]
fn nome_vazio() -> R {
    let p = em(SEG)?;
    for vazio in ["", "  \n"] {
        assert_eq!(
            recusa(&p, &nome(vazio), as_8(SEG)),
            "nome_do_plano_invalido"
        );
    }
    Ok(())
}

#[test]
fn nome_com_41() -> R {
    let p = em(SEG)?;
    let (depois, efeito) = mudado(&p, &nome(&format!(" {} ", "é".repeat(40))), as_8(SEG))?;
    assert_eq!(depois.nome, "é".repeat(40));
    assert!(efeito.efeitos.is_empty() && efeito.termina == efeito.termina_antes);
    // só o nome
    assert_eq!(
        Plano {
            nome: p.nome.clone(),
            ..depois
        },
        p
    );
    let m = nome(&"é".repeat(41));
    assert_eq!(recusa(&p, &m, as_8(SEG)), "nome_do_plano_invalido");
    assert_eq!(recusa(&p, &nome(" Semana "), as_8(SEG)), "lote_vazio");
    Ok(())
}

#[test]
fn nome_comprido_de_antes() -> R {
    let mut p = em(SEG)?;
    p.nome = "a".repeat(50);
    let (depois, _) = mudado(&p, &para(&p, date(2027, 11, 21), Reta::Junto), as_8(SEG))?;
    assert_eq!(depois.nome, p.nome);
    assert_eq!(
        recusa(&p, &nome(&"a".repeat(45)), as_8(SEG)),
        "nome_do_plano_invalido"
    );
    Ok(())
}

#[test]
fn ler_diz_o_que_o_cartao_mostra() -> R {
    assert_eq!(
        ler(&em(SEG)?, as_8(SEG)),
        Some(DadosDoPlano {
            nome: "Semana".into(),
            inicio: SEG,
            limite: LIMITE,
            reta_final: Some(RETA),
            inicio_abre: false,
            limite_abre: true,
            reta_abre: true,
        })
    );
    Ok(())
}

/// A troca "até o fim da fase", na confirmação da Grade semanal, leva o fim que a fase tem agora.
#[test]
fn a_grade_semanal_diz_o_fim_de_agora() -> R {
    let segunda = date(2027, 7, 5);
    let troca = celula(segunda, 1, QUIMICA);
    let p = trocar(&em(SEG)?, troca, Alcance::AteOFimDaFase, as_8(SEG))?;
    let (p, _) = mudado(&p, &para(&p, date(2027, 11, 21), Reta::Junto), as_8(SEG))?;
    let m = rotina::MudancaNaRotina::Grade {
        celulas: vec![rotina::LugarNaGrade {
            dia: segunda.weekday(),
            bloco: 1,
        }],
        conteudo: Conteudo::Materia(MateriaId(4)),
    };
    let continuam = rotina::mudar(&p, &m, as_8(SEG))?.1.continuam;
    assert_eq!(
        continuam[0].ate,
        Ate::FimDaFase {
            inicio: date(2027, 6, 28),
            fim: date(2027, 9, 14)
        }
    );
    Ok(())
}

/// Grava, reabre, desfaz e refaz no `SQLite`, com a troca que segue a fase, a presa e a folga.
#[test]
fn sobrevive_no_banco() -> R {
    let pasta = std::env::temp_dir().join(format!("bosco-datas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let caminho = pasta.join("bosco.db");
    let mut p = em(SEG)?;
    p.agendadas = vec![Agendada {
        assunto: AssuntoId(1005),
        parte: 1,
        dia: date(2027, 8, 25),
        bloco: 1,
        minutos: 60,
    }];
    p.dias_especiais = vec![DiaEspecial {
        dia: date(2027, 8, 26),
        tipo: TipoDia::Folga,
    }];
    let troca = celula(date(2027, 7, 5), 1, QUIMICA);
    let p = trocar(&p, troca, Alcance::AteOFimDaFase, as_8(SEG))?;
    let mut banco = Banco::abrir(&caminho)?;
    banco.aplicar_montando(Autor::Pessoa, |e| Ok(importar(e, p.clone())))?;
    let antes = banco.estado().clone();
    assert_eq!(antes, com_aula(p.clone()));

    // o 2º semestre sai, e a reta final começa no dia dele
    let m = para(&p, LIMITE, Reta::Em(date(2027, 6, 28)));
    let mut esperado = antes.clone();
    for m in [&m, &nome("Outro nome")] {
        esperado = mudado(&esperado, m, as_8(SEG))?.0;
        banco.aplicar_montando(Autor::Pessoa, |e| Ok(mudar(e, m, as_8(SEG))?.0))?;
        assert_eq!(banco.estado(), &esperado);
    }
    assert_eq!(ate(&esperado), [Ate::Dia(date(2027, 8, 31))]);
    drop(banco);
    let mut banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &esperado);
    // pelo Histórico, só depois de desfazer o nome, que mudou depois
    let linhas = banco.linhas_do_historico(3, as_8(SEG))?.linhas;
    assert_eq!(linhas[1].impedimento, Some(Impedimento::PlanoMudou));
    banco.desfazer()?;
    banco.desfazer()?;
    assert_eq!(banco.estado(), &antes);
    drop(banco);
    let mut banco = Banco::abrir(&caminho)?;
    assert_eq!(banco.estado(), &antes);
    banco.refazer()?;
    banco.refazer()?;
    assert_eq!(banco.estado(), &esperado);
    drop(banco);
    std::fs::remove_dir_all(pasta)?;
    Ok(())
}

#[test]
fn definir_datas_recusa_o_que_nao_vale() -> R {
    let p = em(SEG)?;
    let op = |fases: Vec<Fase>, ate| Operacao::DefinirDatas {
        nome: p.nome.clone(),
        inicio: p.inicio,
        limite: p.limite,
        fases,
        ate,
    };
    let mut trocadas = p.fases.clone();
    trocadas.swap(0, 1);
    let mut sem_bloco = p.fases.clone();
    if let Some(c) = sem_bloco[0].grade.as_mut().and_then(|g| g.first_mut()) {
        c.bloco = 3;
    }
    for fases in [trocadas, sem_bloco] {
        let recusada = op(fases, vec![]).validar(&p);
        assert!(matches!(recusada, Err(Erro::FasesInvalidas)));
    }
    let mut q = p.clone();
    let sem_mudanca = op(vec![], vec![(0, Ate::Sempre)]).aplicar(&mut q);
    assert!(matches!(sem_mudanca, Err(Erro::MudancaInexistente)));
    assert_eq!(q, p);
    Ok(())
}

/// O sorteio: histórias de mudanças de datas misturadas com rotinas, grade, Semana, feitas e dias que
/// passam. `HISTORIAS` e `BASE` mudam quantas e quais.
mod sorteado {
    use std::collections::{BTreeMap, BTreeSet};

    use bosco_nucleo::modelo::{Bloco, BlocoDaRotina, RotinaDoPlano};
    use bosco_nucleo::motor::Encaixe;
    use bosco_nucleo::operacoes::marcar_feita;
    use bosco_nucleo::rotina::{LugarNaGrade, MudancaNaRotina};
    use jiff::civil::{Time, Weekday, time};

    use super::*;

    type Falha = Result<(), Box<dyn Error>>;

    /// Um xorshift: a semente refaz a história.
    struct Dado(u64);

    impl Dado {
        fn n(&mut self, k: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) % k
        }

        fn sim(&mut self, por_cento: u64) -> bool {
            self.n(100) < por_cento
        }

        fn dia(&mut self, de: Date, dias: u64) -> Date {
            de.saturating_add(i64::try_from(self.n(dias)).unwrap_or(0).days())
        }
    }

    const FIOS: usize = 16;

    type Conta = BTreeMap<&'static str, u32>;

    fn mais(conta: &mut Conta, o_que: &'static str) {
        *conta.entry(o_que).or_default() += 1;
    }

    /// Fases de duas semanas, para a história passar por todas: a primeira com grade, a segunda às
    /// vezes herdando, às vezes uma Só simulados ou uma Folga no meio e às vezes sem reta final.
    fn comeco(r: &mut Dado) -> Result<Plano, Box<dyn Error>> {
        let mut p = plano(8, None)?;
        // filas de umas três semanas, pelos blocos de cada matéria: o plano dura de uma a seis, e
        // cada encaixe vai até a fila mais comprida acabar
        for (id, quantos) in [(3, 2), (4, 3), (5, 3)] {
            if let Some(fila) = p.filas.get_mut(&MateriaId(id)) {
                fila.truncate(quantos);
            }
        }
        let modelo = p.fases.clone();
        let mut fases = vec![modelo[0].clone(), modelo[1].clone()];
        if r.sim(30) {
            fases[1].grade = None;
        }
        if r.sim(30) {
            let tipo = if r.sim(70) {
                TipoFase::SoSimulados
            } else {
                TipoFase::Folga
            };
            let meio = Fase {
                nome: "Meio".into(),
                tipo,
                grade: None,
                ..modelo[0].clone()
            };
            fases.insert(1, meio);
        }
        if r.sim(70) {
            fases.push(modelo[2].clone());
        }
        let mut inicio = SEG;
        for f in &mut fases {
            f.inicio = inicio;
            f.fim = r.dia(inicio.saturating_add(4.days()), 14);
            inicio = f.fim.tomorrow()?;
        }
        p.limite = inicio.yesterday()?;
        p.fases = fases;
        if r.sim(50) {
            p.tempo_livre_minutos_semana = u16::try_from(r.n(8) * 60)?;
        }
        Ok(p)
    }

    /// O dia como era para ser: fase, blocos, o que cada um recebe, se é de estudo e o que foi feito.
    /// Visto de antes do plano, para os dias passados aparecerem inteiros. O que cada bloco recebe é o
    /// que está na grade, também no dia livre, onde a Semana mostra Livre: numa troca de dias que para,
    /// hoje pode ficar livre, e esse Livre não é o da proteção.
    #[derive(Debug, PartialEq)]
    struct Foto {
        fase: Option<(String, Date, TipoFase)>,
        de_estudo: bool,
        tipo: TipoDia,
        conteudos: Vec<Conteudo>,
        feitas: Vec<Feita>,
    }

    fn fotos(p: &Plano, hoje: Date) -> BTreeMap<Date, Foto> {
        let mut fotos = BTreeMap::new();
        // a grade não depende das tarefas, e sem elas a Semana sai muito mais rápido
        let mut so_a_grade = p.clone();
        so_a_grade.filas.clear();
        so_a_grade.agendadas.clear();
        so_a_grade.feitas.clear();
        // sem dias de estudo escolhidos, todo dia mostra a grade
        let mut todo_dia = so_a_grade.clone();
        todo_dia.dias_ativos.clear();
        for r in &mut todo_dia.rotinas {
            r.dias_ativos.clear();
        }
        let mut segunda = segunda_de(p.inicio);
        let cedo = segunda.at(0, 0, 0, 0);
        while segunda <= hoje.min(p.limite) {
            let [dias, na_grade] =
                [&so_a_grade, &todo_dia].map(|p| semana::semana(p, segunda, cedo).dias);
            for (d, grade) in dias.into_iter().zip(na_grade) {
                if !(p.inicio..=hoje.min(p.limite)).contains(&d.dia) {
                    continue;
                }
                let mut fases = p.fases.iter();
                let fase = fases.find(|f| (f.inicio..=f.fim).contains(&d.dia));
                let feitas = p.feitas.iter().filter(|f| f.tarefa.dia == d.dia).copied();
                fotos.insert(
                    d.dia,
                    Foto {
                        fase: fase.map(|f| (f.nome.clone(), f.inicio, f.tipo)),
                        de_estudo: d.de_estudo,
                        tipo: d.tipo,
                        conteudos: grade.celulas.into_iter().map(|c| c.conteudo).collect(),
                        feitas: feitas.collect(),
                    },
                );
            }
            segunda = segunda.saturating_add(7.days());
        }
        fotos
    }

    fn linha_de(p: &Plano, dia: Date, bloco: u8) -> Option<Linha> {
        let mut rotinas = p.rotinas.iter();
        let vale = rotinas.rfind(|r| r.desde <= dia).or(p.rotinas.first());
        vale.map_or(Some(Linha(bloco)), |r| {
            r.blocos.get(usize::from(bloco)).map(|b| b.linha)
        })
    }

    fn blocos_de(p: &Plano, dia: Date) -> Vec<Bloco> {
        let mut rotinas = p.rotinas.iter();
        let vale = rotinas.rfind(|r| r.desde <= dia).or(p.rotinas.first());
        vale.map_or_else(
            || p.blocos.clone(),
            |r| r.blocos.iter().map(|b| b.bloco.clone()).collect(),
        )
    }

    /// A troca de dias vale na semana de `hoje`: os dois dias no período dela e em fase de Conteúdo,
    /// ou depois do plano.
    fn trocas(p: &Plano, hoje: Date) -> Vec<Option<(Date, Date)>> {
        let segunda = segunda_de(hoje);
        let vale = |m: &MudancaNaGrade| {
            let MudancaNaGrade::Troca { desde, ate, a, b } = m else {
                return None;
            };
            let dias = segunda.series(1.day()).take(7);
            let dias: Vec<Date> = dias
                .filter(|d| [*a, *b].contains(&d.weekday()))
                .filter(|d| d >= desde && ate.ultimo_dia(p).is_none_or(|u| *d <= u))
                .filter(|d| {
                    let mut fases = p.fases.iter();
                    let fase = fases.find(|f| (f.inicio..=f.fim).contains(d));
                    fase.map_or(*d > p.limite, |f| f.tipo == TipoFase::Conteudo)
                })
                .collect();
            (dias.len() == 2).then(|| (dias[0], dias[1]))
        };
        p.mudancas.iter().map(vale).collect()
    }

    fn segunda_de(dia: Date) -> Date {
        dia.saturating_sub(i64::from(dia.weekday().to_monday_zero_offset()).days())
    }

    fn exigir(vale: bool, o_que: impl FnOnce() -> String) -> Falha {
        if vale { Ok(()) } else { Err(o_que().into()) }
    }

    /// O que vale em todo plano, depois de qualquer mudança.
    fn conferir_plano(p: &Plano, hoje: Date) -> Falha {
        let em_ordem = p.fases.iter().all(|f| f.inicio <= f.fim)
            && (p.fases.windows(2)).all(|x| x[0].fim.tomorrow().ok() == Some(x[1].inicio));
        let pontas = p.fases.first().map(|f| f.inicio) == Some(p.inicio)
            && p.fases.last().map(|f| f.fim) == Some(p.limite);
        exigir(em_ordem && pontas, || format!("fases {:?}", fases(p)))?;
        for t in motor::encaixar(p, hoje).tarefas {
            let blocos = blocos_de(p, t.dia).len();
            exigir(usize::from(t.bloco) < blocos, || format!("sem bloco {t:?}"))?;
        }
        Ok(())
    }

    fn sorteia_datas(p: &Plano, r: &mut Dado, hoje: Date) -> MudancaNoPlano {
        let mut inicio = p.inicio;
        if hoje < p.inicio && r.sim(50) {
            inicio = r.dia(hoje, 25);
        }
        // perto de hoje, para a reta final cair nesta semana
        let depois = inicio.max(hoje).saturating_add(1.day());
        let limite = match r.n(3) {
            0 => p.limite.max(depois),
            1 => r.dia(depois, 14),
            _ => r.dia(depois, 70),
        };
        let vespera = (limite - depois).get_days();
        let reta_final = match r.n(5) {
            0 | 1 => Reta::Junto,
            2 => Reta::Sem,
            _ if vespera <= 0 => Reta::Junto,
            _ => {
                let ate = u64::try_from(vespera).unwrap_or(1);
                let ate = if r.sim(60) { ate.min(6) } else { ate };
                Reta::Em(r.dia(depois, ate))
            }
        };
        MudancaNoPlano::Datas {
            inicio,
            limite,
            reta_final,
        }
    }

    /// As abertas de hoje de cada bloco que já começou.
    fn comecadas(
        p: &Plano,
        encaixe: &Encaixe,
        agora: DateTime,
    ) -> BTreeMap<u8, BTreeSet<(AssuntoId, u8)>> {
        let blocos = blocos_de(p, agora.date());
        let mut por_bloco: BTreeMap<u8, BTreeSet<(AssuntoId, u8)>> = BTreeMap::new();
        for t in &encaixe.tarefas {
            if t.dia == agora.date() && blocos[usize::from(t.bloco)].inicio <= agora.time() {
                let feita = foi_feita(p, t);
                let bloco = por_bloco.entry(t.bloco).or_default();
                if !feita {
                    bloco.insert((t.assunto, t.parte));
                }
            }
        }
        por_bloco
    }

    /// A troca desta semana, ou da semana em que a reta final entra, que deixou de valer está no
    /// efeito. Devolve se alguma desta semana parou ou voltou.
    fn conferir_trocas(
        antes: &Plano,
        depois: &Plano,
        efeito: &EfeitoNoPlano,
        hoje: Date,
        conta: &mut Conta,
    ) -> Result<bool, Box<dyn Error>> {
        let (eram, ficam) = (trocas(antes, hoje), trocas(depois, hoje));
        let mudou_troca = eram
            .iter()
            .zip(&ficam)
            .any(|(era, fica)| era.is_some() != fica.is_some());
        let reta = Some(efeito.reta.unwrap_or(depois.limite)).filter(|r| segunda_de(*r) > hoje);
        let da_reta = reta.map(|r| trocas(antes, r).into_iter().zip(trocas(depois, r)));
        let pares = eram.iter().copied().zip(ficam.iter().copied());
        let mut param: Vec<(Date, Date)> = Vec::new();
        for par in pares
            .chain(da_reta.into_iter().flatten())
            .filter_map(|(era, fica)| era.filter(|par| fica.is_none() && par.1 >= hoje))
        {
            match param.iter().position(|x| *x == par) {
                Some(i) => drop(param.remove(i)),
                None => param.push(par),
            }
        }
        exigir(param == efeito.trocas_que_param, || {
            format!("param {param:?} e o efeito {:?}", efeito.trocas_que_param)
        })?;
        if mudou_troca {
            mais(conta, "troca parou ou voltou");
        }
        Ok(mudou_troca)
    }

    /// Os blocos de hoje que não ganham tarefa: o que já começou com uma e o que já acabou.
    fn seguraveis<T>(blocos: &[Bloco], tinham: &BTreeMap<u8, T>, agora: DateTime) -> BTreeSet<u8> {
        let blocos = (0..=u8::MAX).zip(blocos);
        let acabados = blocos.filter(|(_, b)| b.fim <= agora.time());
        acabados
            .map(|(i, _)| i)
            .chain(tinham.keys().copied())
            .collect()
    }

    /// A mudança de datas gravada: o que ela não pode mexer, e se o efeito disse o que aconteceu.
    /// Toda feita de hoje fica no bloco e com os minutos que o Hoje mostrava.
    fn conferir_feitas(antes: &Plano, depois: &Plano, agora: DateTime) -> Falha {
        let [era, fica] = [antes, depois].map(|p| {
            let mut feitas = no_hoje(p, agora);
            feitas.retain(|t| t.2);
            feitas.sort_unstable();
            feitas
        });
        // a troca de dias que parou pode mostrar a feita num dia que não era de estudo
        exigir(era.iter().all(|t| fica.contains(t)), || {
            format!("feitas de hoje {era:?} -> {fica:?}")
        })
    }

    fn conferir_datas(
        antes: &Plano,
        depois: &Plano,
        efeito: &EfeitoNoPlano,
        agora: DateTime,
        conta: &mut Conta,
    ) -> Falha {
        let hoje = agora.date();
        exigir(antes.feitas == depois.feitas, || "feita mudou".into())?;

        let mudou_troca = conferir_trocas(antes, depois, efeito, hoje, conta)?;

        // nenhum dia até hoje muda; na semana da troca (D15), só o planejado, e não o que começou
        let (mut era, fica) = (fotos(antes, hoje), fotos(depois, hoje));
        let blocos = blocos_de(antes, hoje);
        let encaixes = [antes, depois].map(|p| motor::encaixar(p, hoje));
        let tinham = comecadas(antes, &encaixes[0], agora);
        // os que viraram Livre: sem isso, outra entraria neles
        let mut viraram = Vec::new();
        if let (Some(foto), Some(outra)) = (era.get_mut(&hoje), fica.get(&hoje)) {
            for i in &seguraveis(&blocos, &tinham, agora) {
                let onde = usize::from(*i);
                if foto.conteudos[onde] != Conteudo::Livre
                    && outra.conteudos[onde] == Conteudo::Livre
                {
                    // sem o Livre dele, ou sem nenhum: segurar um bloco pode pedir o outro
                    let linha = linha_de(antes, hoje, *i);
                    let precisava = [true, false].into_iter().any(|so_o_dele| {
                        let mut sem = depois.clone();
                        let mut posicao = 0;
                        sem.mudancas.retain(|m| {
                            posicao += 1;
                            let dele = matches!(m, MudancaNaGrade::Celula { bloco, conteudo: Conteudo::Livre, .. } if Some(*bloco) == linha);
                            posicao <= antes.mudancas.len() || (so_o_dele && !dele)
                        });
                        let tarefas = motor::encaixar(&sem, hoje).tarefas;
                        tarefas.iter().any(|t| {
                            (t.dia, t.bloco) == (hoje, *i) && !encaixes[0].tarefas.contains(t)
                        })
                    });
                    exigir(precisava, || format!("o bloco {i} virou Livre à toa"))?;
                    let livres = motor::livres_da_semana(antes, segunda_de(hoje));
                    let motivo = if livres.contains(&(hoje, *i)) {
                        "Livre só hoje: o tempo livre sairia"
                    } else {
                        "Livre só hoje: a fila cresceu"
                    };
                    mais(conta, motivo);
                    foto.conteudos[onde] = Conteudo::Livre;
                    viraram.push(*i);
                }
            }
        }
        for (dia, foto) in &era {
            let outra = fica
                .get(dia)
                .ok_or_else(|| format!("{dia} saiu do plano"))?;
            if !mudou_troca || *dia < segunda_de(hoje) {
                exigir(foto == outra, || {
                    format!("{dia} mudou\n{foto:?}\n{outra:?}")
                })?;
            }
            exigir(
                foto.fase == outra.fase && foto.feitas == outra.feitas,
                || format!("{dia} mudou de fase"),
            )?;
            for (i, b) in blocos.iter().enumerate() {
                if *dia == hoje && b.inicio <= agora.time() {
                    exigir(foto.conteudos[i] == outra.conteudos[i], || {
                        format!("o bloco {i} de hoje mudou\n{foto:?}\n{outra:?}")
                    })?;
                }
            }
        }
        // no bloco de hoje que já começou com tarefa, nenhuma sai e nenhuma entra (motor.md)
        if !era.is_empty() {
            let fica = comecadas(depois, &encaixes[1], agora);
            for (bloco, tarefas) in &tinham {
                let agora_tem = fica.get(bloco).cloned().unwrap_or_default();
                exigir(*tarefas == agora_tem, || {
                    format!("bloco {bloco} de hoje: {tarefas:?} -> {agora_tem:?}")
                })?;
            }
        }
        // a feita e a presa do bloco que virou Livre ficam onde estavam, com os mesmos minutos
        let nos_livres = |p: &Plano| {
            let mut tarefas = no_hoje(p, agora);
            tarefas.retain(|t| {
                viraram.contains(&t.0)
                    && encaixes[0]
                        .tarefas
                        .iter()
                        .any(|x| (x.dia, x.bloco, x.assunto) == (hoje, t.0, t.1))
            });
            tarefas.sort_unstable();
            tarefas
        };
        if !viraram.is_empty() {
            let (era, fica) = (nos_livres(antes), nos_livres(depois));
            exigir(era == fica, || format!("nos livres {era:?} -> {fica:?}"))?;
        }

        conferir_feitas(antes, depois, agora)?;

        // a Só simulados do meio não estica (D16)
        for f in &antes.fases[..antes.fases.len() - 1] {
            let mut ficaram = depois
                .fases
                .iter()
                .filter(|x| (&x.nome, x.inicio) == (&f.nome, f.inicio));
            if f.tipo == TipoFase::SoSimulados {
                exigir(ficaram.all(|x| x.fim <= f.fim), || "esticou".into())?;
            }
        }

        conferir_o_que_sai(antes, depois, efeito, hoje)?;
        conferir_ate(antes, depois, efeito)?;
        conferir_previsao(antes, depois, efeito, &encaixes, hoje)
    }

    /// Nenhuma presa nem dia especial fora do plano ou na reta final nova; e o efeito os conta.
    fn conferir_o_que_sai(
        antes: &Plano,
        depois: &Plano,
        efeito: &EfeitoNoPlano,
        hoje: Date,
    ) -> Falha {
        let fora = |d: Date| {
            d < depois.inicio
                || d > depois.limite
                || efeito.reta.is_some_and(|reta| reta > hoje && d >= reta)
        };
        let presas: Vec<_> = depois.agendadas.iter().filter(|a| fora(a.dia)).collect();
        exigir(presas.is_empty(), || format!("presas {presas:?}"))?;
        let saem = |p: &Plano| p.dias_especiais.iter().filter(|e| fora(e.dia)).count();
        exigir(
            saem(depois) == 0 && u32::try_from(saem(antes))? == efeito.dias_que_saem,
            || format!("dias especiais: {}", efeito.dias_que_saem),
        )?;
        let feitas: BTreeSet<_> = antes
            .feitas
            .iter()
            .map(|f| (f.tarefa.assunto, f.tarefa.parte))
            .collect();
        let soltas = antes
            .agendadas
            .iter()
            .filter(|a| fora(a.dia) && !feitas.contains(&(a.assunto, a.parte)))
            .count();
        exigir(u32::try_from(soltas)? == efeito.soltas, || {
            format!("soltas {soltas} e o efeito {}", efeito.soltas)
        })
    }

    /// O que virou a fase `i` de antes: a que começa no mesmo dia; a reta final, a última; a que
    /// ainda tem dia no plano, a primeira, que mudou de início. O nome não serve: ele pode repetir.
    fn continua<'a>(
        antes: &Plano,
        depois: &'a Plano,
        efeito: &EfeitoNoPlano,
        i: usize,
    ) -> Option<&'a Fase> {
        let f = &antes.fases[i];
        let mesma = |x: &&Fase| x.nome == f.nome && x.tipo == f.tipo;
        let igual = depois.fases.iter().filter(mesma);
        if let Some(x) = igual.clone().find(|x| x.inicio == f.inicio) {
            return Some(x);
        }
        let mut outras = antes.fases.clone();
        let reta = outras.pop_if(|f| f.tipo == TipoFase::SoSimulados);
        if reta.is_some() && i == outras.len() {
            return depois.fases.last().filter(mesma);
        }
        let ultimo_dia = efeito.ultimo_dia.unwrap_or(depois.limite);
        let cabe = |f: &Fase| f.inicio <= ultimo_dia && f.fim >= depois.inicio;
        let de_conteudo = |f: &Fase| f.tipo == TipoFase::Conteudo;
        // o plano foi inteiro para outro período: fica a de Conteúdo mais próxima
        let ficou = if outras.iter().any(cabe) {
            cabe(f)
        } else if antes.fases[0].inicio > ultimo_dia {
            outras.iter().position(de_conteudo) == Some(i)
        } else {
            outras.iter().rposition(de_conteudo) == Some(i)
        };
        depois.fases.first().filter(|x| ficou && mesma(x))
    }

    /// "Até o fim da fase" segue a fase que ficou, e guarda o fim da que saiu.
    fn conferir_ate(antes: &Plano, depois: &Plano, efeito: &EfeitoNoPlano) -> Falha {
        for (era, fica) in ate(antes).iter().zip(ate(depois)) {
            let Ate::FimDaFase { inicio, .. } = era else {
                exigir(*era == fica, || format!("{era:?} -> {fica:?}"))?;
                continue;
            };
            let seguida = antes.fases.iter().position(|f| f.inicio == *inicio);
            let esperado = seguida
                .and_then(|i| continua(antes, depois, efeito, i))
                .map(|f| f.fim)
                .or(era.ultimo_dia(antes));
            exigir(fica.ultimo_dia(depois) == esperado, || {
                format!("{era:?} -> {fica:?}, e não {esperado:?}")
            })?;
        }
        Ok(())
    }

    /// Quando termina cada matéria que ainda tem parte a fazer, como a Configuração diz.
    fn terminam(p: &Plano, encaixe: &Encaixe) -> BTreeMap<MateriaId, Date> {
        let feitas: BTreeSet<_> = p
            .feitas
            .iter()
            .map(|f| (f.tarefa.assunto, f.tarefa.parte))
            .collect();
        let mut previsao = encaixe.previsao.clone();
        previsao.retain(|m, _| {
            let mut partes = (p.filas.get(m).into_iter().flatten())
                .flat_map(|a| (1..=a.blocos).map(move |parte| (a.id, parte)));
            partes.any(|parte| !feitas.contains(&parte))
        });
        previsao
    }

    /// O último dia que recebe assunto: a véspera da reta final por vir, ou a data limite.
    fn ultimo_dia(p: &Plano, hoje: Date) -> Date {
        let reta = p.fases.last().filter(|f| f.tipo == TipoFase::SoSimulados);
        let reta = reta.map(|f| f.inicio).filter(|d| *d > hoje);
        reta.map_or(p.limite, |d| d.saturating_sub(1.day()))
    }

    /// O efeito é o plano gravado: quando cada matéria termina, e quem deixou de caber.
    fn conferir_previsao(
        antes: &Plano,
        depois: &Plano,
        efeito: &EfeitoNoPlano,
        encaixes: &[Encaixe; 2],
        hoje: Date,
    ) -> Falha {
        let (era, fica) = (
            terminam(antes, &encaixes[0]),
            terminam(depois, &encaixes[1]),
        );
        let fins = (era.values().max().copied(), fica.values().max().copied());
        exigir(fins == (efeito.termina_antes, efeito.termina), || {
            "termina".into()
        })?;
        let (ultimo_antes, ultimo) = (ultimo_dia(antes, hoje), ultimo_dia(depois, hoje));
        let em_curso = efeito.reta.is_some_and(|r| r <= hoje);
        exigir(efeito.ultimo_dia == (!em_curso).then_some(ultimo), || {
            "último dia".into()
        })?;
        for id in depois.materias.keys() {
            let (a, b) = (era.get(id).copied(), fica.get(id).copied());
            let deixou = a.is_some_and(|t| t <= ultimo_antes) && b.is_some_and(|t| t > ultimo);
            let no_efeito = efeito.efeitos.iter().find(|e| e.materia == *id);
            exigir((a != b || deixou) == no_efeito.is_some(), || {
                format!("{id:?} de {a:?} para {b:?}, no efeito: {no_efeito:?}")
            })?;
            if let Some(e) = no_efeito {
                let passa = b.is_none_or(|t| t > ultimo);
                let certo = (e.antes, e.termina) == (a, b)
                    && (e.vermelho || !deixou)
                    && (passa || !e.vermelho);
                exigir(certo, || format!("{e:?}"))?;
            }
        }
        Ok(())
    }

    fn hora(r: &mut Dado) -> Result<Time, Box<dyn Error>> {
        Ok(time(
            i8::try_from(5 + r.n(18))?,
            i8::try_from(r.n(6) * 10)?,
            0,
            0,
        ))
    }

    /// Os blocos do começo, com um a mais, um a menos ou em outro horário, de hoje ou de amanhã em
    /// diante. As presas dali em diante são soltas: levá-las é da mudança dos blocos.
    fn rotina_nova(
        p: &Plano,
        r: &mut Dado,
        agora: DateTime,
    ) -> Result<Vec<Operacao>, Box<dyn Error>> {
        let hoje = agora.date();
        // com algo feito hoje, a posição das feitas teria de mudar junto
        let de_hoje = r.sim(40) && !p.feitas.iter().any(|f| f.tarefa.dia == hoje);
        let desde = if de_hoje { hoje } else { hoje.tomorrow()? };
        let linha = |i: u8, nome: &str, inicio: i8, fim: i8| BlocoDaRotina {
            linha: Linha(i),
            bloco: Bloco {
                nome: nome.into(),
                inicio: time(inicio, 0, 0, 0),
                fim: time(fim, 0, 0, 0),
            },
            cortado: None,
        };
        let mut blocos = vec![
            linha(3, "Madrugada", 4, 5),
            linha(0, "Manhã", 6, 10),
            linha(4, "Almoço", 12, 13),
            linha(1, "Tarde", 14, 16),
            linha(2, "Noite", 19, 21),
        ];
        blocos.retain(|b| b.linha == Linha(0) || r.sim(65));
        let mut dias_ativos = p.dias_ativos.clone();
        if r.sim(30) {
            dias_ativos.remove(usize::try_from(r.n(6))?);
        }
        let mut rotinas = p.rotinas.clone();
        if rotinas.is_empty() {
            let linhas = (0..).map(Linha).zip(p.blocos.clone());
            rotinas.push(RotinaDoPlano {
                desde: SEG.saturating_sub(100.days()),
                blocos: linhas
                    .map(|(linha, bloco)| BlocoDaRotina {
                        linha,
                        bloco,
                        cortado: None,
                    })
                    .collect(),
                dias_ativos: p.dias_ativos.clone(),
                tempo_livre_minutos_semana: p.tempo_livre_minutos_semana,
            });
        }
        rotinas.retain(|r| r.desde < desde);
        rotinas.push(RotinaDoPlano {
            desde,
            blocos,
            dias_ativos,
            tempo_livre_minutos_semana: p.tempo_livre_minutos_semana,
        });
        let mut ops: Vec<Operacao> = p
            .agendadas
            .iter()
            .filter(|a| a.dia >= desde)
            .map(|a| Operacao::Desagendar(*a))
            .collect();
        ops.push(Operacao::DefinirRotinas(rotinas));
        ops.extend(ontem::dias_sem_aberta(p, agora));
        Ok(ops)
    }

    fn na_semana(
        p: &Plano,
        r: &mut Dado,
        agora: DateTime,
    ) -> Result<Vec<Operacao>, Box<dyn Error>> {
        let dia = r.dia(agora.date(), 9);
        let alcance = match r.n(3) {
            0 => Alcance::SoEstaSemana,
            1 => Alcance::AteOFimDaFase,
            _ => Alcance::DaquiPraFrente,
        };
        let m = match r.n(10) {
            0..=2 => {
                let conteudo = if r.sim(30) {
                    Conteudo::Livre
                } else {
                    Conteudo::Materia(MateriaId(1 + u32::try_from(r.n(5))?))
                };
                let troca = celula(dia, u8::try_from(r.n(4))?, conteudo);
                MudancaNaSemana::Troca { troca, alcance }
            }
            3..=7 => {
                let outro = segunda_de(dia).saturating_add(i64::try_from(r.n(7))?.days());
                let troca = Troca::Dias { a: dia, b: outro };
                MudancaNaSemana::Troca { troca, alcance }
            }
            _ => MudancaNaSemana::TipoDoDia {
                dia,
                tipo: if r.sim(50) {
                    TipoDia::Folga
                } else {
                    TipoDia::Simulado
                },
            },
        };
        Ok(semana::mudar(p, &m, agora)?.0)
    }

    fn na_grade(p: &Plano, r: &mut Dado, agora: DateTime) -> Result<Vec<Operacao>, Box<dyn Error>> {
        let m = MudancaNaRotina::Grade {
            celulas: vec![LugarNaGrade {
                dia: Weekday::from_monday_one_offset(1 + i8::try_from(r.n(6))?)?,
                bloco: u8::try_from(r.n(3))?,
            }],
            conteudo: Conteudo::Materia(MateriaId(1 + u32::try_from(r.n(5))?)),
        };
        Ok(rotina::mudar(p, &m, agora)?.0)
    }

    /// Marca uma aberta de hoje, às vezes adiantada, ou prende uma num dia qualquer do plano.
    fn no_dia(p: &Plano, r: &mut Dado, agora: DateTime) -> Result<Vec<Operacao>, Box<dyn Error>> {
        let hoje = agora.date();
        if r.sim(25) {
            let abertas: Vec<Tarefa> = motor::encaixar(p, hoje)
                .tarefas
                .into_iter()
                .filter(|t| !foi_feita(p, t) && t.dia > hoje)
                .filter(|t| !p.agendadas.iter().any(|a| a.assunto == t.assunto))
                .take(12)
                .collect();
            if abertas.is_empty() {
                return Ok(Vec::new());
            }
            let t = abertas[usize::try_from(r.n(u64::try_from(abertas.len())?))?];
            let dia = r.dia(hoje.max(p.inicio).tomorrow()?, 25).min(p.limite);
            let blocos = u64::try_from(blocos_de(p, dia).len())?;
            let presa = Agendada {
                assunto: t.assunto,
                parte: t.parte,
                dia,
                bloco: u8::try_from(r.n(blocos))?,
                minutos: 60,
            };
            let mut ops = vec![Operacao::Agendar(presa)];
            // e às vezes já feita
            let blocos = u64::try_from(blocos_de(p, hoje).len())?;
            if r.sim(20) && (p.inicio..=p.limite).contains(&hoje) {
                let bloco = u8::try_from(r.n(blocos))?;
                let tarefa = Tarefa {
                    dia: hoje,
                    bloco,
                    ..t
                };
                let minutos = presa.minutos;
                ops.push(Operacao::MarcarFeita(Feita { tarefa, minutos }));
            }
            ops.extend(ontem::dias_sem_aberta(p, agora));
            return Ok(ops);
        }
        let abertas: Vec<_> = (motor::hoje(p, agora).blocos.into_iter())
            .flat_map(|b| b.tarefas)
            .filter(|t| !t.feita)
            .collect();
        let Some(t) = abertas.first() else {
            return Ok(Vec::new());
        };
        let t = if r.sim(75) {
            t
        } else {
            &abertas[usize::try_from(r.n(u64::try_from(abertas.len())?))?]
        };
        let feita = Tarefa {
            dia: hoje,
            bloco: t.bloco,
            assunto: t.assunto,
            parte: t.parte,
        };
        Ok(marcar_feita(p, feita, agora))
    }

    fn responder(
        p: &Plano,
        r: &mut Dado,
        agora: DateTime,
    ) -> Result<Vec<Operacao>, Box<dyn Error>> {
        let Some(f) = ontem::ficou_de_ontem(p, agora) else {
            return Ok(Vec::new());
        };
        if r.sim(15) {
            return Ok(Vec::new());
        }
        let escolhas: Vec<_> = f
            .tarefas
            .iter()
            .map(|a| {
                let destino = if r.sim(50) {
                    ontem::Destino::FilaAnda
                } else {
                    ontem::Destino::TempoLivre
                };
                (a.tarefa, destino)
            })
            .collect();
        Ok(ontem::resolver(p, &escolhas, agora)?)
    }

    /// Muda as datas; `None` se a mudança foi recusada por um motivo que vale.
    fn nas_datas(
        p: &Plano,
        r: &mut Dado,
        agora: DateTime,
        conta: &mut Conta,
    ) -> Result<Option<Vec<Operacao>>, Box<dyn Error>> {
        let hoje = agora.date();
        let m = sorteia_datas(p, r, hoje);
        let pendentes = |p: &Plano| -> Vec<Tarefa> {
            let ficou = ontem::ficou_de_ontem(p, agora).into_iter();
            ficou.flat_map(|f| f.tarefas).map(|a| a.tarefa).collect()
        };
        let pendente = pendentes(p);
        let (ops, efeito) = match mudar(p, &m, agora) {
            Ok(x) => x,
            Err(Erro::LoteVazio) => return Ok(None),
            Err(Erro::OntemSemResposta) if !pendente.is_empty() => {
                mais(conta, "ontem sem resposta");
                return Ok(None);
            }
            Err(Erro::SemTempoAntesDaRetaFinal)
                if matches!(
                    m,
                    MudancaNoPlano::Datas {
                        reta_final: Reta::Junto,
                        ..
                    }
                ) =>
            {
                mais(conta, "sem tempo antes da reta");
                return Ok(None);
            }
            Err(e) => return Err(format!("recusou {m:?}: {e:?}").into()),
        };
        let depois = aplicar(p, &ops)?;
        mais(conta, "datas");
        if p.fases
            .last()
            .is_some_and(|f| f.tipo == TipoFase::SoSimulados && f.inicio <= hoje)
        {
            mais(conta, "durante a reta final");
        }
        if !efeito.fases_que_saem.is_empty() {
            mais(conta, "fase que sai");
        }
        if efeito.efeitos.iter().any(|e| e.vermelho) {
            mais(conta, "deixou de caber");
        }
        if efeito.soltas > 0 {
            mais(conta, "presa solta");
        }
        if p.rotinas.len() > 1 {
            mais(conta, "com mais de uma rotina");
        }
        conferir_datas(p, &depois, &efeito, agora, conta).map_err(|e| {
            format!(
                "{m:?}\nfases {:?}\nmudanças {:?}\n{e}",
                fases(p),
                p.mudancas
            )
        })?;
        exigir(pendentes(&depois) == pendente, || {
            format!("{m:?}: o Ficou de ontem mudou")
        })?;
        Ok(Some(ops))
    }

    fn historia(semente: u64, conta: &mut Conta) -> Falha {
        let r = &mut Dado(semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut p = comeco(r)?;
        // às vezes alguns dias antes de o plano começar
        let antes = if r.sim(25) { r.n(10) } else { 0 };
        let mut hoje = SEG.saturating_sub(i64::try_from(antes)?.days());
        p.dia_resolvido = Some(hoje.yesterday()?);
        let mut agora = hoje.to_datetime(hora(r)?);
        let mut pilha: Vec<(Plano, Vec<Operacao>)> = Vec::new();
        for passo in 0..18 {
            let onde = format!("semente {semente} passo {passo} {agora}");
            let ops = match r.n(12) {
                0..=3 if hoje <= p.limite => {
                    let ops = nas_datas(&p, r, agora, conta).map_err(|e| format!("{onde}: {e}"))?;
                    ops.unwrap_or_default()
                }
                4 | 5 => na_semana(&p, r, agora).unwrap_or_default(),
                6 => na_grade(&p, r, agora).unwrap_or_default(),
                7 if r.sim(50) => rotina_nova(&p, r, agora)?,
                8 | 9 => no_dia(&p, r, agora)?,
                _ => {
                    // o dia anda, e às vezes pula alguns
                    if r.sim(30) {
                        agora = hoje.to_datetime(hora(r)?).max(agora);
                    } else {
                        let pulo = if r.sim(80) { 1 } else { 1 + r.n(8) };
                        hoje = hoje.saturating_add(i64::try_from(pulo)?.days());
                        agora = hoje.to_datetime(hora(r)?);
                    }
                    responder(&p, r, agora)?
                }
            };
            if ops.is_empty() {
                continue;
            }
            let (depois, inversas) =
                aplicar_e_guardar(&p, &ops).map_err(|e| format!("{onde}: {e:?}"))?;
            pilha.push((std::mem::replace(&mut p, depois), inversas));
            conferir_plano(&p, hoje).map_err(|e| format!("{onde}: {e}"))?;
        }
        while let Some((antes, inversas)) = pilha.pop() {
            for op in inversas {
                op.aplicar(&mut p)?;
            }
            exigir(p == antes, || format!("semente {semente}: desfazer"))?;
        }
        Ok(())
    }

    #[test]
    fn sorteado() -> R {
        let do_ambiente = |nome: &str| std::env::var(nome).ok()?.parse::<u64>().ok();
        let quantas = do_ambiente("HISTORIAS").unwrap_or(2_000);
        let base = do_ambiente("BASE").unwrap_or(1);
        let fio = move |f: u64| {
            let (mut conta, mut erros) = (Conta::new(), Vec::new());
            for semente in (base + f..base + quantas).step_by(FIOS) {
                if let Err(e) = historia(semente, &mut conta) {
                    erros.push(e.to_string());
                }
            }
            (conta, erros)
        };
        let fios: Vec<_> = (0..16)
            .map(|f| std::thread::spawn(move || fio(f)))
            .collect();
        let (mut conta, mut erros) = (Conta::new(), Vec::new());
        for f in fios {
            let (c, e) = f.join().map_err(|_| "pânico numa história")?;
            for (o_que, n) in c {
                *conta.entry(o_que).or_default() += n;
            }
            erros.extend(e);
        }
        println!("{quantas} histórias, {} erros: {conta:?}", erros.len());
        assert!(
            erros.is_empty(),
            "{}",
            erros[..erros.len().min(40)].join("\n\n")
        );
        Ok(())
    }
}
