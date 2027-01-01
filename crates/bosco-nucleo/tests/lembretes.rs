//! Pendências (Plano 12): a vez, os cartões, o sino, as questões do Hoje e os lotes. O plano é o de
//! `semana.json`, de segunda, 2027-01-04, em diante, com a Revisão só na sexta à Noite (19:00–21:00).
//! A reta final começa em 2027-09-01.

mod comum;

use std::error::Error;
use std::time::{Duration, Instant};

use bosco_nucleo::banco::Erro;
use bosco_nucleo::lembretes::{
    self, DadosDoLembrete, EstadoDaLinha, LinhaDePendencia, Mostrado, Pendencias, Sino,
    VoltaNaRevisao,
};
use bosco_nucleo::modelo::{
    Ate, Categoria, CategoriaId, Celula, Conteudo, DiaEspecial, LembreteFeito, LembreteId,
    MateriaId, MudancaNaGrade, Plano, Repeticao, TipoDeLembrete, TipoDia,
};
use bosco_nucleo::operacoes::Operacao;
use bosco_nucleo::{motor, ontem, semana};
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday, date};
use proptest::prelude::*;

use EstadoDaLinha::{Aberta, Encerrada, ErrouDeNovo, Feita, Venceu};
use Repeticao::{Nao, TodaSemana, TodoDia, TodoMes};
use comum::{QUI, aplicar, materia_de};

type R = Result<(), Box<dyn Error>>;

const AULA: CategoriaId = CategoriaId(1);
const ISOLADA: CategoriaId = CategoriaId(2);
const MAT: MateriaId = MateriaId(1);
const UM: LembreteId = LembreteId(1);
const DOIS: LembreteId = LembreteId(2);

/// Um dia de janeiro de 2027: 4, 11, 18 e 25 são segundas.
const fn jan(dia: i8) -> Date {
    date(2027, 1, dia)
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

fn com_categorias(mut p: Plano) -> Plano {
    for (id, nome) in [(AULA, "Aula"), (ISOLADA, "Isolada")] {
        let c = Categoria {
            nome: nome.into(),
            icone: "book-open".into(),
        };
        p.categorias.insert(id, c);
    }
    p
}

fn plano() -> Result<Plano, Box<dyn Error>> {
    let mut p = com_categorias(comum::plano(3, None)?);
    celula(&mut p, Weekday::Wednesday, 1, None);
    celula(&mut p, Weekday::Friday, 2, Some(&Conteudo::Revisao));
    Ok(p)
}

fn tarefa(desde: Date, repete: Repeticao, ate: Option<Date>) -> DadosDoLembrete {
    DadosDoLembrete {
        texto: "Lista".into(),
        referencia: String::new(),
        materia: None,
        tipo: TipoDeLembrete::Tarefa {
            categoria: AULA,
            desde,
            repete,
            ate,
        },
    }
}

fn questao(texto: &str) -> DadosDoLembrete {
    DadosDoLembrete {
        texto: texto.into(),
        referencia: String::new(),
        materia: Some(MAT),
        tipo: TipoDeLembrete::Questao,
    }
}

fn criar(p: &mut Plano, dados: DadosDoLembrete, hoje: Date) -> R {
    *p = aplicar(p, &lembretes::salvar(p, None, dados, hoje)?)?;
    Ok(())
}

fn marcar(p: &mut Plano, id: LembreteId, vez: Date, errou: bool, hoje: Date) -> R {
    *p = aplicar(p, &lembretes::marcar(p, id, vez, errou, hoje)?)?;
    Ok(())
}

/// Um plano com só este lembrete, o 1, criado em `hoje`.
fn com(dados: DadosDoLembrete, hoje: Date) -> Result<Plano, Box<dyn Error>> {
    let mut p = plano()?;
    criar(&mut p, dados, hoje)?;
    Ok(p)
}

fn cartoes(lido: &Pendencias) -> [(&'static str, &[LinhaDePendencia]); 5] {
    [
        ("hoje", &lido.hoje),
        ("questoes", &lido.questoes),
        ("semana", &lido.esta_semana),
        ("longo", &lido.longo),
        ("encerrados", &lido.encerrados),
    ]
}

/// O cartão, a vez e o estado do lembrete; confere que ele tem no máximo uma linha.
fn onde(p: &Plano, id: LembreteId, dia: Date) -> Option<(&'static str, Date, EstadoDaLinha)> {
    let lido = lembretes::ler(p, meio_dia(dia));
    let linhas: Vec<_> = cartoes(&lido)
        .into_iter()
        .flat_map(|(cartao, linhas)| linhas.iter().map(move |l| (cartao, l)))
        .filter(|(_, l)| l.id == id)
        .map(|(cartao, l)| (cartao, l.vez, l.estado))
        .collect();
    assert!(linhas.len() <= 1, "mais de uma linha: {linhas:?}");
    linhas.first().copied()
}

/// O que a janela de editar lê em `dia`.
fn mostrado(p: &Plano, id: LembreteId, dia: Date) -> Result<Mostrado, Box<dyn Error>> {
    let (_, vez, _) = onde(p, id, dia).ok_or("sem linha")?;
    let lembrete = p.lembretes.get(&id).ok_or("sem lembrete")?.clone();
    Ok(Mostrado { id, lembrete, vez })
}

fn ids(linhas: &[LinhaDePendencia]) -> Vec<u32> {
    linhas.iter().map(|l| l.id.0).collect()
}

// ---- a vez

#[test]
fn toda_segunda_sem_marcar_e_uma_linha_so() -> R {
    let p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    assert_eq!(onde(&p, UM, jan(4)), Some(("hoje", jan(4), Aberta)));
    assert_eq!(onde(&p, UM, jan(5)), Some(("hoje", jan(4), Venceu)));
    assert_eq!(onde(&p, UM, jan(10)), Some(("hoje", jan(4), Venceu)));
    assert_eq!(onde(&p, UM, jan(11)), Some(("hoje", jan(11), Aberta)));
    // três semanas ignorada
    assert_eq!(onde(&p, UM, jan(26)), Some(("hoje", jan(25), Venceu)));
    Ok(())
}

#[test]
fn feita_atrasada_vale_para_a_que_venceu() -> R {
    let mut p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    marcar(&mut p, UM, jan(4), false, jan(6))?;
    assert_eq!(onde(&p, UM, jan(6)), Some(("hoje", jan(4), Feita)));
    assert_eq!(onde(&p, UM, jan(7)), Some(("longo", jan(11), Aberta)));
    // adiantada, com a de 4 já feita
    marcar(&mut p, UM, jan(11), false, jan(8))?;
    assert_eq!(onde(&p, UM, jan(8)), Some(("longo", jan(11), Feita)));
    assert_eq!(onde(&p, UM, jan(9)), Some(("longo", jan(18), Aberta)));
    assert_eq!(onde(&p, UM, jan(11)), Some(("longo", jan(18), Aberta)));
    assert_eq!(onde(&p, UM, jan(18)), Some(("hoje", jan(18), Aberta)));
    Ok(())
}

#[test]
fn todo_mes_no_dia_31_e_no_29_de_fevereiro() -> R {
    let p = com(tarefa(jan(31), TodoMes, None), jan(4))?;
    let marco = date(2027, 3, 31);
    assert_eq!(
        onde(&p, UM, date(2027, 2, 27)),
        Some(("hoje", jan(31), Venceu))
    );
    for dia in [date(2027, 2, 28), marco, date(2027, 4, 30)] {
        assert_eq!(onde(&p, UM, dia), Some(("hoje", dia, Aberta)));
    }
    assert_eq!(
        onde(&p, UM, date(2027, 4, 29)),
        Some(("hoje", marco, Venceu))
    );

    let p = com(tarefa(date(2028, 2, 29), TodoMes, None), jan(4))?;
    for dia in [
        date(2028, 3, 29),
        date(2030, 2, 28),
        date(2032, 2, 29),
        date(2032, 12, 29),
    ] {
        assert_eq!(onde(&p, UM, dia), Some(("hoje", dia, Aberta)));
    }
    Ok(())
}

#[test]
fn todo_dia_lido_mais_de_cem_anos_depois() -> R {
    let p = com(tarefa(jan(4), TodoDia, None), jan(4))?;
    let longe = date(2150, 12, 31);
    let mut feita = p.clone();
    marcar(&mut feita, UM, longe, false, longe)?;
    // a melhor de três: a máquina pode estar ocupada
    let levou = (0..3).map(|_| {
        let comeco = Instant::now();
        assert_eq!(onde(&p, UM, longe), Some(("hoje", longe, Aberta)));
        assert_eq!(onde(&feita, UM, longe), Some(("hoje", longe, Feita)));
        comeco.elapsed()
    });
    assert!(levou.min() < Some(Duration::from_millis(100)));
    Ok(())
}

#[test]
fn toda_sexta_ate_31_de_agosto() -> R {
    let (sexta, fim) = (date(2027, 8, 27), date(2027, 8, 31));
    let setembro = date(2027, 9, 1);
    let mut p = com(tarefa(jan(8), TodaSemana, Some(fim)), jan(4))?;
    assert_eq!(onde(&p, UM, fim), Some(("hoje", sexta, Venceu)));
    assert_eq!(
        onde(&p, UM, setembro),
        Some(("encerrados", sexta, Encerrada))
    );
    // a lista lida em 31 de agosto, marcada depois da meia-noite, ainda vale; um dia depois, não
    let tarde = lembretes::marcar(&p, UM, sexta, false, date(2027, 9, 2));
    assert!(matches!(tarde, Err(Erro::LembreteMudou)));
    marcar(&mut p, UM, sexta, false, setembro)?;
    assert_eq!(onde(&p, UM, setembro), Some(("hoje", sexta, Feita)));
    assert_eq!(
        onde(&p, UM, date(2027, 9, 2)),
        Some(("encerrados", sexta, Encerrada))
    );
    Ok(())
}

#[test]
fn serie_toda_feita_vai_para_encerrados_no_dia_seguinte() -> R {
    let mut p = com(tarefa(jan(4), TodaSemana, Some(jan(12))), jan(4))?;
    marcar(&mut p, UM, jan(4), false, jan(4))?;
    marcar(&mut p, UM, jan(11), false, jan(11))?;
    assert_eq!(onde(&p, UM, jan(11)), Some(("hoje", jan(11), Feita)));
    assert_eq!(
        onde(&p, UM, jan(12)),
        Some(("encerrados", jan(11), Encerrada))
    );
    Ok(())
}

#[test]
fn sem_repeticao() -> R {
    let mut p = com(tarefa(jan(6), Nao, None), jan(4))?;
    assert_eq!(onde(&p, UM, jan(4)), Some(("semana", jan(6), Aberta)));
    assert_eq!(onde(&p, UM, jan(20)), Some(("hoje", jan(6), Venceu)));
    marcar(&mut p, UM, jan(6), false, jan(20))?;
    assert_eq!(onde(&p, UM, jan(20)), Some(("hoje", jan(6), Feita)));
    assert_eq!(onde(&p, UM, jan(21)), None);

    // "não vale mais" depois do prazo
    let mut p = com(tarefa(jan(6), Nao, Some(jan(6))), jan(4))?;
    assert_eq!(onde(&p, UM, jan(6)), Some(("hoje", jan(6), Aberta)));
    assert_eq!(
        onde(&p, UM, jan(7)),
        Some(("encerrados", jan(6), Encerrada))
    );
    marcar(&mut p, UM, jan(6), false, jan(5))?;
    assert_eq!(onde(&p, UM, jan(5)), Some(("semana", jan(6), Feita)));
    assert_eq!(onde(&p, UM, jan(7)), None);
    Ok(())
}

#[test]
fn meia_noite() -> R {
    let mut p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    // lida em 10 jan e marcada em 11 jan às 00:01
    let tarde = lembretes::marcar(&p, UM, jan(4), false, jan(12));
    assert!(matches!(tarde, Err(Erro::LembreteMudou)));
    marcar(&mut p, UM, jan(4), false, jan(11))?;
    let feito = LembreteFeito {
        lembrete: UM,
        vez: jan(4),
        dia: jan(11),
        errou: false,
    };
    assert_eq!(p.lembretes_feitos, [feito].into());
    assert_eq!(onde(&p, UM, jan(11)), Some(("hoje", jan(11), Aberta)));
    // com as duas feitas no mesmo dia, a mais nova
    marcar(&mut p, UM, jan(11), false, jan(11))?;
    assert_eq!(onde(&p, UM, jan(11)), Some(("hoje", jan(11), Feita)));
    Ok(())
}

#[test]
fn marcar_e_desmarcar_recusam_o_que_a_tela_nao_mostrava() -> R {
    let mut p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    criar(&mut p, questao("Q"), jan(4))?;
    let recusa = |p: &Plano, id, vez, errou, hoje| {
        matches!(
            lembretes::marcar(p, id, vez, errou, hoje),
            Err(Erro::LembreteMudou)
        )
    };
    assert!(recusa(&p, UM, jan(4), true, jan(4)), "errou num lembrete");
    assert!(recusa(&p, UM, jan(5), false, jan(5)), "fora da série");
    assert!(recusa(&p, UM, jan(11), false, jan(5)), "não é a vez");
    assert!(recusa(&p, LembreteId(9), jan(4), false, jan(4)));
    assert!(recusa(&p, DOIS, jan(4), false, jan(6)), "lida anteontem");
    assert!(recusa(&p, DOIS, jan(7), false, jan(6)), "de amanhã");
    assert!(recusa(&p, DOIS, jan(3), false, jan(4)), "não existia ontem");

    marcar(&mut p, UM, jan(4), false, jan(4))?;
    marcar(&mut p, DOIS, jan(4), true, jan(4))?;
    assert!(recusa(&p, UM, jan(4), false, jan(4)), "já marcada");
    assert!(
        recusa(&p, UM, jan(11), false, jan(4)),
        "a linha está riscada"
    );
    assert!(recusa(&p, DOIS, jan(4), false, jan(4)));
    assert!(recusa(&p, DOIS, jan(4), false, jan(5)));

    for id in [UM, DOIS] {
        // hoje ou na virada do dia, e não depois
        assert!(lembretes::desmarcar(&p, id, jan(4), jan(5)).is_ok());
        let tarde = lembretes::desmarcar(&p, id, jan(4), jan(6));
        assert!(matches!(tarde, Err(Erro::LembreteMudou)));
        let outra = lembretes::desmarcar(&p, id, jan(3), jan(4));
        assert!(matches!(outra, Err(Erro::LembreteMudou)));
        p = aplicar(&p, &lembretes::desmarcar(&p, id, jan(4), jan(4))?)?;
    }
    assert_eq!(onde(&p, UM, jan(4)), Some(("hoje", jan(4), Aberta)));
    assert_eq!(onde(&p, DOIS, jan(4)), Some(("questoes", jan(4), Aberta)));
    Ok(())
}

// ---- salvar

/// Edita o lembrete 1 com a janela aberta em `lido` e salva em `hoje`.
fn editar(
    p: &Plano,
    lido: Date,
    hoje: Date,
    mudar: impl FnOnce(&mut DadosDoLembrete),
) -> Result<Result<Plano, Erro>, Box<dyn Error>> {
    let m = mostrado(p, UM, lido)?;
    let mut dados = DadosDoLembrete {
        texto: m.lembrete.texto.clone(),
        referencia: m.lembrete.referencia.clone(),
        materia: m.lembrete.materia,
        tipo: m.lembrete.tipo,
    };
    // a janela mostra a vez no Prazo
    if let TipoDeLembrete::Tarefa { desde, .. } = &mut dados.tipo {
        *desde = m.vez;
    }
    mudar(&mut dados);
    Ok(lembretes::salvar(p, Some(m), dados, hoje).and_then(|ops| aplicar(p, &ops)))
}

fn serie(p: &Plano) -> Option<(Date, Repeticao, Option<Date>)> {
    match p.lembretes.get(&UM)?.tipo {
        TipoDeLembrete::Tarefa {
            desde, repete, ate, ..
        } => Some((desde, repete, ate)),
        TipoDeLembrete::Questao => None,
    }
}

fn por_serie(d: &mut DadosDoLembrete, desde: Date, repete: Repeticao, ate: Option<Date>) {
    d.tipo = tarefa(desde, repete, ate).tipo;
}

#[test]
fn criar_grava_arrumado_e_com_numero_novo() -> R {
    let mut p = plano()?;
    let mut dados = tarefa(jan(5), Nao, None);
    dados.texto = " Lista\nde humanas ".into();
    criar(&mut p, dados.clone(), jan(4))?;
    criar(&mut p, dados, jan(5))?;
    assert_eq!(p.lembretes[&UM].texto, "Lista de humanas");
    assert_eq!(p.lembretes[&UM].criado, jan(4));
    assert_eq!(p.lembretes.keys().copied().collect::<Vec<_>>(), [UM, DOIS]);
    Ok(())
}

#[test]
fn editar_o_texto_nao_mexe_na_serie() -> R {
    let p = com(tarefa(jan(31), TodoMes, None), jan(4))?;
    let fevereiro = date(2027, 2, 28);
    let q = editar(&p, fevereiro, fevereiro, |d| d.texto = "Outra".into())??;
    assert_eq!(serie(&q), Some((jan(31), TodoMes, None)));
    assert_eq!(q.lembretes[&UM].texto, "Outra");

    // aberta em 30 mar às 23:59 e salva em 31 mar às 00:01
    let q = editar(&p, date(2027, 3, 30), date(2027, 3, 31), |d| {
        d.texto = "Outra".into();
    })??;
    assert_eq!(serie(&q), Some((jan(31), TodoMes, None)));

    // riscada: toda segunda, feita na quarta
    let mut p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    marcar(&mut p, UM, jan(4), false, jan(6))?;
    let q = editar(&p, jan(6), jan(6), |d| d.texto = "Outra".into())??;
    assert_eq!(serie(&q), Some((jan(4), TodaSemana, None)));
    assert_eq!(onde(&q, UM, jan(6)), Some(("hoje", jan(4), Feita)));
    Ok(())
}

#[test]
fn mudar_o_prazo_ou_a_repeticao_comeca_outra_serie() -> R {
    let mut p = com(tarefa(jan(8), TodaSemana, None), jan(4))?;
    marcar(&mut p, UM, jan(8), false, jan(8))?;
    let feitos = p.lembretes_feitos.clone();
    let q = editar(&p, jan(11), jan(11), |d| {
        por_serie(d, jan(16), TodaSemana, None);
    })??;
    assert_eq!(serie(&q), Some((jan(16), TodaSemana, None)));
    assert_eq!(q.lembretes_feitos, feitos);
    assert_eq!(onde(&q, UM, jan(23)), Some(("hoje", jan(23), Aberta)));

    // só a repetição, com o prazo já vencido na janela
    let p = com(tarefa(jan(31), TodoMes, None), jan(4))?;
    let (fevereiro, primeiro) = (date(2027, 2, 28), date(2027, 3, 1));
    let q = editar(&p, primeiro, primeiro, |d| {
        por_serie(d, fevereiro, TodaSemana, None);
    })??;
    assert_eq!(serie(&q), Some((fevereiro, TodaSemana, None)));

    // com a linha riscada, o prazo novo aparece já: a feita não é desta série
    let mut p = com(tarefa(jan(6), Nao, None), jan(4))?;
    marcar(&mut p, UM, jan(6), false, jan(6))?;
    let q = editar(&p, jan(6), jan(6), |d| por_serie(d, jan(8), Nao, None))??;
    assert_eq!(onde(&q, UM, jan(6)), Some(("semana", jan(8), Aberta)));
    Ok(())
}

/// Uma série nova numa data já feita noutro dia sumiria de todos os cartões.
#[test]
fn serie_nova_numa_data_ja_feita_recusa() -> R {
    let recusou = |r: Result<Plano, Erro>| matches!(r, Err(Erro::PrazoJaFeito));
    // toda sexta, feita adiantada na quarta: na quinta a janela mostra 15
    let mut p = com(tarefa(jan(8), TodaSemana, None), jan(4))?;
    marcar(&mut p, UM, jan(8), false, jan(6))?;
    for repete in [Nao, TodaSemana, TodoDia] {
        let r = editar(&p, jan(7), jan(7), |d| por_serie(d, jan(8), repete, None))?;
        assert!(recusou(r), "{repete:?}");
    }
    // no próprio dia em que foi feita, pode: a linha fica riscada
    let q = editar(&p, jan(6), jan(6), |d| por_serie(d, jan(8), Nao, None))??;
    assert_eq!(onde(&q, UM, jan(6)), Some(("semana", jan(8), Feita)));

    // a série toda feita, trocada só para "Não repete"
    let fim = Some(jan(5));
    let mut p = com(tarefa(jan(4), TodaSemana, fim), jan(4))?;
    marcar(&mut p, UM, jan(4), false, jan(4))?;
    let r = editar(&p, jan(6), jan(6), |d| por_serie(d, jan(4), Nao, None))?;
    assert!(recusou(r));
    Ok(())
}

#[test]
fn editar_o_que_mudou_por_fora_recusa() -> R {
    let p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    let janela = mostrado(&p, UM, jan(4))?;
    let por_fora = editar(&p, jan(4), jan(4), |d| d.texto = "Por fora".into())??;
    let salvar = |p: &Plano| {
        let dados = tarefa(jan(4), TodaSemana, None);
        lembretes::salvar(p, Some(janela.clone()), dados, jan(4))
    };
    assert!(matches!(salvar(&por_fora), Err(Erro::LembreteMudou)));
    let apagado = aplicar(&p, &lembretes::apagar(&p, UM, jan(4))?)?;
    assert!(matches!(salvar(&apagado), Err(Erro::LembreteMudou)));
    // sem mudar nada, nem com espaço ou quebra de linha a mais
    assert!(matches!(salvar(&p), Err(Erro::LoteVazio)));
    let igual = editar(&p, jan(4), jan(4), |d| d.texto = " Lista\n".into())?;
    assert!(matches!(igual, Err(Erro::LoteVazio)));
    // trocar o tipo
    let outro = editar(&p, jan(4), jan(4), |d| *d = questao("Q"))?;
    assert!(matches!(outro, Err(Erro::LembreteMudou)));
    Ok(())
}

#[test]
fn prazos() -> R {
    let p = plano()?;
    let novo = |desde, ate| lembretes::salvar(&p, None, tarefa(desde, TodaSemana, ate), jan(5));
    assert!(novo(jan(5), None).is_ok());
    assert!(novo(date(2150, 12, 31), None).is_ok());
    for (desde, ate) in [
        (jan(4), None),
        (date(2151, 1, 1), None),
        (jan(8), Some(jan(7))),
        (jan(8), Some(date(2151, 1, 1))),
    ] {
        assert!(matches!(novo(desde, ate), Err(Erro::PrazoInvalido)));
    }

    let p = com(tarefa(jan(4), Nao, None), jan(4))?;
    // o prazo vencido, sem mexer nele
    let q = editar(&p, jan(9), jan(9), |d| d.texto = "Outra".into())??;
    assert_eq!(onde(&q, UM, jan(9)), Some(("hoje", jan(4), Venceu)));
    // outro prazo que já passou
    let outro = editar(&p, jan(9), jan(9), |d| por_serie(d, jan(8), Nao, None))?;
    assert!(matches!(outro, Err(Erro::PrazoInvalido)));

    // "Repetir até" antes do Prazo que a janela mostra
    let p = com(tarefa(jan(4), TodaSemana, None), jan(4))?;
    let antes = editar(&p, jan(12), jan(12), |d| {
        por_serie(d, jan(11), TodaSemana, Some(jan(8)));
    })?;
    assert!(matches!(antes, Err(Erro::PrazoInvalido)));
    let q = editar(&p, jan(12), jan(12), |d| {
        por_serie(d, jan(11), TodaSemana, Some(jan(25)));
    })??;
    assert_eq!(serie(&q), Some((jan(4), TodaSemana, Some(jan(25)))));
    Ok(())
}

#[test]
fn encerrado_volta() -> R {
    let p = com(tarefa(jan(6), Nao, Some(jan(6))), jan(4))?;
    let q = editar(&p, jan(9), jan(9), |d| por_serie(d, jan(6), Nao, None))??;
    assert_eq!(onde(&q, UM, jan(9)), Some(("hoje", jan(6), Venceu)));
    let q = editar(&p, jan(9), jan(9), |d| {
        por_serie(d, jan(10), Nao, Some(jan(10)));
    })??;
    assert_eq!(onde(&q, UM, jan(9)), Some(("semana", jan(10), Aberta)));

    // a repetição que chegou ao fim continua de onde parou
    let mut p = com(tarefa(jan(4), TodaSemana, Some(jan(5))), jan(4))?;
    marcar(&mut p, UM, jan(4), false, jan(4))?;
    let q = editar(&p, jan(6), jan(6), |d| {
        por_serie(d, jan(4), TodaSemana, None);
    })??;
    assert_eq!(onde(&q, UM, jan(6)), Some(("longo", jan(11), Aberta)));
    Ok(())
}

#[test]
fn materia_do_lembrete() -> R {
    let mut p = com(questao("Q"), jan(4))?;
    let sem = DadosDoLembrete {
        materia: None,
        ..questao("Q")
    };
    let sem = lembretes::salvar(&p, None, sem, jan(4));
    assert!(matches!(sem, Err(Erro::LembreteSemMateria)));

    p.materias.get_mut(&MAT).ok_or("sem matéria")?.apagada = Some(jan(5));
    let nova = lembretes::salvar(&p, None, questao("R"), jan(5));
    assert!(matches!(nova, Err(Erro::MateriaInexistente(MAT))));
    // a que já era a dele fica, e a linha continua com o nome
    let q = editar(&p, jan(5), jan(5), |d| d.texto = "Outra".into())??;
    let linha = &lembretes::ler(&q, meio_dia(jan(5))).questoes[0];
    let nome = linha.materia.as_ref().map(|m| m.nome.as_str());
    assert_eq!(nome, Some("Matemática"));
    // mas não se escolhe de novo depois de sair
    let q = editar(&p, jan(5), jan(5), |d| d.materia = Some(QUI))??;
    let volta = editar(&q, jan(5), jan(5), |d| d.materia = Some(MAT))?;
    assert!(matches!(volta, Err(Erro::MateriaInexistente(MAT))));
    Ok(())
}

#[test]
fn salvar_categoria() -> R {
    let p = plano()?;
    let anki = Categoria {
        nome: " Anki ".into(),
        icone: "star".into(),
    };
    let salvar = |id, c: &Categoria| lembretes::salvar_categoria(&p, id, c.clone());
    let criada = aplicar(&p, &salvar(None, &anki)?)?;
    assert_eq!(criada.categorias[&CategoriaId(3)].nome, "Anki");
    let mudada = aplicar(&p, &salvar(Some(ISOLADA), &anki)?)?;
    assert_eq!(mudada.categorias[&ISOLADA].nome, "Anki");
    assert_eq!(mudada.categorias.len(), 2);

    let igual = salvar(Some(AULA), &p.categorias[&AULA]);
    assert!(matches!(igual, Err(Erro::LoteVazio)));
    let repetida = salvar(None, &p.categorias[&AULA]);
    assert!(matches!(repetida, Err(Erro::NomeDeCategoriaRepetido)));
    let nenhuma = salvar(Some(CategoriaId(9)), &anki);
    assert!(matches!(
        nenhuma,
        Err(Erro::CategoriaInexistente(CategoriaId(9)))
    ));
    Ok(())
}

// ---- a questão

/// Os ids das abertas no bloco, quantas sobram e os das respondidas; `None` sem `no_hoje`.
fn no_hoje(p: &Plano, agora: DateTime) -> Option<(Vec<u32>, u32, Vec<u32>)> {
    lembretes::ler(p, agora)
        .no_hoje
        .map(|q| (ids(&q.abertas), q.mais, ids(&q.respondidas)))
}

/// `volta`, conferindo que o bloco é a Noite.
fn volta(p: &Plano, hoje: Date) -> Option<Date> {
    let VoltaNaRevisao { dia, bloco } = lembretes::volta(p, hoje)?;
    assert_eq!(bloco, "Noite");
    Some(dia)
}

#[test]
fn questao_volta_da_semana_seguinte_em_diante() -> R {
    let p = com(questao("Q"), jan(6))?;
    assert_eq!(volta(&p, jan(6)), Some(jan(15)));
    assert_eq!(volta(&p, jan(10)), Some(jan(15)));
    assert_eq!(volta(&p, jan(11)), Some(jan(22)));
    assert_eq!(no_hoje(&p, meio_dia(jan(8))), None);
    // na página, já pode ser marcada; a vez é o dia da leitura
    assert_eq!(onde(&p, UM, jan(8)), Some(("questoes", jan(8), Aberta)));
    assert_eq!(no_hoje(&p, meio_dia(jan(14))), None);
    for dia in [jan(15), jan(22)] {
        assert_eq!(no_hoje(&p, meio_dia(dia)), Some((vec![1], 0, vec![])));
    }
    let linha = &lembretes::ler(&p, meio_dia(jan(15))).questoes[0];
    assert_eq!(linha.aberta_ha, 9);
    Ok(())
}

#[test]
fn errei_de_novo_volta_na_semana_seguinte() -> R {
    let mut p = com(questao("A"), jan(6))?;
    criar(&mut p, questao("B"), jan(13))?;
    marcar(&mut p, UM, jan(15), true, jan(15))?;
    assert_eq!(
        onde(&p, UM, jan(15)),
        Some(("questoes", jan(15), ErrouDeNovo))
    );
    assert_eq!(no_hoje(&p, meio_dia(jan(15))), Some((vec![], 0, vec![1])));
    // riscada no lugar em que estava
    assert_eq!(ids(&lembretes::ler(&p, meio_dia(jan(15))).questoes), [1, 2]);
    assert_eq!(onde(&p, UM, jan(16)), Some(("questoes", jan(16), Aberta)));
    // atrás da que esperava, que é de antes do clique
    assert_eq!(
        no_hoje(&p, meio_dia(jan(22))),
        Some((vec![2, 1], 0, vec![]))
    );

    // anotada e errada no mesmo dia, e outra vez na semana seguinte
    let mut p = com(questao("Q"), jan(6))?;
    marcar(&mut p, UM, jan(6), true, jan(6))?;
    marcar(&mut p, UM, jan(15), true, jan(15))?;
    marcar(&mut p, UM, jan(22), false, jan(22))?;
    assert_eq!(onde(&p, UM, jan(22)), Some(("questoes", jan(22), Feita)));
    assert_eq!(onde(&p, UM, jan(23)), None);
    let depois = lembretes::marcar(&p, UM, jan(23), false, jan(23));
    assert!(matches!(depois, Err(Erro::LembreteMudou)));
    Ok(())
}

/// Lida no domingo 17 e clicada na segunda 18 às 00:01: conta o dia do clique.
#[test]
fn errei_de_novo_na_virada_do_dia() -> R {
    let mut p = com(questao("Q"), jan(6))?;
    marcar(&mut p, UM, jan(17), true, jan(18))?;
    assert_eq!(
        onde(&p, UM, jan(18)),
        Some(("questoes", jan(17), ErrouDeNovo))
    );
    // outra janela, lida hoje ou ontem, não marca a mesma duas vezes
    for vez in [jan(17), jan(18)] {
        let outra = lembretes::marcar(&p, UM, vez, false, jan(18));
        assert!(matches!(outra, Err(Erro::LembreteMudou)));
    }
    assert_eq!(no_hoje(&p, meio_dia(jan(22))), None);
    assert_eq!(no_hoje(&p, meio_dia(jan(29))), Some((vec![1], 0, vec![])));
    Ok(())
}

#[test]
fn cinco_por_vez() -> R {
    let mut p = plano()?;
    for n in 1..=12 {
        criar(&mut p, questao(&format!("Q{n}")), jan(6))?;
    }
    // as desta semana não entram em `mais`
    criar(&mut p, questao("Nova"), jan(15))?;
    let agora = meio_dia(jan(15));
    assert_eq!(no_hoje(&p, agora), Some((vec![1, 2, 3, 4, 5], 7, vec![])));
    marcar(&mut p, LembreteId(2), jan(15), false, jan(15))?;
    assert_eq!(no_hoje(&p, agora), Some((vec![1, 3, 4, 5, 6], 6, vec![2])));
    // a marcada na página também conta como respondida
    marcar(&mut p, LembreteId(13), jan(15), true, jan(15))?;
    assert_eq!(
        no_hoje(&p, agora),
        Some((vec![1, 3, 4, 5, 6], 6, vec![2, 13]))
    );
    Ok(())
}

#[test]
fn dois_blocos_de_revisao_no_dia() -> R {
    let mut p = com(questao("Q"), jan(6))?;
    celula(&mut p, Weekday::Friday, 1, Some(&Conteudo::Revisao));
    let bloco = |hora, minuto| {
        let lido = lembretes::ler(&p, jan(15).at(hora, minuto, 0, 0));
        lido.no_hoje.map(|q| q.bloco)
    };
    // Tarde 14:00–16:30, Noite 19:00–21:00
    for (hora, minuto, onde) in [
        (7, 0, 1),
        (14, 0, 1),
        (16, 29, 1),
        (16, 30, 2),
        (20, 0, 2),
        (22, 0, 2),
    ] {
        assert_eq!(bloco(hora, minuto), Some(onde), "{hora}:{minuto}");
    }
    assert_eq!(
        lembretes::volta(&p, jan(6)).map(|v| v.bloco),
        Some("Tarde".into())
    );
    Ok(())
}

#[test]
fn fora_de_um_dia_de_estudo_nao_ha_questoes_no_hoje() -> R {
    let sexta = jan(15);
    let p = com(questao("Q"), jan(6))?;
    assert!(no_hoje(&p, meio_dia(sexta)).is_some());
    for tipo in [TipoDia::Folga, TipoDia::Simulado] {
        let mut q = p.clone();
        q.dias_especiais = vec![DiaEspecial { dia: sexta, tipo }];
        assert_eq!(no_hoje(&q, meio_dia(sexta)), None, "{tipo:?}");
    }
    let mut livre = p.clone();
    livre.dias_ativos.retain(|d| *d != Weekday::Friday);
    assert_eq!(no_hoje(&livre, meio_dia(sexta)), None);
    // reta final e depois da data limite
    for dia in [date(2027, 9, 3), date(2027, 11, 12)] {
        assert_eq!(no_hoje(&p, meio_dia(dia)), None, "{dia}");
    }
    let mut antes = p.clone();
    antes.inicio = jan(18);
    antes.fases[0].inicio = jan(18);
    assert_eq!(no_hoje(&antes, meio_dia(sexta)), None);
    assert_eq!(volta(&antes, jan(4)), Some(jan(22)));
    assert_eq!(volta(&antes, date(2026, 10, 1)), Some(jan(22)));
    Ok(())
}

#[test]
fn volta_sem_revisao_a_frente() -> R {
    let p = plano()?;
    // a reta final começa na quarta, 1º de setembro
    let agosto = |dia| date(2027, 8, dia);
    assert_eq!(volta(&p, agosto(18)), Some(agosto(27)));
    assert_eq!(volta(&p, agosto(25)), None);
    assert_eq!(volta(&Plano::default(), jan(4)), None);

    // com a sexta em folga, na outra; trocada com a quinta, na quinta
    let mut q = p.clone();
    q.dias_especiais = vec![DiaEspecial {
        dia: jan(15),
        tipo: TipoDia::Folga,
    }];
    assert_eq!(volta(&q, jan(6)), Some(jan(22)));
    q.dias_especiais.clear();
    q.mudancas = vec![MudancaNaGrade::Troca {
        desde: jan(14),
        ate: Ate::Dia(jan(15)),
        a: Weekday::Thursday,
        b: Weekday::Friday,
    }];
    assert_eq!(volta(&q, jan(6)), Some(jan(14)));

    let mut sem = p.clone();
    celula(&mut sem, Weekday::Friday, 2, None);
    assert_eq!(volta(&sem, jan(6)), None);

    // até 2150, sem Revisão na última fase, ou com ela só num dia que não é de estudo
    let longe = |mut p: Plano| {
        p.limite = date(2150, 12, 31);
        p.fases.truncate(2);
        p.fases[1].fim = p.limite;
        p
    };
    let mut sem_grade = longe(sem);
    sem_grade.fases[0].grade.clone_from(&p.fases[0].grade);
    let mut inativo = longe(p);
    inativo.dias_ativos.retain(|d| *d != Weekday::Friday);
    for (p, hoje) in [(sem_grade, date(2027, 6, 25)), (inativo, jan(4))] {
        // a melhor de três: a máquina pode estar ocupada
        let levou = (0..3).map(|_| {
            let comeco = Instant::now();
            assert_eq!(volta(&p, hoje), None);
            comeco.elapsed()
        });
        assert!(levou.min() < Some(Duration::from_millis(100)));
    }
    Ok(())
}

// ---- apagar, contagens e sino

#[test]
fn apagar_tira_de_tudo_e_guarda_as_feitas() -> R {
    let mut p = com(tarefa(jan(15), TodaSemana, None), jan(4))?;
    criar(&mut p, questao("Q"), jan(6))?;
    marcar(&mut p, UM, jan(15), false, jan(15))?;
    marcar(&mut p, DOIS, jan(15), true, jan(15))?;
    let feitos = p.lembretes_feitos.clone();
    for id in [UM, DOIS] {
        p = aplicar(&p, &lembretes::apagar(&p, id, jan(15))?)?;
        let de_novo = lembretes::apagar(&p, id, jan(15));
        assert!(matches!(de_novo, Err(Erro::LembreteMudou)));
        let marcar = lembretes::marcar(&p, id, jan(16), false, jan(16));
        assert!(matches!(marcar, Err(Erro::LembreteMudou)));
        let desmarcar = lembretes::desmarcar(&p, id, jan(15), jan(15));
        assert!(matches!(desmarcar, Err(Erro::LembreteMudou)));
        assert_eq!(p.lembretes[&id].apagado, Some(jan(15)));
    }
    for dia in [jan(15), jan(22), date(2027, 11, 20)] {
        let lido = lembretes::ler(&p, meio_dia(dia));
        assert!(cartoes(&lido).iter().all(|(_, linhas)| linhas.is_empty()));
        assert_eq!((lido.abertas, lido.para_hoje), (0, 0));
        assert_eq!(lido.sino, sino(0, 0, 0));
        assert_eq!(lido.no_hoje, None);
        assert!(
            lido.categorias
                .iter()
                .all(|c| c.abertas == 0 && !c.feitas_hoje)
        );
    }
    assert_eq!(p.lembretes_feitos, feitos);

    // o encerrado também sai
    let p = com(tarefa(jan(4), Nao, Some(jan(4))), jan(4))?;
    let p = aplicar(&p, &lembretes::apagar(&p, UM, jan(6))?)?;
    assert_eq!(onde(&p, UM, jan(6)), None);
    Ok(())
}

#[test]
fn ordem_e_contagens() -> R {
    let mut p = plano()?;
    let isolada = |mut d: DadosDoLembrete| {
        if let TipoDeLembrete::Tarefa { categoria, .. } = &mut d.tipo {
            *categoria = ISOLADA;
        }
        d
    };
    criar(&mut p, tarefa(jan(12), Nao, None), jan(4))?; // hoje
    criar(&mut p, tarefa(jan(9), Nao, None), jan(4))?; // venceu
    criar(&mut p, isolada(tarefa(jan(5), Nao, None)), jan(4))?; // venceu
    criar(&mut p, tarefa(jan(17), Nao, None), jan(4))?; // domingo
    criar(&mut p, isolada(tarefa(jan(18), Nao, None)), jan(4))?; // segunda
    criar(&mut p, isolada(tarefa(jan(4), Nao, Some(jan(4)))), jan(4))?; // encerrado
    criar(&mut p, questao("Q"), jan(4))?;
    let lido = lembretes::ler(&p, meio_dia(jan(12)));
    assert_eq!(ids(&lido.hoje), [3, 2, 1]);
    assert_eq!(ids(&lido.esta_semana), [4]);
    assert_eq!(ids(&lido.longo), [5]);
    assert_eq!(ids(&lido.encerrados), [6]);
    assert_eq!((lido.abertas, lido.para_hoje), (6, 3));
    let categorias = |p: &Plano| -> Vec<(u32, u32, bool)> {
        let lido = lembretes::ler(p, meio_dia(jan(12)));
        let linhas = lido.categorias.iter();
        linhas.map(|c| (c.id.0, c.abertas, c.feitas_hoje)).collect()
    };
    assert_eq!(categorias(&p), [(1, 3, false), (2, 2, false)]);

    // a feita fica no lugar e sai das contas
    marcar(&mut p, DOIS, jan(9), false, jan(12))?;
    let lido = lembretes::ler(&p, meio_dia(jan(12)));
    assert_eq!(ids(&lido.hoje), [3, 2, 1]);
    assert_eq!((lido.abertas, lido.para_hoje), (5, 2));
    assert_eq!(lido.sino, sino(2, 2, 0));
    assert_eq!(categorias(&p), [(1, 2, true), (2, 2, false)]);
    Ok(())
}

#[test]
fn o_nucleo_conta_as_questoes_abertas() -> R {
    let mut p = plano()?;
    for n in 1..=3 {
        criar(&mut p, questao(&format!("Q{n}")), jan(4))?;
    }
    criar(&mut p, tarefa(jan(12), Nao, None), jan(4))?;
    let ler = |p: &Plano| lembretes::ler(p, meio_dia(jan(12))).questoes_abertas;
    assert_eq!(ler(&p), 3);
    // a refeita e a errada de novo saem da conta, e continuam na lista
    marcar(&mut p, LembreteId(1), jan(12), false, jan(12))?;
    marcar(&mut p, DOIS, jan(12), true, jan(12))?;
    assert_eq!(ler(&p), 1);
    Ok(())
}

/// Do mais novo para o mais antigo: a lista só cresce.
#[test]
fn encerrados_do_mais_novo_para_o_mais_antigo() -> R {
    let mut p = plano()?;
    for dia in [5, 7, 7, 6] {
        criar(&mut p, tarefa(jan(dia), Nao, Some(jan(dia))), jan(4))?;
    }
    let lido = lembretes::ler(&p, meio_dia(jan(12)));
    assert_eq!(ids(&lido.encerrados), [3, 2, 4, 1]);
    Ok(())
}

#[test]
fn a_semana_e_a_da_tela_semana() -> R {
    let p = plano()?;
    for dia in [jan(4), jan(13), date(2027, 8, 31), date(2027, 11, 7)] {
        let lido = lembretes::ler(&p, meio_dia(dia));
        let s = semana::semana(&p, dia, meio_dia(dia));
        assert!(lido.tem_plano);
        let numeros = lido.semana.map(|s| (s.numero, s.total));
        assert_eq!(numeros, Some((s.numero, s.total)), "{dia}");
    }
    for dia in [jan(3), date(2027, 11, 8)] {
        assert_eq!(lembretes::ler(&p, meio_dia(dia)).semana, None);
    }
    let vazio = lembretes::ler(&Plano::default(), meio_dia(jan(4)));
    assert!(!vazio.tem_plano);
    assert_eq!(vazio.semana, None);
    Ok(())
}

fn sino(numero: u32, lembretes: u32, questoes: u32) -> Sino {
    Sino {
        numero,
        lembretes,
        questoes,
    }
}

#[test]
fn o_sino_e_as_questoes() -> R {
    let p = com(questao("Q"), jan(6))?;
    let numero = |p: &Plano, dia: Date| lembretes::ler(p, meio_dia(dia)).sino.numero;
    let semana = |p: &Plano, segunda: Date| -> Vec<u32> {
        let dias = segunda.series(1.day()).take(7);
        dias.map(|d| numero(p, d)).collect()
    };
    // na semana em que foi anotada, nada
    assert_eq!(semana(&p, jan(4)), [0; 7]);
    assert_eq!(semana(&p, jan(11)), [0, 0, 0, 0, 1, 1, 1]);

    // Revisão na quarta e na sexta: entre as duas, a hora reservada é a da sexta
    let mut duas = p.clone();
    celula(&mut duas, Weekday::Wednesday, 1, Some(&Conteudo::Revisao));
    assert_eq!(semana(&duas, jan(11)), [0, 0, 1, 0, 1, 1, 1]);

    let mut folga = p.clone();
    folga.dias_especiais = vec![DiaEspecial {
        dia: jan(15),
        tipo: TipoDia::Folga,
    }];
    assert_eq!(numero(&folga, jan(14)), 1);

    let mut sem = p.clone();
    celula(&mut sem, Weekday::Friday, 2, None);
    assert_eq!(semana(&sem, jan(4)), [0; 7]);
    assert_eq!(semana(&sem, jan(11)), [1; 7]);

    // fora do plano: depois da data limite, e antes do início
    assert_eq!(numero(&p, date(2027, 11, 7)), 1);
    assert_eq!(numero(&p, date(2027, 11, 8)), 0);
    sem.inicio = jan(18);
    sem.fases[0].inicio = jan(18);
    assert_eq!(numero(&sem, jan(15)), 0);
    Ok(())
}

#[test]
fn o_sino_soma_os_lembretes_e_uma_vez_as_questoes() -> R {
    let mut p = plano()?;
    criar(&mut p, tarefa(jan(5), Nao, None), jan(4))?;
    criar(&mut p, tarefa(jan(15), Nao, None), jan(4))?;
    criar(&mut p, tarefa(jan(16), Nao, None), jan(4))?;
    for n in 1..=12 {
        criar(&mut p, questao(&format!("Q{n}")), jan(6))?;
    }
    let ler = |p: &Plano| lembretes::ler(p, meio_dia(jan(15))).sino;
    assert_eq!(ler(&p), sino(3, 2, 12));
    // responder todas, de um jeito ou do outro, as tira do número
    for n in 4..=15 {
        marcar(&mut p, LembreteId(n), jan(15), n % 2 == 0, jan(15))?;
    }
    assert_eq!(ler(&p), sino(2, 2, 0));
    Ok(())
}

// ---- sorteios

fn falha(e: impl std::fmt::Debug) -> TestCaseError {
    TestCaseError::fail(format!("{e:?}"))
}

fn repeticao() -> impl Strategy<Value = Repeticao> {
    prop::sample::select(vec![Nao, TodoDia, TodaSemana, TodoMes])
}

/// `dia` é uma data da série, contada pelo calendário.
fn na_serie(dia: Date, desde: Date, repete: Repeticao, ate: Option<Date>) -> bool {
    let bate = match repete {
        Nao => dia == desde,
        TodoDia => true,
        TodaSemana => dia.weekday() == desde.weekday(),
        TodoMes => dia.day() == desde.day().min(dia.days_in_month()),
    };
    dia >= desde && bate && ate.is_none_or(|a| dia <= a)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(700))]

    /// D2 e D4 contra a conta ingênua, que anda dia por dia.
    #[test]
    fn a_vez_confere_com_o_calendario(
        inicio in 0..400i32,
        repete in repeticao(),
        dura in prop::option::of(0..200i32),
        passo in 0..200i32,
        // quantas datas da série, das mais perto de hoje, ficam feitas, e em que dia
        feitas in prop::collection::vec(prop::option::of(0..3i32), 6),
    ) {
        let desde = jan(1).saturating_add(inicio.days());
        let ate = dura.map(|d| if repete == Nao { desde } else { desde.saturating_add(d.days()) });
        let hoje = desde.saturating_add((passo - 20).days());
        let mut p = com(tarefa(desde, repete, ate), jan(1)).map_err(|e| falha(e.to_string()))?;

        let fim = hoje.saturating_add(400.days());
        let datas: Vec<Date> = desde
            .series(1.day())
            .take_while(|d| *d <= fim)
            .filter(|d| na_serie(*d, desde, repete, ate))
            .collect();
        let chegadas = datas.iter().filter(|d| **d <= hoje).count();
        for (vez, ha) in datas.iter().skip(chegadas.saturating_sub(3)).zip(&feitas) {
            p.lembretes_feitos.extend(ha.map(|ha| LembreteFeito {
                lembrete: UM,
                vez: *vez,
                dia: hoje.saturating_sub(ha.days()),
                errou: false,
            }));
        }

        let feita = |d: &Date| p.lembretes_feitos.iter().any(|f| f.vez == *d);
        let ultima = datas[..chegadas].last().filter(|d| !feita(d));
        let vale = ate.is_none_or(|a| hoje <= a);
        let feita_hoje = p.lembretes_feitos.iter().filter(|f| f.dia == hoje).map(|f| f.vez).max();
        let seguinte = datas[chegadas..].iter().find(|d| !feita(d));
        let espera = match (ultima, feita_hoje, seguinte) {
            (Some(v), _, _) if vale => Some((*v, if *v == hoje { Aberta } else { Venceu })),
            (_, Some(v), _) => Some((v, Feita)),
            (Some(v), _, _) => Some((*v, Encerrada)),
            (None, _, Some(v)) => Some((*v, Aberta)),
            (None, _, None) if repete == Nao => None,
            (None, _, None) => datas.last().map(|v| (*v, Encerrada)),
        };
        let lida = onde(&p, UM, hoje);
        prop_assert_eq!(lida.map(|(_, vez, estado)| (vez, estado)), espera);
        let domingo = hoje.saturating_add(i32::from(7 - hoje.weekday().to_monday_one_offset()).days());
        let cartao = espera.map(|(vez, estado)| match vez {
            _ if estado == Encerrada => "encerrados",
            v if v <= hoje => "hoje",
            v if v <= domingo => "semana",
            _ => "longo",
        });
        prop_assert_eq!(lida.map(|(cartao, _, _)| cartao), cartao);
    }
}

/// Com tarefas de ontem sem resposta, tudo daqui passa, e a pergunta fica igual.
#[test]
fn ficou_de_ontem_nao_atrapalha_nem_muda() -> R {
    let hoje = jan(5);
    let mut p = plano()?;
    let pergunta = ontem::ficou_de_ontem(&p, meio_dia(hoje));
    assert!(pergunta.is_some());
    let igual = |p: &Plano| assert_eq!(ontem::ficou_de_ontem(p, meio_dia(hoje)), pergunta);
    criar(&mut p, tarefa(hoje, Nao, None), hoje)?;
    criar(&mut p, questao("Q"), hoje)?;
    igual(&p);
    p = editar(&p, hoje, hoje, |d| d.texto = "Outra".into())??;
    igual(&p);
    for id in [UM, DOIS] {
        marcar(&mut p, id, hoje, id == DOIS, hoje)?;
        igual(&p);
        p = aplicar(&p, &lembretes::desmarcar(&p, id, hoje, hoje)?)?;
        igual(&p);
        p = aplicar(&p, &lembretes::apagar(&p, id, hoje)?)?;
        igual(&p);
    }
    Ok(())
}

/// Um passo de uma história: o que fazer, em qual linha, e quanto tempo passa antes.
type Passo = (u8, usize, i32, Repeticao, i32);

fn passo() -> impl Strategy<Value = Passo> {
    (0..10u8, 0..30usize, 0..4i32, repeticao(), 0..12i32)
}

/// O lote que a pessoa faria neste passo, visto em `hoje`; `None` se não há o que clicar.
fn clicar(p: &Plano, passo: Passo, hoje: Date) -> Option<Result<Vec<Operacao>, Erro>> {
    let (acao, qual, _, repete, prazo) = passo;
    let prazo = hoje.saturating_add(prazo.days());
    let nova = |prazo: Date| {
        let ate = match repete {
            Nao => (qual % 2 == 0).then_some(prazo),
            _ => (qual % 3 == 0).then(|| prazo.saturating_add(9.days())),
        };
        tarefa(prazo, repete, ate)
    };
    let lido = lembretes::ler(p, meio_dia(hoje));
    let linhas: Vec<&LinhaDePendencia> = cartoes(&lido).iter().flat_map(|(_, l)| *l).collect();
    let uma = |vale: &dyn Fn(&LinhaDePendencia) -> bool| {
        let boas: Vec<_> = linhas.iter().filter(|l| vale(l)).collect();
        boas.get(qual % boas.len().max(1)).map(|l| (**l).clone())
    };
    let aberta = |l: &LinhaDePendencia| matches!(l.estado, Aberta | Venceu);
    let e_questao = |l: &LinhaDePendencia| l.lembrete.tipo == TipoDeLembrete::Questao;
    Some(match acao {
        0 | 1 => lembretes::salvar(p, None, nova(prazo), hoje),
        2 => lembretes::salvar(p, None, questao("Q"), hoje),
        3 | 4 => {
            let l = uma(&|_| true)?;
            let mut dados = questao(&format!("Texto {qual} {hoje}"));
            dados.materia = l.lembrete.materia.or(Some(QUI));
            dados.tipo = l.lembrete.tipo;
            if let TipoDeLembrete::Tarefa { desde, .. } = &mut dados.tipo {
                *desde = l.vez;
                if acao == 4 {
                    // às vezes só a repetição muda
                    dados.tipo = nova(if qual % 4 == 0 { l.vez } else { prazo }).tipo;
                }
            }
            let mostrado = Mostrado {
                id: l.id,
                lembrete: l.lembrete,
                vez: l.vez,
            };
            lembretes::salvar(p, Some(mostrado), dados, hoje)
        }
        5 | 6 => {
            let l = uma(&aberta)?;
            lembretes::marcar(p, l.id, l.vez, false, hoje)
        }
        7 => {
            let l = uma(&|l| aberta(l) && e_questao(l))?;
            lembretes::marcar(p, l.id, l.vez, true, hoje)
        }
        8 => {
            let l = uma(&|l| matches!(l.estado, Feita | ErrouDeNovo))?;
            lembretes::desmarcar(p, l.id, l.vez, hoje)
        }
        _ => lembretes::apagar(p, uma(&|_| true)?.id, hoje),
    })
}

/// A linha aberta que a tela mostrava ontem ainda se marca hoje, se ninguém a marcou no meio.
fn a_tela_de_ontem_ainda_marca(p: &Plano, hoje: Date) -> Result<(), TestCaseError> {
    let lido = lembretes::ler(p, meio_dia(hoje.saturating_sub(1.day())));
    for l in cartoes(&lido).iter().flat_map(|(_, l)| *l) {
        let mexido = p
            .lembretes_feitos
            .iter()
            .any(|f| (f.lembrete, f.dia) == (l.id, hoje));
        if matches!(l.estado, Aberta | Venceu) && l.lembrete.criado < hoje && !mexido {
            let ops = lembretes::marcar(p, l.id, l.vez, false, hoje).map_err(falha)?;
            aplicar(p, &ops).map_err(falha)?;
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Regra 1 da spec: nada daqui mexe no plano, nem é recusado por haver "Ficou de ontem".
    #[test]
    fn nao_mexe_no_plano(
        s in comum::sorteio(),
        passos in prop::collection::vec(passo(), 1..14),
    ) {
        let (antes, comeco) = s.montar().map_err(|e| falha(e.to_string()))?;
        let antes = com_categorias(antes);
        let mut p = antes.clone();
        let mut agora = comeco;
        for passo in passos {
            agora = agora.saturating_add(passo.2.days());
            let hoje = agora.date();
            match clicar(&p, passo, hoje) {
                // a mesma edição duas vezes no dia, ou um prazo já feito
                None | Some(Err(Erro::LoteVazio | Erro::PrazoJaFeito)) => {}
                // `aplicar` valida e confere que desfazer volta ao idêntico
                Some(ops) => {
                    let ops = ops.map_err(falha)?;
                    p = aplicar(&p, &ops).map_err(falha)?;
                    if let [Operacao::DefinirLembrete(id, l)] = ops.as_slice()
                        && l.apagado.is_none()
                    {
                        prop_assert!(onde(&p, *id, hoje).is_some(), "a linha editada sumiu");
                    }
                }
            }
            for (_, linhas) in cartoes(&lembretes::ler(&p, agora)) {
                for l in linhas {
                    prop_assert!(onde(&p, l.id, hoje).is_some());
                }
            }
            a_tela_de_ontem_ainda_marca(&p, hoje)?;

            prop_assert_eq!(motor::encaixar(&p, hoje), motor::encaixar(&antes, hoje));
            prop_assert_eq!(motor::hoje(&p, agora), motor::hoje(&antes, agora));
            prop_assert_eq!(ontem::ficou_de_ontem(&p, agora), ontem::ficou_de_ontem(&antes, agora));
        }
        prop_assert!(p.filas.values().flatten().all(|a| materia_de(&p, a.id) == Some(a.materia)));
        // o resto do plano, com os dias dourados e o dia respondido, é o de antes
        p.lembretes.clear();
        p.lembretes_feitos.clear();
        prop_assert_eq!(p, antes);
    }
}
