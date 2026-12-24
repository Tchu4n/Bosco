//! Mudar a fila de uma matéria (tarefa 2 do plano 5), na fixture `semana.json`: Matemática toda
//! manhã de segunda a sábado; na segunda, Física à tarde; na terça, Química à tarde e Biologia à
//! noite. Cada matéria tem os assuntos N001, N002... em ordem.

use std::collections::BTreeSet;
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::fila::{DadosDoAssunto, EfeitoNaFila, Lugar, MudancaNaFila, mudar};
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, Conteudo, DiaEspecial, MateriaId, MudancaNaGrade, Plano, Tarefa,
    TipoAssunto, TipoDia,
};
use bosco_nucleo::motor::{self, EventoRelevante};
use bosco_nucleo::ontem;
use bosco_nucleo::operacoes::Operacao;
use bosco_nucleo::semana::semana;
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, date};
use proptest::prelude::*;

type R = Result<(), Box<dyn Error>>;

const MAT: MateriaId = MateriaId(1);
const FIS: MateriaId = MateriaId(2);
const QUI: MateriaId = MateriaId(3);
const SEG: Date = date(2027, 1, 4);
const TER: Date = date(2027, 1, 5);

/// Com `por_materia` assuntos em cada fila e os dias até `resolvido` já respondidos.
fn plano(por_materia: usize, resolvido: Option<Date>) -> Result<Plano, Box<dyn Error>> {
    let mut p: Plano = serde_json::from_str(include_str!("fixtures/semana.json"))?;
    for fila in p.filas.values_mut() {
        fila.truncate(por_materia);
    }
    p.dia_resolvido = resolvido;
    Ok(p)
}

fn feita(dia: Date, bloco: u8, assunto: u32, parte: u8) -> Tarefa {
    Tarefa {
        dia,
        bloco,
        assunto: AssuntoId(assunto),
        parte,
    }
}

fn presa(dia: Date, bloco: u8, assunto: u32, parte: u8) -> Agendada {
    Agendada {
        assunto: AssuntoId(assunto),
        parte,
        dia,
        bloco,
        minutos: 0,
    }
}

fn mover(assunto: u32, lugar: Lugar) -> MudancaNaFila {
    MudancaNaFila::Mover {
        assunto: AssuntoId(assunto),
        lugar,
    }
}

fn apagar(assunto: u32) -> MudancaNaFila {
    MudancaNaFila::Apagar {
        assunto: AssuntoId(assunto),
    }
}

fn dados(nome: &str, materia: MateriaId, blocos: u8) -> DadosDoAssunto {
    DadosDoAssunto {
        nome: nome.into(),
        materia,
        tipo: TipoAssunto::Aula,
        blocos,
    }
}

fn criar(materia: MateriaId, lugar: Lugar) -> MudancaNaFila {
    MudancaNaFila::Criar {
        dados: dados("Novo", materia, 1),
        lugar,
    }
}

fn editar(assunto: u32, dados: DadosDoAssunto) -> MudancaNaFila {
    MudancaNaFila::Editar {
        assunto: AssuntoId(assunto),
        dados,
        lugar: None,
    }
}

fn importar(materia: MateriaId, texto: &str, blocos: u8, lugar: Lugar) -> MudancaNaFila {
    MudancaNaFila::Importar {
        materia,
        texto: texto.into(),
        blocos,
        lugar,
    }
}

/// O plano com o lote, montado como `Banco::aplicar_montando`; confere que desfazer volta ao
/// idêntico.
fn aplicar(p: &Plano, ops: &[Operacao]) -> Result<Plano, Erro> {
    let mut q = p.clone();
    let mut inversas = Vec::new();
    for op in ops {
        op.validar(&q)?;
        inversas.push(op.inversa(&q));
        op.aplicar(&mut q)?;
    }
    let mut volta = q.clone();
    for op in inversas.iter().rev() {
        op.aplicar(&mut volta)?;
    }
    assert_eq!(&volta, p, "desfazer");
    Ok(q)
}

fn depois(p: &Plano, m: &MudancaNaFila, agora: DateTime) -> Result<Plano, Erro> {
    aplicar(p, &mudar(p, m, agora)?.0)
}

fn ids(p: &Plano, m: MateriaId) -> Vec<u32> {
    p.filas
        .get(&m)
        .map_or_else(Vec::new, |f| f.iter().map(|a| a.id.0).collect())
}

/// As abertas de hoje nos blocos que já começaram, no bloco para o qual o motor as planejou: a
/// Atrasada conta no bloco de onde veio, mesmo que o seguinte não tenha começado.
fn comecadas(p: &Plano, agora: DateTime) -> BTreeSet<(u8, AssuntoId, u8)> {
    motor::encaixar(p, agora.date())
        .tarefas
        .into_iter()
        .filter(|t| t.dia == agora.date() && !p.feitas.contains(t))
        .filter(|t| p.blocos[usize::from(t.bloco)].inicio <= agora.time())
        .map(|t| (t.bloco, t.assunto, t.parte))
        .collect()
}

fn materia_de(p: &Plano, id: AssuntoId) -> Option<MateriaId> {
    p.filas
        .values()
        .flatten()
        .find(|a| a.id == id)
        .map(|a| a.materia)
}

fn sem_presa_orfa(p: &Plano) -> bool {
    p.agendadas.iter().all(|x| {
        p.filas
            .values()
            .flatten()
            .any(|a| a.id == x.assunto && (1..=a.blocos).contains(&x.parte))
    })
}

// ---------- a ordem ----------

#[test]
fn lugares_entre_os_abertos() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    // 1001 e 1003 concluídos
    p.feitas = vec![feita(SEG, 0, 1001, 1), feita(SEG, 1, 1003, 1)];
    let agora = SEG.at(5, 0, 0, 0);
    let ordem = |m: &MudancaNaFila| depois(&p, m, agora).map(|q| ids(&q, MAT));
    assert_eq!(
        ordem(&mover(1005, Lugar::Comeco))?,
        [1001, 1005, 1002, 1003, 1004]
    );
    assert_eq!(
        ordem(&mover(1002, Lugar::Fim))?,
        [1001, 1003, 1004, 1005, 1002]
    );
    let depois_de = |n| Lugar::DepoisDe(AssuntoId(n));
    assert_eq!(
        ordem(&mover(1005, depois_de(1002)))?,
        [1001, 1002, 1005, 1003, 1004]
    );
    assert_eq!(ordem(&criar(MAT, Lugar::Comeco))?[1], 5006);
    assert_eq!(
        ordem(&importar(MAT, " A \n\nB\nC", 2, depois_de(1004)))?,
        [1001, 1002, 1003, 1004, 5006, 5007, 5008, 1005]
    );
    // só um aberto da mesma matéria serve de vizinho
    for vizinho in [1003, 2001, 9999, 1005] {
        assert!(matches!(
            mudar(&p, &mover(1005, depois_de(vizinho)), agora),
            Err(Erro::AssuntoInexistente(AssuntoId(n))) if n == vizinho
        ));
    }
    Ok(())
}

#[test]
fn importar_e_criar_gravam_os_dados() -> R {
    let p = plano(3, Some(date(2027, 1, 3)))?;
    let agora = SEG.at(5, 0, 0, 0);
    let q = depois(&p, &importar(QUI, "A\nB", 2, Lugar::Comeco), agora)?;
    let novos: Vec<_> = q.filas[&QUI][..2]
        .iter()
        .map(|a| (a.nome.as_str(), a.blocos, a.materia))
        .collect();
    assert_eq!(novos, [("A", 2, QUI), ("B", 2, QUI)]);
    assert!(matches!(
        mudar(&p, &importar(QUI, " \n", 1, Lugar::Fim), agora),
        Err(Erro::LoteVazio)
    ));

    let novo = MudancaNaFila::Criar {
        dados: DadosDoAssunto {
            tipo: TipoAssunto::Questoes,
            ..dados("  Ácidos\ne bases ", QUI, 3)
        },
        lugar: Lugar::Fim,
    };
    let q = depois(&p, &novo, agora)?;
    let a = q.filas[&QUI].last().ok_or("sem assunto")?;
    assert_eq!(
        (a.nome.as_str(), a.blocos, a.tipo),
        ("Ácidos e bases", 3, TipoAssunto::Questoes)
    );

    assert!(matches!(
        mudar(&p, &importar(MateriaId(99), "A", 1, Lugar::Fim), agora),
        Err(Erro::MateriaInexistente(MateriaId(99)))
    ));
    for (m, erro) in [
        (dados(" ", QUI, 1), "assunto_sem_nome"),
        (dados("X", QUI, 0), "assunto_sem_blocos"),
        (dados("X", MateriaId(99), 1), "materia_inexistente"),
    ] {
        for m in [
            MudancaNaFila::Criar {
                dados: m.clone(),
                lugar: Lugar::Fim,
            },
            editar(1002, m),
        ] {
            assert_eq!(
                mudar(&p, &m, agora).err().map(|e| e.tipo()),
                Some(erro),
                "{m:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn nada_muda() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.feitas = vec![feita(SEG, 0, 1001, 1), feita(SEG, 1, 1003, 1)];
    let agora = SEG.at(5, 0, 0, 0);
    let igual = DadosDoAssunto {
        nome: "Matemática 2".into(),
        ..dados("", MAT, 1)
    };
    for m in [
        mover(1002, Lugar::Comeco),
        mover(1005, Lugar::Fim),
        // o 1003, concluído, está no meio: entre os abertos o lugar é o mesmo
        mover(1004, Lugar::DepoisDe(AssuntoId(1002))),
        editar(1002, igual.clone()),
        MudancaNaFila::Editar {
            assunto: AssuntoId(1002),
            dados: igual,
            lugar: Some(Lugar::Comeco),
        },
    ] {
        assert!(
            matches!(mudar(&p, &m, agora), Err(Erro::LoteVazio)),
            "{m:?}"
        );
    }
    Ok(())
}

// ---------- parte feita e presas ----------

#[test]
fn parte_feita_limita() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.filas.get_mut(&MAT).ok_or("sem fila")?[1].blocos = 3;
    p.filas.get_mut(&MAT).ok_or("sem fila")?[1].adiamentos = 2;
    p.feitas = vec![
        feita(SEG, 0, 1001, 1),
        feita(SEG, 1, 1002, 1),
        feita(SEG, 2, 1002, 2),
    ];
    let agora = SEG.at(22, 0, 0, 0);
    for m in [
        mover(1002, Lugar::Fim),
        mover(1001, Lugar::Fim),
        apagar(1002),
        apagar(1001),
        editar(1002, dados("Matemática 2", FIS, 3)),
        MudancaNaFila::Editar {
            assunto: AssuntoId(1002),
            dados: dados("Matemática 2", MAT, 3),
            lugar: Some(Lugar::Fim),
        },
    ] {
        assert!(
            matches!(mudar(&p, &m, agora), Err(Erro::AssuntoComParteFeita(_))),
            "{m:?}"
        );
    }
    for blocos in [0, 1] {
        assert!(matches!(
            mudar(&p, &editar(1002, dados("Matemática 2", MAT, blocos)), agora),
            Err(Erro::BlocosAbaixoDoFeito(2))
        ));
    }
    // 2 blocos: concluído, e a fila segue do 1003
    let q = depois(&p, &editar(1002, dados("Matemática 2", MAT, 2)), agora)?;
    assert!(
        motor::encaixar(&q, TER)
            .tarefas
            .contains(&feita(TER, 0, 1003, 1))
    );
    let outro = DadosDoAssunto {
        tipo: TipoAssunto::Leitura,
        ..dados("Outro nome", MAT, 3)
    };
    let q = depois(&p, &editar(1002, outro), agora)?;
    let a = &q.filas[&MAT][1];
    assert_eq!(
        (a.nome.as_str(), a.tipo, a.adiamentos),
        ("Outro nome", TipoAssunto::Leitura, 2)
    );
    // o concluído ganha um bloco e volta a ter o que fazer
    depois(&p, &editar(1001, dados("Matemática 1", MAT, 2)), agora)?;
    Ok(())
}

#[test]
fn apagar_solta_as_presas() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.filas.get_mut(&MAT).ok_or("sem fila")?[2].blocos = 2;
    p.agendadas = vec![
        presa(date(2027, 1, 9), 2, 1003, 1),
        presa(date(2027, 1, 10), 0, 1003, 2),
        presa(date(2027, 1, 10), 1, 1004, 1),
    ];
    p.agendadas.sort();
    let q = depois(&p, &apagar(1003), SEG.at(8, 0, 0, 0))?;
    assert_eq!(q.agendadas, [presa(date(2027, 1, 10), 1, 1004, 1)]);
    assert_eq!(ids(&q, MAT), [1001, 1002, 1004, 1005]);
    Ok(())
}

#[test]
fn diminuir_blocos_solta_a_parte() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.filas.get_mut(&MAT).ok_or("sem fila")?[2].blocos = 3;
    p.agendadas = vec![
        presa(date(2027, 1, 9), 2, 1003, 1),
        presa(date(2027, 1, 10), 0, 1003, 3),
    ];
    let q = depois(
        &p,
        &editar(1003, dados("Matemática 3", MAT, 2)),
        SEG.at(8, 0, 0, 0),
    )?;
    assert_eq!(q.agendadas, [presa(date(2027, 1, 9), 2, 1003, 1)]);
    Ok(())
}

/// A parte presa num bloco de hoje já começado deixa de existir: a proteção não a prende de volta.
#[test]
fn a_protecao_ignora_a_parte_que_saiu() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.filas.get_mut(&MAT).ok_or("sem fila")?[0].blocos = 2;
    let agora = SEG.at(8, 0, 0, 0);
    p.agendadas = vec![presa(SEG, 0, 1001, 2)];
    for m in [
        editar(1001, dados("Matemática 1", MAT, 1)),
        editar(1001, dados("Matemática 1", FIS, 2)),
        apagar(1001),
    ] {
        let q = depois(&p, &m, agora)?;
        assert!(sem_presa_orfa(&q), "{m:?}");
        assert!(
            !comecadas(&q, agora).contains(&(0, AssuntoId(1001), 2)),
            "{m:?}"
        );
    }
    Ok(())
}

#[test]
fn trocar_materia_solta() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.agendadas = vec![presa(date(2027, 1, 9), 2, 1003, 1)];
    p.filas.get_mut(&MAT).ok_or("sem fila")?[2].adiamentos = 2;
    let agora = SEG.at(8, 0, 0, 0);
    let q = depois(&p, &editar(1003, dados("Matemática 3", QUI, 1)), agora)?;
    assert_eq!(q.agendadas, []);
    assert_eq!(ids(&q, MAT), [1001, 1002, 1004, 1005]);
    // sem lugar escolhido, no fim, com o mesmo número
    assert_eq!(ids(&q, QUI), [3001, 3002, 3003, 3004, 3005, 1003]);
    assert_eq!(q.filas[&QUI][5].adiamentos, 2);
    let q = depois(
        &p,
        &MudancaNaFila::Editar {
            assunto: AssuntoId(1003),
            dados: dados("Matemática 3", QUI, 1),
            lugar: Some(Lugar::DepoisDe(AssuntoId(3002))),
        },
        agora,
    )?;
    assert_eq!(ids(&q, QUI), [3001, 3002, 1003, 3003, 3004, 3005]);
    Ok(())
}

// ---------- o dia em andamento ----------

#[test]
fn bloco_feito_nao_ganha_tarefa() -> R {
    let agora = SEG.at(10, 0, 0, 0);
    // com 2 blocos, o assunto feito de manhã ainda está aberto, e o novo passa na frente dele
    for blocos in [1, 2] {
        let mut p = plano(5, Some(date(2027, 1, 3)))?;
        p.filas.get_mut(&MAT).ok_or("sem fila")?[0].blocos = blocos;
        p.feitas = vec![feita(SEG, 0, 1001, 1)];
        for m in [mover(1005, Lugar::Comeco), criar(MAT, Lugar::Comeco)] {
            let q = depois(&p, &m, agora)?;
            assert_eq!(comecadas(&q, agora), BTreeSet::new(), "{blocos} {m:?}");
            // a duração mostrada da feita continua a mesma
            assert_eq!(
                motor::hoje(&q, agora).blocos[0].minutos_feitos,
                motor::hoje(&p, agora).blocos[0].minutos_feitos
            );
        }
    }
    Ok(())
}

/// Entre a Manhã e a Tarde, a aberta da Manhã já aparece na Tarde, que não começou: ela continua
/// sendo a da Manhã, e nenhuma outra vira Atrasada no lugar dela.
#[test]
fn intervalo_entre_blocos() -> R {
    let p = plano(5, Some(date(2027, 1, 3)))?;
    let agora = SEG.at(12, 30, 0, 0);
    let q = depois(&p, &mover(1005, Lugar::Comeco), agora)?;
    assert_eq!(comecadas(&q, agora), comecadas(&p, agora));
    Ok(())
}

/// O bloco da feita adiantada virou outra coisa na Semana: ela não ocupa bloco nenhum hoje, e
/// continua sem ocupar quando a fila muda.
#[test]
fn feita_sem_bloco_nao_toma_o_de_outra() -> R {
    let mut p = plano(5, Some(date(2027, 1, 3)))?;
    p.feitas = vec![feita(SEG, 0, 1002, 1)];
    let agora = SEG.at(5, 0, 0, 0);
    let q = depois(&p, &mover(1001, Lugar::Fim), agora)?;
    let previsao = |p: &Plano| motor::encaixar(p, SEG).previsao.get(&MAT).copied();
    assert_eq!(previsao(&q), previsao(&p));
    assert!(
        motor::encaixar(&q, SEG)
            .tarefas
            .contains(&feita(SEG, 0, 1003, 1))
    );
    Ok(())
}

#[test]
fn bloco_vazio_recebe() -> R {
    let mut p = plano(5, Some(SEG))?;
    p.filas.remove(&QUI);
    let agora = TER.at(15, 0, 0, 0);
    let q = depois(&p, &criar(QUI, Lugar::Fim), agora)?;
    let novo = q.filas[&QUI][0].id;
    assert!(comecadas(&q, agora).contains(&(1, novo, 1)));
    Ok(())
}

/// O que a pessoa tira do bloco em andamento sai, e o próximo da fila entra.
#[test]
fn apagar_o_de_agora_chama_o_proximo() -> R {
    let p = plano(5, Some(date(2027, 1, 3)))?;
    let agora = SEG.at(8, 0, 0, 0);
    for m in [apagar(1001), editar(1001, dados("Matemática 1", FIS, 1))] {
        let q = depois(&p, &m, agora)?;
        assert_eq!(
            comecadas(&q, agora),
            BTreeSet::from([(0, AssuntoId(1002), 1)]),
            "{m:?}"
        );
    }
    Ok(())
}

// ---------- o "Ficou de ontem" ----------

#[test]
fn ontem_sem_resposta() -> R {
    // terça cedo, a segunda ficou aberta e sem resposta
    let mut p = plano(5, None)?;
    let agora = TER.at(5, 0, 0, 0);
    let recusa =
        |p: &Plano, m: &MudancaNaFila| matches!(mudar(p, m, agora), Err(Erro::OntemSemResposta));
    assert!(recusa(&p, &mover(1005, Lugar::Comeco)));
    assert!(recusa(&p, &criar(MAT, Lugar::Comeco)));
    assert!(recusa(&p, &apagar(1001)));
    let q = depois(&p, &criar(MAT, Lugar::Fim), agora)?;
    assert_eq!(q.dia_resolvido, None);
    assert_eq!(
        ontem::ficou_de_ontem(&q, agora),
        ontem::ficou_de_ontem(&p, agora)
    );
    // a fila de Física acabou, e a tarde de ontem ficou vazia: o novo entraria nela
    p.filas.remove(&FIS);
    assert!(recusa(&p, &criar(FIS, Lugar::Fim)));
    Ok(())
}

/// Sem nada a perguntar, os dias passados ficam respondidos: a nova ordem não abre tarefa ontem.
#[test]
fn ontem_sem_pendencia_fica_respondido() -> R {
    let mut p = plano(5, None)?;
    p.filas.get_mut(&MAT).ok_or("sem fila")?[0].blocos = 2;
    p.feitas = vec![feita(SEG, 0, 1001, 1), feita(SEG, 1, 2001, 1)];
    let agora = TER.at(5, 0, 0, 0);
    assert_eq!(ontem::ficou_de_ontem(&p, agora), None);
    let q = depois(&p, &mover(1005, Lugar::Comeco), agora)?;
    assert_eq!(q.dia_resolvido, Some(SEG));
    assert_eq!(ontem::ficou_de_ontem(&q, agora), None);
    Ok(())
}

// ---------- o efeito ----------

fn efeito(p: &Plano, m: &MudancaNaFila) -> Result<Vec<EfeitoNaFila>, Erro> {
    let (ops, efeitos) = mudar(p, m, SEG.at(5, 0, 0, 0))?;
    // o mostrado é o que o plano gravado diz
    let previsao = motor::encaixar(&aplicar(p, &ops)?, SEG).previsao;
    for e in efeitos.iter().filter(|e| !e.vazia) {
        assert_eq!(previsao.get(&e.materia).copied(), e.termina);
    }
    Ok(efeitos)
}

#[test]
fn efeitos() -> R {
    // Química só na terça à tarde: 5 assuntos terminam em 2 de fevereiro
    let p = plano(5, Some(date(2027, 1, 3)))?;
    let quimica = EfeitoNaFila {
        materia: QUI,
        nome: "Química".into(),
        antes: Some(date(2027, 2, 2)),
        termina: Some(date(2027, 1, 26)),
        vazia: false,
        evento: EventoRelevante::RetaFinal,
        vermelho: false,
    };
    assert_eq!(efeito(&p, &apagar(3002))?.first(), Some(&quimica));
    assert_eq!(efeito(&p, &mover(3005, Lugar::Comeco))?, []);
    assert_eq!(efeito(&p, &editar(3002, dados("Outro", QUI, 1)))?, []);

    // o último aberto sai; a feita continua, e não vale como data em que termina
    let mut um = p.clone();
    um.filas.get_mut(&QUI).ok_or("sem fila")?.truncate(2);
    um.feitas = vec![feita(SEG, 1, 3001, 1)];
    assert_eq!(
        efeito(&um, &apagar(3002))?,
        [EfeitoNaFila {
            antes: Some(TER),
            termina: None,
            vazia: true,
            ..quimica.clone()
        }]
    );
    um.filas.get_mut(&QUI).ok_or("sem fila")?.truncate(1);
    assert_eq!(
        efeito(&um, &importar(QUI, "A\nB", 1, Lugar::Fim))?,
        [EfeitoNaFila {
            antes: None,
            termina: Some(date(2027, 1, 12)),
            ..quimica.clone()
        }]
    );

    // trocar de matéria: as duas mudam
    let duas = efeito(&p, &editar(3002, dados("Química 2", MAT, 1)))?;
    assert_eq!(
        duas.iter()
            .map(|e| (e.materia, e.antes, e.termina, e.vermelho))
            .collect::<Vec<_>>(),
        [
            (MAT, Some(date(2027, 1, 8)), Some(date(2027, 1, 9)), false),
            (QUI, Some(date(2027, 2, 2)), Some(date(2027, 1, 26)), false)
        ]
    );

    // a reta final começa em 1º de setembro: só é vermelho o que termina mais tarde e passa dela
    let longo = efeito(&p, &editar(3002, dados("Química 2", QUI, 40)))?;
    assert_eq!(longo.len(), 1);
    assert!(longo[0].vermelho && longo[0].termina > Some(date(2027, 9, 1)));
    let mut passa = p.clone();
    passa.filas.get_mut(&QUI).ok_or("sem fila")?[1].blocos = 60;
    let menos = efeito(&passa, &editar(3002, dados("Química 2", QUI, 50)))?;
    assert!(menos[0].termina > Some(date(2027, 9, 1)));
    assert!(!menos[0].vermelho);

    // não tinha data e passa a terminar depois da reta final: também não cabe
    let mut vazia = p.clone();
    vazia.filas.remove(&QUI);
    let muitos = efeito(&vazia, &importar(QUI, &"A\n".repeat(40), 1, Lugar::Fim))?;
    assert_eq!(
        (muitos.len(), muitos[0].antes, muitos[0].vermelho),
        (1, None, true)
    );
    assert!(muitos[0].termina > Some(date(2027, 9, 1)));

    // matéria sem bloco na grade: não termina, e a mexida diz isso
    let mut sem = p.clone();
    sem.mudancas = vec![MudancaNaGrade::Celula {
        desde: TER,
        ate: Ate::Sempre,
        bloco: 1,
        conteudo: Conteudo::Livre,
    }];
    let nunca = efeito(&sem, &criar(QUI, Lugar::Fim))?;
    assert_eq!(
        (nunca.len(), nunca[0].termina, nunca[0].vazia),
        (1, None, false)
    );
    // já não terminava antes: a mudança não piorou nada
    assert!(!nunca[0].vermelho);
    // a única, presa no sábado, tinha data; a segunda não cabe em bloco nenhum
    let fila = sem.filas.get_mut(&QUI).ok_or("sem fila")?;
    fila.truncate(1);
    sem.agendadas = vec![presa(date(2027, 1, 9), 2, 3001, 1)];
    let deixa = efeito(&sem, &criar(QUI, Lugar::Fim))?;
    assert_eq!(
        (deixa[0].antes, deixa[0].termina, deixa[0].vermelho),
        (Some(date(2027, 1, 9)), None, true)
    );
    Ok(())
}

// ---------- sorteio ----------

/// Um plano no meio do dia: filas curtas, matéria em mais de um bloco do dia, dias trocados,
/// tempo livre, feitas (no bloco, fora dele e adiantadas de outro dia), uma presa e um dia especial.
#[derive(Debug, Clone)]
struct Sorteio {
    dias: i32,
    hora: i8,
    minuto: i8,
    por_materia: usize,
    blocos: Vec<u8>,
    marcas: Vec<u8>,
    dobra: Vec<(i8, u8, u32)>,
    /// A matéria que ocupa dois ou três blocos de hoje, e que a mudança prefere.
    repetida: Option<(MateriaId, bool)>,
    troca: Option<(i8, i8, bool)>,
    livre: u16,
    adiantadas: Vec<(usize, u8)>,
    presa: Option<(usize, i32, u8)>,
    /// Folga (ou simulado) a tantos dias de hoje.
    especial: Option<(i32, bool)>,
    resolvido: bool,
}

fn sorteio() -> impl Strategy<Value = Sorteio> {
    (
        // quase sempre dentro ou depois de um bloco
        (
            0..12i32,
            prop_oneof![1 => 5..23i8, 4 => prop::sample::select(vec![7i8, 12, 15, 17, 19, 22])],
            0..60i8,
            3..12usize,
        ),
        prop::collection::vec(1..4u8, 60),
        prop::collection::vec(0..8u8, 40),
        (
            prop::collection::vec((0..6i8, 0..3u8, 1..4u32), 0..7),
            prop::option::weighted(0.8, ((1..4u32).prop_map(MateriaId), any::<bool>())),
        ),
        prop::option::of((0..6i8, 0..6i8, any::<bool>())),
        prop_oneof![3 => Just(0u16), 1 => 1..500u16],
        prop::collection::vec((0..12usize, 0..3u8), 0..3),
        // metade das presas é de hoje; as primeiras abertas são as de hoje
        prop::option::of((0..12usize, prop_oneof![Just(0i32), 0..7i32], 0..3u8)),
        (
            prop::option::weighted(0.3, (0..4i32, any::<bool>())),
            prop::bool::weighted(0.7),
        ),
    )
        .prop_map(
            |(
                (dias, hora, minuto, por_materia),
                blocos,
                marcas,
                (dobra, repetida),
                troca,
                livre,
                adiantadas,
                presa,
                (especial, resolvido),
            )| Sorteio {
                dias,
                hora,
                minuto,
                por_materia,
                blocos,
                marcas,
                dobra,
                repetida,
                troca,
                livre,
                adiantadas,
                presa,
                especial,
                resolvido,
            },
        )
}

impl Sorteio {
    /// As células que põem uma matéria em mais blocos.
    fn repeticoes(&self) -> Result<Vec<MudancaNaGrade>, Box<dyn Error>> {
        let mut celulas = self.dobra.clone();
        if let Some((materia, tres)) = self.repetida {
            let hoje = i8::try_from(self.dias % 7)?;
            celulas.extend((0..if tres { 3 } else { 2 }).map(|bloco| (hoje, bloco, materia.0)));
        }
        celulas
            .into_iter()
            .map(|(dia, bloco, materia)| {
                Ok(MudancaNaGrade::Celula {
                    desde: SEG.checked_add(dia.days())?,
                    ate: Ate::Sempre,
                    bloco,
                    conteudo: Conteudo::Materia(MateriaId(materia)),
                })
            })
            .collect()
    }

    fn montar(&self) -> Result<(Plano, DateTime), Box<dyn Error>> {
        let mut p = plano(self.por_materia, None)?;
        // três matérias bastam, e as mudanças caem mais vezes perto de hoje
        p.filas.retain(|m, _| *m <= QUI);
        for (a, blocos) in p.filas.values_mut().flatten().zip(&self.blocos) {
            a.blocos = *blocos;
        }
        p.tempo_livre_minutos_semana = self.livre;
        let hoje = SEG.checked_add(self.dias.days())?;
        p.mudancas = self.repeticoes()?;
        let mut k = 0;
        for d in 0..=self.dias {
            let dia = SEG.checked_add(d.days())?;
            // a troca, na semana de hoje, é feita na segunda dela
            if let Some((a, b, sempre)) = self.troca
                && a != b
                && d == self.dias - self.dias % 7
            {
                let (a, b) = (
                    dia.checked_add(a.min(b).days())?,
                    dia.checked_add(a.max(b).days())?,
                );
                p.mudancas.push(MudancaNaGrade::Troca {
                    desde: a,
                    ate: if sempre { Ate::Sempre } else { Ate::Dia(b) },
                    a: a.weekday(),
                    b: b.weekday(),
                });
            }
            for t in motor::encaixar(&p, dia).tarefas {
                if t.dia != dia || p.feitas.contains(&t) {
                    continue;
                }
                let marca = self.marcas[k % self.marcas.len()];
                k += 1;
                // 0 a 2: aberta; 3 a 5: feita no bloco dela; 6 e 7: feita em outro bloco
                match marca {
                    0..=2 => {}
                    3..=5 => p.feitas.push(t),
                    _ => p.feitas.push(Tarefa {
                        bloco: (t.bloco + marca - 5) % 3,
                        ..t
                    }),
                }
            }
            p.feitas.sort_unstable();
        }
        let abertas = |p: &Plano| -> Vec<Tarefa> {
            motor::encaixar(p, hoje)
                .tarefas
                .into_iter()
                .filter(|t| !p.feitas.contains(t))
                .collect()
        };
        for (i, bloco) in &self.adiantadas {
            let abertas = abertas(&p);
            if let Some(t) = abertas.get(i % abertas.len().max(1)) {
                p.feitas.push(Tarefa {
                    dia: hoje,
                    bloco: *bloco,
                    ..*t
                });
                p.feitas.sort_unstable();
            }
        }
        if let Some((i, dia, bloco)) = self.presa {
            let abertas = abertas(&p);
            if let Some(t) = abertas.get(i % abertas.len().max(1)) {
                p.agendadas = vec![Agendada {
                    assunto: t.assunto,
                    parte: t.parte,
                    dia: hoje.checked_add(dia.days())?,
                    bloco,
                    minutos: 60,
                }];
            }
        }
        if let Some((dia, folga)) = self.especial {
            p.dias_especiais = vec![DiaEspecial {
                dia: hoje.checked_add(dia.days())?,
                tipo: if folga {
                    TipoDia::Folga
                } else {
                    TipoDia::Simulado
                },
            }];
        }
        if self.resolvido {
            p.dia_resolvido = Some(hoje.yesterday()?);
        }
        Ok((p, hoje.at(self.hora, self.minuto, 0, 0)))
    }
}

/// O que mudar, com índices que caem no que existe.
type Escolha = (usize, usize, u8, u8, u32);

fn escolha() -> impl Strategy<Value = Escolha> {
    (0..600usize, 0..600usize, 0..5u8, 1..5u8, 1..4u32)
}

/// Os abertos de `m`, na ordem da fila, e se cada um está sem parte feita.
fn abertos(p: &Plano, m: MateriaId) -> Vec<(AssuntoId, bool)> {
    let feita = |id, parte| p.feitas.iter().any(|t| (t.assunto, t.parte) == (id, parte));
    p.filas
        .get(&m)
        .into_iter()
        .flatten()
        .filter(|a| (1..=a.blocos).any(|parte| !feita(a.id, parte)))
        .map(|a| (a.id, !p.feitas.iter().any(|t| t.assunto == a.id)))
        .collect()
}

fn lugar(p: &Plano, m: MateriaId, n: usize, menos: Option<AssuntoId>) -> Lugar {
    let vizinhos: Vec<AssuntoId> = abertos(p, m)
        .into_iter()
        .map(|(id, _)| id)
        .filter(|id| Some(*id) != menos)
        .collect();
    match n % (vizinhos.len() + 2) {
        0 => Lugar::Comeco,
        1 => Lugar::Fim,
        i => Lugar::DepoisDe(vizinhos[i - 2]),
    }
}

/// Um assunto aberto sem parte feita; três em cada quatro vezes, da matéria repetida hoje.
fn solto(p: &Plano, s: &Sorteio, n: usize) -> Option<(AssuntoId, MateriaId)> {
    let da_repetida = s.repetida.filter(|_| !n.is_multiple_of(4)).map(|(m, _)| m);
    let soltos: Vec<_> = p
        .filas
        .keys()
        .flat_map(|m| {
            abertos(p, *m)
                .into_iter()
                .map(move |(id, solto)| (id, solto, *m))
        })
        .filter(|(_, solto, m)| *solto && da_repetida.is_none_or(|x| x == *m))
        .collect();
    soltos
        .get(n % soltos.len().max(1))
        .map(|(id, _, m)| (*id, *m))
}

fn outra_mudanca(
    p: &Plano,
    sorteio: &Sorteio,
    (i, j, tipo, blocos, materia): Escolha,
) -> Option<MudancaNaFila> {
    let materia = MateriaId(materia);
    Some(match tipo {
        0 => MudancaNaFila::Criar {
            dados: dados("Novo", materia, blocos),
            lugar: lugar(p, materia, j, None),
        },
        1 => importar(materia, "A\nB\nC", blocos, lugar(p, materia, j, None)),
        2 => MudancaNaFila::Apagar {
            assunto: solto(p, sorteio, i)?.0,
        },
        3 => {
            let (assunto, _) = solto(p, sorteio, i)?;
            MudancaNaFila::Editar {
                assunto,
                dados: dados("Editado", materia, blocos),
                lugar: Some(lugar(p, materia, j, Some(assunto))),
            }
        }
        // qualquer um, com parte feita ou não: só os blocos
        _ => {
            let todos: Vec<_> = p.filas.values().flatten().collect();
            let a = todos.get(i % todos.len().max(1))?;
            MudancaNaFila::Editar {
                assunto: a.id,
                dados: dados("Editado", a.materia, blocos),
                lugar: None,
            }
        }
    })
}

/// As feitas de hoje, cada uma no bloco para o qual foi planejada; a que o começo do dia não
/// punha hoje fica de fora.
fn feitas_planejadas(p: &Plano, hoje: Date) -> Vec<Tarefa> {
    let mut comeco = p.clone();
    comeco.feitas.retain(|t| t.dia < hoje);
    let mut tarefas = motor::encaixar(&comeco, hoje).tarefas;
    tarefas.retain(|t| t.dia == hoje && feita_em_algum_dia(p, t));
    tarefas
}

fn feita_em_algum_dia(p: &Plano, t: &Tarefa) -> bool {
    p.feitas
        .iter()
        .any(|f| (f.assunto, f.parte) == (t.assunto, t.parte))
}

/// As células (bloco, matéria) de hoje que tinham tarefa: a aberta e a feita, esta no bloco para
/// o qual foi planejada. Sem as abertas do assunto `menos`.
fn ocupadas(p: &Plano, hoje: Date, menos: Option<AssuntoId>) -> BTreeSet<(u8, MateriaId)> {
    let abertas = motor::encaixar(p, hoje)
        .tarefas
        .into_iter()
        .filter(|t| t.dia == hoje && !feita_em_algum_dia(p, t) && Some(t.assunto) != menos);
    feitas_planejadas(p, hoje)
        .into_iter()
        .chain(abertas)
        .filter_map(|t| Some((t.bloco, materia_de(p, t.assunto)?)))
        .collect()
}

/// O limite escrito em `fila::fora_do_caminho`: a matéria ocupa o dia inteiro, nenhuma feita ou
/// presa dela ocupa bloco hoje, e há uma feita hoje que não era de hoje.
fn sem_bloco_para_a_adiantada(p: &Plano, m: MateriaId, agora: DateTime) -> bool {
    let hoje = agora.date();
    let da_materia = |id| materia_de(p, id) == Some(m);
    let o_dia_todo = semana(p, hoje, agora)
        .dias
        .iter()
        .filter(|d| d.dia == hoje)
        .flat_map(|d| &d.celulas)
        .all(|c| c.conteudo == Conteudo::Materia(m));
    o_dia_todo
        && p.feitas
            .iter()
            .any(|t| t.dia == hoje && da_materia(t.assunto))
        && !feitas_planejadas(p, hoje)
            .iter()
            .any(|t| da_materia(t.assunto))
        && !p
            .agendadas
            .iter()
            .any(|a| a.dia == hoje && da_materia(a.assunto))
}

fn ordem(p: &Plano, m: MateriaId) -> Vec<AssuntoId> {
    abertos(p, m).into_iter().map(|(id, _)| id).collect()
}

/// A ordem dos abertos com `assunto` posto em `lugar`.
fn ordem_esperada(p: &Plano, m: MateriaId, assunto: AssuntoId, lugar: Lugar) -> Vec<AssuntoId> {
    let mut ordem = ordem(p, m);
    ordem.retain(|id| *id != assunto);
    let i = match lugar {
        Lugar::Comeco => 0,
        Lugar::Fim => ordem.len(),
        Lugar::DepoisDe(v) => ordem.iter().position(|id| *id == v).map_or(0, |i| i + 1),
    };
    ordem.insert(i, assunto);
    ordem
}

/// O que vale para toda mudança; devolve o plano depois, ou `None` se ela foi recusada por um
/// motivo que o plano explica.
fn conferir(p: &Plano, m: &MudancaNaFila, agora: DateTime) -> Result<Option<Plano>, TestCaseError> {
    let pendente = ontem::ficou_de_ontem(p, agora);
    let ops = match mudar(p, m, agora) {
        Ok((ops, _)) => ops,
        // o sorteio nunca edita para o mesmo nome; mover para onde já está não muda nada
        Err(Erro::LoteVazio) => {
            let MudancaNaFila::Mover { assunto, lugar } = m else {
                return Err(TestCaseError::fail("só mover pode não mudar nada"));
            };
            let materia = materia_de(p, *assunto).ok_or_else(|| TestCaseError::fail("sumiu"))?;
            prop_assert_eq!(
                ordem_esperada(p, materia, *assunto, *lugar),
                ordem(p, materia)
            );
            return Ok(None);
        }
        Err(Erro::OntemSemResposta) => {
            prop_assert!(pendente.is_some(), "recusou sem ter o que perguntar");
            return Ok(None);
        }
        Err(Erro::BlocosAbaixoDoFeito(n)) => {
            let MudancaNaFila::Editar { assunto, dados, .. } = m else {
                return Err(TestCaseError::fail("não é edição"));
            };
            let ultima = p
                .feitas
                .iter()
                .filter(|t| t.assunto == *assunto)
                .map(|t| t.parte)
                .max();
            prop_assert_eq!(ultima, Some(n));
            prop_assert!(dados.blocos < n);
            return Ok(None);
        }
        Err(e) => return Err(TestCaseError::fail(format!("{e:?}"))),
    };
    let q = aplicar(p, &ops).map_err(|e| TestCaseError::fail(format!("{e:?}")))?;
    prop_assert_eq!(&q.feitas, &p.feitas);
    prop_assert!(sem_presa_orfa(&q));
    if pendente.is_some() {
        let perguntas = |x: Option<ontem::FicouDeOntem>| {
            x.map(|f| f.tarefas.iter().map(|a| a.tarefa).collect::<Vec<_>>())
        };
        prop_assert_eq!(
            perguntas(ontem::ficou_de_ontem(&q, agora)),
            perguntas(pendente)
        );
    } else {
        prop_assert_eq!(ontem::ficou_de_ontem(&q, agora), None);
    }
    Ok(Some(q))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(700))]

    #[test]
    fn fila_e_dia_em_andamento(s in sorteio(), (i, j, ..) in escolha()) {
        let (p, agora) = s.montar().map_err(|e| TestCaseError::fail(e.to_string()))?;
        let Some((assunto, materia)) = solto(&p, &s, i) else { return Ok(()) };
        let lugar = lugar(&p, materia, j, Some(assunto));
        let m = MudancaNaFila::Mover { assunto, lugar };
        if let Some(q) = conferir(&p, &m, agora)? {
            prop_assert_eq!(ordem(&q, materia), ordem_esperada(&p, materia, assunto, lugar));
            prop_assert_eq!(comecadas(&q, agora), comecadas(&p, agora));
            let mut antes = motor::encaixar(&p, agora.date()).previsao;
            let mut fica = motor::encaixar(&q, agora.date()).previsao;
            // a previsão só conta a presa adiante quando a fila não tem mais nada: se tudo o que
            // resta fica preso nos blocos de agora, ela passa de hoje para o dia da presa
            let adiante = p.agendadas.iter().any(|a| {
                a.dia > agora.date() && materia_de(&p, a.assunto) == Some(materia)
            });
            let so_hoje = adiante && antes.get(&materia) == Some(&agora.date());
            if so_hoje || sem_bloco_para_a_adiantada(&p, materia, agora) {
                // na exceção a data pode passar para depois, nunca para antes
                prop_assert!(fica.remove(&materia) >= antes.remove(&materia));
            }
            prop_assert_eq!(fica, antes);
        }
    }

    #[test]
    fn outras_mudancas_e_dia_em_andamento(s in sorteio(), e in escolha()) {
        let (p, agora) = s.montar().map_err(|e| TestCaseError::fail(e.to_string()))?;
        let Some(m) = outra_mudanca(&p, &s, e) else { return Ok(()) };
        let mexido = match &m {
            MudancaNaFila::Editar { assunto, .. } | MudancaNaFila::Apagar { assunto } => Some(*assunto),
            _ => None,
        };
        if let Some(q) = conferir(&p, &m, agora)? {
            let (antes, fica) = (comecadas(&p, agora), comecadas(&q, agora));
            let ocupadas = ocupadas(&p, agora.date(), mexido);
            for t in antes.difference(&fica) {
                prop_assert_eq!(Some(t.1), mexido, "{:?} sumiu com {:?}", t, m);
            }
            for t in fica.difference(&antes).filter(|t| Some(t.1) != mexido) {
                let materia = materia_de(&q, t.1).ok_or_else(|| TestCaseError::fail("sem matéria"))?;
                prop_assert!(!ocupadas.contains(&(t.0, materia)), "{:?} apareceu com {:?}", t, m);
            }
        }
    }
}
