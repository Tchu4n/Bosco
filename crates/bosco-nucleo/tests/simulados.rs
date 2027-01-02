//! Simulados (Plano 14): as linhas, o que a janela sugere, o resultado das listas, a evolução e os
//! lotes. As provas e os números são inventados.

mod comum;
#[path = "comum/simulados.rs"]
mod exemplos;

use std::collections::BTreeSet;
use std::error::Error;
use std::time::{Duration, Instant};

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Acerto, Area, CategoriaDeSimulado, CategoriaDeSimuladoId, Formato, Plano, Simulado, SimuladoId,
    Tarefa,
};
use bosco_nucleo::modelos;
use bosco_nucleo::operacoes::{self, Operacao};
use bosco_nucleo::simulados::{
    self, CategoriaLida, DadosDoSimulado, LinhaDeSimulado, Placar, RegistroLido, ResultadoDaLista,
};
use bosco_nucleo::{lembretes, motor, ontem};
use jiff::ToSpan;
use jiff::civil::{Date, date};
use proptest::prelude::*;

use ResultadoDaLista::{DentroDoTempo, PassouDoTempo, Rapida};
use comum::aplicar;
use exemplos::{area, com_areas, inteira, simulado};

type R = Result<(), Box<dyn Error>>;

const UMA: CategoriaDeSimuladoId = CategoriaDeSimuladoId(1);
const LIN: u8 = 1;
const HUM: u8 = 2;
const NAT: u8 = 3;
const MAT: u8 = 4;
const P: &str = "ENEM 2011 Regular";

/// Um dia de janeiro de 2027.
const fn jan(dia: i8) -> Date {
    date(2027, 1, dia)
}

const HOJE: Date = jan(30);

/// A categoria ENEM pronta: Linguagens, Humanas, Natureza e Matemática, com 45 cada.
fn enem() -> CategoriaDeSimulado {
    modelos::categorias_de_simulado().swap_remove(0)
}

fn registro(data: Date, prova: &str, acertos: &[(u8, u16, u16)]) -> Simulado {
    Simulado {
        data,
        ..simulado(prova, acertos)
    }
}

/// Um registro com 30 de 45 em cada área.
fn fez(data: Date, prova: &str, areas: &[u8]) -> Simulado {
    let acertos: Vec<_> = areas.iter().map(|a| (*a, 30, 45)).collect();
    registro(data, prova, &acertos)
}

/// A categoria 1 com os registros, de número 1 em diante.
fn com(categoria: CategoriaDeSimulado, registros: Vec<Simulado>) -> Plano {
    Plano {
        categorias_de_simulado: [(UMA, categoria)].into(),
        simulados: (1..).map(SimuladoId).zip(registros).collect(),
        ..Plano::default()
    }
}

fn lida(p: &Plano) -> CategoriaLida {
    simulados::ler(p).categorias.swap_remove(0)
}

/// Cada linha como (prova, vez, data, números dos registros).
fn linhas(p: &Plano) -> Vec<(String, u32, Date, Vec<u32>)> {
    let mostra = |l: LinhaDeSimulado| {
        let registros = l.registros.iter().map(|r| r.id.0).collect();
        (l.prova, l.vez, l.data, registros)
    };
    lida(p).linhas.into_iter().map(mostra).collect()
}

fn linha(prova: &str, vez: u32, data: Date, registros: &[u32]) -> (String, u32, Date, Vec<u32>) {
    (prova.into(), vez, data, registros.to_vec())
}

fn dados(s: Simulado) -> DadosDoSimulado {
    DadosDoSimulado {
        categoria: s.categoria,
        prova: s.prova,
        data: s.data,
        minutos: s.minutos,
        acertos: s.acertos,
    }
}

fn lido(p: &Plano, id: u32) -> RegistroLido {
    let id = SimuladoId(id);
    RegistroLido {
        id,
        simulado: p.simulados[&id].clone(),
    }
}

/// O código da recusa, ou "ok".
fn codigo(r: &Result<Vec<Operacao>, Erro>) -> &'static str {
    r.as_ref().map_or_else(Erro::tipo, |_| "ok")
}

// ---- as linhas

#[test]
fn as_tres_situacoes_da_spec() {
    let p = com(
        enem(),
        vec![fez(jan(10), P, &[LIN]), fez(jan(11), P, &[HUM])],
    );
    assert_eq!(linhas(&p), [linha(P, 1, jan(11), &[1, 2])]);

    let p = com(
        enem(),
        vec![
            fez(jan(10), P, &[LIN]),
            fez(jan(11), P, &[LIN]),
            fez(jan(12), P, &[HUM]),
        ],
    );
    assert_eq!(
        linhas(&p),
        [linha(P, 1, jan(12), &[1, 3]), linha(P, 2, jan(11), &[2])]
    );

    let lista = |dia, certas| registro(jan(dia), "Lista 3", &[(0, certas, 15)]);
    let p = com(
        inteira("Treino", Some(40)),
        vec![lista(10, 10), lista(11, 13)],
    );
    assert_eq!(
        linhas(&p),
        [
            linha("Lista 3", 2, jan(11), &[2]),
            linha("Lista 3", 1, jan(10), &[1])
        ]
    );
    assert_eq!(lida(&p).linhas[0].areas, []);
}

#[test]
fn o_mesmo_nome_com_maiusculas_e_espacos() {
    let p = com(
        enem(),
        vec![
            fez(jan(10), P, &[LIN]),
            fez(jan(11), "  enem  2011 regular", &[HUM]),
            fez(jan(12), "ENEM 2011  REGULAR", &[HUM]),
            fez(jan(13), "ENEM 2011", &[NAT]),
        ],
    );
    assert_eq!(
        linhas(&p),
        [
            linha("ENEM 2011", 1, jan(13), &[4]),
            linha(P, 2, jan(12), &[3]),
            linha(P, 1, jan(11), &[1, 2])
        ]
    );
    // a grafia é a do primeiro por data, e não por número
    let p = com(
        enem(),
        vec![
            fez(jan(11), "enem 2011", &[LIN]),
            fez(jan(10), "ENEM 2011", &[HUM]),
        ],
    );
    assert_eq!(linhas(&p), [linha("ENEM 2011", 1, jan(11), &[2, 1])]);
}

#[test]
fn a_ordem_e_a_das_datas() -> R {
    let p = com(
        enem(),
        vec![
            fez(jan(10), P, &[LIN]),
            fez(jan(20), P, &[LIN]),
            fez(jan(15), P, &[HUM]),
        ],
    );
    assert_eq!(
        linhas(&p),
        [linha(P, 2, jan(20), &[2]), linha(P, 1, jan(15), &[1, 3])]
    );

    // um mais antigo passa a ser a 1ª vez
    let antigo = dados(fez(jan(5), " enem 2011  regular", &[LIN]));
    assert_eq!(simulados::lugar(&p, None, &antigo), 1);
    let q = aplicar(&p, &simulados::salvar(&p, None, antigo, HOJE)?)?;
    let nome = "enem 2011 regular";
    assert_eq!(
        linhas(&q),
        [
            linha(nome, 3, jan(20), &[2]),
            linha(nome, 1, jan(15), &[4, 3]),
            linha(nome, 2, jan(10), &[1])
        ]
    );

    let novo = dados(fez(jan(30), P, &[LIN]));
    assert_eq!(simulados::lugar(&p, None, &novo), 3);
    // na edição, sem contar o próprio
    let mesmo = dados(fez(jan(20), P, &[LIN]));
    assert_eq!(simulados::lugar(&p, Some(SimuladoId(2)), &mesmo), 2);
    assert_eq!(simulados::lugar(&p, None, &mesmo), 3);
    let outra = dados(fez(jan(20), P, &[NAT]));
    assert_eq!(simulados::lugar(&p, Some(SimuladoId(2)), &outra), 1);
    let adiado = dados(fez(jan(30), P, &[LIN]));
    assert_eq!(simulados::lugar(&p, Some(SimuladoId(1)), &adiado), 2);
    // outra prova
    assert_eq!(
        simulados::lugar(&p, None, &dados(fez(jan(30), "Outra", &[LIN]))),
        1
    );
    Ok(())
}

#[test]
fn areas_juntas_com_uma_ja_feita() {
    let p = com(
        enem(),
        vec![fez(jan(10), P, &[LIN]), fez(jan(11), P, &[LIN, HUM])],
    );
    assert_eq!(
        linhas(&p),
        [linha(P, 2, jan(11), &[2]), linha(P, 1, jan(10), &[1])]
    );
}

#[test]
fn empate_entre_linhas_e_dentro_delas() {
    let p = com(
        enem(),
        vec![
            fez(jan(10), "Z", &[LIN]),
            fez(jan(9), "C", &[LIN]),
            fez(jan(10), "Z", &[HUM]),
            fez(jan(30), "B", &[LIN]),
            fez(jan(30), "Z", &[NAT]),
        ],
    );
    assert_eq!(
        linhas(&p),
        [
            linha("Z", 1, jan(30), &[1, 3, 5]),
            linha("B", 1, jan(30), &[4]),
            linha("C", 1, jan(9), &[2])
        ]
    );
}

#[test]
fn sem_acertos_ocupa_a_linha_toda() {
    let p = com(enem(), vec![fez(jan(10), P, &[]), fez(jan(11), P, &[LIN])]);
    assert_eq!(
        linhas(&p),
        [linha(P, 2, jan(11), &[2]), linha(P, 1, jan(10), &[1])]
    );
    let feita = &lida(&p).linhas[1];
    assert_eq!((&feita.total, &feita.areas), (&None, &vec![None; 4]));

    // e não entra na que já existe
    let p = com(
        enem(),
        vec![
            fez(jan(10), P, &[LIN]),
            fez(jan(11), P, &[]),
            fez(jan(12), P, &[HUM]),
        ],
    );
    assert_eq!(
        linhas(&p),
        [linha(P, 1, jan(12), &[1, 3]), linha(P, 2, jan(11), &[2])]
    );
    assert_eq!(simulados::lugar(&p, None, &dados(fez(jan(13), P, &[]))), 3);
}

#[test]
fn mudar_o_do_meio_refaz_as_linhas() -> R {
    let p = com(
        enem(),
        vec![
            fez(jan(10), P, &[LIN]),
            fez(jan(20), P, &[LIN]),
            fez(jan(25), P, &[HUM]),
            fez(jan(30), P, &[LIN]),
        ],
    );
    let meio = || lido(&p, 2);
    let editar = |s| simulados::salvar(&p, Some(meio()), dados(s), HOJE);
    for (ops, espera) in [
        (
            simulados::apagar(&p, SimuladoId(2), HOJE)?,
            vec![linha(P, 2, jan(30), &[4]), linha(P, 1, jan(25), &[1, 3])],
        ),
        (
            editar(fez(jan(20), "Outra", &[LIN]))?,
            vec![
                linha(P, 2, jan(30), &[4]),
                linha(P, 1, jan(25), &[1, 3]),
                linha("Outra", 1, jan(20), &[2]),
            ],
        ),
        (
            editar(fez(jan(5), P, &[LIN]))?,
            vec![
                linha(P, 3, jan(30), &[4]),
                linha(P, 1, jan(25), &[2, 3]),
                linha(P, 2, jan(10), &[1]),
            ],
        ),
    ] {
        // `aplicar` confere que o Desfazer volta ao plano idêntico, e a leitura só depende dele
        let q = aplicar(&p, &ops)?;
        assert_eq!(linhas(&q), espera);
        let volta = aplicar(&q, &[ops[0].inversa(&p)])?;
        assert_eq!(simulados::ler(&volta), simulados::ler(&p));
    }
    // o apagado não conta para quem vem depois
    let q = aplicar(&p, &simulados::apagar(&p, SimuladoId(4), HOJE)?)?;
    assert_eq!(
        simulados::lugar(&q, None, &dados(fez(jan(30), P, &[LIN]))),
        3
    );
    assert_eq!(
        simulados::lugar(&p, None, &dados(fez(jan(30), P, &[LIN]))),
        4
    );
    Ok(())
}

#[test]
fn placar_e_total() {
    let placar = |certas, questoes, por_cento| {
        Some(Placar {
            certas,
            questoes,
            por_cento,
        })
    };
    let p = com(
        enem(),
        vec![
            registro(jan(10), P, &[(LIN, 35, 45)]),
            registro(jan(11), P, &[(MAT, 20, 25)]),
            registro(jan(12), "Outra", &[(HUM, 59, 99)]),
            registro(jan(13), "Zero", &[(HUM, 0, 45)]),
            registro(jan(14), "Tudo", &[(HUM, 45, 45)]),
        ],
    );
    let l = lida(&p).linhas;
    assert_eq!(l[0].total, placar(45, 45, 100));
    // zero é zero acerto, e não "não feita"
    assert_eq!(l[1].areas, [None, placar(0, 45, 0), None, None]);
    assert_eq!(l[1].total, placar(0, 45, 0));
    assert_eq!(l[2].total, placar(59, 99, 59));
    assert_eq!(
        l[3].areas,
        [placar(35, 45, 77), None, None, placar(20, 25, 80)]
    );
    assert_eq!(l[3].total, placar(55, 70, 78));
}

#[test]
fn mudar_a_categoria_nao_mexe_no_que_foi_anotado() -> R {
    let p = com(
        enem(),
        vec![registro(jan(10), P, &[(LIN, 30, 45), (MAT, 20, 45)])],
    );
    let mut nova = enem();
    if let Formato::Areas(areas) = &mut nova.formato {
        // Matemática vem para a frente, e todas passam a 40
        areas.rotate_right(1);
        for a in areas {
            a.questoes = 40;
        }
    }
    let q = aplicar(
        &p,
        &simulados::salvar_categoria(&p, Some((UMA, enem())), nova)?,
    )?;
    let l = &lida(&q).linhas[0];
    let questoes = |p: Option<Placar>| p.map(|p| (p.certas, p.questoes));
    assert_eq!(questoes(l.total), Some((50, 90)));
    assert_eq!(
        l.areas.iter().map(|a| questoes(*a)).collect::<Vec<_>>(),
        [Some((20, 45)), Some((30, 45)), None, None]
    );
    Ok(())
}

#[test]
fn so_as_categorias_e_os_registros_que_nao_foram_apagados() -> R {
    let mut p = com(
        enem(),
        vec![fez(jan(10), P, &[LIN]), fez(jan(11), P, &[HUM])],
    );
    let outra = CategoriaDeSimuladoId(2);
    p.categorias_de_simulado
        .insert(outra, com_areas("UERJ", &[1]));
    p = aplicar(&p, &simulados::apagar(&p, SimuladoId(2), HOJE)?)?;
    let c = lida(&p);
    assert_eq!((c.id, c.categoria.clone()), (UMA, enem()));
    assert_eq!(linhas(&p), [linha(P, 1, jan(10), &[1])]);
    // o apagado pode voltar: a área dele continua em uso
    assert_eq!((c.tem_registro, c.areas_em_uso), (true, vec![LIN, HUM]));
    p = aplicar(&p, &simulados::apagar(&p, SimuladoId(1), HOJE)?)?;
    let c = lida(&p);
    assert_eq!((c.tem_registro, c.areas_em_uso), (true, vec![LIN, HUM]));
    assert_eq!((c.linhas, c.provas), (vec![], vec![]));

    p = aplicar(&p, &simulados::apagar_categoria(&p, UMA, HOJE)?)?;
    let c = lida(&p);
    assert_eq!(
        (c.id, c.tem_registro, c.areas_em_uso),
        (outra, false, vec![])
    );
    assert_eq!(simulados::ler(&p).categorias.len(), 1);
    Ok(())
}

// ---- o que a janela sugere

/// Cada prova como (nome, áreas que já tem, se falta).
fn provas(p: &Plano) -> Vec<(String, Vec<String>, bool)> {
    let provas = lida(p).provas.into_iter();
    provas.map(|x| (x.nome, x.ja_tem, x.falta)).collect()
}

fn prova(nome: &str, ja_tem: &[&str], falta: bool) -> (String, Vec<String>, bool) {
    let ja_tem = ja_tem.iter().map(|a| (*a).into()).collect();
    (nome.into(), ja_tem, falta)
}

#[test]
fn provas_conhecidas() {
    let todas = [LIN, HUM, NAT, MAT];
    let nomes = ["Linguagens", "Humanas", "Natureza", "Matemática"];
    let p = com(
        enem(),
        vec![
            fez(jan(1), "Só feita", &[]),
            fez(jan(2), "Feita e depois", &[]),
            fez(jan(3), "Feita e depois", &[LIN]),
            fez(jan(20), "Inteira", &todas),
            fez(jan(4), "De novo", &todas),
            fez(jan(5), "de novo", &[LIN]),
            // a primeira em que falta, e não a última
            fez(jan(6), "Duas abertas", &[HUM, LIN]),
            fez(jan(7), "Duas abertas", &[LIN, NAT, MAT]),
            fez(jan(21), "Duas inteiras", &todas),
            fez(jan(22), "Duas inteiras", &todas),
        ],
    );
    assert_eq!(
        provas(&p),
        [
            prova("Duas abertas", &["Linguagens", "Humanas"], true),
            prova("De novo", &["Linguagens"], true),
            prova("Feita e depois", &["Linguagens"], true),
            prova("Duas inteiras", &nomes, false),
            prova("Inteira", &nomes, false),
            prova("Só feita", &[], false),
        ]
    );
    // a inteira não tem área que falte
    let lista = registro(jan(1), "Lista 1", &[(0, 10, 15)]);
    let p = com(inteira("Treino", None), vec![lista]);
    assert_eq!(provas(&p), [prova("Lista 1", &[], false)]);
}

#[test]
fn proximo_nome() {
    let sugere = |categoria: CategoriaDeSimulado, nomes: &[&str]| {
        let registros = (1..).zip(nomes);
        let registros = registros.map(|(dia, nome)| registro(jan(dia), nome, &[]));
        lida(&com(categoria, registros.collect())).proximo_nome
    };
    let treino = || inteira("Treino", Some(40));
    for (nomes, espera) in [
        (&[][..], "Lista 1"),
        (&["Lista 5"], "Lista 6"),
        (&["Lista 3", "Lista 4", "Lista 5", "Lista 3"], "Lista 6"),
        (&["lista  4", "Lista 3"], "Lista 5"),
        (&["Lista 9", "Treino 09"], "Treino 10"),
        (&["Lista 05"], "Lista 06"),
        (&["Lista 99"], "Lista 100"),
        (&["2019"], "2020"),
        (&["Lista 1", "Simulado final"], ""),
        (&["Lista 99999999999"], ""),
        (&["Lista 4294967295"], ""),
    ] {
        assert_eq!(sugere(treino(), nomes), espera, "{nomes:?}");
    }
    assert_eq!(sugere(inteira("Treino", None), &["Lista 5"]), "");
    assert_eq!(sugere(enem(), &[]), "");

    // com o número a mais, passaria das 60 letras de uma prova; o "ç" é uma letra só
    let comprido = |n: usize, fim: &str| "ç".repeat(n) + fim;
    assert_eq!(sugere(treino(), &[&comprido(58, "9")]), comprido(58, "10"));
    assert_eq!(sugere(treino(), &[&comprido(59, "8")]), comprido(59, "9"));
    assert_eq!(sugere(treino(), &[&comprido(59, "9")]), "");

    // o mais recente é o da data, e o apagado não conta
    let lista = |dia, n| registro(jan(dia), &format!("Lista {n}"), &[]);
    let mut p = com(treino(), vec![lista(9, 7), lista(3, 2), lista(20, 30)]);
    if let Some(s) = p.simulados.get_mut(&SimuladoId(3)) {
        s.apagado = Some(HOJE);
    }
    assert_eq!(lida(&p).proximo_nome, "Lista 8");
}

#[test]
fn resultado_das_listas() {
    let resultado = |meta, certas: Option<u16>, minutos| {
        let acertos: Vec<_> = certas.map(|c| (0, c, 20)).into_iter().collect();
        let lista = Simulado {
            minutos,
            ..registro(jan(1), "Lista 1", &acertos)
        };
        lida(&com(inteira("Treino", meta), vec![lista])).linhas[0].resultado
    };
    for (meta, certas, minutos, espera) in [
        (40, 15, 40, Some(DentroDoTempo)),
        (40, 15, 10, Some(DentroDoTempo)),
        (40, 15, 41, Some(PassouDoTempo)),
        (40, 14, 30, None),
        (40, 14, 50, None),
        (40, 12, 24, None),
        (40, 11, 24, Some(Rapida)),
        (40, 11, 25, None),
        (30, 11, 18, Some(Rapida)),
        (30, 11, 19, None),
    ] {
        let caso = (meta, certas, minutos);
        let r = resultado(Some(meta), Some(certas), Some(minutos));
        assert_eq!(r, espera, "{caso:?}");
    }
    // sem arredondar: 59 de 99 são 59,6%, e 74 de 99, 74,7%
    for (certas, minutos, espera) in [(59, 24, Some(Rapida)), (74, 30, None)] {
        let lista = Simulado {
            minutos: Some(minutos),
            ..registro(jan(1), "Lista 1", &[(0, certas, 99)])
        };
        let lida = lida(&com(inteira("Treino", Some(40)), vec![lista]));
        assert_eq!(lida.linhas[0].resultado, espera, "{certas} de 99");
    }
    assert_eq!(resultado(Some(40), Some(20), None), None);
    assert_eq!(resultado(Some(40), None, Some(10)), None);
    assert_eq!(resultado(None, Some(20), Some(10)), None);
    // com áreas não há resultado, nem com tempo
    let s = Simulado {
        minutos: Some(10),
        ..fez(jan(1), P, &[LIN])
    };
    assert_eq!(lida(&com(enem(), vec![s])).linhas[0].resultado, None);
}

// ---- a evolução

/// Cada série como a área e os pontos (posição, prova, vez, acertos).
type SerieLida = (Option<u8>, Vec<(u8, String, u32, u32)>);

fn evolucao(p: &Plano) -> Vec<SerieLida> {
    let series = lida(p).evolucao.into_iter();
    let ponto = |p: simulados::Ponto| (p.posicao, p.prova, p.vez, p.placar.certas);
    series
        .map(|s| (s.area, s.pontos.into_iter().map(ponto).collect()))
        .collect()
}

#[test]
fn as_doze_ultimas_com_acertos() {
    // a linha do dia 10 não tem acertos: não ocupa posição
    let registros = (1..=16u8).map(|n| {
        let dia = jan(i8::try_from(n).unwrap_or(1));
        let acertos: &[_] = match n {
            10 => &[],
            14 => &[(HUM, 14, 45)],
            _ => &[(LIN, u16::from(n), 45)],
        };
        registro(dia, &format!("P{n}"), acertos)
    });
    let p = com(enem(), registros.collect());
    let ponto = |(posicao, n): (u8, u32)| (posicao, format!("P{n}"), 1, n);
    // das 15 com acertos, saem a 1, a 2 e a 3
    let lin = [4, 5, 6, 7, 8, 9, 11, 12, 13].into_iter();
    let lin = (0..).zip(lin).chain([(10, 15), (11, 16)]).map(ponto);
    assert_eq!(
        evolucao(&p),
        [
            (Some(LIN), lin.collect()),
            (Some(HUM), vec![ponto((9, 14))])
        ]
    );
}

#[test]
fn a_evolucao_precisa_de_dois_pontos() {
    let p = com(
        enem(),
        vec![fez(jan(1), "A", &[LIN]), fez(jan(2), "B", &[HUM])],
    );
    assert_eq!(evolucao(&p), []);

    let p = com(
        enem(),
        vec![fez(jan(1), "A", &[HUM, MAT]), fez(jan(2), "A", &[HUM])],
    );
    let (um, dois) = ((0, "A".to_owned(), 1, 30), (1, "A".to_owned(), 2, 30));
    assert_eq!(
        evolucao(&p),
        [(Some(HUM), vec![um.clone(), dois]), (Some(MAT), vec![um])]
    );

    let lista = |dia, certas| registro(jan(dia), "Lista", &[(0, certas, 15)]);
    let p = com(inteira("Treino", None), vec![lista(1, 9)]);
    assert_eq!(evolucao(&p), []);
    let p = com(inteira("Treino", None), vec![lista(2, 9), lista(1, 8)]);
    let pontos = vec![(0, "Lista".into(), 1, 8), (1, "Lista".into(), 2, 9)];
    assert_eq!(evolucao(&p), [(None, pontos)]);
}

// ---- os lotes

#[test]
fn salvar_confere_a_data() -> R {
    let p = com(enem(), vec![]);
    let salvar = |data| simulados::salvar(&p, None, dados(fez(data, P, &[LIN])), HOJE);
    for (data, espera) in [
        (HOJE, "ok"),
        (HOJE.tomorrow()?, "data_do_simulado_invalida"),
        (date(1999, 12, 31), "data_do_simulado_invalida"),
        (date(2000, 1, 1), "ok"),
    ] {
        assert_eq!(codigo(&salvar(data)), espera, "{data}");
    }
    Ok(())
}

#[test]
fn salvar_cria_e_edita_arrumado() -> R {
    let p = com(enem(), vec![]);
    let novo = dados(registro(
        jan(5),
        "  ENEM \n 2011 ",
        &[(MAT, 1, 45), (LIN, 2, 45)],
    ));
    let ops = simulados::salvar(&p, None, novo, HOJE)?;
    let espera = registro(jan(5), "ENEM 2011", &[(LIN, 2, 45), (MAT, 1, 45)]);
    assert_eq!(
        ops,
        [Operacao::CriarSimulado(SimuladoId(1), espera.clone())]
    );
    let p = aplicar(&p, &ops)?;

    let editar = |s| simulados::salvar(&p, Some(lido(&p, 1)), dados(s), HOJE);
    let igual = registro(jan(5), " ENEM  2011", &[(MAT, 1, 45), (LIN, 2, 45)]);
    assert_eq!(codigo(&editar(igual)), "lote_vazio");
    let com_tempo = Simulado {
        minutos: Some(312),
        ..espera.clone()
    };
    let ops = editar(com_tempo.clone())?;
    assert_eq!(ops, [Operacao::DefinirSimulado(SimuladoId(1), com_tempo)]);

    // o número do apagado não volta a ser usado
    let q = aplicar(&p, &simulados::apagar(&p, SimuladoId(1), HOJE)?)?;
    let ops = simulados::salvar(&q, None, dados(espera.clone()), HOJE)?;
    assert_eq!(ops, [Operacao::CriarSimulado(SimuladoId(2), espera)]);
    Ok(())
}

/// Com a janela aberta, a IA ou o Desfazer mexeu no que ela mostrava.
#[test]
fn salvar_recusa_o_que_mudou_com_a_janela_aberta() -> R {
    let mut p = com(enem(), vec![fez(jan(10), P, &[LIN])]);
    p.categorias_de_simulado
        .insert(CategoriaDeSimuladoId(2), com_areas("UERJ", &[1]));
    let mostrado = lido(&p, 1);
    let novo = || dados(fez(jan(10), P, &[HUM]));
    let salvar = |p: &Plano, d| codigo(&simulados::salvar(p, Some(mostrado.clone()), d, HOJE));
    assert_eq!(salvar(&p, novo()), "ok");

    let mudou = simulados::salvar(
        &p,
        Some(mostrado.clone()),
        dados(fez(jan(9), P, &[LIN])),
        HOJE,
    )?;
    assert_eq!(salvar(&aplicar(&p, &mudou)?, novo()), "simulado_mudou");
    let apagado = aplicar(&p, &simulados::apagar(&p, SimuladoId(1), HOJE)?)?;
    assert_eq!(salvar(&apagado, novo()), "simulado_mudou");
    assert_eq!(
        codigo(&simulados::apagar(&apagado, SimuladoId(1), HOJE)),
        "simulado_mudou"
    );
    assert_eq!(
        codigo(&simulados::apagar(&p, SimuladoId(9), HOJE)),
        "simulado_mudou"
    );
    let sumiu = Plano {
        simulados: [].into(),
        ..p.clone()
    };
    assert_eq!(salvar(&sumiu, novo()), "simulado_mudou");
    // a janela que já mostrava um apagado
    let velho = Some(lido(&apagado, 1));
    let r = simulados::salvar(&apagado, velho, novo(), HOJE);
    assert_eq!(codigo(&r), "simulado_mudou");

    let outra = DadosDoSimulado {
        categoria: CategoriaDeSimuladoId(2),
        ..dados(fez(jan(10), P, &[LIN]))
    };
    assert_eq!(salvar(&p, outra), "simulado_mudou");

    let sem_categoria = aplicar(&p, &simulados::apagar_categoria(&p, UMA, HOJE)?)?;
    let mudou = "categoria_de_simulado_mudou";
    assert_eq!(salvar(&sem_categoria, novo()), mudou);
    let apagar = simulados::apagar(&sem_categoria, SimuladoId(1), HOJE);
    assert_eq!(codigo(&apagar), mudou);
    let criar = |p: &Plano, d| codigo(&simulados::salvar(p, None, d, HOJE));
    assert_eq!(criar(&sem_categoria, novo()), mudou);
    assert_eq!(criar(&Plano::default(), novo()), mudou);

    // a área saiu da categoria
    let mut menor = enem();
    if let Formato::Areas(areas) = &mut menor.formato {
        areas.retain(|a| a.id != HUM);
    }
    let ops = simulados::salvar_categoria(&p, Some((UMA, enem())), menor)?;
    assert_eq!(salvar(&aplicar(&p, &ops)?, novo()), mudou);
    Ok(())
}

#[test]
fn salvar_recusa_o_que_nao_vale() {
    let p = com(enem(), vec![]);
    let salvar = |s| codigo(&simulados::salvar(&p, None, dados(s), HOJE));
    let sem_nome = fez(jan(1), "  ", &[LIN]);
    assert_eq!(salvar(sem_nome), "prova_invalida");
    let a_mais = registro(jan(1), P, &[(LIN, 46, 45)]);
    assert_eq!(salvar(a_mais), "acertos_invalidos");
    let duas_vezes = fez(jan(1), P, &[LIN, LIN]);
    assert_eq!(salvar(duas_vezes), "acertos_invalidos");
    let tempo = Simulado {
        minutos: Some(0),
        ..fez(jan(1), P, &[LIN])
    };
    assert_eq!(salvar(tempo), "tempo_invalido");
}

/// Nem a data de antes do plano, nem o "Ficou de ontem" por responder impedem.
#[test]
fn salvar_nao_depende_do_plano() -> R {
    let mut p = comum::plano(3, None)?;
    p.categorias_de_simulado.insert(UMA, enem());
    let agora = jan(6).at(12, 0, 0, 0);
    assert!(ontem::ficou_de_ontem(&p, agora).is_some());
    for data in [jan(6), date(2026, 11, 8)] {
        let novo = dados(fez(data, P, &[LIN]));
        aplicar(&p, &simulados::salvar(&p, None, novo, agora.date())?)?;
    }
    Ok(())
}

/// As áreas da categoria gravada pelo lote, como (número, nome).
fn areas_de(ops: &[Operacao]) -> Vec<(u8, String)> {
    match ops {
        [Operacao::CriarCategoriaDeSimulado(_, c) | Operacao::DefinirCategoriaDeSimulado(_, c)] => {
            match &c.formato {
                Formato::Areas(areas) => areas.iter().map(|a| (a.id, a.nome.clone())).collect(),
                Formato::Inteira { .. } => Vec::new(),
            }
        }
        _ => Vec::new(),
    }
}

fn nova(nome: &str) -> Area {
    Area {
        id: 0,
        nome: nome.into(),
        ..area(1)
    }
}

/// A categoria com as áreas destes números, e mais as novas.
fn mais(numeros: &[u8], novas: &[&str]) -> CategoriaDeSimulado {
    let mut c = com_areas("UERJ", numeros);
    if let Formato::Areas(areas) = &mut c.formato {
        areas.extend(novas.iter().map(|n| nova(n)));
    }
    c
}

#[test]
fn a_area_nova_recebe_o_maior_numero_mais_um() -> R {
    let vazio = Plano::default();
    let ops = simulados::salvar_categoria(&vazio, None, mais(&[], &[" A  b ", "C"]))?;
    assert_eq!(areas_de(&ops), [(1, "A b".into()), (2, "C".into())]);
    assert!(matches!(
        ops[..],
        [Operacao::CriarCategoriaDeSimulado(UMA, _)]
    ));

    let editar = |antes: &[u8], depois| {
        let antes = com_areas("UERJ", antes);
        let p = com(antes.clone(), vec![]);
        simulados::salvar_categoria(&p, Some((UMA, antes)), depois)
    };
    let nome = |n: u8| (n, format!("Área {n}"));
    // a 3 sai na mesma edição, e o número dela não vai para a nova
    let ops = editar(&[1, 2, 3], mais(&[2, 1], &["X", "Y"]))?;
    assert_eq!(
        areas_de(&ops),
        [nome(2), nome(1), (4, "X".into()), (5, "Y".into())]
    );
    let ops = editar(&[1, 254], mais(&[1, 254], &["X"]))?;
    assert_eq!(areas_de(&ops)[2], (255, "X".into()));
    // depois do 255 não há número: recusa, também se a 255 sai agora
    for depois in [mais(&[1, 255], &["X"]), mais(&[1], &["X"])] {
        assert_eq!(codigo(&editar(&[1, 255], depois)), "areas_invalidas");
    }
    let r = editar(&[1, 254], mais(&[1, 254], &["X", "Y"]));
    assert_eq!(codigo(&r), "areas_invalidas");
    // um número que a categoria não tem pode ser o de uma área que saiu
    assert_eq!(codigo(&editar(&[1], mais(&[1, 2], &[]))), "areas_invalidas");
    let r = simulados::salvar_categoria(&vazio, None, mais(&[7], &[]));
    assert_eq!(codigo(&r), "areas_invalidas");
    Ok(())
}

#[test]
fn salvar_categoria() -> R {
    let p = com(enem(), vec![fez(jan(1), P, &[LIN])]);
    let editar = |p: &Plano, c| simulados::salvar_categoria(p, Some((UMA, enem())), c);
    let com_nome = |nome: &str| CategoriaDeSimulado {
        nome: nome.into(),
        ..enem()
    };
    assert_eq!(codigo(&editar(&p, com_nome(" ENEM "))), "lote_vazio");
    // salvar não apaga: isso é `apagar_categoria`
    let escondida = CategoriaDeSimulado {
        apagada: Some(HOJE),
        ..enem()
    };
    assert_eq!(codigo(&editar(&p, escondida)), "lote_vazio");
    let ops = editar(&p, com_nome(" Meu  ENEM"))?;
    assert_eq!(
        ops,
        [Operacao::DefinirCategoriaDeSimulado(
            UMA,
            com_nome("Meu ENEM")
        )]
    );
    // o formato e a área em uso
    assert_eq!(codigo(&editar(&p, inteira("ENEM", None))), "area_em_uso");
    let mut sem_lin = enem();
    if let Formato::Areas(areas) = &mut sem_lin.formato {
        areas.remove(0);
    }
    assert_eq!(codigo(&editar(&p, sem_lin.clone())), "area_em_uso");
    let apagado = aplicar(&p, &simulados::apagar(&p, SimuladoId(1), HOJE)?)?;
    assert_eq!(codigo(&editar(&apagado, sem_lin)), "area_em_uso");

    // o que a janela mostrava já não é o gravado
    let mudou = "categoria_de_simulado_mudou";
    let q = aplicar(&p, &ops)?;
    assert_eq!(codigo(&editar(&q, com_nome("Outro"))), mudou);
    let q = aplicar(&p, &simulados::apagar_categoria(&p, UMA, HOJE)?)?;
    assert_eq!(codigo(&editar(&q, com_nome("Outro"))), mudou);
    let mostrada = Some((UMA, q.categorias_de_simulado[&UMA].clone()));
    let r = simulados::salvar_categoria(&q, mostrada, com_nome("Outro"));
    assert_eq!(codigo(&r), mudou);
    assert_eq!(codigo(&editar(&Plano::default(), com_nome("Outro"))), mudou);
    assert_eq!(codigo(&simulados::apagar_categoria(&q, UMA, HOJE)), mudou);

    // o nome é o de outra, e o da apagada fica livre com um número novo
    let criar = |p: &Plano| simulados::salvar_categoria(p, None, inteira(" enem", Some(40)));
    assert_eq!(codigo(&criar(&p)), "nome_de_categoria_de_simulado_repetido");
    let ops = criar(&q)?;
    let espera = inteira("enem", Some(40));
    assert_eq!(
        ops,
        [Operacao::CriarCategoriaDeSimulado(
            CategoriaDeSimuladoId(2),
            espera
        )]
    );
    Ok(())
}

#[test]
fn usar_do_enem() -> R {
    let p = aplicar(
        &Plano::default(),
        &simulados::usar_do_enem(&Plano::default())?,
    )?;
    let categorias = |p: &Plano| -> Vec<_> {
        let lidas = simulados::ler(p).categorias.into_iter();
        lidas.map(|c| (c.id.0, c.categoria)).collect()
    };
    let prontas = |de: u32| {
        (de..)
            .zip(modelos::categorias_de_simulado())
            .collect::<Vec<_>>()
    };
    assert_eq!(categorias(&p), prontas(1));
    let mudou = "categoria_de_simulado_mudou";
    assert_eq!(codigo(&simulados::usar_do_enem(&p)), mudou);
    let p = com(inteira("Minha", None), vec![]);
    assert_eq!(codigo(&simulados::usar_do_enem(&p)), mudou);
    // com todas apagadas, cria de novo, com outros números
    let p = aplicar(&p, &simulados::apagar_categoria(&p, UMA, HOJE)?)?;
    let p = aplicar(&p, &simulados::usar_do_enem(&p)?)?;
    assert_eq!(categorias(&p), prontas(2));
    Ok(())
}

#[test]
fn quinhentos_registros_sem_demora() {
    for uma_so in [true, false] {
        let registros = (0..500u16).map(|n| {
            let nome = if uma_so {
                P.to_owned()
            } else {
                format!("Prova {}", n / 3)
            };
            let data = date(2026, 1, 1).saturating_add(i32::from(n % 350).days());
            let areas = [LIN, HUM, NAT, MAT];
            fez(data, &nome, &areas[..=usize::from(n % 4)])
        });
        let p = com(enem(), registros.collect());
        // a melhor de três: a máquina pode estar ocupada
        let levou = (0..3).map(|_| {
            let comeco = Instant::now();
            let lido = simulados::ler(&p);
            let levou = comeco.elapsed();
            assert_ne!(lido.categorias[0].linhas, []);
            levou
        });
        let levou = levou.min();
        println!("ler 500 registros: {levou:?}");
        assert!(levou < Some(Duration::from_millis(50)));
    }
}

// ---- sorteio

fn falha(e: impl std::fmt::Debug) -> TestCaseError {
    TestCaseError::fail(format!("{e:?}"))
}

/// Um passo de uma história: o que fazer, com qual registro ou categoria, e quantos dias passam antes.
type Passo = (u8, usize, i32);

fn registro_sorteado(
    p: &Plano,
    categoria: CategoriaDeSimuladoId,
    qual: usize,
    hoje: Date,
) -> DadosDoSimulado {
    let nomes = ["ENEM 2011", " enem  2011", "ENEM 2012", "Lista 3"];
    let areas: Vec<u8> = match &p.categorias_de_simulado[&categoria].formato {
        Formato::Areas(areas) => areas.iter().map(|a| a.id).collect(),
        Formato::Inteira { .. } => vec![0],
    };
    let acertos = areas.iter().enumerate();
    let acertos = acertos.filter(|(i, _)| (qual >> (i + 2)) & 1 == 1);
    DadosDoSimulado {
        categoria,
        prova: nomes[qual % nomes.len()].into(),
        data: hoje.saturating_sub(i64::try_from(qual % 7).unwrap_or(0).days()),
        minutos: qual.is_multiple_of(3).then_some(30),
        acertos: acertos
            .map(|(_, a)| Acerto {
                area: *a,
                certas: 20,
                questoes: 45,
            })
            .collect(),
    }
}

/// O lote que a pessoa faria na página, com o registro que ele grava e a vez que a janela diria;
/// `None` se não há o que mudar.
type Lote = (Result<Vec<Operacao>, Erro>, Option<u32>);

fn mudar_sorteado(p: &Plano, (acao, qual, _): Passo, hoje: Date) -> Option<Lote> {
    let lidas = simulados::ler(p).categorias;
    if lidas.is_empty() {
        return Some((simulados::usar_do_enem(p), None));
    }
    let c = &lidas[qual % lidas.len()];
    let registros: Vec<_> = c.linhas.iter().flat_map(|l| &l.registros).collect();
    Some(match acao {
        0..=3 => {
            let dados = registro_sorteado(p, c.id, qual, hoje);
            let vez = simulados::lugar(p, None, &dados);
            (simulados::salvar(p, None, dados, hoje), Some(vez))
        }
        4 | 5 => {
            let r = *registros.get(qual % registros.len().max(1))?;
            let dados = registro_sorteado(p, c.id, qual / 2, hoje);
            let vez = simulados::lugar(p, Some(r.id), &dados);
            (
                simulados::salvar(p, Some(r.clone()), dados, hoje),
                Some(vez),
            )
        }
        6 => {
            let r = registros.get(qual % registros.len().max(1))?;
            (simulados::apagar(p, r.id, hoje), None)
        }
        7 => {
            let mut categoria = c.categoria.clone();
            match &mut categoria.formato {
                Formato::Areas(areas) if qual % 2 == 0 => areas.push(nova("Nova")),
                Formato::Areas(areas) => areas.rotate_left(1),
                Formato::Inteira { meta, .. } => *meta = (qual % 2 == 0).then_some(40),
            }
            let mostrada = Some((c.id, c.categoria.clone()));
            (simulados::salvar_categoria(p, mostrada, categoria), None)
        }
        8 => {
            let categoria = mais(&[], &["Um", "Dois"]);
            (simulados::salvar_categoria(p, None, categoria), None)
        }
        _ => (simulados::apagar_categoria(p, c.id, hoje), None),
    })
}

/// O número do registro que o lote grava.
fn gravado(ops: &[Operacao]) -> Option<SimuladoId> {
    match ops {
        [Operacao::CriarSimulado(id, _) | Operacao::DefinirSimulado(id, _)] => Some(*id),
        _ => None,
    }
}

fn vez_de(p: &Plano, id: SimuladoId) -> Option<u32> {
    let categorias = simulados::ler(p).categorias;
    let mut linhas = categorias.iter().flat_map(|c| &c.linhas);
    linhas
        .find(|l| l.registros.iter().any(|r| r.id == id))
        .map(|l| l.vez)
}

/// Cada registro em uma linha só, e nenhuma linha com a mesma área duas vezes.
fn conferir_linhas(p: &Plano) -> Result<(), TestCaseError> {
    for c in simulados::ler(p).categorias {
        let mut vistos = BTreeSet::new();
        for l in &c.linhas {
            let mut areas = BTreeSet::new();
            for r in &l.registros {
                prop_assert!(vistos.insert(r.id), "em duas linhas");
                prop_assert_eq!(Some(&r.simulado), p.simulados.get(&r.id));
                for a in &r.simulado.acertos {
                    prop_assert!(areas.insert(a.area), "a mesma área duas vezes");
                }
            }
            prop_assert_eq!(l.data, l.registros[l.registros.len() - 1].simulado.data);
        }
        let dela = p.simulados.iter();
        let dela = dela.filter(|(_, s)| s.categoria == c.id && s.apagado.is_none());
        let dela: BTreeSet<_> = dela.map(|(id, _)| *id).collect();
        prop_assert_eq!(vistos, dela);
        prop_assert!(c.linhas.windows(2).all(|par| par[0].data >= par[1].data));
    }
    Ok(())
}

proptest! {
    // `HISTORIAS=1000` roda mais; cada processo sorteia as suas
    #![proptest_config(ProptestConfig::with_cases(
        std::env::var("HISTORIAS").ok().and_then(|n| n.parse().ok()).unwrap_or(100)
    ))]

    /// Regra 1 de `simulados-e-provas.md`: nada daqui mexe no plano, nem é recusado por ele.
    #[test]
    fn nao_mexe_no_plano(
        s in comum::sorteio(),
        passos in prop::collection::vec((0..13u8, 0..500usize, 0..4i32), 1..24),
    ) {
        let (mut antes, comeco) = s.montar().map_err(|e| falha(e.to_string()))?;
        let mut p = antes.clone();
        let mut agora = comeco;
        let mut desfazer: Vec<Vec<Operacao>> = Vec::new();
        for passo in passos {
            agora = agora.saturating_add(passo.2.days());
            let hoje = agora.date();
            match passo.0 {
                // estudar: nos dois planos, com o mesmo lote
                10 => {
                    let abertas = motor::hoje(&p, agora).blocos.into_iter().flat_map(|b| b.tarefas);
                    for t in abertas.filter(|t| !t.feita).take(passo.1 % 4) {
                        let t = Tarefa { dia: hoje, bloco: t.bloco, assunto: t.assunto, parte: t.parte };
                        let ops = operacoes::marcar_feita(&p, t, agora);
                        prop_assert_eq!(&ops, &operacoes::marcar_feita(&antes, t, agora));
                        p = aplicar(&p, &ops).map_err(falha)?;
                        antes = aplicar(&antes, &ops).map_err(falha)?;
                    }
                }
                11 | 12 => if let Some(ops) = desfazer.pop() {
                    p = aplicar(&p, &ops).map_err(falha)?;
                },
                _ => match mudar_sorteado(&p, passo, hoje) {
                    // nada mudaria, ou o nome "Nova" ou "UERJ" já está lá
                    None
                    | Some((Err(
                        Erro::LoteVazio
                        | Erro::AreasInvalidas
                        | Erro::NomeDeCategoriaDeSimuladoRepetido,
                    ), _)) => {}
                    Some((ops, vez)) => {
                        let ops = ops.map_err(falha)?;
                        let q = aplicar(&p, &ops).map_err(falha)?;
                        if vez.is_some() {
                            prop_assert_eq!(gravado(&ops).and_then(|id| vez_de(&q, id)), vez);
                        }
                        // cada operação do lote mexe num registro ou numa categoria só dela
                        desfazer.push(ops.iter().rev().map(|op| op.inversa(&p)).collect());
                        p = q;
                    }
                },
            }
            conferir_linhas(&p)?;
            prop_assert_eq!(motor::encaixar(&p, hoje), motor::encaixar(&antes, hoje));
            prop_assert_eq!(motor::hoje(&p, agora), motor::hoje(&antes, agora));
            prop_assert_eq!(&p.dias_completos, &antes.dias_completos);
            prop_assert_eq!(p.dia_resolvido, antes.dia_resolvido);
            prop_assert_eq!(ontem::ficou_de_ontem(&p, agora), ontem::ficou_de_ontem(&antes, agora));
            prop_assert_eq!(lembretes::ler(&p, agora), lembretes::ler(&antes, agora));
        }
        // tirar o que sobrou, do último para o primeiro, volta ao começo
        while let Some(ops) = desfazer.pop() {
            p = aplicar(&p, &ops).map_err(falha)?;
        }
        prop_assert_eq!(p, antes);
    }
}
