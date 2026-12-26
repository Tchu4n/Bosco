//! Os blocos, os dias de estudo e o tempo livre depois do Começar (Plano 7). O efeito mostrado e o
//! lote gravado saem da mesma função, `mudar`; o que o cartão mostra, de `ler`.

use std::collections::{BTreeMap, BTreeSet};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time, Weekday};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::fila::{self, EfeitoNaFila};
use crate::modelo::{
    Agendada, Ate, AtividadeFeita, Bloco, BlocoDaRotina, Conteudo, Feita, Linha, MudancaNaGrade,
    Plano, RotinaDoPlano, Tarefa,
};
use crate::motor::{self, TarefaDeHoje};
use crate::ontem;
use crate::operacoes::Operacao;
use crate::rotina;

/// Quando os blocos novos começam a valer, com o plano já começado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum ValeDesde {
    Hoje,
    Amanha,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct BlocoPedido {
    /// A linha que o bloco já tem na grade; `None` no bloco novo.
    pub linha: Option<Linha>,
    pub bloco: Bloco,
}

/// O cartão como a pessoa o deixou, com todos os blocos, em qualquer ordem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PedidoDeHorarios {
    pub blocos: Vec<BlocoPedido>,
    #[serde(with = "crate::modelo::dias_iso")]
    #[cfg_attr(feature = "specta", specta(type = Vec<u8>))] // número ISO, como o serde escreve
    pub dias_ativos: Vec<Weekday>,
    pub tempo_livre_minutos_semana: u16,
    /// Só conta se algum bloco foi criado, tirado ou mudou de horário: os dias e o tempo livre
    /// mudam sempre de amanhã em diante.
    pub desde: ValeDesde,
}

/// O que o cartão mostra: a última rotina, mesmo que ela ainda não tenha começado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Horarios {
    pub blocos: Vec<BlocoPedido>,
    #[serde(with = "crate::modelo::dias_iso")]
    #[cfg_attr(feature = "specta", specta(type = Vec<u8>))] // número ISO, como o serde escreve
    pub dias_ativos: Vec<Weekday>,
    pub tempo_livre_minutos_semana: u16,
    /// A data limite, do dia dela em diante: nada mais muda.
    pub terminou: Option<Date>,
}

/// Por que a mudança não pode começar hoje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum HojeNaoDa {
    /// Sairia de hoje este bloco, que ainda não começou e já tem algo feito.
    ComFeito(String),
    /// Hoje ficaria sem nenhum bloco.
    SemBloco,
}

/// A tarefa aberta que sai do bloco em que o Hoje a mostrava.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Pulo {
    /// O nome do assunto.
    pub nome: String,
    pub de: String,
    /// `None` se não há outro bloco hoje: ela aparece no "Ficou de ontem" de amanhã.
    pub para: Option<String>,
}

/// As tarefas presas a um bloco que saiu: voltam para a fila.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Voltam {
    pub bloco: String,
    pub quantas: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct EfeitoNosHorarios {
    /// O dia em que a mudança começa; `None` se só os nomes mudam.
    pub desde: Option<Date>,
    /// A escolha entre hoje e amanhã aparece.
    pub pergunta: bool,
    /// Vem também com "Amanhã" escolhido, para a tela apagar o "Hoje".
    pub hoje_nao_da: Option<HojeNaoDa>,
    /// As matérias cuja data em que terminam mudou, como na fila.
    pub efeitos: Vec<EfeitoNaFila>,
    /// Quando o plano termina: a última data entre as matérias com assunto aberto.
    pub termina_antes: Option<Date>,
    pub termina: Option<Date>,
    pub pulam: Vec<Pulo>,
    pub voltam: Vec<Voltam>,
    /// A segunda em que o tempo livre novo começa; `None` se ele não mudou, ou se o plano ainda não
    /// começou e tudo vale desde o primeiro dia.
    pub tempo_livre_desde: Option<Date>,
    /// Os blocos criados, que nascem sem matéria.
    pub sem_materia: Vec<String>,
}

/// O lote da mudança e o efeito dele. O nome de um bloco muda em todas as rotinas; o resto, de
/// hoje ou de amanhã em diante, ou desde o primeiro dia do plano que ainda não começou.
///
/// # Errors
/// `PlanoTerminou` no dia da data limite e depois; `LoteVazio` se nada mudaria; `HojeNaoDa` se a
/// pessoa escolheu "Hoje" e não dá; `BlocoInexistente` se a linha pedida não está na última rotina,
/// ou se não há mais linha livre; `SemBloco`, `SemDia`, `BlocoInvalido`, `BlocosSobrepostos` e
/// `RotinasInvalidas` (duas vezes a mesma linha); `OntemSemResposta`.
pub fn mudar(
    plano: &Plano,
    pedido: &PedidoDeHorarios,
    agora: DateTime,
) -> Result<(Vec<Operacao>, EfeitoNosHorarios), Erro> {
    // sem os segundos: os horários são em minutos, e o bloco cortado termina em `agora`
    let agora = agora.date().at(agora.hour(), agora.minute(), 0, 0);
    let hoje = agora.date();
    if hoje >= plano.limite {
        return Err(Erro::PlanoTerminou(plano.limite));
    }
    let mut rotinas = rotinas(plano);
    let era = ultima(plano);
    let blocos = com_linhas(plano, &rotinas, &pedido.blocos)?;
    let nova = RotinaDoPlano {
        desde: hoje.max(plano.inicio),
        blocos,
        dias_ativos: em_ordem(&pedido.dias_ativos),
        tempo_livre_minutos_semana: pedido.tempo_livre_minutos_semana,
    };
    Operacao::DefinirRotinas(vec![nova.clone()]).validar(plano)?;

    let horarios = |r: &RotinaDoPlano| -> Vec<(Linha, Time, Time)> {
        let blocos = r.blocos.iter();
        blocos
            .map(|b| (b.linha, b.bloco.inicio, b.bloco.fim))
            .collect()
    };
    let mudou_blocos = horarios(&nova) != horarios(&era);
    let mudou_tempo = nova.tempo_livre_minutos_semana != era.tempo_livre_minutos_semana;
    let so_nomes = !mudou_blocos && !mudou_tempo && nova.dias_ativos == em_ordem(&era.dias_ativos);
    let renomeou = dar_nomes(&mut rotinas, &nova.blocos);
    if so_nomes && !renomeou {
        return Err(Erro::LoteVazio);
    }

    let comecou = hoje >= plano.inicio;
    let pergunta = mudou_blocos && comecou;
    let (mut desde, mut hoje_nao_da) = (None, None);
    if !so_nomes && !comecou {
        rotinas = vec![nova];
        desde = Some(plano.inicio);
    } else if !so_nomes {
        // a primeira já valia antes do `desde` dela, e não pode sair com as que ainda não começaram
        if let Some(primeira) = rotinas.first_mut() {
            primeira.desde = primeira.desde.min(plano.inicio);
        }
        let amanha = hoje.saturating_add(1.day());
        rotinas.retain(|r| r.desde <= hoje);
        desde = Some(amanha);
        if pergunta && let Some(vale) = rotinas.last().cloned() {
            let de_hoje = RotinaDoPlano {
                desde: hoje,
                blocos: blocos_de_hoje(&vale.blocos, &nova.blocos, agora.time()),
                ..vale
            };
            hoje_nao_da = por_que_nao_hoje(plano, &de_hoje);
            if pedido.desde == ValeDesde::Hoje {
                if let Some(motivo) = hoje_nao_da {
                    return Err(Erro::HojeNaoDa(motivo));
                }
                rotinas.retain(|r| r.desde < hoje);
                rotinas.push(de_hoje);
                desde = Some(hoje);
            }
        }
        rotinas.push(RotinaDoPlano {
            desde: amanha,
            ..nova
        });
    }

    let ops = trocar(plano, rotinas, desde.unwrap_or(hoje), agora)?;
    let mut depois = plano.clone();
    rotina::aplicar(&mut depois, &ops)?;
    let termina = |p| fila::quando_terminam(p, hoje).into_values().max();
    let efeito = EfeitoNosHorarios {
        desde,
        pergunta,
        hoje_nao_da,
        // ninguém pediu uma matéria: a que não terminava e continua sem terminar não é efeito
        efeitos: fila::efeitos(plano, &depois, &[], hoje),
        termina_antes: termina(plano),
        termina: termina(&depois),
        pulam: pulam(plano, &depois, agora),
        voltam: voltam(plano, &depois),
        tempo_livre_desde: (mudou_tempo && comecou)
            .then(|| motor::segunda_de(hoje).saturating_add(1.week())),
        sem_materia: pedido
            .blocos
            .iter()
            .filter(|b| b.linha.is_none())
            .map(|b| b.bloco.nome.clone())
            .collect(),
    };
    Ok((ops, efeito))
}

/// O lote que põe estas `rotinas`, iguais às de antes até a véspera de `mexe`. O que está preso ou
/// feito de `mexe` em diante vai com o bloco dele para a posição nova; a presa de um bloco que saiu
/// volta para a fila; e a aberta presa a um bloco cortado agora passa para o próximo de hoje. Leva
/// também a proteção do dia em andamento (`segurar_hoje`, `fila::proteger`) e os dias
/// respondidos (`ontem::dias_sem_aberta`).
///
/// # Errors
/// `BlocoInexistente` se sairia um bloco com algo feito; `RotinasInvalidas` e os erros dos blocos;
/// `OntemSemResposta`.
pub(crate) fn trocar(
    plano: &Plano,
    rotinas: Vec<RotinaDoPlano>,
    mexe: Date,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let hoje = agora.date();
    let mut depois = plano.clone();
    depois.rotinas.clone_from(&rotinas);
    let acabou = |p: &Plano, bloco: u8| {
        let blocos = motor::blocos_em(p, hoje);
        let bloco = blocos.get(usize::from(bloco));
        bloco.is_some_and(|b| b.fim <= agora.time())
    };
    let ja_feitas = motor::feitas(plano);
    let (mut ops, mut poe) = levar_feitas(plano, &depois, mexe)?;
    for a in plano.agendadas.iter().filter(|a| a.dia >= mexe) {
        let mut onde = motor::mesma_linha(plano, &depois, a.dia, a.bloco);
        if let Some(bloco) = onde
            && a.dia == hoje
            && !ja_feitas.contains(&(a.assunto, a.parte))
            && acabou(&depois, bloco)
            && !acabou(plano, a.bloco)
        {
            let blocos = (0..=u8::MAX).take(motor::blocos_em(&depois, hoje).len());
            let mut seguintes = blocos.filter(|b| *b > bloco && !acabou(&depois, *b));
            onde = seguintes.next().or(onde);
        }
        if onde != Some(a.bloco) {
            ops.push(Operacao::Desagendar(*a));
            poe.extend(onde.map(|bloco| {
                Operacao::Agendar(Agendada {
                    bloco,
                    minutos: motor::minutos_da_agendada(plano, a),
                    ..*a
                })
            }));
        }
    }
    ops.push(Operacao::DefinirRotinas(rotinas));
    ops.extend(poe);
    let mut depois = plano.clone();
    rotina::aplicar(&mut depois, &ops)?;
    // repete: o bloco segurado gasta tempo livre, que pode sair de outro já começado
    loop {
        let mut protegido = depois.clone();
        let protecao = fila::proteger(plano, &mut protegido, agora)?;
        let segurar = segurar_hoje(plano, &protegido, agora);
        if segurar.is_empty() {
            ops.extend(protecao);
            break;
        }
        rotina::aplicar(&mut depois, &segurar)?;
        ops.extend(segurar);
    }
    ops.extend(ontem::dias_sem_aberta(plano, agora));
    Ok(ops)
}

/// O bloco de hoje que já começou e tinha tarefa, presa ou feita, fica Livre, só hoje, se a fila
/// poria outra nele, porque deixou de ser tempo livre ou porque a presa dele passou para o próximo:
/// `fila::proteger` segura as tarefas dele, mas não impede outra de entrar. O vazio pode receber.
fn segurar_hoje(plano: &Plano, depois: &Plano, agora: DateTime) -> Vec<Operacao> {
    let hoje = agora.date();
    let de_hoje = |p: &Plano| -> Vec<Tarefa> {
        let tarefas = motor::encaixar(p, hoje).tarefas.into_iter();
        tarefas.filter(|t| t.dia == hoje).collect()
    };
    let era = de_hoje(plano);
    // a planejada para ele e feita em outro bloco também o ocupava
    let planejadas = motor::planejados(plano, hoje, &BTreeSet::new());
    let presas = motor::presas(depois);
    let entraram: BTreeSet<Linha> = de_hoje(depois)
        .iter()
        .filter(|t| !presas.contains(&(t.assunto, t.parte)))
        .filter_map(|t| {
            let bloco = motor::mesma_linha(depois, plano, hoje, t.bloco)?;
            let blocos = motor::blocos_em(plano, hoje);
            let comecou =
                motor::bloco_de_hoje_comecou(hoje, blocos.get(usize::from(bloco))?, agora);
            let mut ocupados = era.iter().map(|x| &x.bloco).chain(planejadas.values());
            let tinha = ocupados.any(|b| *b == bloco);
            let estava = era.contains(&Tarefa { bloco, ..*t });
            (comecou && tinha && !estava).then(|| motor::linha_em(plano, hoje, bloco))?
        })
        .collect();
    let livre = |bloco| {
        Operacao::MudarGrade(MudancaNaGrade::Celula {
            desde: hoje,
            ate: Ate::Dia(hoje),
            bloco,
            conteudo: Conteudo::Livre,
        })
    };
    entraram.into_iter().map(livre).collect()
}

/// O que tira cada tarefa e atividade feita, de `mexe` em diante, da posição que tinha em `antes`, e
/// o que a põe na do mesmo bloco em `depois`. É o único lugar daqui que lê e regrava as feitas. A
/// gravada sem minutos passa a guardar os que o Hoje mostrava: vinham do bloco, que pode mudar.
///
/// # Errors
/// `BlocoInexistente` da que perderia o bloco.
fn levar_feitas(
    antes: &Plano,
    depois: &Plano,
    mexe: Date,
) -> Result<(Vec<Operacao>, Vec<Operacao>), Erro> {
    let leva = |dia, bloco| {
        motor::mesma_linha(antes, depois, dia, bloco).ok_or(Erro::BlocoInexistente(bloco))
    };
    let (mut tira, mut poe) = (Vec::new(), Vec::new());
    for f in antes.feitas.iter().filter(|f| f.tarefa.dia >= mexe) {
        let bloco = leva(f.tarefa.dia, f.tarefa.bloco)?;
        if bloco != f.tarefa.bloco || f.minutos == 0 {
            tira.push(Operacao::DesmarcarFeita(*f));
            let minutos = if f.minutos > 0 {
                f.minutos
            } else {
                motor::minutos_no_hoje(antes, &f.tarefa, Time::midnight())
            };
            let tarefa = Tarefa { bloco, ..f.tarefa };
            poe.push(Operacao::MarcarFeita(Feita { tarefa, minutos }));
        }
    }
    for a in antes.atividades_feitas.iter().filter(|a| a.dia >= mexe) {
        let bloco = leva(a.dia, a.bloco)?;
        if bloco != a.bloco {
            tira.push(Operacao::DesmarcarAtividade(a.clone()));
            let a = a.clone();
            poe.push(Operacao::MarcarAtividade(AtividadeFeita { bloco, ..a }));
        }
    }
    Ok((tira, poe))
}

/// O que o cartão mostra, visto em `agora`. `None` sem plano.
#[must_use]
pub fn ler(plano: &Plano, agora: DateTime) -> Option<Horarios> {
    if plano.fases.is_empty() {
        return None;
    }
    let ultima = ultima(plano);
    let blocos = ultima.blocos.into_iter().map(|b| BlocoPedido {
        linha: Some(b.linha),
        bloco: b.bloco,
    });
    Some(Horarios {
        blocos: blocos.collect(),
        dias_ativos: ultima.dias_ativos,
        tempo_livre_minutos_semana: ultima.tempo_livre_minutos_semana,
        terminou: (agora.date() >= plano.limite).then_some(plano.limite),
    })
}

/// A rotina que a pessoa vê e muda: a mais nova.
fn ultima(plano: &Plano) -> RotinaDoPlano {
    let ultima = plano.rotinas.last().cloned();
    ultima.unwrap_or_else(|| do_comeco(plano))
}

/// As rotinas do plano, com a do começo se ainda não houve mudança.
fn rotinas(plano: &Plano) -> Vec<RotinaDoPlano> {
    if plano.rotinas.is_empty() {
        vec![do_comeco(plano)]
    } else {
        plano.rotinas.clone()
    }
}

/// A rotina com que o plano começou. Sem blocos ou dias gravados (banco do Plano 1), os blocos
/// padrão e todos os dias, que é o que o motor já lê ali.
fn do_comeco(plano: &Plano) -> RotinaDoPlano {
    let blocos = motor::blocos_em(plano, plano.inicio);
    let dias_ativos = if plano.dias_ativos.is_empty() {
        Weekday::Monday.cycle_forward().take(7).collect()
    } else {
        plano.dias_ativos.clone()
    };
    RotinaDoPlano {
        desde: plano.inicio,
        blocos: (0..=u8::MAX)
            .zip(blocos.iter())
            .map(|(i, b)| BlocoDaRotina {
                linha: Linha(i),
                bloco: b.clone(),
                cortado: None,
            })
            .collect(),
        dias_ativos,
        tempo_livre_minutos_semana: plano.tempo_livre_minutos_semana,
    }
}

/// Os blocos do pedido em ordem de horário, cada um com a sua linha: a que já tinha, ou a próxima
/// livre, 1 + a maior em uso nas rotinas e na grade (D2). Assim o bloco novo nasce vazio.
fn com_linhas(
    plano: &Plano,
    rotinas: &[RotinaDoPlano],
    pedidos: &[BlocoPedido],
) -> Result<Vec<BlocoDaRotina>, Erro> {
    let nas_rotinas = rotinas.iter().flat_map(|r| &r.blocos).map(|b| b.linha.0);
    let nas_mudancas = plano.mudancas.iter().filter_map(|m| match m {
        MudancaNaGrade::Celula { bloco, .. } => Some(bloco.0),
        MudancaNaGrade::Troca { .. } => None,
    });
    let nas_fases = plano.fases.iter().filter_map(|f| f.grade.as_ref());
    let em_uso = nas_rotinas
        .chain(nas_mudancas)
        .chain(nas_fases.flatten().map(|c| c.bloco));
    let mut livres = em_uso.max().map_or(0, |maior| u16::from(maior) + 1)..;
    let atuais = ultima(plano).blocos;
    let mut blocos = Vec::new();
    for BlocoPedido { linha, bloco } in pedidos {
        let linha = match linha {
            Some(linha) if atuais.iter().any(|b| b.linha == *linha) => *linha,
            Some(linha) => return Err(Erro::BlocoInexistente(linha.0)),
            None => {
                let livre = livres.next().and_then(|l| u8::try_from(l).ok());
                Linha(livre.ok_or(Erro::BlocoInexistente(u8::MAX))?)
            }
        };
        blocos.push(BlocoDaRotina {
            linha,
            bloco: bloco.clone(),
            cortado: None,
        });
    }
    blocos.sort_by_key(|b| b.bloco.inicio);
    Ok(blocos)
}

/// Põe nas rotinas os nomes de `blocos`, pela linha; `true` se algum mudou.
fn dar_nomes(rotinas: &mut [RotinaDoPlano], blocos: &[BlocoDaRotina]) -> bool {
    let mut mudou = false;
    for b in rotinas.iter_mut().flat_map(|r| &mut r.blocos) {
        if let Some(novo) = blocos.iter().find(|n| n.linha == b.linha)
            && novo.bloco.nome != b.bloco.nome
        {
            b.bloco.nome.clone_from(&novo.bloco.nome);
            mudou = true;
        }
    }
    mudou
}

/// Os blocos de hoje com a mudança valendo já, às `hora`: a tabela "O bloco de hoje" de
/// `docs/sistema/dia-e-tarefas.md`. O que começa exatamente em `hora` ainda não começou, senão dois
/// blocos se sobreporiam.
fn blocos_de_hoje(
    antes: &[BlocoDaRotina],
    novos: &[BlocoDaRotina],
    hora: Time,
) -> Vec<BlocoDaRotina> {
    let ate = |b: &BlocoDaRotina, inicio: Time, fim: Time| BlocoDaRotina {
        bloco: Bloco {
            nome: b.bloco.nome.clone(),
            inicio,
            fim,
        },
        ..b.clone()
    };
    let mut blocos = Vec::new();
    for b in antes {
        let Bloco { inicio, fim, .. } = b.bloco;
        let novo = novos.iter().find(|n| n.linha == b.linha);
        // o que ainda vale nesta hora ou mais tarde
        let novo = novo.filter(|n| n.bloco.fim > hora);
        blocos.extend(match novo {
            _ if fim <= hora => Some(b.clone()),
            Some(n) if inicio < hora && n.bloco.inicio <= hora => Some(ate(n, inicio, n.bloco.fim)),
            Some(n) => Some(ate(n, n.bloco.inicio.max(hora), n.bloco.fim)),
            None if inicio < hora => Some(BlocoDaRotina {
                cortado: Some(b.bloco.minutos()),
                ..ate(b, inicio, hora)
            }),
            None => None,
        });
    }
    let criados = novos
        .iter()
        .filter(|n| n.bloco.fim > hora && !antes.iter().any(|b| b.linha == n.linha));
    blocos.extend(criados.map(|n| ate(n, n.bloco.inicio.max(hora), n.bloco.fim)));
    blocos.sort_by_key(|b| b.bloco.inicio);
    blocos
}

/// O motivo para `de_hoje` não poder ser a rotina de hoje.
fn por_que_nao_hoje(plano: &Plano, de_hoje: &RotinaDoPlano) -> Option<HojeNaoDa> {
    let hoje = de_hoje.desde;
    let depois = Plano {
        rotinas: vec![de_hoje.clone()],
        ..plano.clone()
    };
    // só sai o que ainda não começou: os outros ficam, inteiros ou cortados
    if let Err(Erro::BlocoInexistente(bloco)) = levar_feitas(plano, &depois, hoje) {
        let blocos = motor::blocos_em(plano, hoje);
        let nome = blocos.get(usize::from(bloco)).map(|b| b.nome.clone());
        return Some(HojeNaoDa::ComFeito(nome.unwrap_or_default()));
    }
    de_hoje.blocos.is_empty().then_some(HojeNaoDa::SemBloco)
}

/// As abertas de um bloco de hoje já começado, ou Atrasadas, que o Hoje passa a mostrar em outro, e
/// as que ficam num bloco que já acabou porque não há outro. A que `fila::proteger` prende no bloco
/// de origem, com outro bloco à frente, não pulou: é a proteção de sempre.
fn pulam(antes: &Plano, depois: &Plano, agora: DateTime) -> Vec<Pulo> {
    let (hoje, hora) = (agora.date(), agora.time());
    let ficou = motor::hoje(depois, agora);
    let ficou: Vec<_> = ficou.blocos.iter().flat_map(|b| &b.tarefas).collect();
    let blocos = motor::blocos_em(depois, hoje);
    let ha_outro = blocos.iter().any(|b| b.fim > hora);
    let mut pulam = Vec::new();
    for b in motor::hoje(antes, agora).blocos {
        for t in &b.tarefas {
            if t.feita || (b.inicio >= hora && t.origem.is_none()) {
                continue;
            }
            let mesma = |x: &&&TarefaDeHoje| (x.assunto, x.parte) == (t.assunto, t.parte);
            let Some(onde) = ficou.iter().find(mesma).map(|x| x.bloco) else {
                continue;
            };
            let Some(para) = blocos.get(usize::from(onde)) else {
                continue;
            };
            let acabou = para.fim <= hora;
            let mudou = motor::mesma_linha(antes, depois, hoje, t.bloco) != Some(onde);
            if (mudou && !acabou) || (acabou && b.fim > hora && !ha_outro) {
                pulam.push(Pulo {
                    nome: t.nome.clone(),
                    de: b.nome.clone(),
                    para: (!acabou).then(|| para.nome.clone()),
                });
            }
        }
    }
    pulam
}

/// Quantas presas abertas de cada bloco foram soltas.
fn voltam(antes: &Plano, depois: &Plano) -> Vec<Voltam> {
    let (feitas, ficaram) = (motor::feitas(antes), motor::presas(depois));
    let mut por_linha: BTreeMap<Linha, u32> = BTreeMap::new();
    for a in &antes.agendadas {
        let parte = (a.assunto, a.parte);
        if !feitas.contains(&parte)
            && !ficaram.contains(&parte)
            && let Some(linha) = motor::linha_em(antes, a.dia, a.bloco)
        {
            *por_linha.entry(linha).or_default() += 1;
        }
    }
    por_linha
        .into_iter()
        .filter_map(|(linha, quantas)| {
            let bloco = motor::nome_da_linha(antes, linha)?;
            Some(Voltam { bloco, quantas })
        })
        .collect()
}

/// Os dias da semana de segunda a domingo, sem repetir.
fn em_ordem(dias: &[Weekday]) -> Vec<Weekday> {
    let semana = Weekday::Monday.cycle_forward().take(7);
    semana.filter(|dia| dias.contains(dia)).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::{AssuntoId, MateriaId};
    use jiff::civil::date;

    /// Matemática o dia todo, com a da Tarde (150 min) já feita e marcada na Manhã (290 min). Sem a
    /// Tarde, ela tomaria a vez da que está na Noite: é presa fora do caminho, com os 150 min.
    #[test]
    fn feita_planejada_para_o_bloco_que_saiu_conserva_a_duracao()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut antes: Plano = serde_json::from_str(include_str!("../tests/fixtures/semana.json"))?;
        let segunda = date(2027, 1, 4);
        antes.dia_resolvido = Some(date(2027, 1, 3));
        antes.mudancas = [1, 2]
            .map(|bloco| MudancaNaGrade::Celula {
                desde: segunda,
                ate: Ate::Sempre,
                bloco: Linha(bloco),
                conteudo: Conteudo::Materia(MateriaId(1)),
            })
            .to_vec();
        antes.feitas = [1001, 1002]
            .map(|id| Tarefa {
                dia: segunda,
                bloco: 0,
                assunto: AssuntoId(id),
                parte: 1,
            })
            .map(Feita::from)
            .to_vec();
        let agora = segunda.at(9, 0, 0, 0);
        let tarefas = |p: &Plano| -> Vec<(u32, bool, u16)> {
            let blocos = motor::hoje(p, agora).blocos.into_iter();
            blocos
                .flat_map(|b| b.tarefas)
                .map(|t| (t.assunto.0, t.feita, t.minutos))
                .collect()
        };
        let esperadas = [(1001, true, 290), (1002, true, 150), (1003, false, 120)];
        assert_eq!(tarefas(&antes), esperadas);

        let mut rotinas = rotinas(&antes);
        rotinas[0].blocos.remove(1);
        let ops = trocar(&antes, rotinas, segunda, agora)?;
        let mut depois = antes.clone();
        rotina::aplicar(&mut depois, &ops)?;
        assert_eq!(tarefas(&depois), esperadas);
        Ok(())
    }
}
