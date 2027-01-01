//! As rotinas com data (Plano 7): cada dia usa os blocos, os dias de estudo e o tempo livre da
//! rotina que vale nele, e a linha da grade vira a posição do bloco naquele dia.

use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, Bloco, BlocoDaRotina, Conteudo, Linha, MateriaId, MudancaNaGrade,
    Plano, RotinaDoPlano, Tarefa,
};
use bosco_nucleo::motor::{self, EstadoTarefa};
use bosco_nucleo::ontem;
use bosco_nucleo::operacoes::{self, Operacao};
use bosco_nucleo::rotina::{self, LugarNaGrade, MudancaNaRotina};
use bosco_nucleo::semana::{Alcance, CelulaDaSemana, MudancaNaSemana, Troca, mudar, semana};
use jiff::ToSpan;
use jiff::civil::{Date, Time, Weekday, date, time};

type R = Result<(), Box<dyn Error>>;

const SEG: Date = date(2027, 1, 4);
const QUA: Date = date(2027, 1, 6);
const QUI: Date = date(2027, 1, 7);
const SEX: Date = date(2027, 1, 8);
const SAB: Date = date(2027, 1, 9);
const BIO: Conteudo = Conteudo::Materia(MateriaId(4));
const QUIMICA: Conteudo = Conteudo::Materia(MateriaId(3));

fn plano() -> Result<Plano, Box<dyn Error>> {
    Ok(serde_json::from_str(include_str!("fixtures/semana.json"))?)
}

fn bloco(linha: u8, nome: &str, inicio: Time, fim: Time) -> BlocoDaRotina {
    BlocoDaRotina {
        linha: Linha(linha),
        bloco: Bloco {
            nome: nome.into(),
            inicio,
            fim,
        },
        cortado: None,
    }
}

fn manha() -> BlocoDaRotina {
    bloco(0, "Manhã", time(6, 0, 0, 0), time(10, 50, 0, 0))
}

fn tarde() -> BlocoDaRotina {
    bloco(1, "Tarde", time(14, 0, 0, 0), time(16, 30, 0, 0))
}

fn noite() -> BlocoDaRotina {
    bloco(2, "Noite", time(19, 0, 0, 0), time(21, 0, 0, 0))
}

/// O lote que põe a rotina do começo e, de `desde` em diante, a de `blocos`.
fn rotinas(p: &Plano, desde: Date, blocos: Vec<BlocoDaRotina>) -> Vec<RotinaDoPlano> {
    let com = |desde, blocos| RotinaDoPlano {
        desde,
        blocos,
        dias_ativos: p.dias_ativos.clone(),
        tempo_livre_minutos_semana: p.tempo_livre_minutos_semana,
    };
    vec![
        com(p.inicio, vec![manha(), tarde(), noite()]),
        com(desde, blocos),
    ]
}

/// O plano com a operação; confere que desfazer volta ao idêntico.
fn definir(p: &Plano, rotinas: Vec<RotinaDoPlano>) -> Result<Plano, Erro> {
    let op = Operacao::DefinirRotinas(rotinas);
    op.validar(p)?;
    let mut q = p.clone();
    op.aplicar(&mut q)?;
    let mut volta = q.clone();
    op.inversa(p).aplicar(&mut volta)?;
    assert_eq!(&volta, p, "desfazer");
    Ok(q)
}

fn com_rotina(p: &Plano, desde: Date, blocos: Vec<BlocoDaRotina>) -> Result<Plano, Erro> {
    definir(p, rotinas(p, desde, blocos))
}

/// O nome e o horário de cada bloco que o Hoje de `dia` mostra.
fn blocos_de(p: &Plano, dia: Date) -> Vec<(String, Time, Time)> {
    let blocos = motor::hoje(p, dia.at(0, 0, 0, 0)).blocos;
    blocos
        .into_iter()
        .map(|b| (b.nome, b.inicio, b.fim))
        .collect()
}

/// As células de `dia` na Semana vista na segunda, às 5:00.
fn celulas(p: &Plano, dia: Date) -> Result<Vec<CelulaDaSemana>, Box<dyn Error>> {
    let mut dias = semana(p, dia, SEG.at(5, 0, 0, 0)).dias.into_iter();
    Ok(dias.find(|d| d.dia == dia).ok_or("sem o dia")?.celulas)
}

fn assuntos(c: &CelulaDaSemana) -> Vec<AssuntoId> {
    c.tarefas.iter().map(|t| t.tarefa.assunto).collect()
}

/// Cada bloco de antes está na posição `onde` em `p`, com o conteúdo e os assuntos que tinha, e o
/// bloco novo está Livre, por três semanas a partir de quinta.
fn so_mudou_de_posicao(antes: &Plano, p: &Plano, onde: [usize; 3], novo: usize) -> R {
    for dia in QUI.series(1.day()).take(21) {
        let (era, ficou) = (celulas(antes, dia)?, celulas(p, dia)?);
        assert_eq!(ficou.len(), 4, "{dia}");
        for (c, i) in era.iter().zip(onde) {
            assert_eq!(ficou[i].conteudo, c.conteudo, "{dia} {i}");
            assert_eq!(assuntos(&ficou[i]), assuntos(c), "{dia} {i}");
            assert_eq!(ficou[i].tempo_livre, c.tempo_livre, "{dia} {i}");
        }
        assert_eq!(ficou[novo].conteudo, Conteudo::Livre, "{dia}");
        assert!(ficou[novo].tarefas.is_empty(), "{dia}");
        assert!(!ficou[novo].tempo_livre, "{dia}");
    }
    let hoje = SEG.at(5, 0, 0, 0).date();
    assert_eq!(
        motor::encaixar(antes, hoje).previsao,
        motor::encaixar(p, hoje).previsao
    );
    Ok(())
}

#[test]
fn quarta_muda_quinta_vale() -> R {
    let antes = plano()?;
    let nova = vec![
        bloco(0, "Manhã", time(7, 0, 0, 0), time(9, 0, 0, 0)),
        bloco(2, "Noite", time(20, 0, 0, 0), time(22, 0, 0, 0)),
    ];
    let novos: Vec<_> = nova
        .iter()
        .map(|b| (b.bloco.nome.clone(), b.bloco.inicio, b.bloco.fim))
        .collect();
    let p = com_rotina(&antes, QUI, nova)?;
    for dia in SEG.series(1.day()).take(3) {
        assert_eq!(blocos_de(&p, dia), blocos_de(&antes, dia), "{dia}");
        assert_eq!(celulas(&p, dia)?.len(), 3, "{dia}");
    }
    for dia in QUI.series(1.day()).take(10) {
        if dia.weekday() != Weekday::Sunday {
            assert_eq!(blocos_de(&p, dia), novos, "{dia}");
        }
        assert_eq!(celulas(&p, dia)?.len(), 2, "{dia}");
    }
    // na quinta, a Noite (Humanas) é a segunda do dia
    assert_eq!(
        celulas(&p, QUI)?[1].conteudo,
        Conteudo::Materia(MateriaId(5))
    );
    Ok(())
}

/// Os dias de estudo também são os da rotina do dia.
#[test]
fn dias_de_estudo_da_rotina_do_dia() -> R {
    let antes = plano()?;
    let mut rs = rotinas(&antes, QUI, vec![manha(), tarde(), noite()]);
    rs[1].dias_ativos = vec![Weekday::Monday, Weekday::Sunday];
    let p = definir(&antes, rs)?;
    let estudo: Vec<bool> = semana(&p, SEG, SEG.at(5, 0, 0, 0))
        .dias
        .iter()
        .map(|d| d.de_estudo)
        .collect();
    assert_eq!(estudo, [true, true, true, false, false, false, true]);
    Ok(())
}

#[test]
fn bloco_antes_da_manha() -> R {
    let mut antes = plano()?;
    // a Tarde do sábado é o tempo livre da semana
    antes.tempo_livre_minutos_semana = 150;
    antes.dia_resolvido = Some(QUA);
    let madrugada = bloco(3, "Madrugada", time(5, 0, 0, 0), time(5, 50, 0, 0));
    let p = com_rotina(&antes, QUI, vec![madrugada, manha(), tarde(), noite()])?;
    so_mudou_de_posicao(&antes, &p, [1, 2, 3], 0)?;
    // nasceu livre na grade: na sexta, antes de ela começar, o próximo tempo livre é o do sábado
    let agora = SEX.at(4, 0, 0, 0);
    let era = ontem::ficou_de_ontem(&antes, agora).ok_or("nada aberto")?;
    assert_eq!(era.tempo_livre, Some((SAB, 1)));
    let ficou = ontem::ficou_de_ontem(&p, agora).ok_or("nada aberto")?;
    assert_eq!(ficou.tempo_livre, Some((SAB, 2)));
    let minutos = |f: &ontem::FicouDeOntem| -> Vec<(AssuntoId, u16)> {
        let tarefas = f.tarefas.iter();
        tarefas.map(|t| (t.tarefa.assunto, t.minutos)).collect()
    };
    assert_eq!(minutos(&ficou), minutos(&era));
    Ok(())
}

#[test]
fn bloco_entre_manha_e_tarde() -> R {
    let antes = plano()?;
    let meio = bloco(3, "Meio-dia", time(11, 0, 0, 0), time(12, 0, 0, 0));
    let p = com_rotina(&antes, QUI, vec![manha(), meio, tarde(), noite()])?;
    so_mudou_de_posicao(&antes, &p, [0, 2, 3], 1)?;

    let agora = QUI.at(5, 0, 0, 0);
    let hoje = motor::hoje(&p, agora);
    let nomes: Vec<&str> = hoje.blocos.iter().map(|b| b.nome.as_str()).collect();
    assert_eq!(nomes, ["Manhã", "Meio-dia", "Tarde", "Noite"]);
    let era = motor::hoje(&antes, agora);
    for (i, b) in [0, 2, 3].into_iter().zip(&era.blocos) {
        let tarefas = |b: &motor::BlocoDoDia| -> Vec<(AssuntoId, u16)> {
            b.tarefas.iter().map(|t| (t.assunto, t.minutos)).collect()
        };
        assert_eq!(tarefas(&hoje.blocos[i]), tarefas(b));
        assert_eq!(hoje.blocos[i].minutos_planejados, b.minutos_planejados);
    }

    let lida = rotina::ler(&p, agora).ok_or("sem rotina")?;
    assert_eq!(lida.blocos, ["Manhã", "Meio-dia", "Tarde", "Noite"]);
    assert!(lida.celulas.iter().all(|c| c.bloco < 4));
    for (dia, b, conteudo) in rotina::tabela(&antes) {
        let onde = if b == 0 { 0 } else { b + 1 };
        let c = lida
            .celulas
            .iter()
            .find(|c| (c.dia, c.bloco) == (dia, onde));
        assert_eq!(c.map(|c| &c.conteudo), Some(&conteudo), "{dia:?} {b}");
    }

    // o que a pessoa troca vai para a linha do bloco que a tela mostra naquela posição
    let na_grade = MudancaNaRotina::Grade {
        celulas: vec![LugarNaGrade {
            dia: Weekday::Thursday,
            bloco: 1,
        }],
        conteudo: QUIMICA,
    };
    let (ops, efeito) = rotina::mudar(&p, &na_grade, agora)?;
    assert_eq!(efeito.desde, Some(QUI));
    assert_eq!(linhas_postas(&ops), [Linha(3)]);
    // nesta segunda o bloco ainda não existe: vale da outra em diante
    let na_segunda = MudancaNaRotina::Grade {
        celulas: vec![LugarNaGrade {
            dia: Weekday::Monday,
            bloco: 1,
        }],
        conteudo: QUIMICA,
    };
    let (_, efeito) = rotina::mudar(&p, &na_segunda, SEG.at(5, 0, 0, 0))?;
    assert_eq!(efeito.desde, Some(SEG.checked_add(1.week())?));
    let na_semana = MudancaNaSemana::Troca {
        troca: Troca::Celula {
            dia: SEX,
            bloco: 2,
            conteudo: QUIMICA,
        },
        alcance: Alcance::SoEstaSemana,
    };
    let (ops, _) = mudar(&p, &na_semana, agora)?;
    assert_eq!(linhas_postas(&ops), [Linha(1)]);
    Ok(())
}

fn linhas_postas(ops: &[Operacao]) -> Vec<Linha> {
    ops.iter()
        .filter_map(|op| match op {
            Operacao::MudarGrade(MudancaNaGrade::Celula { bloco, .. })
            | Operacao::InserirMudancaNaGrade {
                mudanca: MudancaNaGrade::Celula { bloco, .. },
                ..
            } => Some(*bloco),
            _ => None,
        })
        .collect()
}

#[test]
fn linha_sem_bloco_e_ignorada() -> R {
    let mut antes = plano()?;
    antes.mudancas = vec![MudancaNaGrade::Celula {
        desde: QUI,
        ate: Ate::Sempre,
        bloco: Linha(2),
        conteudo: BIO,
    }];
    let com_a_noite = celulas(&antes, QUI)?;
    assert_eq!(com_a_noite[2].conteudo, BIO);
    let p = com_rotina(&antes, QUI, vec![manha(), tarde()])?;
    for t in motor::encaixar(&p, SEG).tarefas {
        assert!(t.dia < QUI || t.bloco < 2, "{t:?}");
    }
    // antes dela, a Noite continua
    let tarefas = |dia| celulas(&p, dia).map(|c| c.last().map(assuntos));
    assert_eq!(tarefas(QUA)?.map(|a| a.len()), Some(1));
    assert_eq!(p.mudancas, antes.mudancas);
    // e volta com o bloco
    let volta = com_rotina(&antes, QUI, vec![manha(), tarde(), noite()])?;
    assert_eq!(celulas(&volta, QUI)?, com_a_noite);
    Ok(())
}

#[test]
fn tempo_livre_da_segunda() -> R {
    let antes = plano()?;
    let seguinte = SEG.checked_add(1.week())?;
    for (primeiro, segundo, livres) in [(0, 150, [0, 1]), (150, 0, [1, 0])] {
        let mut rs = rotinas(&antes, QUI, vec![manha(), tarde(), noite()]);
        rs[0].tempo_livre_minutos_semana = primeiro;
        rs[1].tempo_livre_minutos_semana = segundo;
        let p = definir(&antes, rs)?;
        let quantos = [SEG, seguinte].map(|s| motor::livres_da_semana(&p, s).len());
        assert_eq!(quantos, livres);
    }
    // na semana em que o plano começa, o da primeira rotina, também antes do `desde` dela
    let mut rs = rotinas(&antes, SAB, vec![manha(), tarde(), noite()]);
    rs[0].desde = QUA;
    rs[0].tempo_livre_minutos_semana = 150;
    let p = definir(&antes, rs)?;
    assert_eq!(motor::livres_da_semana(&p, SEG), [(SAB, 1)]);
    Ok(())
}

/// A Tarde de sexta (Humanas) foi cortada às 15:00: a tarefa e o tempo livre contam os 150 min.
#[test]
fn bloco_cortado_conserva_a_duracao() -> R {
    let antes = plano()?;
    let cortada = BlocoDaRotina {
        cortado: Some(150),
        ..bloco(1, "Tarde", time(14, 0, 0, 0), time(15, 0, 0, 0))
    };
    let p = com_rotina(&antes, SEX, vec![manha(), cortada, noite()])?;
    let hoje = motor::hoje(&p, SEX.at(5, 0, 0, 0));
    assert_eq!(hoje.blocos[1].fim, time(15, 0, 0, 0));
    assert_eq!(hoje.blocos[1].tarefas[0].minutos, 150);
    let t = &hoje.blocos[1].tarefas[0];
    let origem = Tarefa {
        dia: SEX,
        bloco: 1,
        assunto: t.assunto,
        parte: t.parte,
    };
    let presa = Agendada {
        assunto: t.assunto,
        parte: t.parte,
        dia: SEX,
        bloco: 1,
        minutos: 150,
    };
    assert_eq!(
        operacoes::prender_no_bloco(&p, origem),
        [Operacao::Agendar(presa)]
    );
    // a presa antiga, sem minutos, também
    let mut com_presa = p.clone();
    com_presa.agendadas = vec![Agendada {
        minutos: 0,
        ..presa
    }];
    let hoje = motor::hoje(&com_presa, SEX.at(5, 0, 0, 0));
    assert_eq!(hoje.blocos[1].tarefas[0].minutos, 150);
    // a Tarde do sábado, com 150 min e não 60, basta para o tempo livre da semana
    let mut livre = p;
    livre.rotinas[0].tempo_livre_minutos_semana = 150;
    assert_eq!(motor::livres_da_semana(&livre, SEG), [(SAB, 1)]);
    Ok(())
}

/// Às 11:30, a tarefa da Manhã está Atrasada na Tarde; sem a Tarde, passa para a Noite (D8).
#[test]
fn atrasada_sem_destino() -> R {
    let antes = plano()?;
    let agora = SEG.at(11, 30, 0, 0);
    let atrasada = |p: &Plano| -> Vec<(String, AssuntoId, u16, Option<String>)> {
        motor::hoje(p, agora)
            .blocos
            .iter()
            .flat_map(|b| b.tarefas.iter().map(move |t| (b, t)))
            .filter(|(_, t)| t.estado == EstadoTarefa::Atrasada)
            .map(|(b, t)| (b.nome.clone(), t.assunto, t.minutos, t.origem.clone()))
            .collect()
    };
    let na = |bloco: &str| (bloco.to_owned(), AssuntoId(1001), 290, Some("Manhã".into()));
    assert_eq!(atrasada(&antes), [na("Tarde")]);
    let mut p = antes.clone();
    p.rotinas = vec![RotinaDoPlano {
        desde: SEG,
        blocos: vec![manha(), noite()],
        dias_ativos: antes.dias_ativos.clone(),
        tempo_livre_minutos_semana: 0,
    }];
    assert_eq!(atrasada(&p), [na("Noite")]);
    Ok(())
}

#[test]
fn rotinas_que_nao_valem_sao_recusadas() -> R {
    let p = plano()?;
    let com = |mexe: fn(&mut Vec<RotinaDoPlano>)| {
        let mut rs = rotinas(&p, QUI, vec![manha(), tarde(), noite()]);
        mexe(&mut rs);
        definir(&p, rs)
    };
    assert!(com(|_| {}).is_ok());
    assert!(com(Vec::clear).is_ok());
    assert!(matches!(
        com(|rs| rs.reverse()),
        Err(Erro::RotinasInvalidas)
    ));
    assert!(matches!(
        com(|rs| rs[1].desde = rs[0].desde),
        Err(Erro::RotinasInvalidas)
    ));
    assert!(matches!(
        com(|rs| rs[1].blocos[2].linha = Linha(0)),
        Err(Erro::RotinasInvalidas)
    ));
    assert!(matches!(
        com(|rs| rs[1].blocos.reverse()),
        Err(Erro::BlocosSobrepostos)
    ));
    assert!(matches!(
        com(|rs| rs[0].blocos.clear()),
        Err(Erro::SemBloco)
    ));
    assert!(matches!(
        com(|rs| rs[0].dias_ativos.clear()),
        Err(Erro::SemDia)
    ));
    Ok(())
}

/// A presa e a mudança na grade só entram num bloco que existe: ela, no dia; a mudança, na linha.
#[test]
fn bloco_que_nao_existe_e_recusado() -> R {
    let p = com_rotina(&plano()?, QUI, vec![manha(), noite()])?;
    let prender = |dia, bloco| {
        Operacao::Agendar(Agendada {
            assunto: AssuntoId(1001),
            parte: 1,
            dia,
            bloco,
            minutos: 60,
        })
        .validar(&p)
    };
    assert!(prender(QUA, 2).is_ok());
    assert!(prender(QUI, 1).is_ok());
    assert!(matches!(prender(QUI, 2), Err(Erro::BlocoInexistente(2))));
    let trocar = |linha| {
        Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: QUI,
            ate: Ate::Sempre,
            bloco: Linha(linha),
            conteudo: BIO,
        })
        .validar(&p)
    };
    assert!(trocar(2).is_ok());
    assert!(matches!(trocar(3), Err(Erro::BlocoInexistente(3))));
    Ok(())
}

/// Quarta e quinta trocadas, com um bloco antes da Manhã só de quinta em diante: cada tarefa
/// presa fica no bloco de mesmo nome do outro dia, e a do bloco que o outro dia não tem volta
/// para a fila. As matérias trocam de dia junto com o bloco delas.
#[test]
fn trocar_dias_de_rotinas_diferentes() -> R {
    let madrugada = bloco(3, "Madrugada", time(3, 0, 0, 0), time(5, 0, 0, 0));
    let mut p = com_rotina(&plano()?, QUI, vec![madrugada, manha(), tarde(), noite()])?;
    let presa = |dia, bloco, assunto| Agendada {
        dia,
        bloco,
        assunto: AssuntoId(assunto),
        parte: 1,
        minutos: 120,
    };
    p.agendadas = vec![
        presa(QUA, 2, 1001),
        presa(QUI, 3, 1002),
        presa(QUI, 0, 1003),
    ];
    let troca = MudancaNaSemana::Troca {
        troca: Troca::Dias { a: QUA, b: QUI },
        alcance: Alcance::SoEstaSemana,
    };
    let (ops, _) = mudar(&p, &troca, SEG.at(5, 0, 0, 0))?;
    let mut q = p.clone();
    for op in &ops {
        op.validar(&q)?;
        op.aplicar(&mut q)?;
    }
    assert_eq!(q.agendadas, [presa(QUI, 3, 1001), presa(QUA, 2, 1002)]);
    let materias = |p: &Plano, dia, de: usize| -> Result<Vec<Conteudo>, Box<dyn Error>> {
        let c = celulas(p, dia)?;
        Ok(c.iter().skip(de).map(|c| c.conteudo.clone()).collect())
    };
    assert_eq!(materias(&q, QUA, 0)?, materias(&p, QUI, 1)?);
    assert_eq!(materias(&q, QUI, 1)?, materias(&p, QUA, 0)?);
    Ok(())
}

/// O nome e o horário de cada bloco que a Semana mostra em cada dia, um por célula.
fn blocos_da_semana(p: &Plano, agora: Date) -> Vec<Vec<(String, Time, Time)>> {
    let dias = semana(p, SEG, agora.at(5, 0, 0, 0)).dias;
    dias.iter()
        .map(|d| {
            assert_eq!(d.blocos.len(), d.celulas.len(), "{}", d.dia);
            let blocos = d.blocos.iter();
            blocos.map(|b| (b.nome.clone(), b.inicio, b.fim)).collect()
        })
        .collect()
}

#[test]
fn a_semana_traz_os_blocos_de_cada_dia() -> R {
    let p = com_rotina(&plano()?, QUI, vec![manha(), noite()])?;
    let nomes: Vec<Vec<String>> = blocos_da_semana(&p, SEG)
        .into_iter()
        .map(|d| d.into_iter().map(|b| b.0).collect())
        .collect();
    let antes = vec!["Manhã", "Tarde", "Noite"];
    let depois = vec!["Manhã", "Noite"];
    assert_eq!(
        nomes,
        [
            &antes[..],
            &antes,
            &antes,
            &depois,
            &depois,
            &depois,
            &depois
        ]
    );
    Ok(())
}

#[test]
fn a_celula_grava_na_linha_do_bloco_mostrado() -> R {
    // sem a Tarde, a segunda célula de quinta é a Noite, a linha 2 da grade
    let p = com_rotina(&plano()?, QUI, vec![manha(), noite()])?;
    let troca = MudancaNaSemana::Troca {
        troca: Troca::Celula {
            dia: QUI,
            bloco: 1,
            conteudo: QUIMICA,
        },
        alcance: Alcance::SoEstaSemana,
    };
    let (ops, _) = mudar(&p, &troca, SEG.at(5, 0, 0, 0))?;
    assert_eq!(linhas_postas(&ops), [Linha(2)]);
    Ok(())
}

#[test]
fn a_celula_diz_onde_o_bloco_esta_na_grade_da_configuracao() -> R {
    // a grade da Configuração já é a de quinta, sem a Tarde: a Noite de segunda é a segunda linha dela
    let p = com_rotina(&plano()?, QUI, vec![manha(), noite()])?;
    let na_grade = |dia| -> Result<Vec<Option<u8>>, Box<dyn Error>> {
        Ok(celulas(&p, dia)?.iter().map(|c| c.na_grade).collect())
    };
    assert_eq!(na_grade(SEG)?, [Some(0), None, Some(1)]);
    assert_eq!(na_grade(QUI)?, [Some(0), Some(1)]);
    Ok(())
}

#[test]
fn feito_no_bloco_tirado_fica_no_dia() -> R {
    let mut antes = plano()?;
    let na_tarde = celulas(&antes, SEG)?[1].tarefas[0].tarefa;
    antes.feitas = vec![na_tarde.into()];
    let p = com_rotina(&antes, QUI, vec![manha(), noite()])?;
    let dia = semana(&p, SEG, SEX.at(5, 0, 0, 0)).dias.remove(0);
    let tarde = tarde().bloco;
    assert_eq!(dia.blocos[1], tarde);
    let feitas: Vec<Tarefa> = dia.celulas[1].tarefas.iter().map(|t| t.tarefa).collect();
    assert_eq!(feitas, [na_tarde]);
    Ok(())
}

#[test]
fn ficou_de_ontem_traz_os_blocos_de_hoje_em_diante() -> R {
    let p = com_rotina(&plano()?, QUI, vec![manha(), noite()])?;
    let desde = |agora: Date| {
        let f = ontem::ficou_de_ontem(&p, agora.at(5, 0, 0, 0)).ok_or("nada aberto")?;
        let blocos = f.blocos.into_iter();
        Ok::<Vec<_>, Box<dyn Error>>(blocos.map(|b| (b.desde, b.nomes.join(" "))).collect())
    };
    let (tres, dois) = ("Manhã Tarde Noite".to_owned(), "Manhã Noite".to_owned());
    assert_eq!(desde(QUA)?, [(QUA, tres), (QUI, dois.clone())]);
    // a rotina que já vale é a de hoje
    assert_eq!(desde(SEX)?, [(SEX, dois)]);
    Ok(())
}
