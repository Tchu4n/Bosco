//! Os modelos ENEM e do zero: datas, fases, grade automática e a lista de assuntos colada.

use std::collections::BTreeMap;
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{Celula, Conteudo, Estado, Materia, MateriaId, TipoAssunto, TipoFase};
use bosco_nucleo::modelos::{self, Modelo, RetaFinal};
use bosco_nucleo::operacoes::{self, Operacao};
use jiff::civil::{Date, Weekday, date as d};

type R = Result<(), Box<dyn Error>>;

#[test]
fn data_limite_enem_e_o_primeiro_domingo_de_novembro_com_4_semanas() {
    assert_eq!(modelos::data_limite_enem(d(2027, 1, 4)), d(2027, 11, 7));
    // o domingo de novembro de 2027 (7/11) fica a menos de 4 semanas
    assert_eq!(modelos::data_limite_enem(d(2027, 10, 25)), d(2028, 11, 5));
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

/// A grade da tela, lida de "Assistente — 4 Dia" (prévia) e conferida com a "Semana":
/// linhas = blocos (Manhã, Tarde, Noite), colunas = seg a sáb. 1..6 = Matemática, Física,
/// Química, Biologia, Linguagens, Humanas; R = revisão; S = simulado; . = livre.
const GRADE_ENEM: [&str; 3] = ["11111S", "23R46S", "54235."];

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
    let grade = modelos::grade(Modelo::Enem, &marcadas(6), 3, &SEMANA);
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
    let achada = por_celula(&modelos::grade(Modelo::Enem, &materias, 3, &SEMANA));
    assert_eq!(achada.get(&(1, 0)), Some(&Conteudo::Materia(MateriaId(10)))); // seg manhã
    assert_eq!(achada.get(&(1, 1)), Some(&Conteudo::Materia(MateriaId(20)))); // seg tarde
    assert_eq!(achada.get(&(5, 1)), Some(&Conteudo::Materia(MateriaId(60)))); // sex tarde
    // lista curta: as que faltam contam como desmarcadas
    let achada = por_celula(&modelos::grade(Modelo::Enem, &materias[..4], 3, &SEMANA));
    assert_eq!(achada.get(&(1, 2)), Some(&Conteudo::Livre)); // seg noite (Linguagens)
    assert_eq!(achada.get(&(5, 1)), Some(&Conteudo::Livre)); // sex tarde (Humanas)
    assert_eq!(achada.get(&(2, 1)), Some(&Conteudo::Materia(MateriaId(30))));
}

#[test]
fn grade_enem_com_fisica_desmarcada_so_ela_vira_livre() {
    let mut materias = marcadas(6);
    materias[1] = None; // Física
    let achada = por_celula(&modelos::grade(Modelo::Enem, &materias, 3, &SEMANA));
    let completa = por_celula(&modelos::grade(Modelo::Enem, &marcadas(6), 3, &SEMANA));
    for (celula, conteudo) in &completa {
        if *conteudo == Conteudo::Materia(MateriaId(2)) {
            assert_eq!(achada.get(celula), Some(&Conteudo::Livre), "{celula:?}");
        } else {
            assert_eq!(achada.get(celula), Some(conteudo), "{celula:?}");
        }
    }
    assert!(
        achada
            .values()
            .all(|c| *c != Conteudo::Materia(MateriaId(2)))
    );
}

#[test]
fn grade_do_zero_ignora_as_desmarcadas() {
    let materias = [Some(MateriaId(1)), None, Some(MateriaId(3))];
    let grade = modelos::grade(Modelo::DoZero, &materias, 3, &SEMANA[..2]);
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
    // 4 blocos: o quarto não existe na tela, fica livre; domingo fora dos dias
    let dias = [Weekday::Monday, Weekday::Sunday];
    let grade = modelos::grade(Modelo::Enem, &marcadas(6), 4, &dias);
    assert_eq!(grade.len(), 8);
    let achada = por_celula(&grade);
    assert_eq!(achada.get(&(1, 0)), Some(&Conteudo::Materia(MateriaId(1))));
    assert_eq!(achada.get(&(1, 3)), Some(&Conteudo::Livre));
    assert_eq!(achada.get(&(7, 0)), Some(&Conteudo::Livre));
}

fn materias_da_grade(grade: &[Celula], id: MateriaId) -> usize {
    grade
        .iter()
        .filter(|c| c.conteudo == Conteudo::Materia(id))
        .count()
}

#[test]
fn grade_do_zero_rodizio() {
    let grade = modelos::grade(Modelo::DoZero, &marcadas(3), 3, &SEMANA);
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
    let curta = modelos::grade(Modelo::DoZero, &marcadas(3), 3, &SEMANA[..3]);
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
    let grade = modelos::grade(Modelo::DoZero, &[None, None], 2, &SEMANA[..2]);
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
    let grade = modelos::grade(Modelo::DoZero, &marcadas(3), 5, &SEMANA[..2]);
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
    let cheia = modelos::grade(Modelo::DoZero, &marcadas(10), 5, &SEMANA[..2]);
    assert!(
        cheia
            .iter()
            .all(|c| matches!(c.conteudo, Conteudo::Materia(_)))
    );
}

#[test]
fn grade_do_zero_com_uma_materia_so() {
    let grade = modelos::grade(Modelo::DoZero, &marcadas(1), 3, &SEMANA);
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
    let grade = modelos::grade(Modelo::DoZero, &marcadas(15), 4, &SEMANA[..3]);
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
    use jiff::civil::time;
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
