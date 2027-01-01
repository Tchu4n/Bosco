//! "Estudar neste dia" (Plano 8). O plano é o de `semana.json`, de 2027-01-04 em diante: Manhã
//! 06:00–10:50, Tarde 14:00–16:30 e Noite 19:00–21:00; domingo é livre. Matemática toda manhã de
//! segunda a sábado; Física na segunda à tarde, na quarta à noite e no sábado à tarde. Cada
//! matéria tem os assuntos N001, N002... em ordem.

#[allow(dead_code)] // o sorteio de um dia só, de `comum`, não serve aqui
mod comum;

use std::error::Error;

use bosco_nucleo::banco::{Banco, Erro};
use bosco_nucleo::dia_livre::{self, DiaLivre, Escolha, EstadoDoBloco};
use bosco_nucleo::horarios::{self, BlocoPedido, PedidoDeHorarios, ValeDesde};
use bosco_nucleo::modelo::{Agendada, AssuntoId, Bloco, Linha, MateriaId, Plano, Tarefa, TipoDia};
use bosco_nucleo::motor::{self, EstadoTarefa, EventoRelevante};
use bosco_nucleo::operacoes::{self, Autor, Operacao};
use bosco_nucleo::semana::{self, Alcance, MudancaNaSemana, Troca};
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, date, time};

use comum::{QUI, SEG, aplicar, plano};

type R = Result<(), Box<dyn Error>>;

const MAT: MateriaId = MateriaId(1);
const FIS: MateriaId = MateriaId(2);

const SAB: Date = date(2027, 1, 9);
const DOM: Date = date(2027, 1, 10);
/// O domingo da semana seguinte, para olhar da segunda-feira, 11 de janeiro.
const DOM_17: Date = date(2027, 1, 17);
const SEGUNDA_11: DateTime = date(2027, 1, 11).at(5, 0, 0, 0);

fn poe(bloco: u8, assunto: u32) -> Escolha {
    Escolha {
        bloco,
        assunto: Some(AssuntoId(assunto)),
    }
}

fn tira(bloco: u8) -> Escolha {
    Escolha {
        bloco,
        assunto: None,
    }
}

fn presa(assunto: u32, dia: Date, bloco: u8, minutos: u16) -> Operacao {
    Operacao::Agendar(Agendada {
        assunto: AssuntoId(assunto),
        parte: 1,
        dia,
        bloco,
        minutos,
    })
}

/// O domingo, 10 de janeiro, às 15h, com o sábado respondido.
fn domingo_a_tarde() -> Result<(Plano, DateTime), Box<dyn Error>> {
    Ok((plano(200, Some(SAB))?, DOM.at(15, 0, 0, 0)))
}

/// O plano visto de `SEGUNDA_11`, com `ops` por cima.
fn na_segunda_11(ops: &[Operacao]) -> Result<Plano, Box<dyn Error>> {
    Ok(aplicar(&plano(200, Some(DOM))?, ops)?)
}

fn com_dois_blocos(mut p: Plano, assuntos: &[u32]) -> Plano {
    for a in p.filas.values_mut().flatten() {
        if assuntos.contains(&a.id.0) {
            a.blocos = 2;
        }
    }
    p
}

fn estados(d: &DiaLivre) -> Vec<EstadoDoBloco> {
    d.blocos.iter().map(|b| b.estado).collect()
}

/// (assunto, parte) em cada bloco.
fn no_dia(d: &DiaLivre) -> Vec<Vec<(u32, u8)>> {
    let partes = |b: &dia_livre::BlocoDoDiaLivre| {
        let tarefas = b.tarefas.iter();
        tarefas.map(|t| (t.assunto.0, t.parte)).collect()
    };
    d.blocos.iter().map(partes).collect()
}

/// (assunto, parte, o dia em que está) do que a matéria oferece.
fn ofertas(d: &DiaLivre, materia: MateriaId) -> Vec<(u32, u8, Option<Date>)> {
    let da_materia = d.materias.iter().filter(|m| m.materia == materia);
    let assuntos = da_materia.flat_map(|m| &m.assuntos);
    assuntos.map(|a| (a.assunto.0, a.parte, a.quando)).collect()
}

fn oferece(d: &DiaLivre, materia: MateriaId, assunto: u32) -> bool {
    ofertas(d, materia).iter().any(|o| o.0 == assunto)
}

/// O erro como texto: `Erro` não se compara.
fn erro<T>(r: Result<T, Erro>) -> String {
    r.map_or_else(|e| format!("{e:?}"), |_| "abre".into())
}

/// O dia livre em andamento, com Matemática na Tarde e Física na Noite.
fn com_duas() -> Result<(Plano, DateTime), Box<dyn Error>> {
    let (p, agora) = domingo_a_tarde()?;
    let (ops, _) = dia_livre::mudar(&p, DOM, &[poe(1, 1001), poe(2, 2001)], agora)?;
    Ok((aplicar(&p, &ops)?, agora))
}

#[test]
fn hoje_a_tarde() -> R {
    use EstadoDoBloco::{Aberto, JaAcabou};
    let (p, agora) = domingo_a_tarde()?;
    let vazio = dia_livre::ler(&p, DOM, &[], agora)?;
    assert_eq!(estados(&vazio), [JaAcabou, Aberto, Aberto]);
    assert_eq!(no_dia(&vazio), [[], [], []] as [[(u32, u8); 0]; 3]);
    assert_eq!(vazio.evento, EventoRelevante::RetaFinal);
    assert!(!vazio.muda && vazio.efeitos.is_empty() && vazio.cairam.is_empty());
    let seg = date(2027, 1, 11);
    assert_eq!(ofertas(&vazio, MAT)[0], (1001, 1, Some(seg)));
    assert_eq!(ofertas(&vazio, FIS)[0], (2001, 1, Some(seg)));

    let escolhas = [poe(1, 1001), poe(2, 2001)];
    let d = dia_livre::ler(&p, DOM, &escolhas, agora)?;
    assert!(d.muda);
    assert_eq!(no_dia(&d), [vec![], vec![(1001, 1)], vec![(2001, 1)]]);
    assert!(!oferece(&d, MAT, 1001) && oferece(&d, MAT, 1002));
    let efeitos: Vec<_> = d
        .efeitos
        .iter()
        .map(|e| (e.materia, e.antes, e.termina))
        .collect();
    let (mat, fis) = (date(2027, 11, 19), date(2028, 11, 20));
    assert_eq!(
        efeitos,
        [
            (MAT, Some(mat), Some(date(2027, 11, 18))),
            (FIS, Some(fis), Some(date(2028, 11, 18))),
        ]
    );

    let (ops, gravado) = dia_livre::mudar(&p, DOM, &escolhas, agora)?;
    assert_eq!(gravado, d.efeitos);
    let q = aplicar(&p, &ops)?;
    let presas: Vec<_> = q.agendadas.iter().map(|a| (a.bloco, a.minutos)).collect();
    assert_eq!(presas, [(1, 150), (2, 120)]);
    let hoje: Vec<_> = motor::hoje(&q, agora)
        .blocos
        .iter()
        .flat_map(|b| &b.tarefas)
        .map(|t| (t.assunto.0, t.estado))
        .collect();
    assert_eq!(
        hoje,
        [(1001, EstadoTarefa::Atual), (2001, EstadoTarefa::Pendente)]
    );
    Ok(())
}

#[test]
fn reabrir() -> R {
    use EstadoDoBloco::{Aberto, JaAcabou, Travado};
    let (p, agora) = com_duas()?;
    let d = dia_livre::ler(&p, DOM, &[], agora)?;
    assert_eq!(estados(&d), [JaAcabou, Travado, Aberto]);
    assert_eq!(no_dia(&d), [vec![], vec![(1001, 1)], vec![(2001, 1)]]);
    let (ops, efeitos) = dia_livre::mudar(&p, DOM, &[tira(2)], agora)?;
    assert_eq!(efeitos.len(), 1);
    assert_eq!(
        (efeitos[0].materia, efeitos[0].termina),
        (FIS, Some(date(2028, 11, 20)))
    );
    assert_eq!(aplicar(&p, &ops)?.agendadas.len(), 1);
    let nao_vale = |e: &[Escolha]| erro(dia_livre::mudar(&p, DOM, e, agora));
    assert_eq!(nao_vale(&[tira(1)]), "EscolhaNaoVale(1)");
    assert_eq!(nao_vale(&[]), "LoteVazio");
    Ok(())
}

#[test]
fn bloco_acabado_recusa() -> R {
    let (p, agora) = domingo_a_tarde()?;
    let r = dia_livre::mudar(&p, DOM, &[poe(0, 1001)], agora);
    assert_eq!(erro(r), "BlocoJaAcabou(0)");
    Ok(())
}

/// No minuto em que a Tarde acaba ela já não recebe; um minuto antes, ainda recebe.
#[test]
fn bloco_acaba_no_minuto_do_fim() -> R {
    use EstadoDoBloco::{Aberto, JaAcabou};
    let (p, agora) = domingo_a_tarde()?;
    let fim = dia_livre::ler(&p, DOM, &[], agora)?.blocos[1].bloco.fim;
    let no_fim = DOM.to_datetime(fim);
    let antes = no_fim.checked_sub(1.minute())?;
    let estado = |agora| Ok::<_, Erro>(estados(&dia_livre::ler(&p, DOM, &[], agora)?));
    assert_eq!(estado(antes)?, [JaAcabou, Aberto, Aberto]);
    assert_eq!(estado(no_fim)?, [JaAcabou, JaAcabou, Aberto]);
    let r = dia_livre::mudar(&p, DOM, &[poe(1, 1001)], no_fim);
    assert_eq!(erro(r), "BlocoJaAcabou(1)");
    Ok(())
}

/// À noite, com tudo acabado, a janela ainda abre: quem apaga o item do menu é a tela.
#[test]
fn todos_os_blocos_acabados() -> R {
    let (p, _) = domingo_a_tarde()?;
    let d = dia_livre::ler(&p, DOM, &[], DOM.at(22, 0, 0, 0))?;
    assert_eq!(estados(&d), [EstadoDoBloco::JaAcabou; 3]);
    Ok(())
}

#[test]
fn so_dia_livre_abre() -> R {
    let p = plano(200, None)?;
    let agora = SEG.at(5, 0, 0, 0);
    let abre = |p: &Plano, dia| erro(dia_livre::ler(p, dia, &[], agora));
    let nao = |dia: Date| format!("{:?}", Erro::DiaNaoTrocavel(dia));
    assert_eq!(abre(&p, DOM), "abre");
    let (na_reta, depois) = (date(2027, 10, 31), date(2027, 11, 14));
    for dia in [SEG, na_reta, depois] {
        assert_eq!(abre(&p, dia), nao(dia));
    }
    let passado = dia_livre::ler(&p, DOM, &[], date(2027, 1, 12).at(5, 0, 0, 0));
    assert_eq!(erro(passado), format!("{:?}", Erro::DiaPassado(DOM)));
    let com = |m: &MudancaNaSemana| -> Result<Plano, Erro> {
        aplicar(&p, &semana::mudar(&p, m, agora)?.0)
    };
    for tipo in [TipoDia::Folga, TipoDia::Simulado] {
        let especial = com(&MudancaNaSemana::TipoDoDia { dia: DOM, tipo })?;
        assert_eq!(abre(&especial, DOM), nao(DOM), "{tipo:?}");
    }
    let quinta = date(2027, 1, 7);
    let trocou = com(&MudancaNaSemana::Troca {
        troca: Troca::Dias { a: quinta, b: DOM },
        alcance: Alcance::SoEstaSemana,
    })?;
    assert_eq!(abre(&trocou, quinta), "abre");
    assert_eq!(abre(&trocou, DOM), nao(DOM));
    Ok(())
}

#[test]
fn parte_dois_de_dois() -> R {
    let p = na_segunda_11(&[])?;
    let com_2003 = com_dois_blocos(p.clone(), &[2003]);
    let d = dia_livre::ler(&com_2003, DOM_17, &[], SEGUNDA_11)?;
    let sabado = date(2027, 1, 16);
    let tarefas = motor::encaixar(&com_2003, SEGUNDA_11.date()).tarefas;
    let primeira = tarefas
        .iter()
        .find(|t| (t.assunto.0, t.parte) == (2003, 1))
        .ok_or("sem a parte 1")?;
    assert_eq!(primeira.dia, sabado);
    let proxima = &d.materias.iter().find(|m| m.materia == FIS).ok_or("fis")?;
    let proxima = &proxima.assuntos[0];
    assert_eq!(
        (proxima.assunto.0, proxima.parte, proxima.partes),
        (2003, 2, 2)
    );

    let com_2004 = com_dois_blocos(p, &[2003, 2004]);
    let duas = [poe(0, 2004), poe(2, 2004)];
    let d = dia_livre::ler(&com_2004, DOM_17, &duas, SEGUNDA_11)?;
    assert_eq!(no_dia(&d), [vec![(2004, 1)], vec![], vec![(2004, 2)]]);
    assert!(!oferece(&d, FIS, 2004) && d.cairam.is_empty());
    let uma = dia_livre::ler(&com_2004, DOM_17, &duas[..1], SEGUNDA_11)?;
    assert_eq!(ofertas(&uma, FIS)[1].1, 2, "a parte 2 continua oferecida");
    Ok(())
}

#[test]
fn com_a_parte_um_feita_oferece_a_dois() -> R {
    let p = com_dois_blocos(na_segunda_11(&[])?, &[2004]);
    let feita = Tarefa {
        dia: SEGUNDA_11.date(),
        bloco: 1,
        assunto: AssuntoId(2004),
        parte: 1,
    };
    let p = aplicar(&p, &[Operacao::MarcarFeita(feita.into())])?;
    let escolhas = [poe(0, 2004)];
    let d = dia_livre::ler(&p, DOM_17, &[], SEGUNDA_11)?;
    let seguinte = date(2027, 1, 18);
    assert!(ofertas(&d, FIS).contains(&(2004, 2, Some(seguinte))));
    let d = dia_livre::ler(&p, DOM_17, &escolhas, SEGUNDA_11)?;
    assert_eq!(no_dia(&d)[0], [(2004, 2)]);
    assert!(!oferece(&d, FIS, 2004));
    Ok(())
}

/// A parte 2 na Manhã e a 1 na Noite, como o "Ficou de ontem" pode deixar: sem mexer nos blocos do
/// assunto, cada uma fica no seu, com a sua duração.
#[test]
fn partes_fora_de_ordem_ficam_onde_estao() -> R {
    let p = com_dois_blocos(na_segunda_11(&[])?, &[2004]);
    let em = |parte, bloco, minutos| Agendada {
        assunto: AssuntoId(2004),
        parte,
        dia: DOM_17,
        bloco,
        minutos,
    };
    let presas = [em(2, 0, 45), em(1, 2, 75)];
    let p = aplicar(&p, &presas.map(Operacao::Agendar))?;
    let trocadas = [vec![(2004, 2)], vec![], vec![(2004, 1)]];
    for escolhas in [&[][..], &[poe(0, 2004)], &[poe(0, 2004), poe(2, 2004)]] {
        let d = dia_livre::ler(&p, DOM_17, escolhas, SEGUNDA_11)?;
        assert_eq!(no_dia(&d), trocadas);
        assert!(!d.muda, "{escolhas:?}");
        let r = dia_livre::mudar(&p, DOM_17, escolhas, SEGUNDA_11);
        assert_eq!(erro(r), "LoteVazio");
    }
    // só a Tarde
    let (ops, _) = dia_livre::mudar(&p, DOM_17, &[poe(1, 3005)], SEGUNDA_11)?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(q.agendadas.len(), 3);
    assert!(presas.iter().all(|a| q.agendadas.contains(a)));
    // com os blocos dela mudados, as partes vão em ordem
    let d = dia_livre::ler(&p, DOM_17, &[tira(0), poe(1, 2004)], SEGUNDA_11)?;
    assert_eq!(no_dia(&d), [vec![], vec![(2004, 1)], vec![(2004, 2)]]);
    Ok(())
}

/// A presa na Tarde e marcada na Noite: a Tarde está vazia, e a presa não sai com o que a pessoa
/// põe em outro bloco.
#[test]
fn presa_feita_em_outro_bloco_nao_e_solta() -> R {
    let feita = Tarefa {
        dia: DOM,
        bloco: 2,
        assunto: AssuntoId(2001),
        parte: 1,
    };
    let agora = DOM.at(5, 0, 0, 0);
    let lote = [presa(2001, DOM, 1, 0), Operacao::MarcarFeita(feita.into())];
    let p = aplicar(&plano(200, Some(SAB))?, &lote)?;
    let d = dia_livre::ler(&p, DOM, &[], agora)?;
    assert!(!d.muda);
    assert_eq!(no_dia(&d), [vec![], vec![], vec![(2001, 1)]]);
    let (ops, _) = dia_livre::mudar(&p, DOM, &[poe(0, 1001)], agora)?;
    let q = aplicar(&p, &ops)?;
    assert_eq!(q.agendadas.len(), 2);
    assert!(q.agendadas.contains(&p.agendadas[0]) && q.feitas == p.feitas);
    Ok(())
}

/// A quinta que ficou livre por uma troca, com um bloco novo antes da Manhã: na quinta a Tarde é a
/// posição 2, e a linha 1 da grade.
#[test]
fn livre_por_troca_com_a_linha_fora_da_posicao() -> R {
    let agora = SEG.at(5, 0, 0, 0);
    let quinta = date(2027, 1, 7);
    let p = plano(200, None)?;
    let lido = horarios::ler(&p, agora).ok_or("sem plano")?;
    let mut blocos = lido.blocos;
    blocos.push(BlocoPedido {
        linha: None,
        bloco: Bloco {
            nome: "Cedo".into(),
            inicio: time(5, 0, 0, 0),
            fim: time(6, 0, 0, 0),
        },
    });
    let pedido = PedidoDeHorarios {
        blocos,
        dias_ativos: lido.dias_ativos,
        tempo_livre_minutos_semana: lido.tempo_livre_minutos_semana,
        desde: ValeDesde::Amanha,
    };
    let p = aplicar(&p, &horarios::mudar(&p, &pedido, agora)?.0)?;
    let linhas: Vec<Linha> = p.rotinas[p.rotinas.len() - 1]
        .blocos
        .iter()
        .map(|b| b.linha)
        .collect();
    assert_eq!(linhas, [Linha(3), Linha(0), Linha(1), Linha(2)]);
    let troca = MudancaNaSemana::Troca {
        troca: Troca::Dias { a: quinta, b: DOM },
        alcance: Alcance::SoEstaSemana,
    };
    let p = aplicar(&p, &semana::mudar(&p, &troca, agora)?.0)?;

    let escolhas = [poe(0, 3002), poe(2, 3003)];
    let (ops, efeitos) = dia_livre::mudar(&p, quinta, &escolhas, agora)?;
    let d = dia_livre::ler(&p, quinta, &escolhas, agora)?;
    assert_eq!(d.efeitos, efeitos);
    let q = aplicar(&p, &ops)?;
    let gravado = dia_livre::ler(&q, quinta, &[], agora)?;
    let no_bloco: Vec<_> = gravado
        .blocos
        .iter()
        .map(|b| {
            (
                b.bloco.nome.as_str(),
                b.tarefas.first().map(|t| t.assunto.0),
            )
        })
        .collect();
    assert_eq!(
        no_bloco,
        [
            ("Cedo", Some(3002)),
            ("Manhã", None),
            ("Tarde", Some(3003)),
            ("Noite", None),
        ]
    );
    let hoje = motor::hoje(&q, quinta.at(5, 0, 0, 0));
    let no_hoje: Vec<_> = hoje
        .blocos
        .iter()
        .map(|b| (b.nome.as_str(), b.minutos_planejados))
        .collect();
    assert_eq!(no_hoje, [("Cedo", 60), ("Tarde", 150)]);
    Ok(())
}

#[test]
fn tira_e_devolve() -> R {
    let p = na_segunda_11(&[presa(2001, DOM_17, 0, 0)])?;
    let ler = |e: &[Escolha]| dia_livre::ler(&p, DOM_17, e, SEGUNDA_11);
    let tirada = ler(&[tira(0)])?;
    assert_eq!(no_dia(&tirada)[0], []);
    assert_eq!(
        ofertas(&tirada, FIS)[0],
        (2001, 1, Some(SEGUNDA_11.date())),
        "volta à fila antes do dia, e continua na lista"
    );
    let mudada = ler(&[tira(0), poe(2, 2001)])?;
    assert_eq!(no_dia(&mudada), [vec![], vec![], vec![(2001, 1)]]);
    assert!(mudada.muda && mudada.cairam.is_empty());
    let devolvida = ler(&[poe(0, 2001)])?;
    assert_eq!(no_dia(&devolvida)[0], [(2001, 1)]);
    assert!(!devolvida.muda);
    Ok(())
}

/// Com 2001 fora do dia, a fila de Física anda para trás e 2004 fica para depois dele; devolvida,
/// 2004 volta a cair antes.
#[test]
fn devolver_derruba_so_a_outra() -> R {
    let p = na_segunda_11(&[presa(2001, DOM_17, 0, 0)])?;
    let ler = |e: &[Escolha]| dia_livre::ler(&p, DOM_17, e, SEGUNDA_11);
    assert!(!oferece(&ler(&[])?, FIS, 2004));
    assert!(oferece(&ler(&[tira(0)])?, FIS, 2004));
    let com_as_duas = ler(&[tira(0), poe(2, 2004)])?;
    assert_eq!(no_dia(&com_as_duas)[2], [(2004, 1)]);
    let d = ler(&[poe(0, 2001), poe(2, 2004)])?;
    assert_eq!(d.cairam, [2]);
    assert_eq!(no_dia(&d), [vec![(2001, 1)], vec![], vec![]]);
    Ok(())
}

/// O assunto de uma parte, que já estava na Noite, também na Manhã: cai a Manhã, e não ele.
#[test]
fn a_que_ja_estava_no_dia_nao_cai() -> R {
    let p = na_segunda_11(&[presa(2001, DOM_17, 2, 0)])?;
    for escolhas in [&[poe(0, 2001)][..], &[poe(0, 2001), poe(2, 2001)]] {
        let d = dia_livre::ler(&p, DOM_17, escolhas, SEGUNDA_11)?;
        assert_eq!(d.cairam, [0], "{escolhas:?}");
        assert_eq!(no_dia(&d), [vec![], vec![], vec![(2001, 1)]]);
        assert!(!d.muda);
    }
    Ok(())
}

#[test]
fn o_nucleo_recusa_e_a_leitura_tolera() -> R {
    let (p, agora) = domingo_a_tarde()?;
    let casos: [(&[Escolha], &str, &[u8]); 4] = [
        (&[poe(0, 1001), poe(1, 2001)], "BlocoJaAcabou(0)", &[0]),
        (&[poe(1, 2001), poe(2, 9999)], "EscolhaNaoVale(2)", &[2]),
        (&[poe(1, 2001), poe(2, 2001)], "EscolhaNaoVale(2)", &[2]),
        (&[poe(1, 2001), poe(3, 1001)], "BlocoInexistente(3)", &[3]),
    ];
    for (escolhas, recusa, cairam) in casos {
        assert_eq!(erro(dia_livre::mudar(&p, DOM, escolhas, agora)), recusa);
        let d = dia_livre::ler(&p, DOM, escolhas, agora)?;
        assert_eq!(d.cairam, cairam);
        assert_eq!(
            no_dia(&d),
            [vec![], vec![(2001, 1)], vec![]],
            "a outra fica"
        );
        assert!(d.muda && !d.efeitos.is_empty());
    }
    Ok(())
}

#[test]
fn marcada_em_outro_dia() -> R {
    let (antes, depois) = (date(2027, 1, 13), date(2027, 1, 24));
    let p = na_segunda_11(&[presa(3001, antes, 1, 0), presa(3002, depois, 1, 0)])?;
    let d = dia_livre::ler(&p, DOM_17, &[], SEGUNDA_11)?;
    assert!(!oferece(&d, QUI, 3001));
    assert!(ofertas(&d, QUI).contains(&(3002, 1, Some(depois))));
    let (ops, _) = dia_livre::mudar(&p, DOM_17, &[poe(0, 3002)], SEGUNDA_11)?;
    let q = aplicar(&p, &ops)?;
    let dias: Vec<_> = q.agendadas.iter().map(|a| (a.assunto.0, a.dia)).collect();
    assert_eq!(dias, [(3001, antes), (3002, DOM_17)]);
    Ok(())
}

#[test]
fn quem_nao_termina_vem_primeiro() -> R {
    let (p, agora) = domingo_a_tarde()?;
    let d = dia_livre::ler(&p, DOM, &[], agora)?;
    let ordem: Vec<_> = d
        .materias
        .iter()
        .map(|m| (m.materia.0, m.atrasada))
        .collect();
    assert_eq!(
        ordem,
        [(1, true), (2, true), (4, true), (5, true), (3, false)]
    );
    Ok(())
}

#[test]
fn materia_apagada_nao_aparece() -> R {
    let (mut p, agora) = domingo_a_tarde()?;
    p.materias.get_mut(&FIS).ok_or("sem Física")?.apagada = Some(SAB);
    let d = dia_livre::ler(&p, DOM, &[], agora)?;
    assert!(d.materias.iter().all(|m| m.materia != FIS));
    let r = dia_livre::mudar(&p, DOM, &[poe(1, 2001)], agora);
    assert_eq!(erro(r), "EscolhaNaoVale(1)");
    Ok(())
}

/// O sábado ficou aberto, com Matemática e Física: tirar uma delas da fila mudaria a pergunta.
#[test]
fn ontem_sem_resposta() -> R {
    let p = plano(200, None)?;
    let agora = DOM.at(5, 0, 0, 0);
    for materia in [MAT, FIS] {
        let d = dia_livre::ler(&p, DOM, &[], agora)?;
        assert!(!d.ontem_sem_resposta);
        let assunto = ofertas(&d, materia)[0].0;
        let r = dia_livre::mudar(&p, DOM, &[poe(0, assunto)], agora);
        assert_eq!(erro(r), "OntemSemResposta");
        let d = dia_livre::ler(&p, DOM, &[poe(0, assunto)], agora)?;
        assert!(d.ontem_sem_resposta && d.muda);
        assert_eq!(no_dia(&d)[0], [(assunto, 1)]);
        assert!(d.cairam.is_empty() && d.efeitos.is_empty());
    }
    let (ops, _) = dia_livre::mudar(&p, DOM, &[poe(0, 3001)], agora)?;
    assert_eq!(aplicar(&p, &ops)?.dia_resolvido, None);
    Ok(())
}

#[test]
fn duracao_da_nao_mexida() -> R {
    let p = na_segunda_11(&[presa(1050, DOM_17, 1, 290)])?;
    let (ops, _) = dia_livre::mudar(&p, DOM_17, &[poe(2, 3005)], SEGUNDA_11)?;
    let q = aplicar(&p, &ops)?;
    let minutos: Vec<_> = q
        .agendadas
        .iter()
        .map(|a| (a.assunto.0, a.minutos))
        .collect();
    assert_eq!(minutos, [(1050, 290), (3005, 120)]);
    // mudada de bloco, conta o bloco novo
    let (ops, _) = dia_livre::mudar(&p, DOM_17, &[tira(1), poe(2, 1050)], SEGUNDA_11)?;
    assert_eq!(aplicar(&p, &ops)?.agendadas[0].minutos, 120);
    Ok(())
}

#[test]
fn bloco_com_duas_tarefas() -> R {
    let p = na_segunda_11(&[presa(1050, DOM_17, 1, 0), presa(1051, DOM_17, 1, 0)])?;
    let d = dia_livre::ler(&p, DOM_17, &[], SEGUNDA_11)?;
    assert_eq!(d.blocos[1].estado, EstadoDoBloco::Travado);
    assert_eq!(no_dia(&d)[1], [(1050, 1), (1051, 1)]);
    let r = dia_livre::mudar(&p, DOM_17, &[tira(1)], SEGUNDA_11);
    assert_eq!(erro(r), "EscolhaNaoVale(1)");
    Ok(())
}

#[test]
fn desfazer_devolve_identico() -> R {
    // antes de a Tarde começar, e com ela em andamento
    desfeito_as(13)?;
    desfeito_as(15)
}

fn desfeito_as(hora: i8) -> R {
    let (p, agora) = (plano(200, Some(SAB))?, DOM.at(hora, 0, 0, 0));
    let pasta = std::env::temp_dir().join(format!("bosco-dia-livre-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta)?;
    let mut b = Banco::abrir(&pasta.join("bosco.db"))?;
    b.importar(Autor::Pessoa, p)?;
    let antes = b.estado().clone();
    let gravar = |b: &mut Banco| {
        b.aplicar_montando(Autor::Pessoa, |p| {
            Ok(dia_livre::mudar(p, DOM, &[poe(1, 1001), poe(2, 2001)], agora)?.0)
        })
    };
    gravar(&mut b)?;
    assert_ne!(b.estado(), &antes);
    b.desfazer()?;
    assert_eq!(b.estado(), &antes);

    let lote = gravar(&mut b)?;
    // para a linha não ser a mais nova, que é o Desfazer de sempre
    b.aplicar_montando(Autor::Pessoa, |p| {
        Ok(vec![Operacao::DefinirDiaResolvido(p.dia_resolvido)])
    })?;
    b.desfazer_lote(lote, agora)?;
    assert_eq!(b.estado(), &antes);
    drop(b);
    std::fs::remove_dir_all(&pasta)?;
    Ok(())
}

/// D7: hoje dourado que ganha tarefa continua dourado; tirar a última aberta não doura.
#[test]
fn dourado_fica() -> R {
    let (p, agora) = domingo_a_tarde()?;
    let dourado = aplicar(&p, &[Operacao::MarcarDiaCompleto(DOM)])?;
    let (ops, _) = dia_livre::mudar(&dourado, DOM, &[poe(2, 2001)], agora)?;
    assert!(motor::hoje(&aplicar(&dourado, &ops)?, agora).dia_completo);

    // a da Tarde feita e a da Noite aberta
    let (p, agora) = com_duas()?;
    let tarefa = Tarefa {
        dia: DOM,
        bloco: 1,
        assunto: AssuntoId(1001),
        parte: 1,
    };
    let p = aplicar(&p, &operacoes::marcar_feita(&p, tarefa, agora))?;
    let (ops, _) = dia_livre::mudar(&p, DOM, &[tira(2)], agora)?;
    let hoje = motor::hoje(&aplicar(&p, &ops)?, agora);
    assert!(hoje.tudo_feito() && !hoje.dia_completo);
    Ok(())
}
