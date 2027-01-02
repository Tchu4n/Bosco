//! A Semana (decisão D8 do plano 4): o que a tela desenha, já calculado. Reusa a grade única do
//! motor (`grade_do_dia`, `dia_de_estudo`, `dia_especial`) e um só `encaixar` por semana. As
//! mudanças feitas nela viram operações em `operacoes`, com as mesmas regras das marcas.

use std::collections::{BTreeMap, BTreeSet};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::dia_livre;
use crate::fila;
use crate::modelo::{
    Agendada, Assunto, AssuntoId, Ate, Bloco, Celula, Conteudo, Fase, Linha, MateriaId,
    MudancaNaGrade, Plano, Tarefa, TipoDia, TipoFase,
};
use crate::motor::{self, Encaixe, EventoRelevante, TarefaDeHoje};
use crate::ontem::{self, Efeito};
use crate::operacoes::Operacao;
use crate::rotina;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Semana {
    pub segunda: Date,
    /// N de "Semana N de M", pelo ramo do `evento` da semana mostrada.
    pub numero: u32,
    pub total: u32,
    /// Qual ramo da fórmula valeu: o do evento da semana mostrada, não o de hoje.
    pub evento: EventoRelevante,
    pub semanas_ate_evento: u32,
    /// A semana anterior ainda tem dias dentro do plano.
    pub anterior: bool,
    /// A semana seguinte ainda tem dias dentro do plano.
    pub seguinte: bool,
    /// As matérias ativas do plano, na ordem do id: o menu da célula oferece qualquer uma (D6).
    pub materias: Vec<MateriaDaSemana>,
    /// As atividades fixas das grades dos sete dias, já com as mudanças, sem repetir. Na folga e
    /// no simulado conta a grade que o dia teria.
    pub atividades_fixas: Vec<String>,
    pub dias: Vec<DiaDaSemana>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaDaSemana {
    pub id: MateriaId,
    pub nome: String,
    /// Token de cor como gravado (`materia/mat`).
    pub cor: String,
    pub icone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[allow(clippy::struct_excessive_bools)] // são as marcas independentes que a tela lê, como no brief da tarefa 3
pub struct DiaDaSemana {
    pub dia: Date,
    pub tipo: TipoDia,
    /// Vem de `dia_de_estudo`.
    pub de_estudo: bool,
    /// O dia está numa fase Só simulados.
    pub reta_final: bool,
    pub passado: bool,
    pub hoje: bool,
    /// De amanhã em diante, em fase de Conteúdo.
    pub trocavel: bool,
    /// Pode virar simulado ou folga, ou voltar a normal: de hoje em diante, dentro do plano e fora da reta final.
    pub muda_tipo: bool,
    /// Pode virar dia de revisão: o que `muda_tipo` pede, e o dia não tem nada.
    pub pode_revisar: bool,
    /// Se o dia abre em "Estudar neste dia".
    pub estudar: Estudar,
    pub fase: Option<FaseDoDia>,
    /// Os blocos (nome e horário) deste dia, em ordem de bloco: a tela tira do início o selo do
    /// bloco.
    pub blocos: Vec<Bloco>,
    /// Uma por bloco, em ordem de bloco.
    pub celulas: Vec<CelulaDaSemana>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Estudar {
    Nao,
    Sim,
    /// Abriria, mas é hoje e todos os blocos já terminaram.
    JaAcabou,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct FaseDoDia {
    pub nome: String,
    pub inicio: Date,
    pub fim: Date,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CelulaDaSemana {
    pub bloco: u8,
    /// `Livre` no bloco sem célula e no dia que não é de estudo.
    pub conteudo: Conteudo,
    pub editavel: bool,
    /// O tempo livre planejado deixou o bloco sem assunto (`motor::livres_da_semana`); `false`
    /// na matéria cuja fila acabou e no dia que passou.
    // também `false` fora do plano
    pub tempo_livre: bool,
    /// A posição deste bloco na Grade semanal da Configuração, que é a dos blocos mais novos;
    /// `None` se ele não está mais lá.
    pub na_grade: Option<u8>,
    pub tarefas: Vec<TarefaDaSemana>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TarefaDaSemana {
    pub tarefa: Tarefa,
    pub nome: String,
    pub materia: String,
    pub materia_cor: String,
    pub materia_icone: String,
    pub feita: bool,
    pub presa: bool,
}

/// Quantas semanas há de `de` a `ate` (segundas), sem passar de 0 para baixo.
fn semanas_entre(de: Date, ate: Date) -> u32 {
    u32::try_from(i64::from((ate - de).get_days()) / 7).unwrap_or(0)
}

/// Junta a `nomes` as atividades fixas de `dia` que ainda não estão lá.
fn juntar_atividades(plano: &Plano, dia: Date, nomes: &mut Vec<String>) {
    // na folga e no simulado a grade de baixo, para a atividade fixa só daquele dia não sumir
    for c in motor::grade_por_baixo(plano, dia)
        .iter()
        .filter(|c| c.dia_semana == dia.weekday())
    {
        if let Conteudo::AtividadeFixa(nome) = &c.conteudo
            && !nomes.contains(nome)
        {
            nomes.push(nome.clone());
        }
    }
}

fn tarefa_da_semana(
    plano: &Plano,
    assuntos: &BTreeMap<AssuntoId, &Assunto>,
    presas: &BTreeSet<(AssuntoId, u8)>,
    t: &Tarefa,
) -> Option<TarefaDaSemana> {
    let a = assuntos.get(&t.assunto)?;
    let m = plano.materias.get(&a.materia);
    Some(TarefaDaSemana {
        tarefa: *t,
        nome: a.nome.clone(),
        materia: m.map_or_else(String::new, |m| m.nome.clone()),
        materia_cor: m.map_or_else(String::new, |m| m.cor.clone()),
        materia_icone: m.map_or_else(String::new, |m| m.icone.clone()),
        feita: plano.esta_feita(t),
        presa: presas.contains(&(t.assunto, t.parte)),
    })
}

/// As pílulas (D8): o evento da semana mostrada, N, M e K. A reta final só vale se começa em
/// semana depois da mostrada.
pub(crate) fn pilulas(plano: &Plano, segunda: Date) -> (EventoRelevante, u32, u32, u32) {
    let si = motor::segunda_de(plano.inicio);
    let numero = semanas_entre(si, segunda) + 1;
    let reta = plano
        .fases
        .iter()
        .find(|f| f.tipo == TipoFase::SoSimulados && motor::segunda_de(f.inicio) > segunda);
    if let Some(f) = reta {
        let sr = motor::segunda_de(f.inicio);
        (
            EventoRelevante::RetaFinal,
            numero,
            semanas_entre(si, sr),
            semanas_entre(segunda, sr),
        )
    } else {
        let sl = motor::segunda_de(plano.limite);
        (
            EventoRelevante::DataLimite,
            numero,
            semanas_entre(si, sl) + 1,
            semanas_entre(segunda, sl),
        )
    }
}

/// O conteúdo do bloco de `d` na `grade`: `Livre` se não há célula.
pub(crate) fn conteudo_em(grade: &[Celula], d: Date, bloco: u8) -> Conteudo {
    grade
        .iter()
        .find(|c| c.dia_semana == d.weekday() && c.bloco == bloco)
        .map_or(Conteudo::Livre, |c| c.conteudo.clone())
}

/// A semana que contém `dia` (fora do plano, a da ponta mais perto), vista em `agora`. Um só
/// `encaixar` serve os sete dias.
#[must_use]
pub fn semana(plano: &Plano, dia: Date, agora: DateTime) -> Semana {
    // um dia fora do plano traz a semana da ponta: N nunca passa de M, nem antes do início há "Semana 1" falsa
    let dia = if plano.fases.is_empty() {
        dia
    } else {
        dia.max(plano.inicio).min(plano.limite)
    };
    let segunda = motor::segunda_de(dia);
    let domingo = segunda.saturating_add(6.days());
    let hoje = agora.date();

    let (evento, numero, total, semanas_ate_evento) = pilulas(plano, segunda);

    let encaixe = motor::encaixar(plano, hoje);
    let presas = motor::presas(plano);
    let assuntos = motor::assuntos(plano);
    let livres = motor::livres_da_semana(plano, segunda);
    let da_grade = rotina::linhas_da_grade(plano);

    // o menu da célula (D6) oferece todas as matérias ativas do plano
    let materias = plano
        .materias_ativas()
        .map(|(id, m)| MateriaDaSemana {
            id,
            nome: m.nome.clone(),
            cor: m.cor.clone(),
            icone: m.icone.clone(),
        })
        .collect();
    let mut atividades_fixas: Vec<String> = Vec::new();
    let mut dias = Vec::with_capacity(7);
    for d in segunda.series(1.day()).take(7) {
        let fase = fase_de(plano, d);
        let reta_final = fase.is_some_and(|f| f.tipo == TipoFase::SoSimulados);
        let tipo = motor::dia_especial(plano, d).unwrap_or(TipoDia::Normal);
        let de_estudo = motor::dia_de_estudo(plano, d);
        let passado = d < hoje;
        // o passado (D2) e o que está fora do plano só mostram o que foi feito
        let so_feitas = passado || d < plano.inicio || d > plano.limite;
        let grade = motor::grade_do_dia(plano, d);

        juntar_atividades(plano, d, &mut atividades_fixas);

        let blocos = motor::blocos_em(plano, d).into_owned();
        let celulas = (0..=u8::MAX)
            .take(blocos.len())
            .map(|bloco| {
                // sem Revisão, atividade fixa ou simulado; a grade de um dia livre não vale
                let conteudo = if so_feitas || !de_estudo {
                    Conteudo::Livre
                } else {
                    conteudo_em(&grade, d, bloco)
                };
                let tarefas = encaixe
                    .tarefas
                    .iter()
                    .filter(|t| t.dia == d && t.bloco == bloco)
                    .filter(|t| !so_feitas || plano.esta_feita(t))
                    .filter_map(|t| tarefa_da_semana(plano, &assuntos, &presas, t))
                    .collect();
                CelulaDaSemana {
                    bloco,
                    conteudo,
                    editavel: conferir_celula(plano, d, bloco, agora).is_ok(),
                    tempo_livre: !so_feitas && livres.contains(&(d, bloco)),
                    na_grade: motor::linha_em(plano, d, bloco).and_then(|linha| {
                        (0..)
                            .zip(&da_grade)
                            .find_map(|(i, l)| (*l == linha).then_some(i))
                    }),
                    tarefas,
                }
            })
            .collect();

        dias.push(DiaDaSemana {
            dia: d,
            tipo,
            de_estudo,
            reta_final,
            passado,
            hoje: d == hoje,
            trocavel: conferir_troca(plano, d, hoje).is_ok(),
            muda_tipo: conferir_tipo(plano, d, hoje).is_ok(),
            pode_revisar: conferir_revisao(plano, d, hoje, &encaixe).is_ok(),
            estudar: estudar(plano, d, &blocos, agora),
            fase: fase.map(|f| FaseDoDia {
                nome: f.nome.clone(),
                inicio: f.inicio,
                fim: f.fim,
            }),
            blocos,
            celulas,
        });
    }

    let tem_plano = !plano.fases.is_empty();
    Semana {
        segunda,
        numero,
        total,
        evento,
        semanas_ate_evento,
        anterior: tem_plano && plano.inicio < segunda,
        seguinte: tem_plano && plano.limite > domingo,
        materias,
        atividades_fixas,
        dias,
    }
}

fn estudar(plano: &Plano, d: Date, blocos: &[Bloco], agora: DateTime) -> Estudar {
    if dia_livre::conferir(plano, d, agora.date()).is_err() {
        Estudar::Nao
    } else if d == agora.date() && blocos.iter().all(|b| b.fim <= agora.time()) {
        Estudar::JaAcabou
    } else {
        Estudar::Sim
    }
}

/// Até quando uma mudança feita na Semana vale (D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Alcance {
    SoEstaSemana,
    DaquiPraFrente,
    AteOFimDaFase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Troca {
    /// O bloco do dia passa a ter este conteúdo.
    Celula {
        dia: Date,
        bloco: u8,
        conteudo: Conteudo,
    },
    /// Os dois dias, da mesma semana, trocam de lugar.
    Dias { a: Date, b: Date },
}

/// O que a pessoa pediu na Semana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum MudancaNaSemana {
    Troca { troca: Troca, alcance: Alcance },
    TipoDoDia { dia: Date, tipo: TipoDia },
}

pub(crate) fn fase_de(plano: &Plano, d: Date) -> Option<&Fase> {
    plano.fases.iter().find(|f| f.inicio <= d && d <= f.fim)
}

pub(crate) fn em_conteudo(plano: &Plano, d: Date) -> bool {
    fase_de(plano, d).is_some_and(|f| f.tipo == TipoFase::Conteudo)
}

/// O bloco `bloco` de `d` pode trocar de conteúdo em `agora` (D2): o dia não passou, o bloco não
/// começou, e o dia é de estudo, normal e em fase de Conteúdo. É a marca `editavel`.
fn conferir_celula(plano: &Plano, d: Date, bloco: u8, agora: DateTime) -> Result<(), Erro> {
    if d < agora.date() {
        return Err(Erro::DiaPassado(d));
    }
    let blocos = motor::blocos_em(plano, d);
    let b = blocos
        .get(usize::from(bloco))
        .ok_or(Erro::BlocoInexistente(bloco))?;
    if motor::bloco_de_hoje_comecou(d, b, agora) {
        return Err(Erro::BlocoJaComecou(bloco));
    }
    if em_conteudo(plano, d)
        && motor::dia_de_estudo(plano, d)
        && motor::dia_especial(plano, d).is_none()
    {
        Ok(())
    } else {
        Err(Erro::DiaNaoTrocavel(d))
    }
}

/// `d` pode trocar com outro dia (D2): de amanhã em diante, em fase de Conteúdo. É a marca
/// `trocavel`.
fn conferir_troca(plano: &Plano, d: Date, hoje: Date) -> Result<(), Erro> {
    if d < hoje {
        Err(Erro::DiaPassado(d))
    } else if d > hoje && em_conteudo(plano, d) {
        Ok(())
    } else {
        Err(Erro::DiaNaoTrocavel(d))
    }
}

/// `d` pode virar simulado ou folga, ou voltar a normal (D2): de hoje em diante, numa fase de Conteúdo (na fase Só
/// simulados ou Folga, a fase manda). É a marca `muda_tipo`.
fn conferir_tipo(plano: &Plano, d: Date, hoje: Date) -> Result<(), Erro> {
    if d < hoje {
        return Err(Erro::DiaPassado(d));
    }
    match fase_de(plano, d) {
        Some(f) if f.tipo == TipoFase::Conteudo => Ok(()),
        _ => Err(Erro::DiaNaoTrocavel(d)),
    }
}

/// `d` pode virar dia de revisão (D15 do plano 13): pode mudar de tipo e não tem nada. Com a marca
/// de folga ou de revisão, vale o que ele teria sem ela; o simulado já é alguma coisa. É a marca
/// `pode_revisar`; `encaixe` é o de `hoje`.
fn conferir_revisao(plano: &Plano, d: Date, hoje: Date, encaixe: &Encaixe) -> Result<(), Erro> {
    conferir_tipo(plano, d, hoje)?;
    let vazio = match motor::dia_especial(plano, d) {
        None | Some(TipoDia::Normal) => sem_nada(plano, d, encaixe),
        Some(TipoDia::Simulado) => false,
        Some(TipoDia::Folga | TipoDia::Revisao) => {
            let mut normal = plano.clone();
            normal.dias_especiais.retain(|e| e.dia != d);
            sem_nada(&normal, d, &motor::encaixar(&normal, hoje))
        }
    };
    vazio.then_some(()).ok_or(Erro::DiaNaoTrocavel(d))
}

/// O dia não tem tarefa nem atividade marcada, e cada bloco dele está livre: por escolha, pelo
/// tempo livre ou porque a fila da matéria acabou.
fn sem_nada(plano: &Plano, d: Date, encaixe: &Encaixe) -> bool {
    let grade = motor::grade_do_dia(plano, d);
    encaixe.tarefas.iter().all(|t| t.dia != d)
        && plano.atividades_feitas.iter().all(|a| a.dia != d)
        && (!motor::dia_de_estudo(plano, d)
            || (0u8..)
                .zip(motor::blocos_em(plano, d).iter())
                .all(|(bloco, _)| {
                    matches!(
                        conteudo_em(&grade, d, bloco),
                        Conteudo::Livre | Conteudo::Materia(_)
                    )
                }))
}

/// O `Ate` do alcance para uma mudança de `cedo` a `tarde` (o mesmo dia, na célula). "Até o fim
/// da fase" pede os dois dias na mesma fase.
fn ate(plano: &Plano, alcance: Alcance, cedo: Date, tarde: Date) -> Result<Ate, Erro> {
    Ok(match alcance {
        Alcance::SoEstaSemana => Ate::Dia(tarde),
        Alcance::DaquiPraFrente => Ate::Sempre,
        Alcance::AteOFimDaFase => {
            let f = fase_de(plano, cedo)
                .filter(|f| tarde <= f.fim)
                .ok_or(Erro::DiaNaoTrocavel(tarde))?;
            Ate::FimDaFase {
                inicio: f.inicio,
                fim: f.fim,
            }
        }
    })
}

/// A troca de `a` e `b` (D4): a regra na grade e, só nas duas datas, as tarefas presas (para a
/// outra data, no mesmo bloco e com os mesmos minutos) e o tipo do dia.
fn trocar_dias(
    plano: &Plano,
    a: Date,
    b: Date,
    alcance: Alcance,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    conferir_troca(plano, a, hoje)?;
    conferir_troca(plano, b, hoje)?;
    if a == b || motor::segunda_de(a) != motor::segunda_de(b) {
        return Err(Erro::DiaNaoTrocavel(b));
    }
    let (cedo, tarde) = (a.min(b), a.max(b));
    let mut ops = vec![Operacao::MudarGrade(MudancaNaGrade::Troca {
        desde: cedo,
        ate: ate(plano, alcance, cedo, tarde)?,
        a: a.weekday(),
        b: b.weekday(),
    })];
    for x in plano.agendadas.iter().filter(|x| x.dia == a || x.dia == b) {
        let outra = if x.dia == a { b } else { a };
        ops.push(Operacao::Desagendar(*x));
        // o mesmo bloco, na posição que ele tem no outro dia; se lá ele não existe, volta à fila
        let la = motor::linha_em(plano, x.dia, x.bloco)
            .and_then(|linha| motor::posicao_em(plano, outra, linha));
        ops.extend(la.map(|bloco| {
            Operacao::Agendar(Agendada {
                dia: outra,
                bloco,
                ..*x
            })
        }));
    }
    let tipo = |d| motor::dia_especial(plano, d).unwrap_or(TipoDia::Normal);
    let (ta, tb) = (tipo(a), tipo(b));
    if ta != tb {
        ops.push(Operacao::DefinirTipoDia { dia: a, tipo: tb });
        ops.push(Operacao::DefinirTipoDia { dia: b, tipo: ta });
    }
    Ok(ops)
}

/// O lote de uma mudança feita na Semana, visto em `agora`: o mesmo que o efeito mostra e que o
/// banco grava (D1–D4). A célula vira um `MudarGrade(Celula)`; os dois dias, um
/// `MudarGrade(Troca)` com as presas e o tipo das duas datas; o tipo do dia, um `DefinirTipoDia`
/// e, no simulado e na folga, um `Desagendar` por tarefa presa aberta do dia (D3). No fim vai um
/// `Agendar` por tarefa que `manter_no_bloco` prende.
///
/// # Errors
/// `DiaPassado`, `BlocoJaComecou` ou `DiaNaoTrocavel`, como as marcas `editavel`, `trocavel` e
/// `muda_tipo` da `semana`; `DiaNaoTrocavel` também para dois dias de semanas diferentes, ou
/// "até o fim da fase" sem fase em comum aos dois dias; `LoteVazio` se nada mudaria (na
/// célula, em nenhum dia que o alcance cobre); e o que
/// `Operacao::validar` recusa (matéria que não existe), como no caminho que grava.
pub fn operacoes(
    plano: &Plano,
    mudanca: &MudancaNaSemana,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    Ok(lote(plano, mudanca, agora)?.0)
}

/// O lote de `operacoes` e o plano com ele aplicado: o efeito sai desse plano (D7).
fn lote(
    plano: &Plano,
    mudanca: &MudancaNaSemana,
    agora: DateTime,
) -> Result<(Vec<Operacao>, Plano), Erro> {
    let mut ops = montar(plano, mudanca, agora)?;
    if ops.is_empty() {
        return Err(Erro::LoteVazio);
    }
    // como `Banco::aplicar_montando`: cada operação valida no estado deixado pela anterior
    let mut depois = plano.clone();
    for op in &ops {
        op.validar(&depois)?;
        op.aplicar(&mut depois)?;
    }
    if let MudancaNaSemana::Troca {
        troca: Troca::Celula { dia, bloco, .. },
        ..
    } = mudanca
        && let Some(linha) = motor::linha_em(plano, *dia, *bloco)
        && !muda_a_celula(plano, &depois, *dia, linha)
    {
        return Err(Erro::LoteVazio);
    }
    // "hoje vai ser folga" solta as abertas (D3)
    if !matches!(mudanca, MudancaNaSemana::TipoDoDia { dia, .. } if *dia == agora.date()) {
        ops.extend(manter_no_bloco(plano, &mut depois, agora, false)?);
        // repete: o Livre do bloco que acabou muda o tempo livre e solta a Atrasada que vinha dele,
        // que fica presa na origem mesmo no intervalo entre dois blocos
        loop {
            let livres = fila::segurar_acabados(plano, &mut depois, agora)?;
            if livres.is_empty() {
                break;
            }
            ops.extend(livres);
            ops.extend(manter_no_bloco(plano, &mut depois, agora, true)?);
        }
    }
    Ok((ops, depois))
}

/// As abertas de hoje nos blocos que já começaram: o bloco em que cada uma aparece e como
/// prendê-la, no bloco para o qual foi planejada (o de origem, na Atrasada). No intervalo entre dois blocos, a Atrasada já aparece no
/// seguinte, que não começou: só entra com `pela_origem`, que olha o bloco de onde ela veio.
fn abertas_nos_blocos_comecados(
    plano: &Plano,
    agora: DateTime,
    pela_origem: bool,
) -> Vec<(u8, Agendada)> {
    let hoje = motor::hoje(plano, agora);
    let origem = |t: &TarefaDeHoje| {
        hoje.arrastadas
            .iter()
            .find(|a| (a.tarefa.assunto, a.tarefa.parte) == (t.assunto, t.parte))
            .map_or(t.bloco, |a| a.tarefa.bloco)
    };
    hoje.blocos
        .iter()
        .flat_map(|b| b.tarefas.iter().map(move |t| (b.inicio, t)))
        // a Atrasada só anda para a frente: o bloco de origem dela já acabou
        .filter(|(inicio, t)| {
            !t.feita && (*inicio <= agora.time() || (pela_origem && t.origem.is_some()))
        })
        .map(|(_, t)| {
            let presa = Agendada {
                assunto: t.assunto,
                parte: t.parte,
                dia: agora.date(),
                bloco: origem(t),
                minutos: t.minutos,
            };
            (t.bloco, presa)
        })
        .collect()
}

/// Prende em `depois` as abertas que a mudança tiraria de um bloco de hoje que já começou, e
/// devolve as operações (decisão do dono em 2026-12-23). A Atrasada fica no bloco de onde veio,
/// como no Desfazer do arrasto: no bloco para onde foi, ela tomaria a vez da Atual. A parte que
/// deixou de existir, trocou de matéria ou é de uma matéria apagada não volta: foi a pessoa que a
/// tirou.
///
/// Na Semana, a aberta fica se continua no bloco em que aparecia ou no de origem; na fila, com
/// `pela_origem`, só no de origem: a nova ordem poria outra tarefa numa Manhã que já acabou.
///
/// Se os blocos de hoje mudaram: o que passou para mais tarde leva a tarefa dele, e o que foi
/// cortado agora a passa para o próximo que não acabou, e a Atrasada cujo destino saiu também.
pub(crate) fn manter_no_bloco(
    plano: &Plano,
    depois: &mut Plano,
    agora: DateTime,
    pela_origem: bool,
) -> Result<Vec<Operacao>, Erro> {
    // o banco do Plano 1 não tem blocos gravados, e o `Agendar` os exige
    if !motor::tem_blocos(depois) {
        return Ok(Vec::new());
    }
    let hoje = agora.date();
    let blocos = motor::blocos_em(depois, hoje).into_owned();
    let acabou = |b: Option<&Bloco>| b.is_some_and(|b| b.fim <= agora.time());
    // onde cada uma aparecia, o bloco para o qual foi planejada e como prendê-la, nas posições de
    // `depois`
    let mut antes: Vec<(u8, u8, Agendada)> =
        abertas_nos_blocos_comecados(plano, agora, pela_origem)
            .into_iter()
            .filter_map(|(bloco, a)| {
                let origem = motor::mesma_linha(plano, depois, hoje, a.bloco)?;
                // o bloco em que a Atrasada aparecia pode ter saído; o de origem já acabou e fica
                let destino = motor::mesma_linha(plano, depois, hoje, bloco);
                let era = motor::blocos_em(plano, hoje);
                let saiu = !acabou(era.get(usize::from(bloco)))
                    && destino.is_none_or(|d| acabou(blocos.get(usize::from(d))));
                let bloco = destino.unwrap_or(origem);
                let cortado = acabou(blocos.get(usize::from(origem)))
                    && !acabou(era.get(usize::from(a.bloco)));
                let onde = (0..)
                    .zip(&blocos)
                    .find(|(i, b)| (cortado || saiu) && *i > origem && !acabou(Some(b)))
                    .map_or(origem, |(i, _)| i);
                Some((bloco, origem, Agendada { bloco: onde, ..a }))
            })
            .collect();
    let materia = |p: &Plano, a: &Agendada| motor::assuntos(p).get(&a.assunto).map(|x| x.materia);
    antes.retain(|(_, _, a)| {
        let m = materia(depois, a);
        motor::tem_parte(depois, a.assunto, a.parte)
            && materia(plano, a) == m
            && m.and_then(|m| depois.materias.get(&m))
                .is_none_or(|m| m.apagada.is_none())
    });
    let mut ops = Vec::new();
    // repete: a presa ocupa a célula da sua matéria e pode tirar dali outra que tinha ficado
    loop {
        let ficaram = abertas_nos_blocos_comecados(depois, agora, pela_origem);
        let presas = motor::presas(depois);
        let sairam = antes.iter().filter(|(bloco, origem, a)| {
            if presas.contains(&(a.assunto, a.parte)) {
                return false;
            }
            let no_bloco = blocos.get(usize::from(*origem));
            if no_bloco.is_some_and(|b| b.inicio > agora.time()) {
                let tarefa = Tarefa {
                    dia: hoje,
                    bloco: *origem,
                    assunto: a.assunto,
                    parte: a.parte,
                };
                return !motor::encaixar(depois, hoje).tarefas.contains(&tarefa);
            }
            !ficaram.iter().any(|(b, f)| {
                (f.assunto, f.parte) == (a.assunto, a.parte)
                    && if pela_origem {
                        f.bloco == *origem
                    } else {
                        b == bloco || b == origem
                    }
            })
        });
        let prender: Vec<Operacao> = sairam.map(|(_, _, a)| Operacao::Agendar(*a)).collect();
        if prender.is_empty() {
            return Ok(ops);
        }
        for op in &prender {
            op.validar(depois)?;
            op.aplicar(depois)?;
        }
        ops.extend(prender);
    }
}

/// O bloco da `linha` tem outro conteúdo em `depois` em algum dia, de `dia` em diante, na grade por
/// baixo do dia especial. Vai até a segunda semana depois do último dia mexido: dali em diante a projeção
/// se repete.
fn muda_a_celula(plano: &Plano, depois: &Plano, dia: Date, linha: Linha) -> bool {
    let fim = motor::ultimo_mexido(depois)
        .unwrap_or(dia)
        .saturating_add(2.weeks());
    let conteudo = |p: &Plano, d| {
        let bloco = motor::posicao_em(p, d, linha)?;
        Some(conteudo_em(&motor::grade_por_baixo(p, d), d, bloco))
    };
    dia.series(1.week())
        .take_while(|d| *d <= fim)
        .any(|d| conteudo(plano, d) != conteudo(depois, d))
}

/// As matérias que mudaram em `depois`, em `dias`, em `blocos` ou de terminar para não terminar
/// (D7), com o `antes` já encaixado.
fn mudaram(plano: &Plano, antes: &motor::Encaixe, depois: &Plano, hoje: Date) -> Vec<Efeito> {
    let ativas: BTreeSet<MateriaId> = plano.materias_ativas().map(|(id, _)| id).collect();
    let mut efeitos = ontem::comparar(plano, antes, &motor::encaixar(depois, hoje), hoje, &ativas);
    efeitos.retain(|e| {
        e.dias != 0 || e.blocos != 0 || e.termina != antes.previsao.get(&e.materia).copied()
    });
    efeitos
}

/// O efeito de uma mudança feita na Semana: as matérias cuja previsão muda com o lote de
/// `operacoes` aplicado numa cópia.
///
/// # Errors
/// Os de `operacoes`.
pub fn efeito(
    plano: &Plano,
    mudanca: &MudancaNaSemana,
    agora: DateTime,
) -> Result<Vec<Efeito>, Erro> {
    Ok(mudar(plano, mudanca, agora)?.1)
}

/// O lote de `operacoes` e o `efeito` dele, numa conta só: o que o comando grava dentro de
/// `Banco::aplicar_montando` e o que o cartão "Semana reorganizada" mostra (D8). Se nenhum dia
/// passado ficou aberto, o lote leva também o `dia_resolvido` até ontem
/// (`ontem::dias_sem_aberta`): o tempo livre que muda de lugar não abre tarefa num dia que passou.
///
/// # Errors
/// Os de `operacoes`.
pub fn mudar(
    plano: &Plano,
    mudanca: &MudancaNaSemana,
    agora: DateTime,
) -> Result<(Vec<Operacao>, Vec<Efeito>), Erro> {
    let (mut ops, depois) = lote(plano, mudanca, agora)?;
    ops.extend(ontem::dias_sem_aberta(plano, agora));
    let hoje = agora.date();
    Ok((
        ops,
        mudaram(plano, &motor::encaixar(plano, hoje), &depois, hoje),
    ))
}

/// Uma opção da janela "Aplicar a troca" (D7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct OpcaoDeAlcance {
    pub alcance: Alcance,
    /// Só para o texto: o dia (o mais tarde dos dois, na troca), o fim que a fase tem agora ou a
    /// data limite.
    pub ate: Date,
    /// O nome da fase, em "Até o fim da fase".
    pub fase: Option<String>,
    /// O evento contra o qual o efeito foi medido: o de hoje (`proximo_evento`), não o da
    /// semana mostrada.
    pub evento: EventoRelevante,
    pub efeitos: Vec<Efeito>,
}

/// As opções de alcance de uma troca, cada uma com o seu efeito: "Só esta semana", "Até o fim da
/// fase" (só quando o dia, ou os dois dias, estão numa mesma fase) e "Daqui pra frente".
///
/// # Errors
/// Os de `operacoes`, menos `LoteVazio`: a opção que não muda nada vem com `efeitos` vazio.
pub fn alcances(
    plano: &Plano,
    troca: &Troca,
    agora: DateTime,
) -> Result<Vec<OpcaoDeAlcance>, Erro> {
    let hoje = agora.date();
    let (cedo, tarde) = match troca {
        Troca::Celula { dia, .. } => (*dia, *dia),
        Troca::Dias { a, b } => ((*a).min(*b), (*a).max(*b)),
    };
    let mut opcoes = vec![(Alcance::SoEstaSemana, tarde, None)];
    // a mesma condição de `ate`
    if let Some(f) = fase_de(plano, cedo).filter(|f| tarde <= f.fim) {
        opcoes.push((Alcance::AteOFimDaFase, f.fim, Some(f.nome.clone())));
    }
    opcoes.push((Alcance::DaquiPraFrente, plano.limite, None));

    let antes = motor::encaixar(plano, hoje);
    let (evento, _) = motor::proximo_evento(plano, hoje);
    opcoes
        .into_iter()
        .map(|(alcance, ate, fase)| {
            let mudanca = MudancaNaSemana::Troca {
                troca: troca.clone(),
                alcance,
            };
            // `lote` + `mudaram` e não `mudar`: o `encaixar` do `antes` roda uma vez para as opções
            let efeitos = match lote(plano, &mudanca, agora) {
                Ok((_, depois)) => mudaram(plano, &antes, &depois, hoje),
                // nada a fazer neste alcance: a opção fica, sem efeito, ao lado das que mudam algo
                Err(Erro::LoteVazio) => Vec::new(),
                Err(e) => return Err(e),
            };
            Ok(OpcaoDeAlcance {
                alcance,
                ate,
                fase,
                evento,
                efeitos,
            })
        })
        .collect()
}

fn montar(
    plano: &Plano,
    mudanca: &MudancaNaSemana,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let hoje = agora.date();
    match mudanca {
        MudancaNaSemana::Troca {
            troca:
                Troca::Celula {
                    dia,
                    bloco,
                    conteudo,
                },
            alcance,
        } => {
            conferir_celula(plano, *dia, *bloco, agora)?;
            if let Conteudo::Materia(id) = conteudo {
                rotina::ativa(plano, *id)?;
            }
            Ok(vec![Operacao::MudarGrade(MudancaNaGrade::Celula {
                desde: *dia,
                ate: ate(plano, *alcance, *dia, *dia)?,
                bloco: motor::linha_em(plano, *dia, *bloco)
                    .ok_or(Erro::BlocoInexistente(*bloco))?,
                conteudo: conteudo.clone(),
            })])
        }
        MudancaNaSemana::Troca {
            troca: Troca::Dias { a, b },
            alcance,
        } => trocar_dias(plano, *a, *b, *alcance, hoje),
        MudancaNaSemana::TipoDoDia { dia, tipo } => {
            conferir_tipo(plano, *dia, hoje)?;
            let antes = motor::dia_especial(plano, *dia).unwrap_or(TipoDia::Normal);
            if *tipo == TipoDia::Revisao && antes != TipoDia::Revisao {
                conferir_revisao(plano, *dia, hoje, &motor::encaixar(plano, hoje))?;
            }
            // o mesmo tipo não grava: o Desfazer não pode desfazer um passo invisível
            let mut ops: Vec<Operacao> = (*tipo != antes)
                .then_some(Operacao::DefinirTipoDia {
                    dia: *dia,
                    tipo: *tipo,
                })
                .into_iter()
                .collect();
            if *tipo != TipoDia::Normal {
                // a presa já feita fica
                let feitas = motor::feitas(plano);
                ops.extend(
                    plano
                        .agendadas
                        .iter()
                        .filter(|x| x.dia == *dia && !feitas.contains(&(x.assunto, x.parte)))
                        .map(|x| Operacao::Desagendar(*x)),
                );
            }
            Ok(ops)
        }
    }
}
