//! Revisão (`docs/sistema/revisao.md`): quando um assunto visto volta, o que o Hoje sugere em cada
//! bloco e os lotes de responder. A sugestão não é gravada, e o `motor` não lê nada daqui.

use std::collections::{BTreeMap, BTreeSet};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::Serialize;

use crate::banco::Erro;
use crate::lembretes::{self, LINHAS_NA_REVISAO, segunda_da_volta};
use crate::modelo::{AssuntoId, Conteudo, MateriaId, Plano, RespostaDaRevisao, RevisaoRespondida};
use crate::motor;
use crate::operacoes::Operacao;
use crate::semana::MateriaDaSemana;

/// Quantos assuntos um bloco de matéria mostra por vez.
const POR_BLOCO: usize = 2;

/// As revisões de um bloco de hoje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct RevisoesDoBloco {
    /// A posição do bloco no dia, como em `motor::Hoje`.
    pub bloco: u8,
    /// Só as que couberam.
    pub abertas: Vec<LinhaDeRevisao>,
    /// As respondidas hoje que estariam neste bloco: não gastam vaga.
    pub respondidas: Vec<LinhaDeRevisao>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LinhaDeRevisao {
    pub assunto: AssuntoId,
    pub nome: String,
    pub materia: MateriaDaSemana,
    /// Dias desde que foi visto.
    pub vista_ha: u32,
    /// Voltou por um "Rever de novo"; na respondida, era o que a linha mostrava.
    pub de_novo: bool,
    /// A de hoje; `None` na aberta.
    pub resposta: Option<RevisaoRespondida>,
}

/// A revisão de um assunto num dia (D2 do plano 13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoDaRevisao {
    Nenhuma,
    /// Respondida no próprio dia.
    Respondida,
    /// O "Rever de novo" que já voltou: não vence.
    DeNovo,
    /// `ate` é o último dia.
    Aberta {
        ate: Date,
    },
}

/// O dia em que cada assunto foi visto: o da última parte feita, só nos que têm todas.
fn vistos(plano: &Plano) -> BTreeMap<AssuntoId, Date> {
    let mut feitas: BTreeMap<AssuntoId, (BTreeSet<u8>, Date)> = BTreeMap::new();
    for t in plano.feitas.iter().map(|f| f.tarefa) {
        let (partes, ultima) = feitas.entry(t.assunto).or_insert((BTreeSet::new(), t.dia));
        partes.insert(t.parte);
        *ultima = t.dia.max(*ultima);
    }
    let assuntos = motor::assuntos(plano);
    feitas
        .into_iter()
        .filter(|(id, (partes, _))| {
            let assunto = assuntos.get(id);
            assunto.is_some_and(|a| (1..=a.blocos).all(|parte| partes.contains(&parte)))
        })
        .map(|(id, (_, ultima))| (id, ultima))
        .collect()
}

/// Todas as respostas do assunto, em ordem de dia.
fn respostas(
    plano: &Plano,
    assunto: AssuntoId,
) -> impl DoubleEndedIterator<Item = &RevisaoRespondida> {
    let ponta = |dia, resposta| RevisaoRespondida {
        assunto,
        dia,
        resposta,
    };
    plano.revisoes.range(
        ponta(Date::MIN, RespostaDaRevisao::Revisou)
            ..=ponta(Date::MAX, RespostaDaRevisao::Dispensou),
    )
}

/// A resposta dada em `dia` ao assunto visto em `vista`. As do dia em que foi visto, ou de antes, são
/// de uma conta que já recomeçou.
fn respondida(
    plano: &Plano,
    assunto: AssuntoId,
    vista: Date,
    dia: Date,
) -> Option<&RevisaoRespondida> {
    respostas(plano, assunto).find(|r| r.dia == dia && dia > vista)
}

/// A revisão à vista em `dia`, sem contar a resposta do próprio dia.
#[derive(Clone, Copy)]
enum Vez {
    /// Pelo "Rever de novo" deste dia.
    DeNovo(Date),
    /// Até este dia.
    Ate(Date),
}

/// A conta de D2 do plano 13 para o assunto visto em `vista`. Conta a resposta de depois de
/// `dia`, que existe se o relógio voltou: a linha apareceria, e `responder` recusaria o clique.
fn vez(plano: &Plano, assunto: AssuntoId, vista: Date, dia: Date) -> Option<Vez> {
    let ultima = respostas(plano, assunto)
        .rev()
        .find(|r| r.dia != dia && r.dia > vista);
    if let Some(r) = ultima.filter(|r| r.resposta == RespostaDaRevisao::VaiRever) {
        return (segunda_da_volta(r.dia) <= dia).then_some(Vez::DeNovo(r.dia));
    }
    // o banco pode trazer intervalos fora da regra: o 0 não conta, e a ordem não importa
    let intervalos = plano.intervalos_das_revisoes().iter();
    let abre = intervalos
        .filter(|n| **n > 0)
        .filter_map(|n| vista.checked_add(i32::from(*n).days()).ok())
        .filter(|abre| *abre <= dia)
        .max()?;
    let ate = abre.saturating_add(6.days());
    (dia <= ate && ultima.is_none_or(|r| r.dia < abre)).then_some(Vez::Ate(ate))
}

/// A revisão do assunto em `dia`, como se `dia` fosse hoje.
#[must_use]
pub fn situacao(plano: &Plano, assunto: AssuntoId, dia: Date) -> SituacaoDaRevisao {
    let Some(&vista) = vistos(plano).get(&assunto) else {
        return SituacaoDaRevisao::Nenhuma;
    };
    if respondida(plano, assunto, vista, dia).is_some() {
        return SituacaoDaRevisao::Respondida;
    }
    match vez(plano, assunto, vista, dia) {
        None => SituacaoDaRevisao::Nenhuma,
        Some(Vez::DeNovo(_)) => SituacaoDaRevisao::DeNovo,
        Some(Vez::Ate(ate)) => SituacaoDaRevisao::Aberta { ate },
    }
}

/// O que revisar em cada bloco em `agora`, com `questoes_a_vista` abertas no de Revisão; vazio fora de
/// um dia de estudo ou de revisão. No de revisão a grade não vale, e todas as matérias vão para o
/// bloco de Revisão. O bloco que o tempo livre esvaziou não conta (D7 do plano 13).
#[must_use]
pub fn no_hoje(plano: &Plano, agora: DateTime, questoes_a_vista: usize) -> Vec<RevisoesDoBloco> {
    let hoje = agora.date();
    if !motor::tem_revisao(motor::situacao_do_dia(plano, hoje)) {
        return Vec::new();
    }
    let segunda = motor::segunda_de(hoje);
    let livres = motor::livres_da_semana(plano, segunda);
    let mut das_materias: BTreeMap<MateriaId, BTreeSet<u8>> = BTreeMap::new();
    let grade = motor::grade_do_dia(plano, hoje);
    for c in grade.iter().filter(|c| c.dia_semana == hoje.weekday()) {
        if let Conteudo::Materia(m) = c.conteudo
            && !livres.contains(&(hoje, c.bloco))
        {
            das_materias.entry(m).or_default().insert(c.bloco);
        }
    }
    let de_revisao = motor::revisoes_da_semana(plano, segunda)
        .into_iter()
        .filter_map(|(dia, bloco)| (dia == hoje).then_some(bloco))
        .collect();
    let de_revisao = lembretes::bloco_da_vez(plano, agora, &de_revisao);
    let sobram = LINHAS_NA_REVISAO.saturating_sub(questoes_a_vista);

    let vistos = vistos(plano);
    // (ordem, bloco, vagas dele, linha)
    let mut linhas = Vec::new();
    for (materia, _) in plano.materias_ativas() {
        let (bloco, vagas) = match das_materias.get(&materia) {
            Some(blocos) => (lembretes::bloco_da_vez(plano, agora, blocos), POR_BLOCO),
            None => (de_revisao, sobram),
        };
        let (Some(bloco), Some(da_linha)) = (bloco, lembretes::materia(plano, materia)) else {
            continue;
        };
        for a in plano.filas.get(&materia).into_iter().flatten() {
            let Some(&vista) = vistos.get(&a.id) else {
                continue;
            };
            let resposta = respondida(plano, a.id, vista, hoje).copied();
            let vez = vez(plano, a.id, vista, hoje);
            let ordem = match vez {
                Some(Vez::DeNovo(clique)) => (0, clique),
                Some(Vez::Ate(ate)) => (1, ate),
                // respondida, e sem ela já não estaria à vista
                None if resposta.is_some() => (2, hoje),
                None => continue,
            };
            let linha = LinhaDeRevisao {
                assunto: a.id,
                nome: a.nome.clone(),
                materia: da_linha.clone(),
                vista_ha: u32::try_from((hoje - vista).get_days()).unwrap_or(0),
                de_novo: matches!(vez, Some(Vez::DeNovo(_))),
                resposta,
            };
            linhas.push((ordem, bloco, vagas, linha));
        }
    }
    // a ordenação é estável: no empate, fica a ordem das matérias e a da fila
    linhas.sort_by_key(|(ordem, ..)| *ordem);

    let mut blocos: BTreeMap<u8, RevisoesDoBloco> = BTreeMap::new();
    for (_, bloco, vagas, linha) in linhas {
        let dele = blocos.entry(bloco).or_insert_with(|| RevisoesDoBloco {
            bloco,
            abertas: Vec::new(),
            respondidas: Vec::new(),
        });
        if linha.resposta.is_some() {
            dele.respondidas.push(linha);
        } else if dele.abertas.len() < vagas {
            dele.abertas.push(linha);
        }
    }
    let com_linha = |b: &RevisoesDoBloco| !b.abertas.is_empty() || !b.respondidas.is_empty();
    blocos.into_values().filter(com_linha).collect()
}

/// O assunto existe, e a matéria dele não foi apagada.
fn ativo(plano: &Plano, assunto: AssuntoId) -> bool {
    let materia = motor::assuntos(plano).get(&assunto).map(|a| a.materia);
    plano.materias_ativas().any(|(id, _)| Some(id) == materia)
}

/// O lote de responder à revisão que a tela mostrava em `visto`, que pode ser hoje ou ontem: a
/// meia-noite pode passar entre ler e clicar. "Rever de novo" conta do clique; as outras, de
/// `visto`, para não gastar a revisão que abriu à meia-noite (D5 do plano 13).
///
/// # Errors
/// `RevisaoMudou` se ela não estava aberta em `visto`, se já há resposta desse dia em diante, ou se a
/// matéria foi apagada.
pub fn responder(
    plano: &Plano,
    assunto: AssuntoId,
    resposta: RespostaDaRevisao,
    visto: Date,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    let aberta = matches!(
        situacao(plano, assunto, visto),
        SituacaoDaRevisao::DeNovo | SituacaoDaRevisao::Aberta { .. }
    );
    let de_agora = visto == hoje || hoje.yesterday().is_ok_and(|ontem| visto == ontem);
    let ja_tem = respostas(plano, assunto).any(|r| r.dia >= visto);
    if !aberta || !de_agora || ja_tem || !ativo(plano, assunto) {
        return Err(Erro::RevisaoMudou);
    }
    let dia = if resposta == RespostaDaRevisao::VaiRever {
        hoje
    } else {
        visto
    };
    Ok(vec![Operacao::MarcarRevisao(RevisaoRespondida {
        assunto,
        dia,
        resposta,
    })])
}

/// O lote de desmarcar a resposta de `dia`, que pode ser hoje ou ontem.
///
/// # Errors
/// `RevisaoMudou` se não há resposta nesse dia, se ele é outro, ou se o assunto ou a matéria foi
/// apagado.
pub fn desmarcar(
    plano: &Plano,
    assunto: AssuntoId,
    dia: Date,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    let de_agora = dia == hoje || hoje.yesterday().is_ok_and(|ontem| dia == ontem);
    let resposta = respostas(plano, assunto)
        .find(|r| r.dia == dia)
        .filter(|_| de_agora && ativo(plano, assunto));
    Ok(vec![Operacao::DesmarcarRevisao(
        *resposta.ok_or(Erro::RevisaoMudou)?,
    )])
}

/// O lote de mudar os intervalos das revisões; vazio é "nenhum".
///
/// # Errors
/// `LoteVazio` se são os que já valem; `IntervalosInvalidos` fora da regra.
pub fn definir_intervalos(plano: &Plano, intervalos: Vec<u16>) -> Result<Vec<Operacao>, Erro> {
    if intervalos == plano.intervalos_das_revisoes() {
        return Err(Erro::LoteVazio);
    }
    let op = Operacao::DefinirIntervalos(Some(intervalos));
    op.validar(plano)?;
    Ok(vec![op])
}
