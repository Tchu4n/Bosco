//! Histórias sorteadas de um plano que muda de blocos: cada passo muda os horários, marca tarefas,
//! troca a grade ou a Semana, ou deixa o tempo andar; no fim, tudo é desfeito (Plano 7).

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use bosco_nucleo::banco::Erro;
use bosco_nucleo::horarios::{
    self, BlocoPedido, EfeitoNosHorarios, PedidoDeHorarios, Pulo, ValeDesde,
};
use bosco_nucleo::modelo::{
    AssuntoId, Ate, Bloco, BlocoDaRotina, Conteudo, Linha, MateriaId, MudancaNaGrade, Plano,
    RotinaDoPlano, Tarefa,
};
use bosco_nucleo::motor::{self, BlocoDoDia, EstadoTarefa, TarefaDeHoje};
use bosco_nucleo::ontem::{self, Destino};
use bosco_nucleo::operacoes::{self, Operacao};
use bosco_nucleo::rotina::{self, LugarNaGrade, MudancaNaRotina};
use bosco_nucleo::semana::{self, Alcance, MudancaNaSemana, Troca};
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time, Weekday, date};

use crate::comum;

type R<T = ()> = Result<T, Box<dyn Error>>;

macro_rules! confere {
    ($certo:expr, $($texto:tt)+) => {
        if !$certo {
            return Err(format!($($texto)+).into());
        }
    };
}

/// Números sorteados (xorshift): a mesma semente dá sempre a mesma história.
pub struct Sorte(u64);

impl Sorte {
    pub fn da_semente(semente: u64) -> Sorte {
        Sorte(semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// De 0 a `ate - 1`.
    pub fn n(&mut self, ate: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from((self.0 >> 33) % (ate.max(1) as u64)).unwrap_or(0)
    }

    pub fn sim(&mut self, por_cento: usize) -> bool {
        self.n(100) < por_cento
    }

    fn dia_da_semana(&mut self) -> R<Weekday> {
        Ok(Weekday::from_monday_zero_offset(i8::try_from(self.n(7))?)?)
    }

    fn materia(&mut self) -> R<Conteudo> {
        Ok(Conteudo::Materia(MateriaId(u32::try_from(1 + self.n(5))?)))
    }
}

/// A hora que fica tantas dezenas de minutos depois da meia-noite.
fn hora(dezenas: usize) -> R<Time> {
    let (h, m) = (dezenas / 6, dezenas % 6 * 10);
    Ok(Time::new(i8::try_from(h)?, i8::try_from(m)?, 0, 0)?)
}

/// A rotina que vale em `dia`, contada aqui e não pelo motor.
pub fn rotina_em(p: &Plano, dia: Date) -> R<RotinaDoPlano> {
    if p.rotinas.is_empty() {
        let blocos = (0..).zip(&p.blocos).map(|(i, b)| BlocoDaRotina {
            linha: Linha(i),
            bloco: b.clone(),
            cortado: None,
        });
        return Ok(RotinaDoPlano {
            desde: p.inicio,
            blocos: blocos.collect(),
            dias_ativos: p.dias_ativos.clone(),
            tempo_livre_minutos_semana: p.tempo_livre_minutos_semana,
        });
    }
    let vale = p.rotinas.iter().rfind(|r| r.desde <= dia);
    Ok(vale
        .or(p.rotinas.first())
        .cloned()
        .ok_or("rotinas vazias")?)
}

pub fn linha(p: &Plano, dia: Date, posicao: u8) -> R<Linha> {
    let r = rotina_em(p, dia)?;
    let bloco = r.blocos.get(usize::from(posicao));
    Ok(bloco
        .ok_or_else(|| format!("{dia} não tem o bloco {posicao}"))?
        .linha)
}

/// `k` blocos em ordem de horário, às vezes encostados.
fn horarios_sorteados(s: &mut Sorte, k: usize) -> R<Vec<(Time, Time)>> {
    let mut pontas = BTreeSet::new();
    while pontas.len() < 2 * k {
        pontas.insert(s.n(143));
    }
    let mut pontas: Vec<usize> = pontas.into_iter().collect();
    if s.sim(40) {
        for i in 1..k {
            pontas[2 * i] = pontas[2 * i - 1];
        }
    }
    pontas
        .chunks(2)
        .map(|par| Ok((hora(par[0])?, hora(par[1])?)))
        .collect()
}

fn pedido(p: &Plano, s: &mut Sorte, agora: DateTime) -> R<PedidoDeHorarios> {
    let lido = horarios::ler(p, agora).ok_or("sem plano")?;
    let mut blocos = lido.blocos;
    let um = s.n(blocos.len());
    let novo = |nome: String| BlocoPedido {
        linha: None,
        bloco: Bloco {
            nome,
            inicio: Time::MIN,
            fim: Time::MIN,
        },
    };
    match s.n(6) {
        0 if blocos.len() > 1 => {
            blocos.remove(um);
        }
        // encolhe pelo fim ou pelo começo
        1 | 2 => {
            let b = &mut blocos[um].bloco;
            let dezenas = |t: Time| {
                usize::from(t.hour().unsigned_abs()) * 6
                    + usize::from(t.minute().unsigned_abs()) / 10
            };
            let meio = usize::midpoint(dezenas(b.inicio), dezenas(b.fim));
            if hora(meio)? > b.inicio {
                if s.sim(50) {
                    b.fim = hora(meio)?;
                } else {
                    b.inicio = hora(meio)?;
                }
            }
        }
        // nenhum bloco
        3 => {}
        // tira, cria e troca tudo de lugar
        _ => {
            blocos.retain(|_| s.sim(75));
            for _ in 0..s.n(3) {
                blocos.push(novo(format!("N{}", s.n(1000))));
            }
            if blocos.is_empty() {
                blocos.push(novo("Único".into()));
            }
            if s.sim(50) {
                let i = s.n(blocos.len());
                blocos.rotate_left(i);
            }
            let horas = horarios_sorteados(s, blocos.len())?;
            for (b, (inicio, fim)) in blocos.iter_mut().zip(horas) {
                (b.bloco.inicio, b.bloco.fim) = (inicio, fim);
            }
        }
    }
    if s.sim(25) {
        let i = s.n(blocos.len());
        blocos[i].bloco.nome = format!("R{}", s.n(1000));
    }
    let mut dias_ativos = lido.dias_ativos;
    if s.sim(30) {
        dias_ativos = vec![s.dia_da_semana()?];
        for dia in Weekday::Monday.cycle_forward().take(7) {
            if s.sim(70) {
                dias_ativos.push(dia);
            }
        }
    }
    Ok(PedidoDeHorarios {
        blocos,
        dias_ativos,
        tempo_livre_minutos_semana: if s.sim(30) {
            u16::try_from(s.n(8) * 60)?
        } else {
            lido.tempo_livre_minutos_semana
        },
        desde: if s.sim(60) {
            ValeDesde::Hoje
        } else {
            ValeDesde::Amanha
        },
    })
}

/// O que um dia mostra, bloco a bloco e fora o nome deles: a linha, o horário e o conteúdo; se é
/// de estudo; e o que foi feito, na linha em que foi.
#[derive(Debug, PartialEq)]
pub struct Foto {
    pub blocos: Vec<(Linha, Time, Time, Conteudo)>,
    pub de_estudo: bool,
    pub feitas: BTreeSet<(Linha, AssuntoId, u8, u16)>,
    pub atividades: BTreeSet<(Linha, String, u16)>,
}

/// Uma foto por dia, da semana em que o plano começa até a de `ate`.
pub fn fotos(p: &Plano, ate: Date) -> R<BTreeMap<Date, Foto>> {
    let mut fotos = BTreeMap::new();
    // o conteúdo não depende da fila, e sem ela a semana sai bem mais rápido
    let mut so_a_grade = p.clone();
    so_a_grade.filas.clear();
    so_a_grade.agendadas.clear();
    let mut segunda = p.inicio;
    while segunda.weekday() != Weekday::Monday {
        segunda = segunda.yesterday()?;
    }
    while segunda <= ate {
        // vista na segunda, a semana inteira ainda não passou e mostra o que a grade tem
        for d in semana::semana(&so_a_grade, segunda, segunda.at(0, 0, 0, 0)).dias {
            let blocos = rotina_em(p, d.dia)?.blocos;
            confere!(blocos.len() == d.celulas.len(), "blocos de {}", d.dia);
            let feitas = p.feitas.iter().filter(|f| f.tarefa.dia == d.dia);
            let atividades = p.atividades_feitas.iter().filter(|a| a.dia == d.dia);
            let foto = Foto {
                blocos: blocos
                    .into_iter()
                    .zip(d.celulas)
                    .map(|(b, c)| (b.linha, b.bloco.inicio, b.bloco.fim, c.conteudo))
                    .collect(),
                de_estudo: d.de_estudo,
                feitas: feitas
                    .map(|f| {
                        let (t, minutos) = (f.tarefa, motor::minutos_da_feita(p, f));
                        Ok((linha(p, d.dia, t.bloco)?, t.assunto, t.parte, minutos))
                    })
                    .collect::<R<_>>()?,
                atividades: atividades
                    .map(|a| Ok((linha(p, d.dia, a.bloco)?, a.nome.clone(), a.minutos)))
                    .collect::<R<_>>()?,
            };
            fotos.insert(d.dia, foto);
        }
        segunda = segunda.checked_add(1.week())?;
    }
    Ok(fotos)
}

/// Nenhuma tarefa sem bloco, nenhum bloco sobre outro e as rotinas em ordem.
pub fn vale(p: &Plano, hoje: Date) -> R {
    for t in motor::encaixar(p, hoje).tarefas {
        linha(p, t.dia, t.bloco)?;
    }
    for a in &p.agendadas {
        linha(p, a.dia, a.bloco)?;
    }
    for r in &p.rotinas {
        let sobrepostos = r
            .blocos
            .windows(2)
            .any(|par| par[1].bloco.inicio < par[0].bloco.fim);
        let vazio = r.blocos.iter().any(|b| b.bloco.inicio >= b.bloco.fim);
        confere!(!sobrepostos && !vazio, "blocos de {}: {r:?}", r.desde);
    }
    let em_ordem = p.rotinas.windows(2).all(|par| par[0].desde < par[1].desde);
    confere!(em_ordem, "rotinas fora de ordem");
    Ok(())
}

/// As abertas que o Hoje mostra, cada uma com o seu bloco.
fn abertas(hoje: &motor::Hoje) -> impl Iterator<Item = (&BlocoDoDia, &TarefaDeHoje)> {
    let tarefas = hoje.blocos.iter();
    tarefas
        .flat_map(|b| b.tarefas.iter().map(move |t| (b, t)))
        .filter(|(_, t)| !t.feita)
}

/// A mudança de `antes` para `depois`, com as regras da spec.
fn conferir_mudanca(
    antes: &Plano,
    depois: &Plano,
    pedido: &PedidoDeHorarios,
    efeito: &EfeitoNosHorarios,
    agora: DateTime,
) -> R {
    let hoje = agora.date();
    let vale_hoje = efeito.desde == Some(hoje)
        && hoje > antes.inicio.yesterday()?
        && pedido.desde == ValeDesde::Hoje
        && efeito.pergunta;
    let fim = hoje.max(antes.inicio).checked_add(8.days())?;
    let mut sem_as_seguradas = depois.clone();
    sem_as_seguradas.mudancas.truncate(antes.mudancas.len());
    let [era, ficou] = [fotos(antes, fim)?, fotos(&sem_as_seguradas, fim)?];
    let velhas: BTreeSet<Linha> = antes
        .rotinas
        .iter()
        .flat_map(|r| &r.blocos)
        .map(|b| b.linha)
        .chain(rotina_em(antes, hoje)?.blocos.iter().map(|b| b.linha))
        .collect();
    for (dia, foto) in &era {
        let nova = &ficou[dia];
        confere!(
            (&foto.feitas, &foto.atividades) == (&nova.feitas, &nova.atividades),
            "a feita de {dia} mudou de bloco"
        );
        if *dia < antes.inicio {
            continue;
        }
        if *dia < hoje || (*dia == hoje && !vale_hoje) {
            confere!(foto == nova, "{dia} mudou:\n{foto:?}\n{nova:?}");
        }
        if *dia == hoje {
            for b in foto.blocos.iter().filter(|b| b.2 <= agora.time()) {
                confere!(nova.blocos.contains(b), "o que acabou mudou: {b:?}");
            }
        }
        // a grade segue a linha, e o bloco novo nasce vazio
        for (linha, _, _, conteudo) in &nova.blocos {
            match foto.blocos.iter().find(|b| b.0 == *linha) {
                Some(b) if foto.de_estudo == nova.de_estudo => {
                    confere!(
                        b.3 == *conteudo,
                        "{linha:?} em {dia}: {:?} -> {conteudo:?}",
                        b.3
                    );
                }
                None if !velhas.contains(linha) => {
                    confere!(*conteudo == Conteudo::Livre, "bloco novo com {conteudo:?}");
                }
                _ => {}
            }
        }
        let trocas = |m: &MudancaNaGrade| matches!(m, MudancaNaGrade::Troca { .. });
        if *dia > hoje && !antes.mudancas.iter().any(trocas) {
            let pedido = pedido.dias_ativos.contains(&dia.weekday());
            confere!(
                nova.de_estudo == pedido,
                "{dia} de estudo: {}",
                nova.de_estudo
            );
        }
    }
    confere!(
        antes.dias_completos == depois.dias_completos,
        "o dourado mudou"
    );
    conferir_comecados(antes, depois, agora)?;
    for b in depois.rotinas.iter().flat_map(|r| &r.blocos) {
        if let Some(pedido) = pedido.blocos.iter().find(|p| p.linha == Some(b.linha)) {
            confere!(
                b.bloco.nome == pedido.bloco.nome,
                "o nome não mudou em todas"
            );
        }
    }
    let ultima = horarios::ler(depois, agora).ok_or("sem plano")?;
    confere!(
        ultima.blocos.len() == pedido.blocos.len(),
        "o cartão ficou {ultima:?}"
    );
    conferir_abertas(antes, depois, efeito, agora, vale_hoje)?;
    conferir_efeito(antes, depois, pedido, efeito, agora)
}

/// Nenhuma tarefa da fila entra num bloco de hoje que já começou e tinha tarefa; a grade só muda
/// para isso: Livre, só hoje, num bloco assim.
fn conferir_comecados(antes: &Plano, depois: &Plano, agora: DateTime) -> R {
    let hoje = agora.date();
    let tarefas = |p: &Plano| -> R<BTreeSet<(Linha, AssuntoId, u8)>> {
        let tarefas = motor::encaixar(p, hoje).tarefas.into_iter();
        tarefas
            .filter(|t| t.dia == hoje)
            .map(|t| Ok((linha(p, hoje, t.bloco)?, t.assunto, t.parte)))
            .collect()
    };
    let [era, ficou] = [tarefas(antes)?, tarefas(depois)?];
    let comecou = |l: Linha| -> R<bool> {
        let blocos = rotina_em(antes, hoje)?.blocos;
        let mut blocos = blocos.iter();
        Ok(blocos.any(|b| b.linha == l && b.bloco.inicio <= agora.time()))
    };
    // a feita em outro bloco ainda ocupa o bloco para o qual foi planejada
    let mostradas = motor::hoje(antes, agora).blocos.into_iter();
    let mostradas: BTreeSet<Linha> = mostradas
        .flat_map(|b| b.tarefas)
        .map(|t| linha(antes, hoje, t.bloco))
        .collect::<R<_>>()?;
    for t in ficou.difference(&era) {
        let presa = depois
            .agendadas
            .iter()
            .any(|a| (a.assunto, a.parte) == (t.1, t.2));
        let tinha = era.iter().any(|x| x.0 == t.0) || mostradas.contains(&t.0);
        let ocupado = tinha && comecou(t.0)?;
        confere!(
            presa || !ocupado,
            "{t:?} entrou num bloco já começado com tarefa"
        );
    }
    let (iguais, seguradas) = depois
        .mudancas
        .split_at_checked(antes.mudancas.len())
        .ok_or("a grade perdeu mudança")?;
    confere!(iguais == antes.mudancas, "a grade mudou");
    for m in seguradas {
        let MudancaNaGrade::Celula {
            desde,
            ate,
            bloco,
            conteudo,
        } = m
        else {
            return Err("trocou dias".into());
        };
        let so_hoje = *desde == hoje && *ate == Ate::Dia(hoje) && *conteudo == Conteudo::Livre;
        confere!(so_hoje && comecou(*bloco)?, "segurou {m:?}");
    }
    Ok(())
}

/// Nenhuma aberta de um bloco de hoje já começado some, e o efeito diz as que pulam.
fn conferir_abertas(
    antes: &Plano,
    depois: &Plano,
    efeito: &EfeitoNosHorarios,
    agora: DateTime,
    vale_hoje: bool,
) -> R {
    let (hoje, hora) = (agora.date(), agora.time());
    let [era, ficou] = [antes, depois].map(|p| motor::hoje(p, agora));
    let presa = |x: &TarefaDeHoje| {
        let mut presas = depois.agendadas.iter();
        presas.any(|a| (a.assunto, a.parte) == (x.assunto, x.parte))
    };
    let mut pulam = Vec::new();
    for (b, t) in abertas(&era) {
        if b.inicio >= hora && t.origem.is_none() {
            continue;
        }
        let Some((b1, x)) =
            abertas(&ficou).find(|(_, x)| (x.assunto, x.parte) == (t.assunto, t.parte))
        else {
            return Err(format!("{} sumiu de {}", t.nome, b.nome).into());
        };
        let mesmo = linha(antes, hoje, t.bloco)? == linha(depois, hoje, x.bloco)?;
        let acabou = b1.fim <= hora;
        let outro = ficou.blocos.iter().any(|z| z.fim > hora);
        let destino = linha(antes, hoje, t.bloco)?;
        let destino_fica = rotina_em(depois, hoje)?
            .blocos
            .iter()
            .any(|b| b.linha == destino && b.bloco.fim > hora);
        if acabou && outro && t.origem.is_some() && destino_fica {
            // a proteção da fila prendeu a Atrasada no bloco de onde veio: no destino, que ficou,
            // ela tomaria a vez da Atual
            confere!(presa(x), "{} voltou sem ser presa", t.nome);
        } else if (!acabou && !mesmo) || (acabou && b.fim > hora) {
            confere!(!acabou || !outro, "{} ficou no bloco cortado", t.nome);
            // no bloco seguinte, ou é Atrasada ou o lote a prendeu
            let atrasada = x.estado == EstadoTarefa::Atrasada;
            confere!(
                acabou || presa(x) || atrasada,
                "{} pulou como {:?}",
                t.nome,
                x.estado
            );
            pulam.push(Pulo {
                nome: t.nome.clone(),
                de: b.nome.clone(),
                para: (!acabou).then(|| b1.nome.clone()),
            });
        }
        // só muda a duração da que está num bloco que mudou de horário
        let horarios = |p: &Plano| -> R<BTreeSet<(Linha, Time, Time)>> {
            let blocos = rotina_em(p, hoje)?
                .blocos
                .into_iter()
                .filter(|b| b.cortado.is_none());
            Ok(blocos
                .map(|b| (b.linha, b.bloco.inicio, b.bloco.fim))
                .collect())
        };
        let mexeu = horarios(depois)?
            .difference(&horarios(antes)?)
            .next()
            .is_some();
        confere!(
            x.minutos == t.minutos || mexeu,
            "{}: {} -> {} min",
            t.nome,
            t.minutos,
            x.minutos
        );
    }
    confere!(
        vale_hoje || pulam.is_empty(),
        "pulou sem ser hoje: {pulam:?}"
    );
    confere!(
        pulam == efeito.pulam,
        "pulam {:?}, e o efeito diz {:?}",
        pulam,
        efeito.pulam
    );
    Ok(())
}

/// Cada presa continua no bloco dela ou volta para a fila com ele, e o efeito diz quantas voltam.
fn conferir_presas(antes: &Plano, depois: &Plano, efeito: &EfeitoNosHorarios, hoje: Date) -> R {
    let feitas: BTreeSet<_> = antes
        .feitas
        .iter()
        .map(|f| (f.tarefa.assunto, f.tarefa.parte))
        .collect();
    let mut voltam: BTreeMap<Linha, u32> = BTreeMap::new();
    for a in &antes.agendadas {
        let de = linha(antes, a.dia, a.bloco)?;
        let blocos = rotina_em(depois, a.dia)?.blocos;
        let onde = depois
            .agendadas
            .iter()
            .find(|x| (x.assunto, x.parte) == (a.assunto, a.parte));
        let Some(x) = onde else {
            confere!(
                !blocos.iter().any(|b| b.linha == de),
                "{a:?} solta sem o bloco sair"
            );
            if !feitas.contains(&(a.assunto, a.parte)) {
                *voltam.entry(de).or_default() += 1;
            }
            continue;
        };
        let para = linha(depois, x.dia, x.bloco)?;
        let cortado = blocos.iter().any(|b| b.linha == de && b.cortado.is_some());
        let feita = feitas.contains(&(a.assunto, a.parte));
        confere!(
            a.dia == x.dia && (de == para || feita || (cortado && a.dia == hoje)),
            "{a:?} foi para {x:?}"
        );
    }
    let quantas: Vec<u32> = efeito.voltam.iter().map(|v| v.quantas).collect();
    let esperadas: Vec<u32> = voltam.into_values().collect();
    confere!(
        quantas == esperadas,
        "voltam {esperadas:?}, e o efeito diz {:?}",
        efeito.voltam
    );
    Ok(())
}

/// O efeito mostrado, contra o plano depois de aplicado.
fn conferir_efeito(
    antes: &Plano,
    depois: &Plano,
    pedido: &PedidoDeHorarios,
    efeito: &EfeitoNosHorarios,
    agora: DateTime,
) -> R {
    let hoje = agora.date();
    match efeito.desde {
        Some(desde) => {
            let tem = depois.rotinas.iter().any(|r| r.desde == desde);
            confere!(tem, "nenhuma rotina começa em {desde}");
        }
        None => confere!(
            depois.rotinas.len() == antes.rotinas.len().max(1),
            "só o nome criou rotina"
        ),
    }

    conferir_presas(antes, depois, efeito, hoje)?;

    let termina = |p: &Plano| {
        let mut previsao = motor::encaixar(p, hoje).previsao;
        previsao.retain(|m, _| {
            if p.materias[m].apagada.is_some() {
                return false;
            }
            let partes = p.filas[m]
                .iter()
                .map(|a| usize::from(a.blocos))
                .sum::<usize>();
            let da_materia = |t: &&Tarefa| p.filas[m].iter().any(|a| a.id == t.assunto);
            p.feitas.iter().filter(|f| da_materia(&&f.tarefa)).count() < partes
        });
        previsao
    };
    let [era, fica] = [antes, depois].map(termina);
    confere!(
        efeito.termina_antes == era.values().max().copied(),
        "termina_antes"
    );
    confere!(efeito.termina == fica.values().max().copied(), "termina");
    for m in antes.materias.keys() {
        let (a, d) = (era.get(m).copied(), fica.get(m).copied());
        let dito = efeito.efeitos.iter().find(|e| e.materia == *m);
        confere!(
            dito.is_some() || a == d,
            "{m:?} mudou de {a:?} para {d:?} sem aviso"
        );
        confere!(
            dito.is_none_or(|e| (e.antes, e.termina) == (a, d)),
            "{dito:?}: {a:?} {d:?}"
        );
        confere!(
            dito.is_none() || a != d || d.is_none(),
            "{dito:?} não mudou"
        );
    }

    if hoje >= antes.inicio {
        let tempo =
            |p: &Plano, dia| Ok::<_, Box<dyn Error>>(rotina_em(p, dia)?.tempo_livre_minutos_semana);
        let segunda = hoje.checked_sub(i64::from(hoje.weekday().to_monday_zero_offset()).days())?;
        confere!(
            tempo(antes, segunda)? == tempo(depois, segunda)?,
            "o tempo livre desta semana mudou"
        );
        let seguinte = segunda.checked_add(1.week())?;
        confere!(
            tempo(depois, seguinte)? == pedido.tempo_livre_minutos_semana,
            "tempo livre"
        );
        confere!(
            efeito.tempo_livre_desde.is_none_or(|d| d == seguinte),
            "tempo_livre_desde"
        );
        confere!(
            efeito.tempo_livre_desde.is_some()
                || tempo(antes, seguinte.max(hoje.checked_add(8.days())?))?
                    == pedido.tempo_livre_minutos_semana,
            "o tempo livre mudou sem aviso"
        );
    }
    let novos = pedido.blocos.iter().filter(|b| b.linha.is_none()).count();
    confere!(efeito.sem_materia.len() == novos, "sem_materia");
    Ok(())
}

pub type Conta = BTreeMap<&'static str, u32>;

/// O plano, as mudanças gravadas (o plano de antes, as operações e as inversas) e quantas de cada
/// tipo.
pub struct Historia {
    pub plano: Plano,
    pub agora: DateTime,
    pub gravadas: Vec<(Plano, Vec<Operacao>, Vec<Operacao>)>,
    pub conta: Conta,
}

impl Historia {
    pub fn gravar(&mut self, tipo: &'static str, ops: &[Operacao]) -> R {
        let antes = self.plano.clone();
        let mut inversas = Vec::new();
        for op in ops {
            op.validar(&self.plano)?;
            inversas.push(op.inversa(&self.plano));
            op.aplicar(&mut self.plano)?;
        }
        inversas.reverse();
        self.gravadas.push((antes, ops.to_vec(), inversas));
        self.contar(tipo);
        Ok(())
    }

    pub fn contar(&mut self, tipo: &'static str) {
        *self.conta.entry(tipo).or_default() += 1;
    }

    pub fn passo(&mut self, s: &mut Sorte) -> R {
        match s.n(10) {
            0..=3 => self.mudar_horarios(s)?,
            4 | 5 => self.marcar(s)?,
            6 => self.mudar_grade(s)?,
            7 => self.mudar_semana(s)?,
            _ => self.passar_o_tempo(s)?,
        }
        Ok(())
    }

    fn mudar_horarios(&mut self, s: &mut Sorte) -> R {
        let pedido = pedido(&self.plano, s, self.agora)?;
        let antes = self.plano.clone();
        let (ops, efeito) = match horarios::mudar(&antes, &pedido, self.agora) {
            Ok(mudou) => mudou,
            Err(Erro::HojeNaoDa(motivo)) => {
                confere!(pedido.desde == ValeDesde::Hoje, "recusou hoje com Amanhã");
                let amanha = PedidoDeHorarios {
                    desde: ValeDesde::Amanha,
                    ..pedido
                };
                if let Ok((_, efeito)) = horarios::mudar(&antes, &amanha, self.agora) {
                    confere!(
                        efeito.hoje_nao_da == Some(motivo),
                        "{:?}",
                        efeito.hoje_nao_da
                    );
                }
                self.contar("hoje apagado");
                return Ok(());
            }
            Err(Erro::OntemSemResposta) => {
                self.contar("ontem sem resposta");
                return Ok(());
            }
            Err(Erro::LoteVazio) => {
                self.contar("nada mudou");
                return Ok(());
            }
            // o Histórico também muda a data limite
            Err(Erro::PlanoTerminou(_)) if self.agora.date() >= antes.limite => return Ok(()),
            Err(e) => return Err(format!("recusou {pedido:?}: {e}").into()),
        };
        let tipo = match efeito.desde {
            None => "só o nome",
            Some(_) if self.agora.date() < antes.inicio => "antes de começar",
            Some(d) if d == self.agora.date() => "mudou hoje",
            Some(_) => "mudou amanhã",
        };
        self.gravar(tipo, &ops)?;
        if self.plano.mudancas.len() > antes.mudancas.len() {
            self.contar("com bloco segurado");
        }
        if !efeito.pulam.is_empty() {
            self.contar("com pulo");
        }
        if !efeito.voltam.is_empty() {
            self.contar("com presa que volta");
        }
        vale(&self.plano, self.agora.date())?;
        conferir_mudanca(&antes, &self.plano, &pedido, &efeito, self.agora)
            .map_err(|e| format!("{e}\n{pedido:?}").into())
    }

    /// Marca a primeira aberta, ou uma adiantada; ou a atividade fixa.
    fn marcar(&mut self, s: &mut Sorte) -> R {
        let hoje = motor::hoje(&self.plano, self.agora);
        let dia = self.agora.date();
        let atividade = hoje
            .blocos
            .iter()
            .filter_map(|b| b.atividade.as_ref())
            .find(|a| !a.feita);
        if let Some(a) = atividade
            && s.sim(30)
        {
            let ops = operacoes::marcar_atividade(&self.plano, dia, a.bloco, self.agora)?;
            return self.gravar("atividade", &ops);
        }
        let abertas: Vec<_> = abertas(&hoje).collect();
        let i = if s.sim(70) { 0 } else { s.n(abertas.len()) };
        let Some((_, t)) = abertas.get(i) else {
            return Ok(());
        };
        let tarefa = Tarefa {
            dia,
            bloco: t.bloco,
            assunto: t.assunto,
            parte: t.parte,
        };
        let ops = operacoes::marcar_feita(&self.plano, tarefa, self.agora);
        self.gravar("feita", &ops)
    }

    fn mudar_grade(&mut self, s: &mut Sorte) -> R {
        let ultima = horarios::ler(&self.plano, self.agora).ok_or("sem plano")?;
        let lugar = LugarNaGrade {
            dia: s.dia_da_semana()?,
            bloco: u8::try_from(s.n(ultima.blocos.len()))?,
        };
        let conteudo = s.materia()?;
        let mudanca = MudancaNaRotina::Grade {
            celulas: vec![lugar],
            conteudo: conteudo.clone(),
        };
        if let Ok((ops, _)) = rotina::mudar(&self.plano, &mudanca, self.agora) {
            self.gravar("grade", &ops)?;
            let tabela = rotina::tabela(&self.plano);
            confere!(
                tabela.contains(&(lugar.dia, lugar.bloco, conteudo)),
                "a grade não ficou"
            );
        }
        Ok(())
    }

    fn mudar_semana(&mut self, s: &mut Sorte) -> R {
        let dia = self
            .agora
            .date()
            .checked_add(i64::try_from(s.n(9))?.days())?;
        let bloco = u8::try_from(s.n(rotina_em(&self.plano, dia)?.blocos.len()))?;
        let conteudo = if s.sim(30) {
            Conteudo::Livre
        } else {
            s.materia()?
        };
        let (tipo, troca) = if s.sim(60) {
            (
                "semana",
                Troca::Celula {
                    dia,
                    bloco,
                    conteudo: conteudo.clone(),
                },
            )
        } else {
            let b = dia.checked_add(i64::try_from(1 + s.n(3))?.days())?;
            ("troca de dias", Troca::Dias { a: dia, b })
        };
        let alcance = [
            Alcance::SoEstaSemana,
            Alcance::DaquiPraFrente,
            Alcance::AteOFimDaFase,
        ][s.n(3)];
        let mudanca = MudancaNaSemana::Troca { troca, alcance };
        if let Ok((ops, _)) = semana::mudar(&self.plano, &mudanca, self.agora) {
            self.gravar(tipo, &ops)?;
            if tipo == "semana" {
                let dias = semana::semana(&self.plano, dia, self.agora).dias;
                let d = dias.iter().find(|d| d.dia == dia).ok_or("sem o dia")?;
                confere!(
                    d.celulas[usize::from(bloco)].conteudo == conteudo,
                    "a célula não ficou"
                );
            }
        }
        Ok(())
    }

    /// Umas horas, ou o dia seguinte, em que quase sempre se responde o "Ficou de ontem"; às vezes,
    /// prendendo uma tarefa num dia escolhido.
    fn passar_o_tempo(&mut self, s: &mut Sorte) -> R {
        let hoje = self.agora.date();
        if s.sim(40) {
            let h = (usize::from(self.agora.hour().unsigned_abs()) + 1 + s.n(5)).min(23);
            self.agora = hoje.to_datetime(hora(h * 6 + s.n(6))?);
            return Ok(());
        }
        self.agora = hoje
            .tomorrow()?
            .to_datetime(hora((5 + s.n(12)) * 6 + s.n(6))?);
        let Some(ficou) = ontem::ficou_de_ontem(&self.plano, self.agora) else {
            return Ok(());
        };
        if s.sim(15) {
            return Ok(());
        }
        let mut escolhas = Vec::new();
        for a in ficou.tarefas {
            let dia = self
                .agora
                .date()
                .checked_add(i64::try_from(1 + s.n(4))?.days())?;
            let destino = match s.n(3) {
                0 => Destino::FilaAnda,
                1 => Destino::TempoLivre,
                // o Histórico também muda a data limite
                _ if dia > self.plano.limite => Destino::FilaAnda,
                _ => Destino::Dia {
                    dia,
                    bloco: u8::try_from(s.n(rotina_em(&self.plano, dia)?.blocos.len()))?,
                },
            };
            escolhas.push((a.tarefa, destino));
        }
        let ops = ontem::resolver(&self.plano, &escolhas, self.agora)?;
        self.gravar("ficou de ontem", &ops)
    }

    fn desfazer_tudo(&mut self) -> R {
        while let Some((antes, _, inversas)) = self.gravadas.pop() {
            for op in inversas {
                op.aplicar(&mut self.plano)?;
            }
            confere!(self.plano == antes, "desfazer não voltou");
        }
        Ok(())
    }
}

/// O plano curto de uma história, no primeiro dia dela.
pub fn comecar(s: &mut Sorte) -> R<Historia> {
    // seis semanas, e não dez meses: a fila que não termina é procurada até a data limite
    let mut plano = comum::plano(8, None)?;
    let [base, semestre, reta_final] = &mut plano.fases[..] else {
        return Err("a fixture tem três fases".into());
    };
    base.fim = date(2027, 1, 17);
    (semestre.inicio, semestre.fim) = (date(2027, 1, 18), date(2027, 2, 7));
    (reta_final.inicio, reta_final.fim) = (date(2027, 2, 8), date(2027, 2, 14));
    plano.limite = reta_final.fim;
    // começa até três dias antes do plano ou num dos primeiros seis
    let depois = if s.sim(15) {
        -1 - i64::try_from(s.n(3))?
    } else {
        i64::try_from(s.n(6))?
    };
    let primeiro = plano.inicio.checked_add(depois.days())?;
    plano.dia_resolvido = Some(primeiro.max(plano.inicio).yesterday()?);
    Ok(Historia {
        agora: primeiro.at(7, 0, 0, 0),
        plano,
        gravadas: Vec::new(),
        conta: BTreeMap::new(),
    })
}

fn historia(semente: u64, conta: &mut Conta) -> R {
    let s = &mut Sorte::da_semente(semente);
    let mut historia = comecar(s)?;
    historia.conta = std::mem::take(conta);
    let fim = (0..10)
        .try_for_each(|passo| {
            let r = historia.passo(s);
            r.map_err(|e| format!("passo {passo}, {}: {e}", historia.agora))
        })
        .map_err(Into::into)
        .and_then(|()| historia.desfazer_tudo());
    *conta = historia.conta;
    fim
}

/// `quantas` histórias, com as sementes depois de `base`; falha com as primeiras que quebraram.
pub fn rodar(base: u64, quantas: u64) -> R {
    // sem isto, uma mudança no sorteio poderia deixar de exercitar uma regra sem ninguém ver
    let tipos = [
        "mudou hoje",
        "mudou amanhã",
        "só o nome",
        "antes de começar",
        "hoje apagado",
        "com pulo",
        "com presa que volta",
        "com bloco segurado",
        "feita",
        "atividade",
        "grade",
        "semana",
        "troca de dias",
        "ficou de ontem",
    ];
    let fios = std::thread::available_parallelism().map_or(4, |n| n.get() as u64);
    rodar_com(base, quantas, fios, historia, &tipos)
}

/// `rodar` com outra `historia`; cada um dos `tipos` tem de aparecer.
pub fn rodar_com(
    base: u64,
    quantas: u64,
    fios: u64,
    historia: fn(u64, &mut Conta) -> R,
    tipos: &[&str],
) -> R {
    let feito: Vec<_> = std::thread::scope(|escopo| {
        let fios: Vec<_> = (0..fios)
            .map(|fio| {
                escopo.spawn(move || {
                    let (mut conta, mut erros) = (BTreeMap::new(), Vec::new());
                    for semente in (base + 1..=base + quantas).filter(|s| s % fios == fio) {
                        if let Err(e) = historia(semente, &mut conta) {
                            erros.push(format!("semente {semente}: {e}"));
                        }
                    }
                    (conta, erros)
                })
            })
            .collect();
        fios.into_iter()
            .map(std::thread::ScopedJoinHandle::join)
            .collect()
    });
    let (mut conta, mut erros) = (BTreeMap::<&str, u32>::new(), Vec::new());
    for fio in feito {
        let (c, e) = fio.map_err(|_| "uma história entrou em pânico")?;
        for (tipo, n) in c {
            *conta.entry(tipo).or_default() += n;
        }
        erros.extend(e);
    }
    println!("{quantas} histórias, {} erros: {conta:?}", erros.len());
    for e in erros.iter().take(4) {
        println!("- {e}");
    }
    confere!(erros.is_empty(), "{} histórias com erro", erros.len());
    for tipo in tipos {
        confere!(conta.contains_key(tipo), "nenhuma história com \"{tipo}\"");
    }
    Ok(())
}
