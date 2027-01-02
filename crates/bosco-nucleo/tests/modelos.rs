//! Os modelos ENEM e do zero: datas, fases, grade automática e a lista de assuntos colada.

use std::collections::BTreeMap;
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Bloco, Celula, Conteudo, Estado, Formato, Materia, MateriaId, TipoAssunto, TipoFase,
};
use bosco_nucleo::modelos::{self, Modelo, RetaFinal, UsoDoPeriodo};
use bosco_nucleo::operacoes::{self, Operacao};
use jiff::civil::{Date, Time, Weekday, date as d, time};

type R = Result<(), Box<dyn Error>>;

#[test]
fn data_limite_enem_e_o_primeiro_domingo_de_novembro_com_4_semanas() {
    assert_eq!(modelos::data_limite_enem(d(2027, 1, 4)), d(2027, 11, 7));
    // o domingo de novembro de 2027 (7/11) fica a menos de 4 semanas
    assert_eq!(modelos::data_limite_enem(d(2027, 10, 25)), d(2028, 11, 5));
    // no limite: com 4 semanas exatas vale este ano; com um dia a menos, o ano que vem
    assert_eq!(modelos::data_limite_enem(d(2027, 10, 10)), d(2027, 11, 7));
    assert_eq!(modelos::data_limite_enem(d(2027, 10, 11)), d(2028, 11, 5));
}

fn resumo(f: &[bosco_nucleo::modelo::Fase]) -> Vec<(&str, Date, Date, TipoFase)> {
    f.iter()
        .map(|f| (f.nome.as_str(), f.inicio, f.fim, f.tipo))
        .collect()
}

#[test]
fn fases_enem_padrao() {
    let fases = modelos::fases(
        Modelo::Enem,
        d(2027, 1, 4),
        d(2027, 11, 7),
        RetaFinal::Padrao,
    );
    assert_eq!(
        resumo(&fases),
        vec![
            (
                "1º semestre",
                d(2027, 1, 4),
                d(2027, 6, 30),
                TipoFase::Conteudo
            ),
            (
                "2º semestre",
                d(2027, 7, 1),
                d(2027, 9, 4),
                TipoFase::Conteudo
            ),
            (
                "Reta final",
                d(2027, 9, 5),
                d(2027, 11, 7),
                TipoFase::SoSimulados
            ),
        ]
    );
    assert!(fases.iter().all(|f| f.grade.is_none()));
}

#[test]
fn fases_enem_comeca_em_agosto() {
    let fases = modelos::fases(
        Modelo::Enem,
        d(2027, 8, 2),
        d(2027, 11, 7),
        RetaFinal::Padrao,
    );
    assert_eq!(
        resumo(&fases),
        vec![
            (
                "2º semestre",
                d(2027, 8, 2),
                d(2027, 9, 4),
                TipoFase::Conteudo
            ),
            (
                "Reta final",
                d(2027, 9, 5),
                d(2027, 11, 7),
                TipoFase::SoSimulados
            ),
        ]
    );
}

#[test]
fn fases_enem_sem_reta_final_e_personalizada() {
    let sem = modelos::fases(Modelo::Enem, d(2027, 1, 4), d(2027, 11, 7), RetaFinal::Sem);
    assert_eq!(
        resumo(&sem),
        vec![
            (
                "1º semestre",
                d(2027, 1, 4),
                d(2027, 6, 30),
                TipoFase::Conteudo
            ),
            (
                "2º semestre",
                d(2027, 7, 1),
                d(2027, 11, 7),
                TipoFase::Conteudo
            ),
        ]
    );
    let pers = modelos::fases(
        Modelo::Enem,
        d(2027, 1, 4),
        d(2027, 11, 7),
        RetaFinal::Personalizada(d(2027, 10, 1)),
    );
    assert_eq!(
        resumo(&pers)[1..],
        [
            (
                "2º semestre",
                d(2027, 7, 1),
                d(2027, 9, 30),
                TipoFase::Conteudo
            ),
            (
                "Reta final",
                d(2027, 10, 1),
                d(2027, 11, 7),
                TipoFase::SoSimulados
            ),
        ]
    );
}

#[test]
fn fases_do_zero_sem_reta_final() {
    let fases = modelos::fases(Modelo::DoZero, d(2027, 3, 1), d(2027, 8, 1), RetaFinal::Sem);
    assert_eq!(
        resumo(&fases),
        vec![("Conteúdo", d(2027, 3, 1), d(2027, 8, 1), TipoFase::Conteudo)]
    );
    let com = modelos::fases(
        Modelo::DoZero,
        d(2027, 3, 1),
        d(2027, 8, 1),
        RetaFinal::Padrao,
    );
    assert_eq!(
        resumo(&com),
        vec![
            (
                "Conteúdo",
                d(2027, 3, 1),
                d(2027, 5, 29),
                TipoFase::Conteudo
            ),
            (
                "Reta final",
                d(2027, 5, 30),
                d(2027, 8, 1),
                TipoFase::SoSimulados
            ),
        ]
    );
}

#[test]
fn materias_enem_tem_nome_icone_e_token_de_cor() {
    let m = modelos::materias_enem();
    let linhas: Vec<_> = m
        .iter()
        .map(|m| (m.nome.as_str(), m.icone.as_str(), m.cor.as_str()))
        .collect();
    assert_eq!(
        linhas,
        vec![
            ("Matemática", "sigma", "materia/mat"),
            ("Física", "atom", "materia/fis"),
            ("Química", "flask", "materia/qui"),
            ("Biologia", "dna", "materia/bio"),
            ("Linguagens", "book-open-text", "materia/lin"),
            ("Humanas", "globe", "materia/hum"),
        ]
    );
}

#[test]
fn padroes_de_blocos_e_dias() {
    assert_eq!(modelos::blocos_padrao().len(), 3);
    assert_eq!(modelos::dias_padrao().len(), 6);
}

/// As `n` primeiras matérias, todas marcadas, com os ids 1 a `n`.
fn marcadas(n: u32) -> Vec<Option<MateriaId>> {
    ids(n).into_iter().map(Some).collect()
}

fn ids(n: u32) -> Vec<MateriaId> {
    (1..=n).map(MateriaId).collect()
}

/// A grade da tela "Assistente — 4 Dia", com as trocas da D1 do plano 10 (quarta à tarde, sexta à
/// tarde e sexta à noite): linhas = blocos (Manhã, Tarde, Noite), colunas = seg a sáb. 1..6 =
/// Matemática, Física, Química, Biologia, Linguagens, Humanas; R = revisão; S = simulado;
/// . = livre.
const GRADE_ENEM: [&str; 3] = ["11111S", "23645S", "5423R."];

const USOS: [UsoDoPeriodo; 2] = [UsoDoPeriodo::Variado, UsoDoPeriodo::UmaMateria];

/// Blocos que começam nestas horas (a grade só olha o início).
fn blocos_as(inicios: &[Time]) -> Vec<Bloco> {
    inicios
        .iter()
        .map(|inicio| Bloco {
            nome: "Bloco".into(),
            inicio: *inicio,
            fim: inicio.saturating_add(jiff::ToSpan::minutes(30)),
        })
        .collect()
}

/// Tantos blocos de manhã (desde 06:00), à tarde (desde 12:00) e à noite (desde 18:00).
fn blocos_por_periodo(manha: i8, tarde: i8, noite: i8) -> Vec<Bloco> {
    let inicios: Vec<Time> = [(6, manha), (12, tarde), (18, noite)]
        .into_iter()
        .flat_map(|(hora, quantos)| (0..quantos).map(move |n| time(hora + n / 2, n % 2 * 30, 0, 0)))
        .collect();
    blocos_as(&inicios)
}

/// 06:00, 08:25, 14:00, 15:20, 16:40 e 19:00.
fn seis_blocos() -> Vec<Bloco> {
    blocos_as(&[
        time(6, 0, 0, 0),
        time(8, 25, 0, 0),
        time(14, 0, 0, 0),
        time(15, 20, 0, 0),
        time(16, 40, 0, 0),
        time(19, 0, 0, 0),
    ])
}

/// Uma palavra por dia, na ordem dos dias da grade, com as letras de `GRADE_ENEM`.
fn em_letras(grade: &[Celula]) -> String {
    grade
        .chunk_by(|a, b| a.dia_semana == b.dia_semana)
        .map(|dia| {
            dia.iter()
                .map(|c| match &c.conteudo {
                    Conteudo::Materia(id) => id.0.to_string(),
                    Conteudo::Revisao => "R".into(),
                    Conteudo::Simulado => "S".into(),
                    Conteudo::Livre => ".".into(),
                    Conteudo::AtividadeFixa(_) => "?".into(),
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn grade_enem(blocos: &[Bloco], dias: &[Weekday], uso: UsoDoPeriodo) -> String {
    em_letras(&modelos::grade(
        Modelo::Enem,
        &marcadas(6),
        blocos,
        dias,
        uso,
    ))
}

const SEMANA: [Weekday; 6] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
];

fn conteudo_da_letra(letra: char) -> Conteudo {
    match letra {
        'R' => Conteudo::Revisao,
        'S' => Conteudo::Simulado,
        '.' => Conteudo::Livre,
        n => Conteudo::Materia(MateriaId(n.to_digit(10).unwrap_or(0))),
    }
}

fn por_celula(grade: &[Celula]) -> BTreeMap<(i8, u8), Conteudo> {
    grade
        .iter()
        .map(|c| {
            (
                (c.dia_semana.to_monday_one_offset(), c.bloco),
                c.conteudo.clone(),
            )
        })
        .collect()
}

#[test]
fn grade_enem_igual_a_tela() {
    let grade = modelos::grade(
        Modelo::Enem,
        &marcadas(6),
        &blocos_por_periodo(1, 1, 1),
        &SEMANA,
        UsoDoPeriodo::Variado,
    );
    assert_eq!(grade.len(), 18, "uma célula por dia e bloco");
    let achada = por_celula(&grade);
    for (bloco, linha) in (0_u8..).zip(GRADE_ENEM) {
        for (dia, letra) in SEMANA.iter().zip(linha.chars()) {
            assert_eq!(
                achada.get(&(dia.to_monday_one_offset(), bloco)),
                Some(&conteudo_da_letra(letra)),
                "{dia:?}, bloco {bloco}"
            );
        }
    }
}

#[test]
fn grade_enem_associa_a_materia_pela_posicao() {
    // ids que não são 1..6: vale a posição em `materias`
    let materias = [10, 20, 30, 40, 50, 60].map(|n| Some(MateriaId(n)));
    let achada = por_celula(&modelos::grade(
        Modelo::Enem,
        &materias,
        &blocos_por_periodo(1, 1, 1),
        &SEMANA,
        UsoDoPeriodo::Variado,
    ));
    assert_eq!(achada.get(&(1, 0)), Some(&Conteudo::Materia(MateriaId(10)))); // seg manhã
    assert_eq!(achada.get(&(1, 1)), Some(&Conteudo::Materia(MateriaId(20)))); // seg tarde
    assert_eq!(achada.get(&(5, 1)), Some(&Conteudo::Materia(MateriaId(50)))); // sex tarde
    // lista curta: as que faltam contam como desmarcadas
    let achada = por_celula(&modelos::grade(
        Modelo::Enem,
        &materias[..4],
        &blocos_por_periodo(1, 1, 1),
        &SEMANA,
        UsoDoPeriodo::Variado,
    ));
    assert_eq!(achada.get(&(1, 2)), Some(&Conteudo::Livre)); // seg noite (Linguagens)
    assert_eq!(achada.get(&(5, 1)), Some(&Conteudo::Livre)); // sex tarde (Linguagens)
    assert_eq!(achada.get(&(2, 1)), Some(&Conteudo::Materia(MateriaId(30))));
}

#[test]
fn grade_enem_com_fisica_desmarcada_so_ela_vira_livre() {
    let mut materias = marcadas(6);
    materias[1] = None; // Física
    for blocos in [modelos::blocos_padrao(), seis_blocos()] {
        for uso in USOS {
            let sem = modelos::grade(Modelo::Enem, &materias, &blocos, &SEMANA, uso);
            let completa = grade_enem(&blocos, &SEMANA, uso);
            assert!(completa.contains('2'));
            assert_eq!(em_letras(&sem), completa.replace('2', "."));
        }
    }
}

#[test]
fn grade_do_zero_ignora_as_desmarcadas() {
    let materias = [Some(MateriaId(1)), None, Some(MateriaId(3))];
    let grade = modelos::grade(
        Modelo::DoZero,
        &materias,
        &blocos_por_periodo(1, 1, 1),
        &SEMANA[..2],
        UsoDoPeriodo::Variado,
    );
    assert_eq!(grade.len(), 6);
    assert!(
        grade
            .iter()
            .all(|c| matches!(c.conteudo, Conteudo::Materia(MateriaId(1 | 3))))
    );
    assert_eq!(materias_da_grade(&grade, MateriaId(1)), 3);
    assert_eq!(materias_da_grade(&grade, MateriaId(3)), 3);
}

#[test]
fn grade_enem_respeita_dias_e_blocos_escolhidos() {
    // só um dia útil: ele faz o papel da sexta; o domingo, mesmo escolhido, fica livre
    let dias = [Weekday::Monday, Weekday::Sunday];
    assert_eq!(
        grade_enem(&blocos_por_periodo(1, 1, 2), &dias, UsoDoPeriodo::Variado),
        "1R32 ...."
    );
}

#[test]
fn grade_enem_com_ate_tres_blocos() {
    for uso in USOS {
        for (manha, tarde, noite, esperada) in [
            (1, 1, 1, "125 134 162 143 15R SS."),
            // dois blocos: a mesma semana em qualquer período, sempre com Matemática
            (0, 1, 1, "13 12 56 14 1R S."),
            (1, 1, 0, "13 12 56 14 1R SS"),
            (1, 0, 1, "13 12 56 14 1R S."),
            (0, 0, 2, "13 12 56 14 1R .."),
            (2, 0, 0, "13 12 56 14 1R SS"),
            // um bloco: só Matemática
            (1, 0, 0, "1 1 1 1 1 S"),
            (0, 0, 1, "1 1 1 1 1 ."),
            (0, 0, 0, ""),
        ] {
            assert_eq!(
                grade_enem(&blocos_por_periodo(manha, tarde, noite), &SEMANA, uso),
                esperada,
                "{manha}+{tarde}+{noite} {uso:?}"
            );
        }
    }
}

#[test]
fn grade_enem_com_seis_blocos() {
    assert_eq!(
        grade_enem(&seis_blocos(), &SEMANA, UsoDoPeriodo::Variado),
        "153264 114322 116346 112633 11R656 SSSSS."
    );
    assert_eq!(
        grade_enem(&seis_blocos(), &SEMANA, UsoDoPeriodo::UmaMateria),
        "153333 112222 116666 114443 11R656 SSSSS."
    );
}

/// De 2 a 10 blocos por dia, em qualquer divisão entre os períodos, a grade nunca esquece uma
/// matéria. O motor ainda pode deixar uma sem assunto: com 4 h livres e poucos blocos curtos, o
/// tempo livre tira todos os blocos dela. Visto na prova do plano 10 com três blocos à noite e uma
/// matéria por noite (Biologia), e com dois blocos no mesmo período (Biologia; à noite, também
/// Humanas).
#[test]
fn grade_enem_de_2_a_10_blocos_nao_esquece_materia() {
    for (manha, tarde, noite) in (0..=10_i8)
        .flat_map(|m| (0..=10_i8).flat_map(move |t| (0..=10_i8).map(move |n| (m, t, n))))
        .filter(|(m, t, n)| (2..=10).contains(&(m + t + n)))
    {
        for uso in USOS {
            let blocos = blocos_por_periodo(manha, tarde, noite);
            let grade = grade_enem(&blocos, &SEMANA[..5], uso);
            let caso = format!("{manha}+{tarde}+{noite} {uso:?}: {grade}");
            assert_eq!(
                grade.len(),
                5 * blocos.len() + 4,
                "uma letra por célula: {caso}"
            );
            assert!(!grade.contains('.'), "célula sem conteúdo: {caso}");
            for materia in '1'..='6' {
                assert!(grade.contains(materia), "falta a matéria {materia}: {caso}");
            }
            if uso == UsoDoPeriodo::UmaMateria {
                continue;
            }
            // a sexta só alterna Humanas e Linguagens (D1), então ali a repetição é da regra
            for dia in grade.split(' ').take(4) {
                let mut resto = dia;
                for quantos in [manha, tarde, noite].map(|n| usize::try_from(n).unwrap_or(0)) {
                    let (periodo, depois) = resto.split_at(quantos);
                    resto = depois;
                    for materia in ['2', '3', '4', '6'] {
                        assert!(
                            quantos > 4 || periodo.matches(materia).count() <= 1,
                            "{materia} repetida no período {periodo}: {caso}"
                        );
                    }
                }
            }
        }
    }
}

/// Segunda a sexta, menos `fora`.
fn dias_uteis_sem(fora: &[Weekday]) -> Vec<Weekday> {
    SEMANA[..5]
        .iter()
        .copied()
        .filter(|dia| !fora.contains(dia))
        .collect()
}

fn materias_que_faltam(grade: &str) -> String {
    ('1'..='6').filter(|m| !grade.contains(*m)).collect()
}

#[test]
fn grade_enem_reparte_entre_os_dias_uteis_marcados() {
    use Weekday::{Friday, Monday, Thursday, Tuesday, Wednesday};
    for uso in USOS {
        for (blocos, fora, esperada) in [
            // dois blocos: a palavra que sobra é a da Revisão
            ((0, 1, 1), &[Tuesday][..], "13 12 56 14"),
            ((0, 1, 1), &[Monday, Friday], "13 12 56"),
            ((0, 0, 1), &[Wednesday], "1 1 1 1"),
            // uma vaga só no último dia: a matéria que falta entra no lugar da Revisão
            ((2, 0, 1), &[Wednesday], "153 112 116 114"),
            // um dia só: o papel da sexta, com as matérias depois da Revisão
            ((1, 1, 1), &[Monday, Tuesday, Wednesday, Thursday], "1R3"),
        ] {
            let blocos = blocos_por_periodo(blocos.0, blocos.1, blocos.2);
            assert_eq!(grade_enem(&blocos, &dias_uteis_sem(fora), uso), esperada);
        }
        for fora in [Wednesday, Friday] {
            let dias = dias_uteis_sem(&[fora]);
            let grade = grade_enem(&modelos::blocos_padrao(), &dias, uso);
            assert_eq!(materias_que_faltam(&grade), "", "sem {fora:?}: {grade}");
        }
    }
    for fora in [Tuesday, Thursday] {
        let dias = dias_uteis_sem(&[fora]);
        let grade = grade_enem(&seis_blocos(), &dias, UsoDoPeriodo::UmaMateria);
        assert_eq!(materias_que_faltam(&grade), "", "sem {fora:?}: {grade}");
    }
    // a ordem em que os dias foram marcados não conta
    let mut ao_contrario = dias_uteis_sem(&[Tuesday]);
    ao_contrario.reverse();
    let grade = |dias: &[Weekday]| {
        por_celula(&modelos::grade(
            Modelo::Enem,
            &marcadas(6),
            &seis_blocos(),
            dias,
            UsoDoPeriodo::Variado,
        ))
    };
    assert_eq!(grade(&ao_contrario), grade(&dias_uteis_sem(&[Tuesday])));
}

#[test]
fn grade_enem_sem_um_dia_util_nao_esquece_materia() {
    let mut esquecidas = Vec::new();
    for (manha, tarde, noite) in (0..=4_i8)
        .flat_map(|m| (0..=4_i8).flat_map(move |t| (0..=4_i8).map(move |n| (m, t, n))))
        .filter(|(m, t, n)| m + t + n >= 3)
    {
        let blocos = blocos_por_periodo(manha, tarde, noite);
        for uso in USOS {
            for fora in &SEMANA[..5] {
                let grade = grade_enem(&blocos, &dias_uteis_sem(&[*fora]), uso);
                let faltam = materias_que_faltam(&grade);
                if !faltam.is_empty() {
                    esquecidas.push(format!(
                        "{manha}+{tarde}+{noite} {uso:?} sem {fora:?}: {grade} (falta {faltam})"
                    ));
                }
            }
        }
    }
    assert!(
        esquecidas.is_empty(),
        "{} casos:\n{}",
        esquecidas.len(),
        esquecidas.join("\n")
    );
}

#[test]
fn grade_enem_com_blocos_fora_de_ordem() {
    // a prévia também é calculada enquanto a pessoa ainda acerta os horários
    let tres = blocos_as(&[time(19, 0, 0, 0), time(6, 0, 0, 0), time(14, 0, 0, 0)]);
    let quatro = blocos_as(&[
        time(19, 0, 0, 0),
        time(6, 0, 0, 0),
        time(14, 0, 0, 0),
        time(6, 0, 0, 0),
    ]);
    for uso in USOS {
        assert_eq!(grade_enem(&tres, &SEMANA, uso), "125 134 162 143 15R .SS");
        assert_eq!(
            grade_enem(&quatro, &SEMANA, uso),
            "3135 2121 6161 3141 R161 .SSS"
        );
    }
}

fn materias_da_grade(grade: &[Celula], id: MateriaId) -> usize {
    grade
        .iter()
        .filter(|c| c.conteudo == Conteudo::Materia(id))
        .count()
}

#[test]
fn grade_do_zero_rodizio() {
    let grade = modelos::grade(
        Modelo::DoZero,
        &marcadas(3),
        &blocos_por_periodo(1, 1, 1),
        &SEMANA,
        UsoDoPeriodo::Variado,
    );
    assert_eq!(grade.len(), 18);
    for id in ids(3) {
        assert!(materias_da_grade(&grade, id) >= 1, "{id:?}");
    }
    let revisoes = grade
        .iter()
        .filter(|c| c.conteudo == Conteudo::Revisao)
        .count();
    assert_eq!(revisoes, 1, "18 blocos na semana: um vira revisão");
    let contagens: Vec<usize> = ids(3)
        .into_iter()
        .map(|id| materias_da_grade(&grade, id))
        .collect();
    let (menor, maior) = (contagens.iter().min(), contagens.iter().max());
    assert!(
        maior.zip(menor).is_some_and(|(a, b)| a - b <= 1),
        "{contagens:?}"
    );
    // menos de 10 blocos: sem revisão
    let curta = modelos::grade(
        Modelo::DoZero,
        &marcadas(3),
        &blocos_por_periodo(1, 1, 1),
        &SEMANA[..3],
        UsoDoPeriodo::Variado,
    );
    assert_eq!(curta.len(), 9);
    assert!(
        curta
            .iter()
            .all(|c| matches!(c.conteudo, Conteudo::Materia(_)))
    );
    for id in ids(3) {
        assert!(materias_da_grade(&curta, id) >= 1);
    }
}

#[test]
fn grade_do_zero_sem_materias_e_toda_livre() {
    let grade = modelos::grade(
        Modelo::DoZero,
        &[None, None],
        &blocos_por_periodo(1, 1, 0),
        &SEMANA[..2],
        UsoDoPeriodo::Variado,
    );
    assert_eq!(grade.len(), 4);
    assert!(grade.iter().all(|c| c.conteudo == Conteudo::Livre));
}

fn estado_com_fisica() -> Estado {
    let mut e = Estado::default();
    e.materias.insert(
        MateriaId(1),
        Materia {
            nome: "Física".into(),
            ..Materia::default()
        },
    );
    e
}

fn nomes_das_operacoes(ops: &[Operacao]) -> Vec<(String, TipoAssunto, u8)> {
    ops.iter()
        .filter_map(|o| match o {
            Operacao::InserirAssunto { assunto: a, .. } => Some((a.nome.clone(), a.tipo, a.blocos)),
            _ => None,
        })
        .collect()
}

#[test]
fn colar_lista_suja() -> R {
    let e = estado_com_fisica();
    let ops = operacoes::assuntos_colados(
        &e,
        MateriaId(1),
        "  Cinemática \n\n Dinâmica\nDinâmica\n",
        TipoAssunto::Questoes,
        2,
    )?;
    assert_eq!(
        nomes_das_operacoes(&ops),
        vec![
            ("Cinemática".to_owned(), TipoAssunto::Questoes, 2),
            ("Dinâmica".to_owned(), TipoAssunto::Questoes, 2),
            ("Dinâmica".to_owned(), TipoAssunto::Questoes, 2),
        ]
    );
    assert_eq!(ops.len(), 3);
    // ids novos e consecutivos
    let ids: Vec<u32> = ops
        .iter()
        .filter_map(|o| match o {
            Operacao::InserirAssunto { assunto: a, .. } => Some(a.id.0),
            _ => None,
        })
        .collect();
    assert_eq!(ids, vec![1, 2, 3]);
    Ok(())
}

#[test]
fn colar_so_linhas_vazias_da_lote_vazio() {
    let e = estado_com_fisica();
    let r = operacoes::assuntos_colados(&e, MateriaId(1), " \n\t\n\r\n", TipoAssunto::Aula, 1);
    assert!(matches!(r, Err(Erro::LoteVazio)));
}

#[test]
fn colar_500_linhas_entra_num_lote_so() -> R {
    let e = estado_com_fisica();
    let texto = (1..=500)
        .map(|n| format!("Assunto {n}"))
        .collect::<Vec<_>>()
        .join("\r\n");
    let ops = operacoes::assuntos_colados(&e, MateriaId(1), &texto, TipoAssunto::Aula, 1)?;
    assert_eq!(ops.len(), 500);
    Ok(())
}

#[test]
fn colar_em_materia_que_nao_existe_e_erro() {
    let e = estado_com_fisica();
    assert!(operacoes::assuntos_colados(&e, MateriaId(9), "x", TipoAssunto::Aula, 1).is_err());
}

#[test]
fn grade_do_zero_com_exatamente_10_blocos() {
    // 2 dias x 5 blocos = 10: com 3 matérias sobra bloco, então 1 revisão (a última)
    let grade = modelos::grade(
        Modelo::DoZero,
        &marcadas(3),
        &blocos_por_periodo(1, 2, 2),
        &SEMANA[..2],
        UsoDoPeriodo::Variado,
    );
    assert_eq!(grade.len(), 10);
    assert_eq!(
        grade
            .iter()
            .filter(|c| c.conteudo == Conteudo::Revisao)
            .count(),
        1
    );
    assert_eq!(grade.last().map(|c| &c.conteudo), Some(&Conteudo::Revisao));
    for id in ids(3) {
        assert!(materias_da_grade(&grade, id) >= 1);
    }
    // 10 matérias em 10 blocos: não sobra bloco, nenhuma revisão
    let cheia = modelos::grade(
        Modelo::DoZero,
        &marcadas(10),
        &blocos_por_periodo(1, 2, 2),
        &SEMANA[..2],
        UsoDoPeriodo::Variado,
    );
    assert!(
        cheia
            .iter()
            .all(|c| matches!(c.conteudo, Conteudo::Materia(_)))
    );
}

#[test]
fn grade_do_zero_com_uma_materia_so() {
    let grade = modelos::grade(
        Modelo::DoZero,
        &marcadas(1),
        &blocos_por_periodo(1, 1, 1),
        &SEMANA,
        UsoDoPeriodo::Variado,
    );
    assert_eq!(
        grade
            .iter()
            .filter(|c| c.conteudo == Conteudo::Revisao)
            .count(),
        1
    );
    assert_eq!(materias_da_grade(&grade, MateriaId(1)), 17);
}

#[test]
fn grade_do_zero_com_mais_materias_que_blocos() {
    // 12 matérias em 12 blocos: cada uma ganha um; 15 matérias em 12 blocos: todos os blocos
    // têm matéria, nenhuma revisão, e as 3 últimas matérias não cabem
    let grade = modelos::grade(
        Modelo::DoZero,
        &marcadas(15),
        &blocos_por_periodo(1, 1, 2),
        &SEMANA[..3],
        UsoDoPeriodo::Variado,
    );
    assert_eq!(grade.len(), 12);
    assert!(
        grade
            .iter()
            .all(|c| matches!(c.conteudo, Conteudo::Materia(_)))
    );
    assert!(grade.iter().all(|c| c.conteudo != Conteudo::Revisao));
    assert_eq!(materias_da_grade(&grade, MateriaId(13)), 0);
}

/// Nenhuma fase vazia ou fora de `inicio..=limite`, em ordem e sem buraco entre elas.
fn confere_fases(f: &[bosco_nucleo::modelo::Fase], inicio: Date, limite: Date) {
    for fase in f {
        assert!(fase.inicio <= fase.fim, "fase vazia {fase:?}");
        assert!(
            fase.inicio >= inicio && fase.fim <= limite,
            "fora do plano {fase:?}"
        );
    }
    for par in f.windows(2) {
        assert_eq!(
            par[0].fim.saturating_add(jiff::ToSpan::day(1)),
            par[1].inicio,
            "{par:?}"
        );
    }
    assert_eq!(f.first().map(|x| x.inicio), Some(inicio));
    assert_eq!(f.last().map(|x| x.fim), Some(limite));
}

#[test]
fn fases_enem_que_atravessa_o_ano() {
    let fases = modelos::fases(
        Modelo::Enem,
        d(2026, 12, 21),
        d(2027, 11, 7),
        RetaFinal::Padrao,
    );
    assert_eq!(
        resumo(&fases),
        vec![
            (
                "1º semestre",
                d(2026, 12, 21),
                d(2027, 6, 30),
                TipoFase::Conteudo
            ),
            (
                "2º semestre",
                d(2027, 7, 1),
                d(2027, 9, 4),
                TipoFase::Conteudo
            ),
            (
                "Reta final",
                d(2027, 9, 5),
                d(2027, 11, 7),
                TipoFase::SoSimulados
            ),
        ]
    );
}

#[test]
fn fases_com_reta_final_personalizada_nas_bordas() {
    let (inicio, limite) = (d(2027, 1, 4), d(2027, 11, 7));
    // depois do limite: sem reta final
    let depois = modelos::fases(
        Modelo::Enem,
        inicio,
        limite,
        RetaFinal::Personalizada(d(2027, 12, 1)),
    );
    confere_fases(&depois, inicio, limite);
    assert_eq!(resumo(&depois).last().map(|x| x.0), Some("2º semestre"));
    // igual ao limite: reta final de um dia
    let igual = modelos::fases(
        Modelo::Enem,
        inicio,
        limite,
        RetaFinal::Personalizada(limite),
    );
    confere_fases(&igual, inicio, limite);
    assert_eq!(
        resumo(&igual).last(),
        Some(&("Reta final", limite, limite, TipoFase::SoSimulados))
    );
    // antes do início (e no início): o plano inteiro é a reta final
    for dia in [d(2026, 12, 1), inicio] {
        let tudo = modelos::fases(Modelo::Enem, inicio, limite, RetaFinal::Personalizada(dia));
        assert_eq!(
            resumo(&tudo),
            vec![("Reta final", inicio, limite, TipoFase::SoSimulados)]
        );
    }
    // do zero, com o mesmo tratamento
    let zero = modelos::fases(
        Modelo::DoZero,
        inicio,
        limite,
        RetaFinal::Personalizada(d(2028, 1, 1)),
    );
    assert_eq!(
        resumo(&zero),
        vec![("Conteúdo", inicio, limite, TipoFase::Conteudo)]
    );
}

#[test]
fn fases_enem_com_inicio_depois_de_30_de_junho_e_plano_curto() {
    let (inicio, limite) = (d(2027, 9, 1), d(2027, 9, 20));
    for reta in [
        RetaFinal::Sem,
        RetaFinal::Padrao,
        RetaFinal::Personalizada(d(2027, 9, 10)),
    ] {
        confere_fases(
            &modelos::fases(Modelo::Enem, inicio, limite, reta),
            inicio,
            limite,
        );
    }
    let sem = modelos::fases(Modelo::Enem, inicio, limite, RetaFinal::Sem);
    assert_eq!(
        resumo(&sem),
        vec![("2º semestre", inicio, limite, TipoFase::Conteudo)]
    );
    // limite antes do 30 de junho: só o 1º semestre
    let curto = modelos::fases(Modelo::Enem, d(2027, 3, 1), d(2027, 4, 1), RetaFinal::Sem);
    assert_eq!(
        resumo(&curto),
        vec![(
            "1º semestre",
            d(2027, 3, 1),
            d(2027, 4, 1),
            TipoFase::Conteudo
        )]
    );
}

#[test]
fn linhas_da_lista_limpa_como_o_colar() {
    let texto = "  Um  \n\n\t\nDois\r\n   \n  Um  \n";
    assert_eq!(operacoes::linhas_da_lista(texto), vec!["Um", "Dois", "Um"]);
    assert_eq!(operacoes::linhas_da_lista(" \n\t\n"), Vec::<String>::new());
    assert_eq!(operacoes::linhas_da_lista(""), Vec::<String>::new());
}

#[test]
fn sugestao_de_materia_segue_a_posicao_e_da_a_volta() {
    let a = modelos::sugestao_de_materia(0);
    assert_eq!((a.icone.as_str(), a.cor.as_str()), ("sigma", "materia/mat"));
    let c = modelos::sugestao_de_materia(2);
    assert_eq!((c.icone.as_str(), c.cor.as_str()), ("flask", "materia/qui"));
    assert_eq!(modelos::sugestao_de_materia(7), a);
}

#[test]
fn bloco_novo_comeca_onde_o_ultimo_termina_e_dura_1_hora() {
    let blocos = modelos::blocos_padrao();
    let b = modelos::bloco_novo(&blocos);
    assert_eq!(
        (b.nome.as_str(), b.inicio, b.fim),
        ("Bloco 4", time(21, 0, 0, 0), time(22, 0, 0, 0))
    );
    let tarde = [bosco_nucleo::modelo::Bloco {
        nome: "Noite".into(),
        inicio: time(22, 0, 0, 0),
        fim: time(23, 30, 0, 0),
    }];
    assert_eq!(modelos::bloco_novo(&tarde).fim, time(23, 59, 0, 0));
    assert_eq!(modelos::bloco_novo(&[]).inicio, time(8, 0, 0, 0));
}

#[test]
fn data_da_reta_final_conta_semanas_para_tras() {
    assert_eq!(
        modelos::data_da_reta_final(d(2027, 11, 7), 8),
        d(2027, 9, 12)
    );
}

fn bloco(nome: &str, inicio: Time, fim: Time) -> Bloco {
    Bloco {
        nome: nome.into(),
        inicio,
        fim,
    }
}

#[test]
fn dividir_bloco_em_partes_iguais() {
    let tarde = bloco("Tarde", time(14, 0, 0, 0), time(18, 0, 0, 0));
    assert_eq!(
        modelos::dividir_bloco(&tarde, 3).ok(),
        Some(vec![
            bloco("Tarde 1", time(14, 0, 0, 0), time(15, 20, 0, 0)),
            bloco("Tarde 2", time(15, 20, 0, 0), time(16, 40, 0, 0)),
            bloco("Tarde 3", time(16, 40, 0, 0), time(18, 0, 0, 0)),
        ])
    );
    let manha = bloco("Manhã", time(6, 0, 0, 0), time(10, 50, 0, 0));
    assert_eq!(
        modelos::dividir_bloco(&manha, 2).ok(),
        Some(vec![
            bloco("Manhã 1", time(6, 0, 0, 0), time(8, 25, 0, 0)),
            bloco("Manhã 2", time(8, 25, 0, 0), time(10, 50, 0, 0)),
        ])
    );
}

#[test]
fn dividir_bloco_da_a_sobra_ao_ultimo() {
    let noite = bloco("Noite", time(19, 0, 0, 0), time(20, 40, 0, 0));
    assert_eq!(
        modelos::dividir_bloco(&noite, 3).ok(),
        Some(vec![
            bloco("Noite 1", time(19, 0, 0, 0), time(19, 33, 0, 0)),
            bloco("Noite 2", time(19, 33, 0, 0), time(20, 6, 0, 0)),
            bloco("Noite 3", time(20, 6, 0, 0), time(20, 40, 0, 0)),
        ])
    );
}

#[test]
fn dividir_bloco_recusa_o_que_nao_da() {
    let de = |fim: Time| bloco("B", time(10, 0, 0, 0), fim);
    for (fim, partes) in [
        (time(11, 0, 0, 0), 0),
        (time(11, 0, 0, 0), 1),
        (time(10, 2, 0, 0), 3),
        (time(10, 0, 0, 0), 2),
        (time(9, 0, 0, 0), 2),
    ] {
        assert!(
            matches!(
                modelos::dividir_bloco(&de(fim), partes),
                Err(Erro::BlocoInvalido)
            ),
            "{fim} em {partes}"
        );
    }
    // um minuto por parte é o mínimo
    assert_eq!(
        modelos::dividir_bloco(&de(time(10, 3, 0, 0)), 3)
            .ok()
            .map(|p| p.len()),
        Some(3)
    );
}

#[test]
fn dividir_bloco_sem_nome_numera_sem_espaco_na_frente() {
    let nomes = |nome: &str, partes: u8| {
        let b = bloco(nome, time(19, 0, 0, 0), time(21, 0, 0, 0));
        modelos::dividir_bloco(&b, partes)
            .map(|p| p.into_iter().map(|b| b.nome).collect::<Vec<_>>())
            .ok()
    };
    assert_eq!(nomes("", 2), Some(vec!["1".into(), "2".into()]));
    // a parte dividida de novo leva o número atrás do que já tinha
    assert_eq!(
        nomes("Tarde 1", 2),
        Some(vec!["Tarde 1 1".into(), "Tarde 1 2".into()])
    );
}

#[test]
fn grade_enem_com_a_noite_dividida_em_dois() {
    // o falso das telas repete
    let blocos = blocos_as(&[
        time(6, 0, 0, 0),
        time(14, 0, 0, 0),
        time(19, 0, 0, 0),
        time(20, 0, 0, 0),
    ]);
    assert_eq!(
        grade_enem(&blocos, &SEMANA, UsoDoPeriodo::Variado),
        "1335 1226 1634 1426 1R65 SS.."
    );
    assert_eq!(
        grade_enem(&blocos, &SEMANA, UsoDoPeriodo::UmaMateria),
        "1335 1222 1666 1433 1R65 SS.."
    );
}

#[test]
fn grade_enem_com_a_tarde_dividida_em_tres() {
    // os blocos que o assistente dá depois de dividir a Tarde em 3 (o falso das telas repete)
    let blocos = blocos_as(&[
        time(6, 0, 0, 0),
        time(14, 0, 0, 0),
        time(15, 20, 0, 0),
        time(16, 40, 0, 0),
        time(19, 0, 0, 0),
    ]);
    assert_eq!(
        grade_enem(&blocos, &SEMANA, UsoDoPeriodo::Variado),
        "13265 14324 16342 12636 1R656 SSSS."
    );
    assert_eq!(
        grade_enem(&blocos, &SEMANA, UsoDoPeriodo::UmaMateria),
        "13335 12223 16662 14446 1R656 SSSS."
    );
}

/// A tabela das prontas, na spec.
#[test]
fn categorias_de_simulado_prontas() {
    let prontas = modelos::categorias_de_simulado();
    let nomes: Vec<&str> = prontas.iter().map(|c| c.nome.as_str()).collect();
    assert_eq!(
        nomes,
        ["ENEM", "Treinamento ENEM", "ENCCEJA · Fatec · UERJ"]
    );
    let areas = |formato: &Formato| match formato {
        Formato::Areas(areas) => areas
            .iter()
            .map(|a| format!("{} {} {} {}", a.id, a.nome, a.cor, a.questoes))
            .collect(),
        Formato::Inteira { .. } => Vec::new(),
    };
    assert_eq!(
        areas(&prontas[0].formato),
        [
            "1 Linguagens materia/lin 45",
            "2 Humanas materia/hum 45",
            "3 Natureza materia/nat 45",
            "4 Matemática materia/mat 45"
        ]
    );
    let treino = Formato::Inteira {
        questoes: 15,
        meta: Some(40),
    };
    assert_eq!(prontas[1].formato, treino);
    assert_eq!(areas(&prontas[2].formato), ["1 Matemática materia/mat 30"]);
    assert!(prontas.iter().all(|c| c.apagada.is_none()));
}
