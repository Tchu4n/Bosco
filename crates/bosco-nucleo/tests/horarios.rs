//! Mudar os blocos, os dias de estudo e o tempo livre depois do Começar (Plano 7). O plano é o de
//! `semana.json`: Manhã 06:00–10:50, Tarde 14:00–16:30 e Noite 19:00–21:00. Matemática toda manhã
//! de segunda a sábado; na segunda, Física à tarde e o Treinamento à noite; na terça, Química à
//! tarde e Biologia à noite; na quinta, Biologia e Humanas; na sexta, Humanas à tarde; no sábado,
//! Física à tarde. Cada matéria tem os assuntos N001, N002... em ordem.

#[allow(dead_code)] // o sorteio de um dia só, de `comum`, não serve aqui
mod comum;
#[path = "comum/horarios.rs"]
mod sorteado;

use std::collections::BTreeSet;
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::horarios::{
    self, BlocoPedido, EfeitoNosHorarios, HojeNaoDa, PedidoDeHorarios, Pulo, ValeDesde, Voltam,
};
use bosco_nucleo::modelo::{
    Agendada, AssuntoId, Ate, AtividadeFeita, Bloco, Conteudo, Feita, Linha, MateriaId,
    MudancaNaGrade, Plano, Tarefa,
};
use bosco_nucleo::motor::{self, EstadoTarefa};
use bosco_nucleo::ontem;
use bosco_nucleo::rotina::{self, LugarNaGrade, MudancaNaRotina};
use bosco_nucleo::semana::semana;
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time, Weekday, date, time};

use comum::{SEG, aplicar, plano};

type R = Result<(), Box<dyn Error>>;

const DOM: Date = date(2027, 1, 3);
const TER: Date = date(2027, 1, 5);
const QUA: Date = date(2027, 1, 6);
const QUI: Date = date(2027, 1, 7);
const SEX: Date = date(2027, 1, 8);
const SAB: Date = date(2027, 1, 9);
const LIMITE: Date = date(2027, 11, 7);

/// Um bloco de hoje: o nome, o horário e a duração de antes do corte.
type DeHoje = (String, Time, Time, Option<u16>);

fn h(hora: i8, minuto: i8) -> Time {
    time(hora, minuto, 0, 0)
}

fn de_hoje(nome: &str, inicio: Time, fim: Time) -> DeHoje {
    (nome.into(), inicio, fim, None)
}

fn manha() -> DeHoje {
    de_hoje("Manhã", h(6, 0), h(10, 50))
}

fn tarde() -> DeHoje {
    de_hoje("Tarde", h(14, 0), h(16, 30))
}

fn noite() -> DeHoje {
    de_hoje("Noite", h(19, 0), h(21, 0))
}

fn base() -> Result<Plano, Box<dyn Error>> {
    plano(200, Some(DOM))
}

/// Sem minutos, como as gravadas antes da versão 8 do banco.
fn feita(dia: Date, bloco: u8, id: u32) -> Feita {
    Feita::from(Tarefa {
        dia,
        bloco,
        assunto: AssuntoId(id),
        parte: 1,
    })
}

fn presa(dia: Date, bloco: u8, id: u32) -> Agendada {
    Agendada {
        assunto: AssuntoId(id),
        parte: 1,
        dia,
        bloco,
        minutos: 60,
    }
}

/// O cartão como está gravado, com esta escolha.
fn cartao(
    p: &Plano,
    agora: DateTime,
    desde: ValeDesde,
) -> Result<PedidoDeHorarios, Box<dyn Error>> {
    let lido = horarios::ler(p, agora).ok_or("sem plano")?;
    Ok(PedidoDeHorarios {
        blocos: lido.blocos,
        dias_ativos: lido.dias_ativos,
        tempo_livre_minutos_semana: lido.tempo_livre_minutos_semana,
        desde,
    })
}

fn sem(mut pedido: PedidoDeHorarios, nome: &str) -> PedidoDeHorarios {
    pedido.blocos.retain(|b| b.bloco.nome != nome);
    pedido
}

fn com(mut pedido: PedidoDeHorarios, nome: &str, inicio: Time, fim: Time) -> PedidoDeHorarios {
    pedido.blocos.push(BlocoPedido {
        linha: None,
        bloco: Bloco {
            nome: nome.into(),
            inicio,
            fim,
        },
    });
    pedido
}

fn no_horario(
    mut pedido: PedidoDeHorarios,
    nome: &str,
    inicio: Time,
    fim: Time,
) -> PedidoDeHorarios {
    for b in pedido.blocos.iter_mut().filter(|b| b.bloco.nome == nome) {
        (b.bloco.inicio, b.bloco.fim) = (inicio, fim);
    }
    pedido
}

/// O plano com o lote da mudança, que se desfaz igual, e o efeito dela.
fn mudar(
    p: &Plano,
    pedido: &PedidoDeHorarios,
    agora: DateTime,
) -> Result<(Plano, EfeitoNosHorarios), Erro> {
    let (ops, efeito) = horarios::mudar(p, pedido, agora)?;
    Ok((aplicar(p, &ops)?, efeito))
}

/// Os blocos que valem em `dia`, pela última rotina que já começou.
fn blocos_em(p: &Plano, dia: Date) -> Vec<DeHoje> {
    let Some(r) = p.rotinas.iter().rfind(|r| r.desde <= dia) else {
        return Vec::new();
    };
    let blocos = r.blocos.iter();
    blocos
        .map(|b| {
            let bloco = &b.bloco;
            (bloco.nome.clone(), bloco.inicio, bloco.fim, b.cortado)
        })
        .collect()
}

/// Onde o Hoje mostra cada tarefa: o bloco, o assunto, o estado e os minutos.
fn tarefas(p: &Plano, agora: DateTime) -> Vec<(String, u32, EstadoTarefa, u16)> {
    let hoje = motor::hoje(p, agora);
    let blocos = hoje.blocos.iter();
    blocos
        .flat_map(|b| b.tarefas.iter().map(move |t| (b, t)))
        .map(|(b, t)| (b.nome.clone(), t.assunto.0, t.estado, t.minutos))
        .collect()
}

fn pulo(nome: &str, de: &str, para: Option<&str>) -> Pulo {
    Pulo {
        nome: nome.into(),
        de: de.into(),
        para: para.map(Into::into),
    }
}

// A tabela "O bloco de hoje", linha a linha.

#[test]
fn bloco_que_ja_acabou_fica_como_foi() -> R {
    let (p, agora) = (base()?, SEG.at(12, 0, 0, 0));
    let pedido = no_horario(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Manhã",
        h(7, 0),
        h(9, 0),
    );
    let (q, _) = mudar(&p, &pedido, agora)?;
    assert_eq!(blocos_em(&q, SEG), [manha(), tarde(), noite()]);
    let nova = de_hoje("Manhã", h(7, 0), h(9, 0));
    assert_eq!(blocos_em(&q, TER), [nova, tarde(), noite()]);
    Ok(())
}

#[test]
fn em_andamento_que_continua_mantem_o_comeco() -> R {
    let (p, agora) = (base()?, SEG.at(15, 0, 0, 0));
    let pedido = no_horario(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Tarde",
        h(13, 0),
        h(17, 0),
    );
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    let estica = de_hoje("Tarde", h(14, 0), h(17, 0));
    assert_eq!(blocos_em(&q, SEG), [manha(), estica, noite()]);
    let nova = de_hoje("Tarde", h(13, 0), h(17, 0));
    assert_eq!(blocos_em(&q, TER), [manha(), nova, noite()]);
    assert_eq!(efeito.pulam, []);
    Ok(())
}

#[test]
fn em_andamento_que_passa_para_mais_tarde_leva_a_tarefa() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001)];
    let agora = SEG.at(15, 0, 0, 0);
    let pedido = no_horario(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Tarde",
        h(16, 0),
        h(18, 0),
    );
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    let nova = de_hoje("Tarde", h(16, 0), h(18, 0));
    assert_eq!(blocos_em(&q, SEG), [manha(), nova, noite()]);
    assert_eq!(
        tarefas(&q, agora),
        [
            ("Manhã".into(), 1001, EstadoTarefa::Feita, 290),
            ("Tarde".into(), 2001, EstadoTarefa::Pendente, 120),
        ]
    );
    assert_eq!(efeito.pulam, []);
    Ok(())
}

/// O bloco que saiu está em `tirar_a_tarde_as_15h`; este só tem o horário novo já passado.
#[test]
fn em_andamento_com_o_horario_novo_passado_termina_agora() -> R {
    let (p, agora) = (base()?, SEG.at(15, 0, 0, 0));
    let pedido = no_horario(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Tarde",
        h(12, 0),
        h(14, 30),
    );
    let (q, _) = mudar(&p, &pedido, agora)?;
    let cortada = ("Tarde".into(), h(14, 0), h(15, 0), Some(150));
    assert_eq!(blocos_em(&q, SEG), [manha(), cortada, noite()]);
    let nova = de_hoje("Tarde", h(12, 0), h(14, 30));
    assert_eq!(blocos_em(&q, TER), [manha(), nova, noite()]);
    Ok(())
}

#[test]
fn que_nao_comecou_segue_o_horario_novo() -> R {
    let (p, agora) = (base()?, SEG.at(12, 0, 0, 0));
    let pedido = cartao(&p, agora, ValeDesde::Hoje)?;
    let pedido = no_horario(pedido, "Noite", h(20, 0), h(22, 0));
    let pedido = no_horario(pedido, "Tarde", h(11, 0), h(13, 0));
    let (q, _) = mudar(&p, &pedido, agora)?;
    // a hora de começar da Tarde já passou: começa agora
    let na_segunda = [
        manha(),
        de_hoje("Tarde", h(12, 0), h(13, 0)),
        de_hoje("Noite", h(20, 0), h(22, 0)),
    ];
    assert_eq!(blocos_em(&q, SEG), na_segunda);
    let na_terca = [
        manha(),
        de_hoje("Tarde", h(11, 0), h(13, 0)),
        de_hoje("Noite", h(20, 0), h(22, 0)),
    ];
    assert_eq!(blocos_em(&q, TER), na_terca);
    Ok(())
}

/// A feita gravada sem minutos (antes da versão 8 do banco) valia a duração do bloco: passa a
/// guardá-la, e esticar o bloco hoje não a muda.
#[test]
fn feita_sem_minutos_conserva_a_duracao() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 1, 2001)];
    let agora = SEG.at(15, 0, 0, 0);
    let gravado = cartao(&p, agora, ValeDesde::Hoje)?;
    let (q, _) = mudar(&p, &no_horario(gravado, "Tarde", h(14, 0), h(18, 0)), agora)?;
    assert_eq!(blocos_em(&q, SEG)[1], de_hoje("Tarde", h(14, 0), h(18, 0)));
    let minutos: Vec<u16> = q.feitas.iter().map(|f| f.minutos).collect();
    assert_eq!(minutos, [150]);
    Ok(())
}

/// A presa gravada sem minutos continua com a duração de antes quando o bloco dela encolhe.
#[test]
fn presa_sem_minutos_conserva_a_duracao() -> R {
    let mut p = base()?;
    let agora = SEG.at(5, 0, 0, 0);
    let antiga = Agendada {
        minutos: 0,
        ..presa(TER, 1, 3001)
    };
    p.agendadas = vec![antiga];
    let pedido = no_horario(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Tarde",
        h(14, 0),
        h(15, 0),
    );
    let (depois, _) = mudar(&p, &pedido, agora)?;
    assert_eq!(
        depois.agendadas,
        [Agendada {
            minutos: 150,
            ..antiga
        }]
    );
    Ok(())
}

#[test]
fn que_nao_comecou_e_saiu_devolve_a_tarefa() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001)];
    let agora = SEG.at(12, 0, 0, 0);
    let gravado = cartao(&p, agora, ValeDesde::Hoje)?;
    let tirado = sem(gravado.clone(), "Tarde");
    let passado = no_horario(gravado, "Tarde", h(11, 0), h(12, 0));
    for pedido in [tirado, passado] {
        let (q, efeito) = mudar(&p, &pedido, agora)?;
        assert_eq!(blocos_em(&q, SEG), [manha(), noite()]);
        // Física volta para a fila: não pula para a Noite, que é do Treinamento
        assert_eq!(
            tarefas(&q, agora),
            [("Manhã".into(), 1001, EstadoTarefa::Feita, 290)]
        );
        assert_eq!(efeito.pulam, []);
        let mut tarefas = motor::encaixar(&q, SEG).tarefas.into_iter();
        let fisica = tarefas.find(|t| t.assunto == AssuntoId(2001));
        assert!(fisica.is_some_and(|t| t.dia > SEG));
    }
    Ok(())
}

#[test]
fn bloco_novo_entra_vazio_se_nao_acabou() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001)];
    let agora = SEG.at(12, 0, 0, 0);
    let gravado = cartao(&p, agora, ValeDesde::Hoje)?;
    for (inicio, fim, hoje) in [
        (
            h(12, 30),
            h(13, 30),
            Some(de_hoje("Extra", h(12, 30), h(13, 30))),
        ),
        (
            h(11, 0),
            h(13, 0),
            Some(de_hoje("Extra", h(12, 0), h(13, 0))),
        ),
        (h(11, 0), h(12, 0), None),
    ] {
        let (q, efeito) = mudar(&p, &com(gravado.clone(), "Extra", inicio, fim), agora)?;
        let blocos: Vec<_> = [manha()]
            .into_iter()
            .chain(hoje)
            .chain([tarde(), noite()])
            .collect();
        assert_eq!(blocos_em(&q, SEG), blocos);
        let nova = de_hoje("Extra", inicio, fim);
        assert_eq!(blocos_em(&q, TER), [manha(), nova, tarde(), noite()]);
        assert!(!tarefas(&q, agora).iter().any(|t| t.0 == "Extra"));
        assert_eq!(efeito.sem_materia, ["Extra"]);
        assert_eq!(efeito.desde, Some(SEG));
    }
    Ok(())
}

/// Sem a exceção, dois blocos se sobreporiam. Os segundos não contam.
#[test]
fn que_comeca_na_hora_da_mudanca_ainda_nao_comecou() -> R {
    let p = base()?;
    for agora in [SEG.at(14, 0, 0, 0), SEG.at(14, 0, 40, 0)] {
        let (q, _) = mudar(
            &p,
            &sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde"),
            agora,
        )?;
        assert_eq!(blocos_em(&q, SEG), [manha(), noite()]);
    }
    let agora = SEG.at(15, 0, 40, 0);
    let (q, _) = mudar(
        &p,
        &sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde"),
        agora,
    )?;
    assert_eq!(blocos_em(&q, SEG)[1].2, h(15, 0));
    Ok(())
}

#[test]
fn tirar_a_tarde_as_15h() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001)];
    let agora = SEG.at(15, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde");
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    assert_eq!(
        tarefas(&q, agora),
        [
            ("Manhã".into(), 1001, EstadoTarefa::Feita, 290),
            ("Noite".into(), 2001, EstadoTarefa::Atrasada, 150),
        ]
    );
    let cortada = ("Tarde".into(), h(14, 0), h(15, 0), Some(150));
    assert_eq!(blocos_em(&q, SEG), [manha(), cortada, noite()]);
    assert_eq!(blocos_em(&q, TER), [manha(), noite()]);
    assert_eq!(efeito.pulam, [pulo("Física 1", "Tarde", Some("Noite"))]);
    assert_eq!((efeito.desde, efeito.pergunta), (Some(SEG), true));
    assert_eq!(efeito.voltam, []);
    // com "Amanhã", nada pula
    let amanha = PedidoDeHorarios {
        desde: ValeDesde::Amanha,
        ..pedido
    };
    let (q, efeito) = mudar(&p, &amanha, agora)?;
    assert_eq!(tarefas(&q, agora), tarefas(&p, agora));
    assert_eq!((efeito.pulam, efeito.desde), (Vec::new(), Some(TER)));
    Ok(())
}

/// A presa não é arrastada: o lote a prende no próximo bloco, com a duração que tinha.
#[test]
fn presa_no_bloco_cortado_vai_para_o_proximo() -> R {
    let mut p = base()?;
    p.agendadas = vec![presa(SEG, 1, 3005)];
    let agora = SEG.at(15, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde");
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    assert!(q.agendadas.contains(&presa(SEG, 2, 3005)));
    let quimica = pulo("Química 5", "Tarde", Some("Noite"));
    assert!(efeito.pulam.contains(&quimica), "{:?}", efeito.pulam);
    assert_eq!(efeito.voltam, []);
    Ok(())
}

/// Às 11:30, a da Manhã está Atrasada na Tarde, que sai antes de começar (D8).
#[test]
fn atrasada_cujo_destino_sai_passa_para_o_seguinte() -> R {
    let (p, agora) = (base()?, SEG.at(11, 30, 0, 0));
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde");
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    assert_eq!(
        tarefas(&q, agora),
        [("Noite".into(), 1001, EstadoTarefa::Atrasada, 290)]
    );
    assert_eq!(efeito.pulam, [pulo("Matemática 1", "Tarde", Some("Noite"))]);
    Ok(())
}

#[test]
fn tirar_a_tarde_sem_noite() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001)];
    let cedo = SEG.at(5, 0, 0, 0);
    let (p, _) = mudar(&p, &sem(cartao(&p, cedo, ValeDesde::Hoje)?, "Noite"), cedo)?;
    let agora = SEG.at(15, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde");
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    assert_eq!(efeito.pulam, [pulo("Física 1", "Tarde", None)]);
    let ficou = ontem::ficou_de_ontem(&q, TER.at(7, 0, 0, 0)).ok_or("nada aberto")?;
    let abertas: Vec<_> = ficou
        .tarefas
        .iter()
        .map(|t| (t.tarefa, t.minutos))
        .collect();
    assert_eq!(abertas, [(feita(SEG, 1, 2001).tarefa, 150)]);
    Ok(())
}

/// "Hoje" fica apagado: com "Amanhã" o motivo vem no efeito, e com "Hoje" o pedido é recusado.
fn hoje_apagado(p: &Plano, pedido: &PedidoDeHorarios, agora: DateTime, motivo: &HojeNaoDa) -> R {
    let com = |desde| PedidoDeHorarios {
        desde,
        ..pedido.clone()
    };
    let (q, efeito) = mudar(p, &com(ValeDesde::Amanha), agora)?;
    assert_eq!(efeito.hoje_nao_da.as_ref(), Some(motivo));
    assert!(efeito.pergunta);
    assert_eq!(tarefas(&q, agora), tarefas(p, agora));
    let recusa = horarios::mudar(p, &com(ValeDesde::Hoje), agora);
    assert!(matches!(recusa, Err(Erro::HojeNaoDa(m)) if m == *motivo));
    Ok(())
}

#[test]
fn noite_com_feito() -> R {
    let motivo = HojeNaoDa::ComFeito("Noite".into());
    // a tarefa adiantada
    let mut p = plano(200, Some(SEG))?;
    p.feitas = vec![feita(TER, 2, 4001)];
    let agora = TER.at(12, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Noite");
    hoje_apagado(&p, &pedido, agora, &motivo)?;
    // e a atividade fixa
    let mut p = base()?;
    p.atividades_feitas.insert(AtividadeFeita {
        dia: SEG,
        bloco: 2,
        nome: "Treinamento".into(),
        minutos: 120,
    });
    let agora = SEG.at(12, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Noite");
    hoje_apagado(&p, &pedido, agora, &motivo)
}

#[test]
fn hoje_sem_bloco() -> R {
    let (p, agora) = (base()?, SEG.at(5, 0, 0, 0));
    let mut pedido = cartao(&p, agora, ValeDesde::Hoje)?;
    pedido.blocos.truncate(1);
    let pedido = no_horario(pedido, "Manhã", h(4, 0), h(4, 50));
    hoje_apagado(&p, &pedido, agora, &HojeNaoDa::SemBloco)
}

#[test]
fn mudar_duas_vezes_no_mesmo_dia() -> R {
    let mut p = plano(200, Some(SEG))?;
    p.feitas = vec![feita(TER, 0, 1001)];
    let agora = TER.at(15, 0, 0, 0);
    let (p, _) = mudar(
        &p,
        &sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde"),
        agora,
    )?;
    let agora = TER.at(16, 0, 0, 0);
    let pedido = com(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Extra",
        h(17, 0),
        h(18, 0),
    );
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    let extra = de_hoje("Extra", h(17, 0), h(18, 0));
    let cortada = ("Tarde".into(), h(14, 0), h(15, 0), Some(150));
    assert_eq!(
        blocos_em(&q, TER),
        [manha(), cortada, extra.clone(), noite()]
    );
    assert_eq!(blocos_em(&q, QUA), [manha(), extra, noite()]);
    let desde: Vec<Date> = q.rotinas.iter().map(|r| r.desde).collect();
    assert_eq!(desde, [SEG, TER, QUA]);
    // a de Química, que estava na Noite, passa para o bloco novo, mais perto
    assert_eq!(efeito.pulam, [pulo("Química 1", "Noite", Some("Extra"))]);
    Ok(())
}

/// O que cada dia de duas semanas tem no bloco `nome`.
fn conteudos(p: &Plano, nome: &str) -> Vec<Conteudo> {
    let mut conteudos = Vec::new();
    for segunda in [SEG, SEG.saturating_add(1.week())] {
        for dia in semana(p, segunda, SEG.at(5, 0, 0, 0)).dias {
            let onde = blocos_em(p, dia.dia).iter().position(|b| b.0 == nome);
            conteudos.extend(onde.map(|i| dia.celulas[i].conteudo.clone()));
        }
    }
    conteudos
}

#[test]
fn criar_dar_materia_tirar_criar() -> R {
    let agora = SEG.at(5, 0, 0, 0);
    let criar = |p: &Plano| {
        let pedido = cartao(p, agora, ValeDesde::Hoje)?;
        let (q, _) = mudar(p, &com(pedido, "Extra", h(17, 0), h(18, 0)), agora)?;
        assert_eq!(conteudos(&q, "Extra"), vec![Conteudo::Livre; 14]);
        Ok::<Plano, Box<dyn Error>>(q)
    };
    let p = criar(&base()?)?;
    let quimica = Conteudo::Materia(MateriaId(3));
    let na_grade = MudancaNaRotina::Grade {
        celulas: vec![LugarNaGrade {
            dia: Weekday::Monday,
            bloco: 2,
        }],
        conteudo: quimica.clone(),
    };
    let p = aplicar(&p, &rotina::mudar(&p, &na_grade, agora)?.0)?;
    assert!(conteudos(&p, "Extra").contains(&quimica));
    let (p, _) = mudar(
        &p,
        &sem(cartao(&p, agora, ValeDesde::Hoje)?, "Extra"),
        agora,
    )?;
    criar(&p)?;
    Ok(())
}

#[test]
fn so_o_nome() -> R {
    let mut p = plano(200, Some(SEG))?;
    p.agendadas = vec![presa(SEX, 1, 3005)];
    let agora = TER.at(15, 0, 0, 0);
    let nome = "Depois do almoço";
    let renomear = |p: &Plano| {
        let mut pedido = cartao(p, agora, ValeDesde::Hoje)?;
        for b in pedido
            .blocos
            .iter_mut()
            .filter(|b| b.linha == Some(Linha(1)))
        {
            b.bloco.nome = nome.into();
        }
        let (ops, efeito) = horarios::mudar(p, &pedido, agora)?;
        assert_eq!((efeito.desde, efeito.pergunta), (None, false));
        assert_eq!((&efeito.hoje_nao_da, &efeito.efeitos), (&None, &vec![]));
        assert_eq!(efeito.termina_antes, efeito.termina);
        let q = aplicar(p, &ops)?;
        assert_eq!(q.agendadas, p.agendadas);
        // num dia que passou, a Semana mostra o nome novo
        let nomes: Vec<String> = semana(&q, SEG, agora)
            .dias
            .remove(0)
            .blocos
            .into_iter()
            .map(|b| b.nome)
            .collect();
        assert_eq!(nomes, ["Manhã", nome, "Noite"]);
        Ok::<Plano, Box<dyn Error>>(q)
    };
    // sem nenhuma rotina, grava a do começo
    let q = renomear(&p)?;
    assert_eq!((q.rotinas.len(), q.rotinas[0].desde), (1, SEG));
    // com as de antes, troca o nome em todas, e só ele
    let mais_tarde = no_horario(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Noite",
        h(20, 0),
        h(22, 0),
    );
    let (p, _) = mudar(&p, &mais_tarde, agora)?;
    let q = renomear(&p)?;
    let mut esperadas = p.rotinas.clone();
    for r in &mut esperadas {
        r.blocos[1].bloco.nome = nome.into();
    }
    assert_eq!(esperadas.len(), 3);
    assert_eq!(q.rotinas, esperadas);
    Ok(())
}

#[test]
fn antes_de_comecar() -> R {
    let p = plano(200, None)?;
    let agora = date(2026, 12, 30).at(15, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Amanha)?, "Noite");
    let (mut p, efeito) = mudar(&p, &pedido, agora)?;
    assert_eq!((efeito.desde, efeito.pergunta), (Some(SEG), false));
    assert_eq!(p.rotinas.len(), 1);
    // adiantar o início em 3 dias
    let sexta = date(2027, 1, 1);
    p.inicio = sexta;
    p.fases[0].inicio = sexta;
    let cedo = sexta.at(5, 0, 0, 0);
    let nomes = |p: &Plano| -> Vec<String> {
        let blocos = motor::hoje(p, cedo).blocos;
        blocos.into_iter().map(|b| b.nome).collect()
    };
    assert_eq!(nomes(&p), ["Manhã", "Tarde"]);
    // mudar de novo, já começado e antes da data daquela rotina: hoje fica como estava
    let pedido = sem(cartao(&p, cedo, ValeDesde::Amanha)?, "Tarde");
    let (q, _) = mudar(&p, &pedido, cedo)?;
    assert_eq!(nomes(&q), ["Manhã", "Tarde"]);
    assert_eq!(tarefas(&q, cedo), tarefas(&p, cedo));
    assert_eq!(blocos_em(&q, date(2027, 1, 2)), [manha()]);
    Ok(())
}

#[test]
fn tempo_livre_da_proxima_segunda() -> R {
    let p = plano(200, Some(TER))?;
    let agora = QUA.at(12, 0, 0, 0);
    let mut pedido = cartao(&p, agora, ValeDesde::Hoje)?;
    pedido.tempo_livre_minutos_semana = 150;
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    let seguinte = date(2027, 1, 11);
    assert_eq!(efeito.tempo_livre_desde, Some(seguinte));
    // sem bloco mudado, a escolha não vale
    assert_eq!((efeito.desde, efeito.pergunta), (Some(QUI), false));
    assert_eq!(
        motor::livres_da_semana(&q, SEG),
        motor::livres_da_semana(&p, SEG)
    );
    assert_eq!(
        motor::livres_da_semana(&q, seguinte),
        [(date(2027, 1, 16), 1)]
    );
    // e quem só muda os dias não fala do tempo livre
    let mut pedido = cartao(&q, agora, ValeDesde::Hoje)?;
    pedido.dias_ativos.pop();
    let (q, efeito) = mudar(&q, &pedido, agora)?;
    assert_eq!(efeito.tempo_livre_desde, None);
    let sabado = |p| semana(p, SAB, agora).dias[5].de_estudo;
    assert!(sabado(&p) && !sabado(&q));
    Ok(())
}

#[test]
fn presa_acompanha_o_bloco() -> R {
    let mut p = base()?;
    p.agendadas = vec![presa(SEX, 1, 3005)];
    let agora = SEG.at(12, 0, 0, 0);
    let pedido = com(
        cartao(&p, agora, ValeDesde::Amanha)?,
        "Madrugada",
        h(4, 0),
        h(5, 0),
    );
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    assert_eq!(q.agendadas, [presa(SEX, 2, 3005)]);
    assert_eq!(blocos_em(&q, SEX)[2], tarde());
    assert_eq!(efeito.voltam, []);

    // a presa que já foi feita, noutro dia, sai junto sem voltar para a fila
    let mut q = q;
    q.agendadas.push(presa(SEX, 2, 3006));
    q.feitas = vec![feita(SEG, 0, 3006)];
    let pedido = sem(cartao(&q, agora, ValeDesde::Amanha)?, "Tarde");
    let (q, efeito) = mudar(&q, &pedido, agora)?;
    assert_eq!(q.agendadas, []);
    let voltam = Voltam {
        bloco: "Tarde".into(),
        quantas: 1,
    };
    assert_eq!(efeito.voltam, [voltam]);
    Ok(())
}

/// Na sexta, com a Noite de quinta no tempo livre da semana (900 min, de trás para a frente): a
/// Tarde de sábado, maior, tira a quinta dele.
#[test]
fn ontem_nao_ganha_tarefa() -> R {
    let mut p = plano(200, Some(QUA))?;
    p.tempo_livre_minutos_semana = 900;
    assert!(motor::livres_da_semana(&p, SEG).contains(&(QUI, 2)));
    let agora = SEX.at(5, 0, 0, 0);
    let pedido = |p: &Plano| {
        let gravado = cartao(p, agora, ValeDesde::Amanha)?;
        Ok::<_, Box<dyn Error>>(no_horario(gravado, "Tarde", h(14, 0), h(18, 0)))
    };

    let mut sem_pendencia = p.clone();
    sem_pendencia.feitas = vec![feita(QUI, 0, 1001), feita(QUI, 1, 4001)];
    assert_eq!(ontem::ficou_de_ontem(&sem_pendencia, agora), None);
    let (q, _) = mudar(&sem_pendencia, &pedido(&sem_pendencia)?, agora)?;
    assert!(!motor::livres_da_semana(&q, SEG).contains(&(QUI, 2)));
    assert_eq!(q.dia_resolvido, Some(QUI));
    assert_eq!(ontem::ficou_de_ontem(&q, agora), None);

    // com a Manhã e a Tarde de quinta abertas, a pergunta mudaria
    let recusa = horarios::mudar(&p, &pedido(&p)?, agora);
    assert!(matches!(recusa, Err(Erro::OntemSemResposta)));
    // e a mudança que não mexe nela passa, sem responder por ninguém
    let extra = com(
        cartao(&p, agora, ValeDesde::Amanha)?,
        "Extra",
        h(17, 0),
        h(18, 0),
    );
    let (q, _) = mudar(&p, &extra, agora)?;
    assert_eq!(q.dia_resolvido, Some(QUA));
    Ok(())
}

/// Sábado às 15:00, com a Tarde no tempo livre da semana. O domingo vira dia de estudo e leva o
/// tempo livre: a Tarde, que já começou, só recebe Física se estava vazia.
#[test]
fn bloco_comecado_com_tarefa_nao_ganha_outra() -> R {
    let mut p = plano(200, Some(SEX))?;
    p.tempo_livre_minutos_semana = 150;
    p.feitas = vec![feita(SAB, 0, 1001)];
    p.mudancas = vec![MudancaNaGrade::Celula {
        desde: DOM.checked_add(1.week())?,
        ate: Ate::Sempre,
        bloco: Linha(1),
        conteudo: Conteudo::Materia(MateriaId(1)),
    }];
    let agora = SAB.at(15, 0, 0, 0);
    let com_domingo = |p: &Plano| {
        let mut pedido = cartao(p, agora, ValeDesde::Amanha)?;
        pedido.dias_ativos.push(Weekday::Sunday);
        let (q, _) = mudar(p, &pedido, agora)?;
        assert!(!motor::livres_da_semana(&q, SEG).contains(&(SAB, 1)));
        Ok::<Plano, Box<dyn Error>>(q)
    };

    let mut com_presa = p.clone();
    com_presa.agendadas = vec![presa(SAB, 1, 3005)];
    let mut com_feita = p.clone();
    com_feita.feitas.push(feita(SAB, 1, 3005));
    // presa na Tarde e feita na Manhã: a Tarde continua ocupada
    let mut feita_antes = com_presa.clone();
    feita_antes.feitas.push(feita(SAB, 0, 3005));
    let livre_hoje = MudancaNaGrade::Celula {
        desde: SAB,
        ate: Ate::Dia(SAB),
        bloco: Linha(1),
        conteudo: Conteudo::Livre,
    };
    for p in [com_presa, com_feita, feita_antes] {
        assert_eq!(tarefas(&p, agora).len(), 2);
        let q = com_domingo(&p)?;
        assert_eq!(tarefas(&q, agora), tarefas(&p, agora));
        assert_eq!(q.mudancas, [p.mudancas[0].clone(), livre_hoje.clone()]);
    }

    let q = com_domingo(&p)?;
    assert_eq!(
        tarefas(&q, agora).last(),
        Some(&("Tarde".into(), 2001, EstadoTarefa::Atual, 150))
    );
    assert_eq!(q.mudancas, p.mudancas);
    Ok(())
}

/// Sábado às 15:00, com a Manhã e a Tarde no tempo livre da semana e uma presa em cada. A Tarde mais
/// longa completa os 160 minutos sozinha e tira a Manhã dele; a Manhã segurada como Livre tira a Tarde.
#[test]
fn segurar_um_bloco_pode_pedir_o_outro() -> R {
    let mut p = plano(200, Some(SEX))?;
    p.tempo_livre_minutos_semana = 160;
    p.agendadas = vec![presa(SAB, 0, 3005), presa(SAB, 1, 3006)];
    let agora = SAB.at(15, 0, 0, 0);
    let livres = motor::livres_da_semana(&p, SEG);
    assert!(livres.contains(&(SAB, 0)) && livres.contains(&(SAB, 1)));
    let mut pedido = cartao(&p, agora, ValeDesde::Hoje)?;
    pedido.blocos[1].bloco.fim = h(17, 0);
    let (q, _) = mudar(&p, &pedido, agora)?;
    let so_as_partes = |p: &Plano| -> Vec<(String, u32)> {
        let tarefas = tarefas(p, agora).into_iter();
        tarefas.map(|t| (t.0, t.1)).collect()
    };
    assert_eq!(so_as_partes(&q), so_as_partes(&p));
    let segurados: BTreeSet<Linha> = q
        .mudancas
        .iter()
        .filter_map(|m| match m {
            MudancaNaGrade::Celula { bloco, .. } => Some(*bloco),
            MudancaNaGrade::Troca { .. } => None,
        })
        .collect();
    assert_eq!(segurados, BTreeSet::from([Linha(0), Linha(1)]));
    Ok(())
}

#[test]
fn dourado_fica() -> R {
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001), feita(SEG, 1, 2001)];
    p.dias_completos = vec![SEG];
    let agora = SEG.at(17, 0, 0, 0);
    let pedido = com(
        cartao(&p, agora, ValeDesde::Hoje)?,
        "Extra",
        h(17, 30),
        h(18, 30),
    );
    let (q, _) = mudar(&p, &pedido, agora)?;
    assert_eq!(q.dias_completos, [SEG]);

    // sem a Tarde, tudo o que o Hoje mostra está feito, mas ninguém marcou nada agora
    let mut p = base()?;
    p.feitas = vec![feita(SEG, 0, 1001)];
    let agora = SEG.at(12, 0, 0, 0);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Tarde");
    let (q, _) = mudar(&p, &pedido, agora)?;
    assert!(motor::hoje(&q, agora).tudo_feito());
    assert_eq!(q.dias_completos, []);
    Ok(())
}

/// O banco do Plano 1 não tem blocos nem dias gravados: valem os blocos padrão e todos os dias.
#[test]
fn plano_1_sem_blocos() -> R {
    let mut p = base()?;
    p.blocos.clear();
    p.dias_ativos.clear();
    let agora = SEG.at(12, 0, 0, 0);
    let lido = horarios::ler(&p, agora).ok_or("sem plano")?;
    let nomes: Vec<&str> = lido.blocos.iter().map(|b| b.bloco.nome.as_str()).collect();
    assert_eq!(nomes, ["Manhã", "Tarde", "Noite"]);
    let linhas: Vec<_> = lido.blocos.iter().map(|b| b.linha).collect();
    assert_eq!(linhas, [0, 1, 2].map(|l| Some(Linha(l))));
    assert_eq!(lido.dias_ativos.len(), 7);
    let pedido = sem(cartao(&p, agora, ValeDesde::Hoje)?, "Noite");
    let (q, _) = mudar(&p, &pedido, agora)?;
    let nomes: Vec<String> = blocos_em(&q, SEG).into_iter().map(|b| b.0).collect();
    assert_eq!(nomes, ["Manhã", "Tarde"]);
    assert_eq!(tarefas(&q, agora), tarefas(&p, agora));
    Ok(())
}

#[test]
fn o_que_nao_muda_nada_nao_e_gravado() -> R {
    let (p, agora) = (base()?, SEG.at(12, 0, 0, 0));
    let mut pedido = cartao(&p, agora, ValeDesde::Hoje)?;
    // a ordem dos blocos e dos dias não conta
    pedido.blocos.reverse();
    pedido.dias_ativos.reverse();
    let igual = |p: &Plano, pedido: &PedidoDeHorarios| {
        matches!(horarios::mudar(p, pedido, agora), Err(Erro::LoteVazio))
    };
    assert!(igual(&p, &pedido));
    let (q, _) = mudar(&p, &sem(pedido.clone(), "Noite"), agora)?;
    assert!(igual(&q, &cartao(&q, agora, ValeDesde::Hoje)?));
    // a Noite de antes já não existe: não volta pela linha que tinha
    assert!(matches!(
        horarios::mudar(&q, &pedido, agora),
        Err(Erro::BlocoInexistente(2))
    ));
    Ok(())
}

#[test]
fn os_erros_do_assistente() -> R {
    let (p, agora) = (base()?, SEG.at(12, 0, 0, 0));
    let gravado = cartao(&p, agora, ValeDesde::Hoje)?;
    let erro = |mexe: fn(&mut PedidoDeHorarios)| {
        let mut pedido = gravado.clone();
        mexe(&mut pedido);
        horarios::mudar(&p, &pedido, agora).err()
    };
    assert!(matches!(erro(|p| p.blocos.clear()), Some(Erro::SemBloco)));
    assert!(matches!(
        erro(|p| p.dias_ativos.clear()),
        Some(Erro::SemDia)
    ));
    assert!(matches!(
        erro(|p| p.blocos[0].bloco.fim = h(6, 0)),
        Some(Erro::BlocoInvalido)
    ));
    assert!(matches!(
        erro(|p| p.blocos[0].bloco.fim = h(15, 0)),
        Some(Erro::BlocosSobrepostos)
    ));
    assert!(matches!(
        erro(|p| p.blocos[0].linha = Some(Linha(1))),
        Some(Erro::RotinasInvalidas)
    ));
    Ok(())
}

#[test]
fn no_ultimo_dia_o_cartao_nao_abre() -> R {
    let p = plano(200, Some(LIMITE.yesterday()?))?;
    let vespera = LIMITE.yesterday()?.at(12, 0, 0, 0);
    assert_eq!(horarios::ler(&p, vespera).and_then(|l| l.terminou), None);
    let pedido = sem(cartao(&p, vespera, ValeDesde::Amanha)?, "Noite");
    assert!(horarios::mudar(&p, &pedido, vespera).is_ok());
    for dia in [LIMITE, LIMITE.tomorrow()?] {
        let agora = dia.at(5, 0, 0, 0);
        let terminou = horarios::ler(&p, agora).and_then(|l| l.terminou);
        assert_eq!(terminou, Some(LIMITE));
        let recusa = horarios::mudar(&p, &pedido, agora);
        assert!(matches!(recusa, Err(Erro::PlanoTerminou(LIMITE))));
    }
    assert_eq!(horarios::ler(&Plano::default(), vespera), None);
    Ok(())
}

/// Química só tem bloco na Tarde da terça: sem a Tarde, ela deixa de terminar.
#[test]
fn o_efeito_diz_quem_deixa_de_caber() -> R {
    let (p, agora) = (base()?, SEG.at(5, 0, 0, 0));
    let pedido = sem(cartao(&p, agora, ValeDesde::Amanha)?, "Tarde");
    let (q, efeito) = mudar(&p, &pedido, agora)?;
    let mut efeitos = efeito.efeitos.iter();
    let quimica = efeitos.find(|e| e.nome == "Química").ok_or("sem Química")?;
    assert!(quimica.vermelho && quimica.antes.is_some() && quimica.termina.is_none());
    let ultima = |p: &Plano| motor::encaixar(p, SEG).previsao.into_values().max();
    assert_eq!(efeito.termina, ultima(&q));
    assert_eq!(efeito.termina_antes, ultima(&p));
    Ok(())
}

/// Duas mil histórias; `HISTORIAS=10000 BASE=2000` roda outras, uma vez só.
#[test]
fn sorteado() -> R {
    let numero = |nome: &str, padrao: u64| -> Result<u64, Box<dyn Error>> {
        std::env::var(nome).map_or(Ok(padrao), |n| Ok(n.parse()?))
    };
    sorteado::rodar(numero("BASE", 0)?, numero("HISTORIAS", 2_000)?)
}
