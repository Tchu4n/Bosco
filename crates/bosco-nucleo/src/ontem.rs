//! O "Ficou de ontem" (decisão D4 do plano 3): as tarefas que os dias passados deixaram
//! abertas e para onde cada uma vai. Puro: o plano e o `agora` entram por parâmetro.

use std::collections::BTreeSet;

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{Agendada, AssuntoId, Feita, MateriaId, Plano, Tarefa, TipoFase};
use crate::motor;
use crate::operacoes::Operacao;
use crate::semana;

/// O que a janela mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct FicouDeOntem {
    /// O último dia com tarefa aberta ("Segunda terminou com 1 tarefa aberta").
    pub dia: Date,
    /// Em ordem de dia e bloco.
    pub tarefas: Vec<Aberta>,
    /// O "No próximo tempo livre"; `None` se não há nenhum até a data limite.
    pub tempo_livre: Option<(Date, u8)>,
    /// Os blocos de hoje em diante, para escolher o bloco de um dia: os de hoje e os de cada
    /// rotina que ainda vai começar, em ordem de data.
    pub blocos: Vec<BlocosDesde>,
    /// Os blocos de hoje que já tinham acabado em `agora`: não servem de destino para hoje.
    pub blocos_acabados: Vec<u8>,
    /// A data limite do plano (para o aviso de que uma matéria passa dela).
    pub limite: Date,
}

/// Os blocos que valem de `desde` até a entrada seguinte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct BlocosDesde {
    pub desde: Date,
    /// Na ordem do bloco.
    pub nomes: Vec<String>,
}

/// Uma tarefa que ficou aberta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Aberta {
    /// No dia e no bloco para os quais foi planejada.
    pub tarefa: Tarefa,
    pub nome: String,
    pub materia: String,
    pub materia_cor: String,
    /// A duração do bloco para o qual foi planejada.
    pub minutos: u16,
    /// O destino que já vem marcado: "No próximo tempo livre" se ela cabe no tempo livre da
    /// semana, senão "A fila anda".
    pub padrao: Destino,
    /// O dia e o bloco para onde ela vai se for para o tempo livre; `None` sem tempo livre.
    pub tempo_livre: Option<(Date, u8)>,
}

/// Para onde a tarefa aberta vai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Destino {
    TempoLivre,
    Dia { dia: Date, bloco: u8 },
    FilaAnda,
}

/// Quanto a previsão de uma matéria muda de um plano para outro (`comparar_previsoes`): no
/// "Ficou de ontem", do plano em que as tarefas tivessem sido feitas para o das escolhas; na
/// Semana, de antes para depois da mudança.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[allow(clippy::struct_excessive_bools)] // marcas independentes que a janela lê; a regra fica no núcleo
pub struct Efeito {
    pub materia: MateriaId,
    pub nome: String,
    /// Dias a mais (negativo: a menos); 0 se a matéria não termina num dos dois planos.
    pub dias: i32,
    /// Partes encaixadas de hoje até `ultimo_dia_com_assunto`, depois menos antes. No "Ficou de
    /// ontem" o antes é o plano "como se tivesse feito": a tarefa reaberta conta +1, e a janela
    /// não mostra este número.
    pub blocos: i32,
    /// Quando a matéria termina depois; `None` se não termina.
    pub termina: Option<Date>,
    /// `termina` vem depois da data limite do plano.
    pub passa_do_limite: bool,
    /// `termina` vazio, ou depois de `ultimo_dia_com_assunto` (o próximo evento relevante).
    pub passa_do_evento: bool,
    /// Termina até `ultimo_dia_com_assunto`, mas com menos de 7 dias de sobra.
    pub apertada: bool,
    /// A matéria perde (D7): `dias` > 0, `blocos` < 0, ou terminava e deixou de terminar.
    pub perde: bool,
}

/// A previsão de cada matéria de `materias` em `depois`, comparada com `antes`, vista em `hoje`;
/// uma por matéria, mesmo as que não mudaram.
#[must_use]
pub fn comparar_previsoes(
    antes: &Plano,
    depois: &Plano,
    hoje: Date,
    materias: &BTreeSet<MateriaId>,
) -> Vec<Efeito> {
    comparar(
        antes,
        &motor::encaixar(antes, hoje),
        &motor::encaixar(depois, hoje),
        hoje,
        materias,
    )
}

/// `comparar_previsoes` com os encaixes já feitos (a Semana encaixa o antes uma vez só).
pub(crate) fn comparar(
    plano: &Plano,
    antes: &motor::Encaixe,
    depois: &motor::Encaixe,
    hoje: Date,
    materias: &BTreeSet<MateriaId>,
) -> Vec<Efeito> {
    let ultimo = motor::ultimo_dia_com_assunto(plano, hoje);
    let assuntos = motor::assuntos(plano);
    let partes = |e: &motor::Encaixe, m: MateriaId| {
        let n = e
            .tarefas
            .iter()
            .filter(|t| hoje <= t.dia && t.dia <= ultimo)
            .filter(|t| assuntos.get(&t.assunto).is_some_and(|a| a.materia == m))
            .count();
        i32::try_from(n).unwrap_or(i32::MAX)
    };
    materias
        .iter()
        .map(|&m| {
            let termina = depois.previsao.get(&m).copied();
            let era = antes.previsao.get(&m).copied();
            let dias = match (era, termina) {
                (Some(a), Some(d)) => (d - a).get_days(),
                _ => 0,
            };
            let blocos = partes(depois, m) - partes(antes, m);
            Efeito {
                materia: m,
                nome: plano
                    .materias
                    .get(&m)
                    .map_or_else(String::new, |x| x.nome.clone()),
                dias,
                blocos,
                termina,
                passa_do_limite: termina.is_some_and(|d| d > plano.limite),
                passa_do_evento: termina.is_none_or(|d| d > ultimo),
                apertada: termina.is_some_and(|d| d <= ultimo && (ultimo - d).get_days() < 7),
                perde: dias > 0 || blocos < 0 || (era.is_some() && termina.is_none()),
            }
        })
        .collect()
}

/// O que as escolhas gastam do tempo livre da semana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct UsoDoTempoLivre {
    /// Minutos das escolhas desta janela que caem nos blocos livres (`TempoLivre` e `Dia` neles).
    pub escolhidos: u16,
    /// Minutos que já estavam marcados nos blocos livres (tarefas presas, escolhas `Dia`).
    pub ja_ocupados: u16,
    /// Minutos dos blocos livres da semana.
    pub total: u16,
    /// Alguma escolha `TempoLivre` não coube em bloco nenhum (a regra do `resolver`).
    pub passa: bool,
}

/// O que o `efeito` devolve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Efeitos {
    pub efeitos: Vec<Efeito>,
    /// `None` se nenhuma escolha vai para o tempo livre.
    pub tempo_livre: Option<UsoDoTempoLivre>,
}

/// As tarefas abertas dos dias depois de `dia_resolvido` até ontem (sem `dia_resolvido`, só
/// ontem; no máximo os últimos 14 dias), dentro do plano; `None` se nenhuma ficou aberta.
#[must_use]
pub fn ficou_de_ontem(plano: &Plano, agora: DateTime) -> Option<FicouDeOntem> {
    let assuntos = motor::assuntos(plano);
    let hoje = agora.date();
    let mais_tarde = plano.rotinas.iter().map(|r| r.desde).filter(|d| *d > hoje);
    let blocos_desde = std::iter::once(hoje)
        .chain(mais_tarde)
        .map(|desde| BlocosDesde {
            desde,
            nomes: motor::blocos_em(plano, desde)
                .iter()
                .map(|b| b.nome.clone())
                .collect(),
        })
        .collect();
    let abertas: Vec<Tarefa> = abertas(plano, agora.date())
        .into_iter()
        .filter(|t| assuntos.contains_key(&t.assunto))
        .collect();
    // o que veio marcado: todas no tempo livre; a que não cabe não gasta sobra, e vira "A fila anda"
    let todas: Vec<(Tarefa, Destino)> = abertas.iter().map(|t| (*t, Destino::TempoLivre)).collect();
    let destinos = no_tempo_livre(plano, agora, &todas);
    let tarefas: Vec<Aberta> = abertas
        .into_iter()
        .zip(destinos)
        .filter_map(|(tarefa, livre)| {
            let a = assuntos.get(&tarefa.assunto)?;
            let materia = plano.materias.get(&a.materia);
            Some(Aberta {
                tarefa,
                nome: a.nome.clone(),
                materia: materia.map_or_else(String::new, |m| m.nome.clone()),
                materia_cor: materia.map_or_else(String::new, |m| m.cor.clone()),
                minutos: minutos(plano, &tarefa),
                padrao: match livre {
                    Some((_, true)) => Destino::TempoLivre,
                    _ => Destino::FilaAnda,
                },
                tempo_livre: livre.map(|(onde, _)| onde),
            })
        })
        .collect();
    Some(FicouDeOntem {
        dia: tarefas.last()?.tarefa.dia,
        tarefas,
        tempo_livre: tempo_livre(plano, agora),
        blocos: blocos_desde,
        blocos_acabados: (0..=u8::MAX)
            .take(motor::blocos_em(plano, hoje).len())
            .filter(|b| acabou(plano, agora, hoje, *b))
            .collect(),
        limite: plano.limite,
    })
}

/// Cada dia é refeito como o Hoje o mostrava: o encaixe daquele dia com as feitas até ele (as
/// de depois, de hoje inclusive, não mudam o passado) e com as abertas dos dias anteriores da
/// conta presas onde estavam, para a fila não voltar a pôr a mesma parte no dia seguinte.
/// Aberta é a tarefa do dia, agendadas incluídas, cuja parte não foi feita em data nenhuma; a de
/// matéria apagada não conta.
pub(crate) fn abertas(plano: &Plano, hoje: Date) -> Vec<Tarefa> {
    let Ok(ontem) = hoje.yesterday() else {
        return Vec::new();
    };
    let desde = match plano.dia_resolvido {
        Some(d) => match d.tomorrow() {
            Ok(d) => d,
            Err(_) => return Vec::new(),
        },
        None => ontem,
    }
    .max(plano.inicio)
    // shortcut: refaz no máximo os últimos 14 dias (um `encaixar` por dia, e o comando trava a
    // tela); o que ficou aberto antes disso volta para a fila sem pergunta. Aumentar se ela
    // costuma ficar mais de duas semanas sem abrir o app.
    .max(ontem.checked_sub(13.days()).unwrap_or(ontem));
    let ate = ontem.min(plano.limite);
    let feitas = motor::feitas(plano);
    let presas = motor::presas(plano);

    let mut abertas: Vec<Tarefa> = Vec::new();
    let mut naquele_dia = plano.clone();
    for dia in desde.series(1.day()).take_while(|d| *d <= ate) {
        naquele_dia.feitas = plano
            .feitas
            .iter()
            .filter(|f| f.tarefa.dia <= dia)
            .copied()
            .collect();
        naquele_dia.agendadas.clone_from(&plano.agendadas);
        naquele_dia.agendadas.extend(
            abertas
                .iter()
                .filter(|t| !presas.contains(&(t.assunto, t.parte)))
                .map(|t| Agendada {
                    assunto: t.assunto,
                    parte: t.parte,
                    dia: t.dia,
                    bloco: t.bloco,
                    // 0: a duração do bloco em que ela está, para o qual foi planejada
                    minutos: 0,
                }),
        );
        let encaixe = motor::encaixar(&naquele_dia, dia);
        abertas.extend(
            encaixe
                .tarefas
                .into_iter()
                .filter(|t| t.dia == dia && !feitas.contains(&(t.assunto, t.parte))),
        );
    }
    // só no fim: durante a conta, ela segura os dias em que estava
    let assuntos = motor::assuntos(plano);
    abertas.retain(|t| {
        let materia = assuntos.get(&t.assunto).map(|a| a.materia);
        materia
            .and_then(|m| plano.materias.get(&m))
            .is_none_or(|m| m.apagada.is_none())
    });
    abertas
}

/// O `bloco` do `dia` é de hoje e já acabou em `agora`.
fn acabou(plano: &Plano, agora: DateTime, dia: Date, bloco: u8) -> bool {
    dia == agora.date()
        && motor::blocos_em(plano, dia)
            .get(usize::from(bloco))
            .is_some_and(|b| b.fim <= agora.time())
}

/// O "No próximo tempo livre": o primeiro bloco de `tempo_livre_da_semana`.
fn tempo_livre(plano: &Plano, agora: DateTime) -> Option<(Date, u8)> {
    tempo_livre_da_semana(plano, agora).first().copied()
}

/// O tempo livre da semana do próximo tempo livre, em ordem: os blocos liberados pelo tempo
/// livre e os de matéria trocados por Livre (`motor::livres_escolhidos`), de `agora` até a data
/// limite e sem os blocos de hoje que já acabaram, e o primeiro bloco de cada dia que não é de
/// estudo (`motor::dia_de_estudo`, depois das trocas), nem especial, nem de fase Só simulados ou
/// Folga (hoje, o primeiro que não acabou). Vazio se não há nenhum até a data limite.
fn tempo_livre_da_semana(plano: &Plano, agora: DateTime) -> Vec<(Date, u8)> {
    let hoje = agora.date();
    let desde = hoje.max(plano.inicio);
    let serve = |(dia, bloco): &(Date, u8)| {
        desde <= *dia && *dia <= plano.limite && !acabou(plano, agora, *dia, *bloco)
    };
    let mut segunda = desde
        .iso_week_date()
        .first_of_week()
        .map_or(desde, jiff::civil::ISOWeekDate::date);
    while segunda <= plano.limite {
        let mut livres: Vec<(Date, u8)> = motor::livres_da_semana(plano, segunda)
            .into_iter()
            .chain(motor::livres_escolhidos(plano, segunda))
            .filter(serve)
            .collect();
        livres.extend(
            segunda
                .series(1.day())
                .take(7)
                .filter(|dia| {
                    !motor::dia_de_estudo(plano, *dia)
                        && motor::dia_especial(plano, *dia).is_none()
                        && semana::fase_de(plano, *dia).is_none_or(|f| f.tipo == TipoFase::Conteudo)
                })
                .filter_map(|dia| {
                    let n = motor::blocos_em(plano, dia).len();
                    (0..=u8::MAX).take(n).map(|b| (dia, b)).find(serve)
                }),
        );
        if !livres.is_empty() {
            livres.sort_unstable();
            return livres;
        }
        let Ok(proxima) = segunda.checked_add(1.week()) else {
            break;
        };
        segunda = proxima;
    }
    Vec::new()
}

/// Para cada escolha `TempoLivre`, em ordem, onde ela fica no tempo livre da semana (decisão do
/// dono, 2026-12-22): vai para o primeiro bloco livre que ainda tem os minutos dela, e cada bloco
/// recebe até os seus minutos (`true`, cabe). A que não cabe em nenhum iria para o último bloco
/// livre da semana (`false`), passando do tempo dele. As outras escolhas e a falta de tempo livre
/// até a data limite dão `None`.
///
/// O que já está num bloco livre gasta a sobra dele: as tarefas presas ali (fora as desta janela,
/// que saem da agenda), pelos minutos gravados, e as escolhas `Dia` desta janela que apontam
/// para ele, pelos minutos da tarefa.
fn no_tempo_livre(
    plano: &Plano,
    agora: DateTime,
    escolhas: &[(Tarefa, Destino)],
) -> Vec<Option<((Date, u8), bool)>> {
    let livres = tempo_livre_da_semana(plano, agora);
    let mut sobra: Vec<u16> = livres
        .iter()
        .map(|(dia, b)| motor::minutos_em(plano, *dia, *b))
        .collect();
    for (celula, m) in ja_ocupado(plano, escolhas) {
        if let Some(i) = livres.iter().position(|c| *c == celula)
            && let Some(resto) = sobra.get_mut(i)
        {
            *resto = resto.saturating_sub(m);
        }
    }
    escolhas
        .iter()
        .map(|(t, destino)| {
            if *destino != Destino::TempoLivre {
                return None;
            }
            let ultimo = *livres.last()?;
            let precisa = minutos(plano, t);
            match sobra.iter().position(|m| *m >= precisa) {
                Some(i) => {
                    let m = sobra.get_mut(i)?;
                    *m -= precisa;
                    Some((*livres.get(i)?, true))
                }
                None => Some((ultimo, false)),
            }
        })
        .collect()
}

/// As tarefas presas fora desta janela (as desta saem da agenda), pelos minutos gravados.
fn presas_de_fora(plano: &Plano, escolhas: &[(Tarefa, Destino)]) -> Vec<((Date, u8), u16)> {
    let nesta_janela: BTreeSet<(AssuntoId, u8)> =
        escolhas.iter().map(|(t, _)| (t.assunto, t.parte)).collect();
    plano
        .agendadas
        .iter()
        .filter(|a| !nesta_janela.contains(&(a.assunto, a.parte)))
        .map(|a| ((a.dia, a.bloco), motor::minutos_da_agendada(plano, a)))
        .collect()
}

/// As escolhas `Dia` desta janela, pelos minutos da tarefa.
fn dias_escolhidos(plano: &Plano, escolhas: &[(Tarefa, Destino)]) -> Vec<((Date, u8), u16)> {
    escolhas
        .iter()
        .filter_map(|(t, d)| match *d {
            Destino::Dia { dia, bloco } => Some(((dia, bloco), minutos(plano, t))),
            _ => None,
        })
        .collect()
}

/// O que já ocupa as células: as presas de fora e as escolhas `Dia` desta janela.
fn ja_ocupado(plano: &Plano, escolhas: &[(Tarefa, Destino)]) -> Vec<((Date, u8), u16)> {
    let mut v = presas_de_fora(plano, escolhas);
    v.extend(dias_escolhidos(plano, escolhas));
    v
}

/// Quanto do tempo livre da semana as escolhas gastam; `None` sem escolha `TempoLivre` ou sem
/// tempo livre até a data limite. Passa de `total` quando uma escolha não cabe (ver `no_tempo_livre`).
fn uso_do_tempo_livre(
    plano: &Plano,
    agora: DateTime,
    escolhas: &[(Tarefa, Destino)],
) -> Option<UsoDoTempoLivre> {
    if !escolhas.iter().any(|(_, d)| *d == Destino::TempoLivre) {
        return None;
    }
    let livres = tempo_livre_da_semana(plano, agora);
    let total: u32 = livres
        .iter()
        .map(|(dia, b)| u32::from(motor::minutos_em(plano, *dia, *b)))
        .sum();
    let nos_livres = |v: Vec<((Date, u8), u16)>| -> u32 {
        v.into_iter()
            .filter(|(c, _)| livres.contains(c))
            .map(|(_, m)| u32::from(m))
            .sum()
    };
    let ocupado = nos_livres(presas_de_fora(plano, escolhas));
    let novos: u32 = escolhas
        .iter()
        .filter(|(_, d)| *d == Destino::TempoLivre)
        .map(|(t, _)| u32::from(minutos(plano, t)))
        .sum::<u32>()
        + nos_livres(dias_escolhidos(plano, escolhas));
    let passa = no_tempo_livre(plano, agora, escolhas)
        .iter()
        .any(|l| matches!(l, Some((_, false))));
    (!livres.is_empty()).then_some(UsoDoTempoLivre {
        escolhidos: u16::try_from(novos).unwrap_or(u16::MAX),
        ja_ocupados: u16::try_from(ocupado).unwrap_or(u16::MAX),
        total: u16::try_from(total).unwrap_or(u16::MAX),
        passa,
    })
}

/// A duração para a qual a tarefa foi planejada: a gravada, se ela já está presa
/// (`motor::minutos_da_agendada`); senão, a do bloco em que estava.
fn minutos(plano: &Plano, t: &Tarefa) -> u16 {
    plano
        .agendadas
        .iter()
        .find(|a| (a.assunto, a.parte) == (t.assunto, t.parte))
        .map_or_else(
            || motor::minutos_em(plano, t.dia, t.bloco),
            |a| motor::minutos_da_agendada(plano, a),
        )
}

/// Se o bloco do dia já tem tarefa, feita, agendada ou da fila.
/// shortcut: encaixa a fila a partir do próprio `dia`, então perto do fim de uma fila pode
/// dizer cheio um bloco que, encaixado desde hoje, ficaria vazio; só muda um aviso que não
/// bloqueia. Passar `hoje` se isso incomodar.
#[must_use]
pub fn bloco_cheio(plano: &Plano, dia: Date, bloco: u8) -> bool {
    motor::encaixar(plano, dia)
        .tarefas
        .iter()
        .any(|t| t.dia == dia && t.bloco == bloco)
}

/// A previsão de cada matéria das `escolhas` com elas aplicadas, comparada com o plano em que
/// essas tarefas tivessem sido feitas nos seus dias (D4).
///
/// # Errors
/// O de `resolver`, ou o da operação que não se aplica: a escolha não pode ser gravada assim.
pub fn efeito(
    plano: &Plano,
    escolhas: &[(Tarefa, Destino)],
    agora: DateTime,
) -> Result<Efeitos, Erro> {
    let hoje = agora.date();
    let mut feito = plano.clone();
    feito
        .feitas
        .extend(escolhas.iter().map(|(t, _)| Feita::from(*t)));
    let mut escolhido = plano.clone();
    for op in resolver(plano, escolhas, agora)? {
        op.aplicar(&mut escolhido)?;
    }
    let assuntos = motor::assuntos(plano);
    let materias: BTreeSet<MateriaId> = escolhas
        .iter()
        .filter_map(|(t, _)| assuntos.get(&t.assunto).map(|a| a.materia))
        .collect();
    Ok(Efeitos {
        efeitos: comparar_previsoes(&feito, &escolhido, hoje, &materias),
        tempo_livre: uso_do_tempo_livre(plano, agora, escolhas),
    })
}

/// O lote que aplica as escolhas: um `Agendar` por tarefa que não é `FilaAnda` e, no fim,
/// `DefinirDiaResolvido(ontem)`. A aberta que já era agendada sai da agenda antes (volta para
/// a fila, ou vai para o destino). `TempoLivre` vai para o bloco que `no_tempo_livre` dá a ela
/// entre as escolhas `TempoLivre` (com as que vieram marcadas, o mesmo que a janela mostrou);
/// sem tempo livre até a data limite, fica como `FilaAnda` (avisa, não bloqueia).
///
/// # Errors
/// `DiaForaDoPlano` se um `Dia` vem antes de `hoje` ou depois da data limite; `BlocoJaAcabou`
/// se é um bloco de hoje que já acabou.
pub fn resolver(
    plano: &Plano,
    escolhas: &[(Tarefa, Destino)],
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let hoje = agora.date();
    let ontem = hoje.yesterday().map_err(|_| Erro::DiaForaDoPlano(hoje))?;
    let livres = no_tempo_livre(plano, agora, escolhas);
    let mut ops = Vec::new();
    for ((t, destino), livre) in escolhas.iter().zip(livres) {
        let onde = match *destino {
            Destino::FilaAnda => None,
            Destino::TempoLivre => livre.map(|(onde, _)| onde),
            Destino::Dia { dia, .. } if dia < hoje || dia > plano.limite => {
                return Err(Erro::DiaForaDoPlano(dia));
            }
            Destino::Dia { dia, bloco } if acabou(plano, agora, dia, bloco) => {
                return Err(Erro::BlocoJaAcabou(bloco));
            }
            Destino::Dia { dia, bloco } => Some((dia, bloco)),
        };
        if let Some(a) = plano
            .agendadas
            .iter()
            .find(|a| (a.assunto, a.parte) == (t.assunto, t.parte))
        {
            ops.push(Operacao::Desagendar(*a));
        }
        if let Some((dia, bloco)) = onde {
            ops.push(Operacao::Agendar(Agendada {
                assunto: t.assunto,
                parte: t.parte,
                dia,
                bloco,
                minutos: minutos(plano, t),
            }));
        }
    }
    ops.push(Operacao::DefinirDiaResolvido(Some(ontem)));
    Ok(ops)
}

/// O `DefinirDiaResolvido(ontem)` que vai no mesmo lote de uma gravação da pessoa (marcar
/// feita, criar assunto) quando nenhum dia passado ficou aberto. Sem ele, um dia todo feito
/// nunca é resolvido: a janela refaria esse dia com as filas de agora e mostraria aberto um
/// assunto criado depois dele. `None` se o dia já está resolvido ou se há o que perguntar.
#[must_use]
pub fn dias_sem_aberta(plano: &Plano, agora: DateTime) -> Option<Operacao> {
    let ontem = agora.date().yesterday().ok()?;
    (plano.dia_resolvido.is_none_or(|d| d < ontem) && abertas(plano, agora.date()).is_empty())
        .then_some(Operacao::DefinirDiaResolvido(Some(ontem)))
}
