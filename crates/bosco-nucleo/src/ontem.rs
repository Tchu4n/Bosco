//! O "Ficou de ontem" (decisão D4 do plano 3): as tarefas que os dias passados deixaram
//! abertas e para onde cada uma vai. Puro: o plano e o `agora` entram por parâmetro.

use std::collections::{BTreeMap, BTreeSet};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{Agendada, Assunto, AssuntoId, Bloco, MateriaId, Plano, Tarefa};
use crate::motor;
use crate::operacoes::Operacao;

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
    /// Os nomes dos blocos do plano, na ordem do bloco (para escolher o bloco de um dia).
    pub blocos: Vec<String>,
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
    /// O destino que já vem marcado.
    pub padrao: Destino,
}

/// Para onde a tarefa aberta vai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Destino {
    TempoLivre,
    Dia { dia: Date, bloco: u8 },
    FilaAnda,
}

/// Quanto a previsão de uma matéria muda, comparada com o plano em que as tarefas tivessem
/// sido feitas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Efeito {
    pub materia: MateriaId,
    pub nome: String,
    /// Dias a mais (negativo: a menos); 0 se a matéria não termina num dos dois planos.
    pub dias: i32,
    /// Quando a matéria termina com as escolhas; `None` se não termina.
    pub termina: Option<Date>,
}

/// As tarefas abertas dos dias depois de `dia_resolvido` até ontem (sem `dia_resolvido`, só
/// ontem), dentro do plano; `None` se nenhuma ficou aberta.
#[must_use]
pub fn ficou_de_ontem(plano: &Plano, agora: DateTime) -> Option<FicouDeOntem> {
    let assuntos = assuntos(plano);
    let blocos = motor::blocos_do_plano(plano);
    let tempo_livre = tempo_livre(plano, agora);
    let padrao = if tempo_livre.is_some() {
        Destino::TempoLivre
    } else {
        Destino::FilaAnda
    };
    let tarefas: Vec<Aberta> = abertas(plano, agora.date())
        .into_iter()
        .filter_map(|tarefa| {
            let a = assuntos.get(&tarefa.assunto)?;
            let materia = plano.materias.get(&a.materia);
            Some(Aberta {
                tarefa,
                nome: a.nome.clone(),
                materia: materia.map_or_else(String::new, |m| m.nome.clone()),
                materia_cor: materia.map_or_else(String::new, |m| m.cor.clone()),
                minutos: blocos
                    .get(usize::from(tarefa.bloco))
                    .map_or(0, Bloco::minutos),
                padrao,
            })
        })
        .collect();
    Some(FicouDeOntem {
        dia: tarefas.last()?.tarefa.dia,
        tarefas,
        tempo_livre,
        blocos: blocos.iter().map(|b| b.nome.clone()).collect(),
    })
}

/// Cada dia é refeito como o Hoje o mostrava: o encaixe daquele dia com as feitas até ele (as
/// de depois, de hoje inclusive, não mudam o passado) e com as abertas dos dias anteriores da
/// conta presas onde estavam, para a fila não voltar a pôr a mesma parte no dia seguinte.
/// Aberta é a tarefa do dia, agendadas incluídas, cuja parte não foi feita em data nenhuma.
fn abertas(plano: &Plano, hoje: Date) -> Vec<Tarefa> {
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
    .max(plano.inicio);
    let ate = ontem.min(plano.limite);
    let feitas: BTreeSet<(AssuntoId, u8)> =
        plano.feitas.iter().map(|t| (t.assunto, t.parte)).collect();
    let presas: BTreeSet<(AssuntoId, u8)> = plano
        .agendadas
        .iter()
        .map(|a| (a.assunto, a.parte))
        .collect();

    let mut abertas: Vec<Tarefa> = Vec::new();
    let mut naquele_dia = plano.clone();
    for dia in desde.series(1.day()).take_while(|d| *d <= ate) {
        naquele_dia.feitas = plano
            .feitas
            .iter()
            .filter(|t| t.dia <= dia)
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
    abertas
}

/// O primeiro bloco liberado pelo tempo livre, de `agora` até a data limite, sem os blocos de
/// hoje que já acabaram; um dia fora dos dias de estudo que venha antes vale pelo seu primeiro
/// bloco (hoje, o primeiro que não acabou).
fn tempo_livre(plano: &Plano, agora: DateTime) -> Option<(Date, u8)> {
    let hoje = agora.date();
    let desde = hoje.max(plano.inicio);
    let blocos = motor::blocos_do_plano(plano);
    let n = u8::try_from(blocos.len()).unwrap_or(u8::MAX);
    let serve = |(dia, bloco): (Date, u8)| {
        desde <= dia
            && dia <= plano.limite
            && !(dia == hoje
                && blocos
                    .get(usize::from(bloco))
                    .is_some_and(|b| b.fim <= agora.time()))
    };
    let mut segunda = desde
        .iso_week_date()
        .first_of_week()
        .map_or(desde, jiff::civil::ISOWeekDate::date);
    while segunda <= plano.limite {
        let livre = motor::livres_da_semana(plano, segunda)
            .into_iter()
            .find(|c| serve(*c));
        let dia_livre = segunda
            .series(1.day())
            .take(7)
            .filter(|dia| !motor::dia_ativo(plano, *dia))
            .flat_map(|dia| (0..n).map(move |b| (dia, b)))
            .find(|c| serve(*c));
        if let Some(primeiro) = livre.into_iter().chain(dia_livre).min() {
            return Some(primeiro);
        }
        segunda = segunda.checked_add(1.week()).ok()?;
    }
    None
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
/// essas tarefas tivessem sido feitas nos seus dias (D4). Vazio se `resolver` recusa.
#[must_use]
pub fn efeito(plano: &Plano, escolhas: &[(Tarefa, Destino)], agora: DateTime) -> Vec<Efeito> {
    let hoje = agora.date();
    let mut feito = plano.clone();
    feito.feitas.extend(escolhas.iter().map(|(t, _)| *t));
    let mut escolhido = plano.clone();
    let Ok(ops) = resolver(plano, escolhas, agora) else {
        return Vec::new();
    };
    if ops.iter().any(|op| op.aplicar(&mut escolhido).is_err()) {
        return Vec::new();
    }
    let antes = motor::encaixar(&feito, hoje).previsao;
    let depois = motor::encaixar(&escolhido, hoje).previsao;
    let assuntos = assuntos(plano);
    let materias: BTreeSet<MateriaId> = escolhas
        .iter()
        .filter_map(|(t, _)| assuntos.get(&t.assunto).map(|a| a.materia))
        .collect();
    materias
        .into_iter()
        .map(|m| {
            let termina = depois.get(&m).copied();
            Efeito {
                materia: m,
                nome: plano
                    .materias
                    .get(&m)
                    .map_or_else(String::new, |x| x.nome.clone()),
                dias: match (antes.get(&m), termina) {
                    (Some(a), Some(d)) => (d - *a).get_days(),
                    _ => 0,
                },
                termina,
            }
        })
        .collect()
}

/// O lote que aplica as escolhas: um `Agendar` por tarefa que não é `FilaAnda` e, no fim,
/// `DefinirDiaResolvido(ontem)`. A aberta que já era agendada sai da agenda antes (volta para
/// a fila, ou vai para o destino). `TempoLivre` sem tempo livre até a data limite fica como
/// `FilaAnda` (avisa, não bloqueia).
///
/// # Errors
/// `DiaForaDoPlano` se um `Dia` vem antes de `hoje` ou depois da data limite.
pub fn resolver(
    plano: &Plano,
    escolhas: &[(Tarefa, Destino)],
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let hoje = agora.date();
    let ontem = hoje.yesterday().map_err(|_| Erro::DiaForaDoPlano(hoje))?;
    let livre = tempo_livre(plano, agora);
    let mut ops = Vec::new();
    for (t, destino) in escolhas {
        let onde = match *destino {
            Destino::FilaAnda => None,
            Destino::TempoLivre => livre,
            Destino::Dia { dia, .. } if dia < hoje || dia > plano.limite => {
                return Err(Erro::DiaForaDoPlano(dia));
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
            }));
        }
    }
    ops.push(Operacao::DefinirDiaResolvido(Some(ontem)));
    Ok(ops)
}

fn assuntos(plano: &Plano) -> BTreeMap<AssuntoId, &Assunto> {
    plano.filas.values().flatten().map(|a| (a.id, a)).collect()
}
