//! Motor de encaixe (`docs/sistema/motor.md`). Puro: o estado e o `hoje` entram por parâmetro.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time, Weekday};
use serde::Serialize;

use crate::modelo::{
    Agendada, Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, Feita, Linha, MateriaId,
    MudancaNaGrade, Plano, RotinaDoPlano, Tarefa, TipoAssunto, TipoDia, TipoFase,
};
use crate::modelos;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Encaixe {
    /// As feitas, nas suas datas, e as encaixadas de `hoje` em diante, em ordem de data e bloco.
    pub tarefas: Vec<Tarefa>,
    /// Dia da última tarefa de cada matéria; ausente se a fila não termina.
    pub previsao: BTreeMap<MateriaId, Date>,
    pub avisos: Vec<Aviso>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Aviso {
    /// A matéria termina depois da data limite; `None` quando não termina nunca
    /// (sem bloco na grade que se repete depois da última fase).
    PassaDoLimite {
        materia: MateriaId,
        termina: Option<Date>,
    },
    /// Adiado 3 vezes seguidas (regra 7).
    AssuntoAdiado { assunto: AssuntoId },
}

/// Encaixa o próximo assunto de cada fila nos blocos da sua matéria, de `hoje` em diante.
///
/// A grade de cada semana é a de `montar_semana` (fase, mudanças, trocas); dias especiais, dias
/// que não são de estudo e fases Só simulados e Folga não recebem assunto. Em cada semana, os últimos blocos de matéria
/// da grade, do fim para o começo, ficam livres, seja qual for a matéria, até somarem pelo menos
/// `tempo_livre_minutos_semana` minutos de duração (a de cada `Bloco`): arredonda para cima em
/// blocos inteiros, e com 0 nenhum fica livre. Depois da última fase, repete a grade da última fase de Conteúdo.
/// A matéria já apagada em `hoje` não tem fila nem presa aberta: dela só ficam as feitas.
#[must_use]
pub fn encaixar(plano: &Plano, hoje: Date) -> Encaixe {
    let grades = Grades::new(plano);

    let assuntos = assuntos(plano);
    let feitas = feitas(plano);
    let agendadas = agendadas(plano, &assuntos);
    let presas: BTreeSet<(AssuntoId, u8)> =
        agendadas.iter().map(|a| (a.assunto, a.parte)).collect();
    let mut filas: BTreeMap<MateriaId, VecDeque<(AssuntoId, u8)>> = plano
        .filas
        .iter()
        .filter(|(m, _)| !apagada_em(plano, **m, hoje))
        .map(|(m, fila)| {
            let partes = fila
                .iter()
                .flat_map(|a| (1..=a.blocos).map(move |p| (a.id, p)))
                .filter(|parte| !feitas.contains(parte) && !presas.contains(parte))
                .collect();
            (*m, partes)
        })
        .collect();

    let mut tarefas: Vec<Tarefa> = plano.feitas.iter().map(|f| f.tarefa).collect();
    tarefas.extend(
        agendadas
            .iter()
            .filter(|a| !feitas.contains(&(a.assunto, a.parte)))
            // a feita presa da apagada, se desmarcada, não volta aberta
            .filter(|a| {
                let assunto = assuntos.get(&a.assunto);
                assunto.is_none_or(|a| !apagada_em(plano, a.materia, hoje))
            }),
    );
    let mut previsao: BTreeMap<MateriaId, Date> = BTreeMap::new();
    for t in &tarefas {
        if let Some(a) = assuntos.get(&t.assunto) {
            let dia = previsao.entry(a.materia).or_insert(t.dia);
            *dia = (*dia).max(t.dia);
        }
    }

    let inicio = hoje.max(plano.inicio);
    let ocupadas = ocupadas(plano, &assuntos, &agendadas, &presas, inicio);
    let mut segunda = segunda_de(inicio);
    let ultimo_mexido = ultimo_mexido(plano);
    let mut fim_da_fila: BTreeMap<MateriaId, Date> = BTreeMap::new();
    while !filas.values().all(VecDeque::is_empty) {
        let (celulas, _) = celulas_da_semana(plano, &grades, segunda);

        let mut encaixou = false;
        for (dia, bloco, m) in celulas {
            if dia < inicio || ocupadas.contains(&(dia, bloco, m)) {
                continue;
            }
            if let Some((assunto, parte)) = filas.get_mut(&m).and_then(VecDeque::pop_front) {
                tarefas.push(Tarefa {
                    dia,
                    bloco,
                    assunto,
                    parte,
                });
                // na semana de uma troca, o último a encaixar pode não ser o dia mais tarde
                let ultimo = fim_da_fila.entry(m).or_insert(dia);
                *ultimo = (*ultimo).max(dia);
                encaixou = true;
            }
        }
        // Depois do plano as semanas são iguais: uma semana inteira (sem dias antes de `hoje`)
        // vazia quer dizer que o resto não cabe nunca.
        let projetada = segunda >= inicio && ultimo_mexido.is_none_or(|fim| segunda > fim);
        match segunda.checked_add(1.week()).ok() {
            Some(proxima) if encaixou || !projetada => segunda = proxima,
            _ => break,
        }
    }
    for (m, fim) in fim_da_fila {
        // a presa pode estar depois do fim da fila
        let dia = previsao.entry(m).or_insert(fim);
        *dia = (*dia).max(fim);
    }
    tarefas.sort_unstable();
    let avisos = avisos(plano, &filas, &mut previsao);
    Encaixe {
        tarefas,
        previsao,
        avisos,
    }
}

/// As semanas só ficam iguais depois do plano, do último dia que uma mudança ou um dia especial
/// ainda mexe (o início de cada mudança e o fim das que têm fim) e do começo da rotina mais nova.
pub(crate) fn ultimo_mexido(plano: &Plano) -> Option<Date> {
    plano
        .mudancas
        .iter()
        .map(|m| {
            let (MudancaNaGrade::Celula { desde, ate, .. }
            | MudancaNaGrade::Troca { desde, ate, .. }) = m;
            ate.ultimo_dia(plano).map_or(*desde, |u| u.max(*desde))
        })
        .chain(plano.dias_especiais.iter().map(|e| e.dia))
        .chain(plano.rotinas.iter().map(|r| r.desde))
        .chain(plano.fases.iter().map(|f| f.fim))
        .max()
}

/// A grade em vigor em cada fase (a própria ou a herdada da anterior), a que se repete depois
/// da última fase e o último dia do plano.
struct Grades<'a> {
    fases: &'a [Fase],
    por_fase: Vec<Option<&'a [Celula]>>,
    repetida: Option<&'a [Celula]>,
    fim_do_plano: Option<Date>,
}

impl<'a> Grades<'a> {
    fn new(plano: &'a Plano) -> Self {
        let mut vigente: Option<&[Celula]> = None;
        let grades: Vec<Option<&[Celula]>> = plano
            .fases
            .iter()
            .map(|f| {
                vigente = f.grade.as_deref().or(vigente);
                vigente
            })
            .collect();
        let repetida = plano
            .fases
            .iter()
            .zip(&grades)
            .rev()
            .find(|(f, _)| f.tipo == TipoFase::Conteudo)
            .and_then(|(_, g)| *g);
        Grades {
            fases: &plano.fases,
            por_fase: grades,
            repetida,
            fim_do_plano: plano.fases.iter().map(|f| f.fim).max(),
        }
    }

    /// A grade da fase de Conteúdo que contém o dia, ou a repetida depois da última fase; `None`
    /// em fase Só simulados ou Folga e fora das fases (ali as mudanças não valem: a fase manda).
    fn da_fase(&self, dia: Date) -> Option<&'a [Celula]> {
        match self
            .fases
            .iter()
            .zip(&self.por_fase)
            .find(|(f, _)| f.inicio <= dia && dia <= f.fim)
        {
            Some((f, g)) if f.tipo == TipoFase::Conteudo => Some(g.unwrap_or_default()),
            None if self.fim_do_plano.is_some_and(|fim| dia > fim) => self.repetida,
            _ => None,
        }
    }
}

/// A matéria já estava apagada em `dia` (D1 do plano 6).
fn apagada_em(plano: &Plano, materia: MateriaId, dia: Date) -> bool {
    plano
        .materias
        .get(&materia)
        .and_then(|m| m.apagada)
        .is_some_and(|desde| desde <= dia)
}

/// A segunda-feira da semana de `dia`.
// shortcut: perto de `Date::MIN` não há segunda anterior e a semana começa no próprio dia; irrelevante fora dessa borda.
pub(crate) fn segunda_de(dia: Date) -> Date {
    dia.iso_week_date()
        .first_of_week()
        .map_or(dia, jiff::civil::ISOWeekDate::date)
}

/// A posição do dia da semana, de 0 (segunda) a 6.
fn indice(dia: Weekday) -> usize {
    usize::try_from(dia.to_monday_zero_offset()).unwrap_or(0)
}

/// O que um dia recebe depois das mudanças: as células de `origem` na `grade`. O bloco delas e dos
/// `livres` é a linha enquanto `montar_semana` aplica as mudanças, e a posição no dia quando ela
/// termina.
struct DiaMontado<'a> {
    grade: Cow<'a, [Celula]>,
    /// O dia da semana de onde o dia veio: o próprio, sem troca.
    origem: Weekday,
    /// Os blocos de matéria que uma mudança de célula trocou para Livre.
    livres: Vec<u8>,
}

impl DiaMontado<'_> {
    fn celulas(&self) -> impl Iterator<Item = &Celula> {
        self.grade.iter().filter(|c| c.dia_semana == self.origem)
    }

    /// O bloco passa a ter o conteúdo; a célula que não existia passa a existir.
    fn mudar(&mut self, Linha(bloco): Linha, conteudo: &Conteudo) {
        let mut celulas: Vec<Celula> = self.celulas().cloned().collect();
        let era_materia = self.livres.contains(&bloco)
            || celulas
                .iter()
                .any(|c| c.bloco == bloco && matches!(c.conteudo, Conteudo::Materia(_)));
        celulas.retain(|c| c.bloco != bloco);
        celulas.push(Celula {
            dia_semana: self.origem,
            bloco,
            conteudo: conteudo.clone(),
        });
        self.livres.retain(|b| *b != bloco);
        if era_materia && *conteudo == Conteudo::Livre {
            self.livres.push(bloco);
        }
        self.grade = Cow::Owned(celulas);
    }

    /// Troca a linha de cada bloco pela posição dele em `dia`; a linha sem bloco no dia sai.
    fn nas_posicoes(&mut self, plano: &Plano, dia: Date) {
        let posicao = |linha: u8| posicao_em(plano, dia, Linha(linha));
        let celulas = self
            .celulas()
            .filter_map(|c| {
                Some(Celula {
                    bloco: posicao(c.bloco)?,
                    ..c.clone()
                })
            })
            .collect();
        self.grade = Cow::Owned(celulas);
        self.livres = self.livres.iter().filter_map(|b| posicao(*b)).collect();
    }
}

/// A semana que começa em `segunda`, como `grade_do_dia` a lê (D1): a grade da fase de cada dia
/// e, por cima, as `mudancas` que cobrem a semana, na ordem gravada (vale a última). A mudança
/// de célula muda o bloco nos dias da semana iguais ao de `desde` (a de bloco que não existe é
/// ignorada); a troca permuta os dois dias inteiros, só se os dois estão no período dela e em
/// fase de Conteúdo (ou na projeção). Dentro de fase Só simulados ou Folga nada disso vale. No fim,
/// a célula de matéria já apagada naquela data vira Livre, sem entrar em `livres`: não gasta o
/// tempo livre.
struct Semana<'a> {
    datas: [Date; 7],
    dias: [DiaMontado<'a>; 7],
    /// A vez de cada posição no encaixe: na semana do `desde` de uma troca, o dia trocado vai na
    /// vez do dia de onde veio (D4); nas outras semanas, a do calendário.
    ordem: [usize; 7],
}

fn montar_semana<'a>(plano: &'a Plano, grades: &Grades<'a>, segunda: Date) -> Semana<'a> {
    // sem rotinas a linha é a posição, e as células da fase não precisam de cópia
    let com_rotinas = !plano.rotinas.is_empty();
    let n_blocos = blocos_do_comeco(plano).len();
    let mut datas = [segunda; 7];
    for (data, dia) in datas.iter_mut().zip(segunda.series(1.day())) {
        *data = dia;
    }
    let da_fase = datas.map(|d| grades.da_fase(d));
    let mut dias = std::array::from_fn(|i| DiaMontado {
        grade: Cow::Borrowed(da_fase[i].unwrap_or_default()),
        origem: datas[i].weekday(),
        livres: Vec::new(),
    });
    let mut ordem = std::array::from_fn(|i| i);
    for m in &plano.mudancas {
        let (desde, ate) = match m {
            MudancaNaGrade::Celula { desde, ate, .. }
            | MudancaNaGrade::Troca { desde, ate, .. } => (*desde, ate),
        };
        let ultimo = ate.ultimo_dia(plano);
        let vale = |i: usize| {
            da_fase[i].is_some() && datas[i] >= desde && ultimo.is_none_or(|u| datas[i] <= u)
        };
        match m {
            MudancaNaGrade::Celula {
                bloco, conteudo, ..
            } => {
                let i = indice(desde.weekday());
                if (com_rotinas || usize::from(bloco.0) < n_blocos) && vale(i) {
                    dias[i].mudar(*bloco, conteudo);
                }
            }
            MudancaNaGrade::Troca { a, b, .. } => {
                let (ia, ib) = (indice(*a), indice(*b));
                if ia != ib && vale(ia) && vale(ib) {
                    dias.swap(ia, ib);
                    if segunda_de(desde) == segunda {
                        ordem.swap(ia, ib);
                    }
                }
            }
        }
    }
    for (montado, dia) in dias.iter_mut().zip(datas) {
        if com_rotinas {
            montado.nas_posicoes(plano, dia);
        }
        let saiu =
            |c: &Celula| matches!(c.conteudo, Conteudo::Materia(m) if apagada_em(plano, m, dia));
        if montado.celulas().any(saiu) {
            let mut celulas: Vec<Celula> = montado.celulas().cloned().collect();
            for c in celulas.iter_mut().filter(|c| saiu(c)) {
                c.conteudo = Conteudo::Livre;
            }
            montado.grade = Cow::Owned(celulas);
        }
    }
    Semana { datas, dias, ordem }
}

/// Os dois dias de uma troca, do mais cedo ao mais tarde, se ela vale na semana que começa em
/// `segunda`: a mesma regra de `montar_semana`.
pub(crate) fn troca_na_semana(
    plano: &Plano,
    m: &MudancaNaGrade,
    segunda: Date,
) -> Option<(Date, Date)> {
    let MudancaNaGrade::Troca { desde, ate, a, b } = m else {
        return None;
    };
    let grades = Grades::new(plano);
    let ultimo = ate.ultimo_dia(plano);
    let dias = segunda.series(1.day()).take(7);
    let mut dela = dias.filter(|d| [*a, *b].contains(&d.weekday()));
    let par = (dela.next()?, dela.next()?);
    let vale =
        |d: Date| grades.da_fase(d).is_some() && d >= *desde && ultimo.is_none_or(|u| d <= u);
    (vale(par.0) && vale(par.1)).then_some(par)
}

impl Semana<'_> {
    /// O dia de onde a posição `i` veio está nos dias de estudo da rotina da data `i` (ou não há
    /// `dias_ativos`).
    fn de_estudo(&self, plano: &Plano, i: usize) -> bool {
        let ativos = rotina_em(plano, self.datas[i]).map_or(&plano.dias_ativos, |r| &r.dias_ativos);
        ativos.is_empty() || ativos.contains(&self.dias[i].origem)
    }
}

/// As células de `dia` (D1): as da sua semana montada (`Semana`); num dia especial, nenhuma.
/// Sem mudança no dia, a grade inteira da fase (quem lê filtra pelo dia da semana).
pub(crate) fn grade_do_dia(plano: &Plano, dia: Date) -> Cow<'_, [Celula]> {
    if dia_especial(plano, dia).is_some() {
        return Cow::Borrowed(&[]);
    }
    grade_por_baixo(plano, dia)
}

/// A grade de `dia` sem olhar o dia especial: a que valeria se ele fosse normal.
pub(crate) fn grade_por_baixo(plano: &Plano, dia: Date) -> Cow<'_, [Celula]> {
    let grades = Grades::new(plano);
    let semana = montar_semana(plano, &grades, segunda_de(dia));
    let Some(montado) = semana.dias.into_iter().nth(indice(dia.weekday())) else {
        return Cow::Borrowed(&[]);
    };
    match montado.grade {
        Cow::Borrowed(g) if montado.origem == dia.weekday() => Cow::Borrowed(g),
        g => Cow::Owned(
            g.iter()
                .filter(|c| c.dia_semana == montado.origem)
                .map(|c| Celula {
                    dia_semana: dia.weekday(),
                    ..c.clone()
                })
                .collect(),
        ),
    }
}

/// O dia de onde `dia` veio, depois das trocas que valem na semana dele, está nos dias de
/// estudo da rotina de `dia` (ou `dias_ativos` vazio, estado gravado antes de eles existirem).
pub(crate) fn dia_de_estudo(plano: &Plano, dia: Date) -> bool {
    let grades = Grades::new(plano);
    montar_semana(plano, &grades, segunda_de(dia)).de_estudo(plano, indice(dia.weekday()))
}

/// O bloco de `dia` já começou em `agora`: só hoje, do início do bloco em diante.
pub(crate) fn bloco_de_hoje_comecou(dia: Date, bloco: &Bloco, agora: DateTime) -> bool {
    dia == agora.date() && bloco.inicio <= agora.time()
}

/// O tipo do dia, se é de simulado ou de folga.
pub(crate) fn dia_especial(plano: &Plano, dia: Date) -> Option<TipoDia> {
    plano
        .dias_especiais
        .iter()
        .find(|e| e.dia == dia && e.tipo != TipoDia::Normal)
        .map(|e| e.tipo)
}

/// A rotina que vale em `dia`: a última que já começou, ou a primeira, se nenhuma começou. `None`
/// enquanto valem os blocos, os dias e o tempo livre do começo do plano.
pub(crate) fn rotina_em(plano: &Plano, dia: Date) -> Option<&RotinaDoPlano> {
    let ultima = plano.rotinas.iter().rfind(|r| r.desde <= dia);
    ultima.or(plano.rotinas.first())
}

/// Os blocos de `dia`, em ordem de posição.
pub(crate) fn blocos_em(plano: &Plano, dia: Date) -> Cow<'_, [Bloco]> {
    rotina_em(plano, dia).map_or_else(
        || blocos_do_comeco(plano),
        |r| r.blocos.iter().map(|b| b.bloco.clone()).collect(),
    )
}

/// A duração, em minutos, do bloco que está em `posicao` no `dia`: a de antes do corte, se ele foi
/// cortado no meio; 0 se ele não existe.
pub(crate) fn minutos_em(plano: &Plano, dia: Date, posicao: u8) -> u16 {
    let i = usize::from(posicao);
    match rotina_em(plano, dia) {
        Some(r) => r
            .blocos
            .get(i)
            .map_or(0, |b| b.cortado.unwrap_or_else(|| b.bloco.minutos())),
        None => blocos_do_comeco(plano).get(i).map_or(0, Bloco::minutos),
    }
}

/// A linha na grade do bloco que está em `posicao` no `dia`; `None` se ele não existe.
pub(crate) fn linha_em(plano: &Plano, dia: Date, posicao: u8) -> Option<Linha> {
    let i = usize::from(posicao);
    match rotina_em(plano, dia) {
        Some(r) => r.blocos.get(i).map(|b| b.linha),
        None => (i < blocos_do_comeco(plano).len()).then_some(Linha(posicao)),
    }
}

/// A posição no `dia` do bloco dessa `linha`; `None` se nesse dia ele não existe.
pub(crate) fn posicao_em(plano: &Plano, dia: Date, linha: Linha) -> Option<u8> {
    match rotina_em(plano, dia) {
        Some(r) => (0..)
            .zip(&r.blocos)
            .find_map(|(i, b)| (b.linha == linha).then_some(i)),
        None => (usize::from(linha.0) < blocos_do_comeco(plano).len()).then_some(linha.0),
    }
}

/// A posição em `depois` do bloco que está em `posicao` em `antes`, no mesmo `dia`.
pub(crate) fn mesma_linha(antes: &Plano, depois: &Plano, dia: Date, posicao: u8) -> Option<u8> {
    posicao_em(depois, dia, linha_em(antes, dia, posicao)?)
}

/// O nome do bloco dessa `linha`: o da rotina mais nova que a tem; senão, o do começo do plano.
pub(crate) fn nome_da_linha(plano: &Plano, linha: Linha) -> Option<String> {
    let mut nas_rotinas = plano.rotinas.iter().rev().flat_map(|r| &r.blocos);
    match nas_rotinas.find(|b| b.linha == linha) {
        Some(b) => Some(b.bloco.nome.clone()),
        None => blocos_do_comeco(plano)
            .get(usize::from(linha.0))
            .map(|b| b.nome.clone()),
    }
}

/// O plano tem blocos gravados: o banco do Plano 1 não tinha, e o `Agendar` os exige.
pub(crate) fn tem_blocos(plano: &Plano) -> bool {
    !plano.blocos.is_empty() || !plano.rotinas.is_empty()
}

/// Os blocos do começo do plano; sem nenhum gravado (banco do Plano 1), os padrão, como nos dias
/// ativos.
pub(crate) fn blocos_do_comeco(plano: &Plano) -> Cow<'_, [Bloco]> {
    if plano.blocos.is_empty() {
        Cow::Owned(modelos::blocos_padrao())
    } else {
        Cow::Borrowed(&plano.blocos)
    }
}

/// Cada assunto das filas pelo id.
pub(crate) fn assuntos(plano: &Plano) -> BTreeMap<AssuntoId, &Assunto> {
    plano.filas.values().flatten().map(|a| (a.id, a)).collect()
}

/// O assunto existe e tem essa parte.
pub(crate) fn tem_parte(plano: &Plano, assunto: AssuntoId, parte: u8) -> bool {
    assuntos(plano)
        .get(&assunto)
        .is_some_and(|a| (1..=a.blocos).contains(&parte))
}

/// As partes feitas, como (assunto, parte).
pub(crate) fn feitas(plano: &Plano) -> BTreeSet<(AssuntoId, u8)> {
    let tarefas = plano.feitas.iter().map(|f| f.tarefa);
    tarefas.map(|t| (t.assunto, t.parte)).collect()
}

/// As partes presas (agendadas), como (assunto, parte).
pub(crate) fn presas(plano: &Plano) -> BTreeSet<(AssuntoId, u8)> {
    plano
        .agendadas
        .iter()
        .map(|a| (a.assunto, a.parte))
        .collect()
}

/// A duração que a tarefa presa conta: a gravada na agendada (a do bloco para o qual foi
/// planejada); 0, de agendada antiga, vale a duração do bloco em que ela está.
pub(crate) fn minutos_da_agendada(plano: &Plano, a: &Agendada) -> u16 {
    if a.minutos > 0 {
        a.minutos
    } else {
        minutos_em(plano, a.dia, a.bloco)
    }
}

/// Os minutos de uma feita: os guardados; 0, das gravadas antes de eles existirem, vale a duração do
/// bloco dela naquele dia.
#[must_use]
pub fn minutos_da_feita(plano: &Plano, f: &Feita) -> u16 {
    if f.minutos > 0 {
        f.minutos
    } else {
        minutos_em(plano, f.tarefa.dia, f.tarefa.bloco)
    }
}

/// Os minutos que o Hoje do dia da `tarefa` mostra nela às `hora`; se ele não a mostra (a fila mudou
/// antes do clique), a duração do bloco.
pub(crate) fn minutos_no_hoje(plano: &Plano, tarefa: &Tarefa, hora: Time) -> u16 {
    let blocos = hoje(plano, tarefa.dia.to_datetime(hora)).blocos;
    let mut tarefas = blocos.iter().flat_map(|b| &b.tarefas);
    tarefas
        .find(|t| (t.assunto, t.parte) == (tarefa.assunto, tarefa.parte))
        .map_or_else(
            || minutos_em(plano, tarefa.dia, tarefa.bloco),
            |t| t.minutos,
        )
}

/// As agendadas como tarefas, ignorando a de assunto (ou parte) que não existe mais.
fn agendadas(plano: &Plano, assuntos: &BTreeMap<AssuntoId, &Assunto>) -> Vec<Tarefa> {
    plano
        .agendadas
        .iter()
        .filter(|x| {
            assuntos
                .get(&x.assunto)
                .is_some_and(|a| (1..=a.blocos).contains(&x.parte))
        })
        .map(|a| Tarefa {
            dia: a.dia,
            bloco: a.bloco,
            assunto: a.assunto,
            parte: a.parte,
        })
        .collect()
}

/// As células (dia, bloco, matéria), de `inicio` em diante, que a fila da matéria pula: a de
/// cada agendada e a de cada feita, no bloco para o qual foi planejada (`planejados`).
fn ocupadas(
    plano: &Plano,
    assuntos: &BTreeMap<AssuntoId, &Assunto>,
    agendadas: &[Tarefa],
    presas: &BTreeSet<(AssuntoId, u8)>,
    inicio: Date,
) -> BTreeSet<(Date, u8, MateriaId)> {
    let mut ocupadas: BTreeSet<(Date, u8, MateriaId)> = agendadas
        .iter()
        .filter_map(|a| Some((a.dia, a.bloco, assuntos.get(&a.assunto)?.materia)))
        .collect();
    let dias: BTreeSet<Date> = plano
        .feitas
        .iter()
        .map(|f| f.tarefa.dia)
        .filter(|d| *d >= inicio)
        .collect();
    for dia in dias {
        ocupadas.extend(planejados(plano, dia, presas).into_iter().filter_map(
            |((assunto, _), bloco)| Some((dia, bloco, assuntos.get(&assunto)?.materia)),
        ));
    }
    ocupadas
}

/// O bloco para o qual cada feita de `dia` foi planejada, fora as presas (que ficam no seu): o
/// que o encaixe do começo do dia (o plano sem as feitas de `dia` em diante) deu à parte dela
/// naquele dia (D4, A1). Assim vale a ordem do encaixe, inclusive a de origem de um dia trocado.
/// Não importa o bloco em que foram marcadas: a Atrasada feita no bloco seguinte (D3, R3)
/// devolve o bloco de onde veio, e a tarefa marcada adiantada fica com o seu. A feita que o
/// começo do dia não punha no dia não ocupa nenhum. O encaixe de dentro não tem feitas de `dia`
/// em diante, então não volta a chamar este.
pub(crate) fn planejados(
    plano: &Plano,
    dia: Date,
    presas: &BTreeSet<(AssuntoId, u8)>,
) -> BTreeMap<(AssuntoId, u8), u8> {
    let feitas_no_dia: BTreeSet<(AssuntoId, u8)> = plano
        .feitas
        .iter()
        .map(|f| f.tarefa)
        .filter(|t| t.dia == dia)
        .map(|t| (t.assunto, t.parte))
        .filter(|parte| !presas.contains(parte))
        .collect();
    if feitas_no_dia.is_empty() {
        return BTreeMap::new();
    }
    let mut comeco = plano.clone();
    comeco.feitas.retain(|f| f.tarefa.dia < dia);
    // a matéria apagada no próprio dia ainda estava no plano quando ele começou
    for m in comeco.materias.values_mut() {
        m.apagada = m.apagada.filter(|desde| *desde != dia);
    }
    encaixar(&comeco, dia)
        .tarefas
        .into_iter()
        .filter(|t| t.dia == dia && feitas_no_dia.contains(&(t.assunto, t.parte)))
        .map(|t| ((t.assunto, t.parte), t.bloco))
        .collect()
}

/// As células (dia, bloco, matéria) de matéria da semana que começa em `segunda`, nos dias de
/// estudo (`dia_de_estudo`) e fora dos dias especiais: as que recebem assunto e as que o tempo
/// livre deixa livres. A ordem é a do encaixe: por dia e bloco, salvo na semana do `desde` de
/// uma troca, em que o dia trocado vai na vez do dia de onde veio (D4). O tempo livre da semana
/// perde os minutos dos blocos de matéria que uma mudança de célula trocou para Livre, nos dias
/// normais, e os dos blocos de matéria sem feita de cada dia de folga, os trocados para Livre
/// inclusive (D3, D6). O dia de revisão entra na conta como dia normal, e só depois perde as
/// células dele: assim marcá-lo num dia vazio não muda os outros (D14 do plano 13). Vale o tempo
/// livre da rotina da segunda-feira, para a semana toda.
#[allow(clippy::type_complexity)] // par usado só aqui e em `livres_da_semana`; um tipo nomeado não clareia
fn celulas_da_semana(
    plano: &Plano,
    grades: &Grades<'_>,
    segunda: Date,
) -> (Vec<(Date, u8, MateriaId)>, Vec<(Date, u8, MateriaId)>) {
    let semana = montar_semana(plano, grades, segunda);
    let minutos = |dia: Date, b: u8| u32::from(minutos_em(plano, dia, b));
    let mut gasto = 0;
    let mut celulas: Vec<(usize, Date, u8, MateriaId)> = Vec::new();
    for (i, (&dia, montado)) in semana.datas.iter().zip(&semana.dias).enumerate() {
        if !semana.de_estudo(plano, i) {
            continue;
        }
        let materias = montado.celulas().filter_map(|c| match c.conteudo {
            Conteudo::Materia(m) => Some((c.bloco, m)),
            _ => None,
        });
        match dia_especial(plano, dia) {
            Some(TipoDia::Folga) => {
                // shortcut: "bloco com feita" é o bloco em que a feita foi marcada, não o planejado (uma Atrasada da manhã feita à tarde poupa a tarde); trocar por `planejados` se o dono quiser o bloco planejado.
                gasto += materias
                    .map(|(b, _)| b)
                    .chain(montado.livres.iter().copied())
                    .filter(|b| {
                        let mut feitas = plano.feitas.iter().map(|f| f.tarefa);
                        !feitas.any(|t| t.dia == dia && t.bloco == *b)
                    })
                    .map(|b| minutos(dia, b))
                    .sum::<u32>();
            }
            Some(TipoDia::Simulado) => {}
            None | Some(TipoDia::Normal | TipoDia::Revisao) => {
                gasto += montado.livres.iter().map(|b| minutos(dia, *b)).sum::<u32>();
                celulas.extend(materias.map(|(b, m)| (semana.ordem[i], dia, b, m)));
            }
        }
    }
    celulas.sort_unstable();
    let mut celulas: Vec<(Date, u8, MateriaId)> =
        celulas.into_iter().map(|(_, d, b, m)| (d, b, m)).collect();
    let livre = rotina_em(plano, segunda).map_or(plano.tempo_livre_minutos_semana, |r| {
        r.tempo_livre_minutos_semana
    });
    let livre = u32::from(livre).saturating_sub(gasto);
    let mut livres = deixar_livre(&mut celulas, minutos, livre);
    for lista in [&mut celulas, &mut livres] {
        lista.retain(|(dia, ..)| dia_especial(plano, *dia) != Some(TipoDia::Revisao));
    }
    (celulas, livres)
}

/// O bloco de `dia` recebe assunto de `materia`: está na grade, em dia de estudo e sem tipo
/// especial, e o tempo livre não o deixou livre.
pub(crate) fn recebe_assunto(plano: &Plano, dia: Date, bloco: u8, materia: MateriaId) -> bool {
    let grades = Grades::new(plano);
    celulas_da_semana(plano, &grades, segunda_de(dia))
        .0
        .contains(&(dia, bloco, materia))
}

/// Os blocos (dia, bloco) que o tempo livre deixa sem assunto na semana que começa em `segunda`.
#[must_use]
pub fn livres_da_semana(plano: &Plano, segunda: Date) -> Vec<(Date, u8)> {
    let (_, livres) = celulas_da_semana(plano, &Grades::new(plano), segunda);
    livres
        .into_iter()
        .map(|(dia, bloco, _)| (dia, bloco))
        .collect()
}

/// Os blocos (dia, bloco) de matéria que uma mudança de célula trocou para Livre na semana que
/// começa em `segunda`, nos dias de estudo e sem tipo especial: também são próximo tempo livre.
pub(crate) fn livres_escolhidos(plano: &Plano, segunda: Date) -> Vec<(Date, u8)> {
    let grades = Grades::new(plano);
    let semana = montar_semana(plano, &grades, segunda);
    let mut livres = Vec::new();
    for (i, (&dia, montado)) in semana.datas.iter().zip(&semana.dias).enumerate() {
        if semana.de_estudo(plano, i) && dia_especial(plano, dia).is_none() {
            livres.extend(montado.livres.iter().map(|b| (dia, *b)));
        }
    }
    livres
}

/// Os blocos (dia, bloco) de Revisão da semana que começa em `segunda`, em ordem: os da grade, nos
/// dias que o Hoje trata como de estudo, e todos os do dia de revisão. O dia livre com tarefa presa
/// não conta: a grade dele não vale.
pub(crate) fn revisoes_da_semana(plano: &Plano, segunda: Date) -> Vec<(Date, u8)> {
    let semana = montar_semana(plano, &Grades::new(plano), segunda);
    let mut revisoes = Vec::new();
    for (i, (&dia, montado)) in semana.datas.iter().zip(&semana.dias).enumerate() {
        if dia_especial(plano, dia) == Some(TipoDia::Revisao) {
            let blocos = blocos_em(plano, dia);
            revisoes.extend((0u8..).zip(blocos.iter()).map(|(bloco, _)| (dia, bloco)));
        } else if semana.de_estudo(plano, i) {
            let celulas = montado.celulas();
            let dele = celulas.filter(|c| c.conteudo == Conteudo::Revisao);
            revisoes.extend(dele.map(|c| (dia, c.bloco)));
        }
    }
    revisoes.retain(|(dia, _)| tem_revisao(situacao_do_dia(plano, *dia)));
    revisoes.sort_unstable();
    revisoes
}

/// Os dias em que há o que revisar: o de estudo, nos blocos da grade, e o de revisão.
pub(crate) fn tem_revisao(situacao: Situacao) -> bool {
    matches!(situacao, Situacao::DiaDeEstudo | Situacao::Revisao)
}

/// Tira de `celulas` (na ordem do encaixe) as últimas, do fim para o começo, até somarem
/// pelo menos `livre` minutos, e as devolve; `minutos` é a duração do bloco no dia.
fn deixar_livre(
    celulas: &mut Vec<(Date, u8, MateriaId)>,
    minutos: impl Fn(Date, u8) -> u32,
    livre: u32,
) -> Vec<(Date, u8, MateriaId)> {
    let mut liberado = 0;
    let mut corte = celulas.len();
    while liberado < livre && corte > 0 {
        corte -= 1;
        liberado += celulas
            .get(corte)
            .map_or(0, |(dia, bloco, _)| minutos(*dia, *bloco));
    }
    celulas.split_off(corte)
}

/// Assuntos adiados, fora os de matéria apagada, e matérias que passam do limite. Tira da previsão
/// a matéria cuja fila não termina.
fn avisos(
    plano: &Plano,
    restos: &BTreeMap<MateriaId, VecDeque<(AssuntoId, u8)>>,
    previsao: &mut BTreeMap<MateriaId, Date>,
) -> Vec<Aviso> {
    let mut avisos: Vec<Aviso> = plano
        .filas
        .values()
        .flatten()
        .filter(|a| a.adiamentos >= 3)
        // o plano antigo não tem as matérias, só as filas
        .filter(|a| {
            let materia = plano.materias.get(&a.materia);
            materia.is_none_or(|m| m.apagada.is_none())
        })
        .map(|a| Aviso::AssuntoAdiado { assunto: a.id })
        .collect();
    for (m, resto) in restos {
        if !resto.is_empty() {
            previsao.remove(m);
            avisos.push(Aviso::PassaDoLimite {
                materia: *m,
                termina: None,
            });
        } else if let Some(&termina) = previsao.get(m).filter(|t| **t > plano.limite) {
            avisos.push(Aviso::PassaDoLimite {
                materia: *m,
                termina: Some(termina),
            });
        }
    }
    avisos
}

/// Como o dia de hoje se apresenta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Situacao {
    /// Plano sem fases: nada começou, ou o Começar foi desfeito.
    SemPlano,
    AntesDoInicio,
    DiaDeEstudo,
    /// Dia que não é de estudo (`dia_de_estudo`), ou numa fase de Folga.
    DiaLivre,
    DepoisDoLimite,
    /// Dia de uma fase Só simulados (a reta final): sem assunto novo e sem blocos.
    SoSimulados,
    /// Dia especial de folga: sem assunto novo; só os blocos com feitas ou presas.
    Folga,
    /// Dia especial de simulado: sem assunto novo; só os blocos com feitas ou presas.
    Simulado,
    /// Dia especial de revisão: sem assunto novo; todos os blocos, e todos são de Revisão.
    Revisao,
}

/// O próximo evento relevante do plano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EventoRelevante {
    /// O início de uma fase Só simulados.
    RetaFinal,
    DataLimite,
}

/// O início da primeira fase Só simulados que ainda não começou em `hoje`; senão, a data limite.
#[must_use]
pub fn proximo_evento(plano: &Plano, hoje: Date) -> (EventoRelevante, Date) {
    plano
        .fases
        .iter()
        .find(|f| f.tipo == TipoFase::SoSimulados && f.inicio > hoje)
        .map_or((EventoRelevante::DataLimite, plano.limite), |f| {
            (EventoRelevante::RetaFinal, f.inicio)
        })
}

/// O último dia que ainda recebe assunto antes do próximo evento: a véspera da reta final que
/// ainda não começou, ou a data limite. As duas medidas do efeito (D7 do plano 4) usam ele.
pub(crate) fn ultimo_dia_com_assunto(plano: &Plano, hoje: Date) -> Date {
    match proximo_evento(plano, hoje) {
        (EventoRelevante::RetaFinal, inicio) => inicio.yesterday().unwrap_or(inicio),
        (EventoRelevante::DataLimite, limite) => limite,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum EstadoTarefa {
    Pendente,
    /// A primeira aberta, e não Atrasada, do bloco em que `agora` está.
    Atual,
    Feita,
    /// Aberta num bloco que já acabou: aparece no próximo bloco do dia que não acabou (D3).
    Atrasada,
}

/// Uma tarefa de hoje, com o que a tela precisa para desenhá-la.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TarefaDeHoje {
    pub bloco: u8,
    pub assunto: AssuntoId,
    pub nome: String,
    pub materia_id: MateriaId,
    pub materia: String,
    /// Token de cor do tema da matéria, como `materia/mat`; vazio em matéria antiga.
    pub materia_cor: String,
    /// Nome do ícone da matéria; vazio em matéria antiga.
    pub materia_icone: String,
    pub tipo: TipoAssunto,
    /// Parte do assunto, de 1 a `blocos`.
    pub parte: u8,
    pub blocos: u8,
    pub feita: bool,
    pub estado: EstadoTarefa,
    /// O nome do bloco de onde a Atrasada veio; `None` nas outras.
    pub origem: Option<String>,
    /// A duração do bloco para o qual a tarefa foi planejada. A feita marcada fora de um bloco
    /// da sua matéria (a Atrasada feita) conta o último bloco da matéria antes dele, no dia. A que
    /// guardou os minutos ao ser marcada fica com eles.
    pub minutos: u16,
}

/// A atividade fixa de um bloco de hoje (D11 do plano 6). Não é tarefa: não arrasta, não é a
/// Atual e não conta para o dourado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct AtividadeDeHoje {
    /// A posição do bloco no dia: num dia só com algumas coisas, `Hoje.blocos` pula os vazios.
    pub bloco: u8,
    pub nome: String,
    pub minutos: u16,
    pub feita: bool,
}

/// Um bloco do dia, com as tarefas que o motor pôs nele.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct BlocoDoDia {
    pub nome: String,
    pub inicio: jiff::civil::Time,
    pub fim: jiff::civil::Time,
    /// A hora de `agora` está dentro de [início, fim).
    pub agora: bool,
    /// Bloco de Revisão num dia de estudo (`revisoes_da_semana`).
    pub revisao: bool,
    /// Num dia de estudo, a grade do dia põe Simulado neste bloco.
    pub simulado: bool,
    pub tarefas: Vec<TarefaDeHoje>,
    /// A marcada hoje neste bloco; senão, num dia de estudo, a da grade.
    pub atividade: Option<AtividadeDeHoje>,
    /// As matérias que a grade põe neste bloco hoje e que não têm nada a encaixar.
    pub sem_assuntos: Vec<MateriaSemAssuntos>,
    /// O começo do bloco, quando ele tem uma Atual: a pílula dela conta desde aí (D5).
    pub cronometro_desde: Option<jiff::civil::Time>,
    /// A soma dos `minutos` das tarefas do bloco, Atrasadas incluídas.
    pub minutos_planejados: u16,
    pub minutos_feitos: u16,
}

/// Uma tarefa arrastada para o próximo bloco, para o toast "<de> não terminou · <nome> foi
/// para <para>". A `tarefa` está no bloco de onde saiu: é o que o Desfazer agenda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Arrasto {
    pub tarefa: Tarefa,
    pub nome: String,
    pub de: String,
    pub para: String,
}

/// Uma matéria sem assunto a encaixar; o `id` é o que os comandos de criar assunto pedem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaSemAssuntos {
    pub id: MateriaId,
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Hoje {
    pub situacao: Situacao,
    /// Vazio fora de `DiaDeEstudo`, salvo num dia de `Folga` ou `Simulado`, que traz os blocos
    /// com feitas, presas ou atividade marcada.
    pub blocos: Vec<BlocoDoDia>,
    /// O primeiro dia do plano; `None` sem plano.
    pub inicio_do_plano: Option<Date>,
    /// As Atrasadas de agora, em ordem de bloco.
    pub arrastadas: Vec<Arrasto>,
    /// O dia está dourado no calendário.
    pub dia_completo: bool,
    /// O nome da pessoa (`perfil.nome`); vazio sem plano ou enquanto ela não disse.
    pub nome: String,
    /// "Bom dia", "Boa tarde" ou "Boa noite" (corte às 12h e às 18h), com ", <nome>" se há nome.
    pub saudacao: String,
    /// A frase de contexto do momento ("— Manhã já começou."); vazia fora de um dia
    /// de estudo e quando não há nada a dizer.
    pub mensagem: String,
}

impl Hoje {
    /// Todas as tarefas do dia estão feitas (as Atrasadas e as agendadas contam), e há ao menos
    /// uma: um dia sem tarefa nunca fecha.
    #[must_use]
    pub fn tudo_feito(&self) -> bool {
        let mut tarefas = self.blocos.iter().flat_map(|b| &b.tarefas).peekable();
        tarefas.peek().is_some() && tarefas.all(|t| t.feita)
    }
}

/// A situação do `data` no `plano`.
pub(crate) fn situacao_do_dia(plano: &Plano, data: Date) -> Situacao {
    if plano.fases.is_empty() {
        Situacao::SemPlano
    } else if data < plano.inicio {
        Situacao::AntesDoInicio
    } else if data > plano.limite {
        Situacao::DepoisDoLimite
    } else if let Some(tipo) = dia_especial(plano, data) {
        // o dia especial vale só naquela data, por cima de tudo (D1)
        match tipo {
            TipoDia::Folga => Situacao::Folga,
            TipoDia::Revisao => Situacao::Revisao,
            TipoDia::Simulado | TipoDia::Normal => Situacao::Simulado,
        }
    } else {
        let fase = plano
            .fases
            .iter()
            .find(|f| f.inicio <= data && data <= f.fim);
        if !dia_de_estudo(plano, data) || fase.is_some_and(|f| f.tipo == TipoFase::Folga) {
            Situacao::DiaLivre
        } else if fase.is_some_and(|f| f.tipo == TipoFase::SoSimulados) {
            Situacao::SoSimulados
        } else {
            Situacao::DiaDeEstudo
        }
    }
}

/// O dia de `agora`: a situação e, num dia de estudo, os blocos com as tarefas e o estado de cada
/// uma. Fase Só simulados tem situação própria, sem blocos nem tarefas de assunto. Sem blocos
/// gravados no plano, valem os padrão. Um dia livre com agendada (o
/// "Estudar neste dia" ou o "Ficou de ontem" pôs ali) ou com atividade marcada aparece como dia de estudo, só com os blocos que têm uma delas. Um dia
/// de folga ou de simulado fica com a sua situação e só os blocos com feitas, presas (D3) ou
/// atividade marcada. O de revisão fica com a dele e com todos os blocos, que são de Revisão.
#[must_use]
pub fn hoje(plano: &Plano, agora: DateTime) -> Hoje {
    let data = agora.date();
    let situacao = situacao_do_dia(plano, data);
    let inicio_do_plano = (!plano.fases.is_empty()).then_some(plano.inicio);
    let vazio = Hoje {
        situacao,
        blocos: Vec::new(),
        inicio_do_plano,
        arrastadas: Vec::new(),
        dia_completo: plano.dias_completos.contains(&data),
        nome: plano.perfil.nome.clone(),
        saudacao: saudacao(agora.time(), &plano.perfil.nome),
        mensagem: String::new(),
    };
    let especial = matches!(
        situacao,
        Situacao::Folga | Situacao::Simulado | Situacao::Revisao
    );
    let livre_com_algo = situacao == Situacao::DiaLivre
        && (plano.agendadas.iter().any(|a| a.dia == data)
            || plano.atividades_feitas.iter().any(|a| a.dia == data));
    let so_com_tarefa = livre_com_algo || especial;
    if situacao != Situacao::DiaDeEstudo && !so_com_tarefa {
        return vazio;
    }

    let grade = grade_do_dia(plano, data);
    let revisoes = revisoes_da_semana(plano, segunda_de(data));
    let feitas = feitas(plano);
    let hora = agora.time();
    let blocos = blocos_em(plano, data);
    let (por_bloco, arrastadas) = tarefas_de_hoje(plano, data, hora, &blocos);
    let mut blocos: Vec<BlocoDoDia> = blocos
        .iter()
        .zip(por_bloco)
        .zip(0u8..)
        .map(|((b, mut tarefas), numero)| {
            let agora_aqui = b.inicio <= hora && hora < b.fim;
            // as Atrasadas vêm primeiro
            tarefas.sort_by_key(|t| t.estado != EstadoTarefa::Atrasada);
            let atual = tarefas
                .iter_mut()
                .find(|t| agora_aqui && t.estado == EstadoTarefa::Pendente);
            let cronometro_desde = atual.map(|t| {
                t.estado = EstadoTarefa::Atual;
                b.inicio
            });
            let soma = |so_feitas: bool| {
                tarefas
                    .iter()
                    .filter(|t| !so_feitas || t.feita)
                    .map(|t| t.minutos)
                    .fold(0, u16::saturating_add)
            };
            let (minutos_planejados, minutos_feitos) = (soma(false), soma(true));
            let sem_assuntos = sem_assuntos(plano, &grade, &feitas, data, numero);
            // fora de um dia de estudo, só a marcada: a grade de um dia livre não vale
            let da_grade: &[Celula] = if situacao == Situacao::DiaDeEstudo {
                &grade
            } else {
                &[]
            };
            let atividade = atividade(plano, da_grade, data, numero, b);
            BlocoDoDia {
                nome: b.nome.clone(),
                inicio: b.inicio,
                fim: b.fim,
                agora: agora_aqui,
                revisao: revisoes.contains(&(data, numero)),
                simulado: simulado_na_grade(da_grade, data, numero),
                tarefas,
                atividade,
                sem_assuntos,
                cronometro_desde,
                minutos_planejados,
                minutos_feitos,
            }
        })
        .collect();
    if so_com_tarefa {
        if situacao != Situacao::Revisao {
            blocos.retain(|b| !b.tarefas.is_empty() || b.atividade.is_some());
        }
        for b in &mut blocos {
            b.sem_assuntos.clear();
        }
        // agendada de assunto que não existe mais: o dia continua livre
        if blocos.is_empty() {
            return vazio;
        }
    }
    if especial {
        return Hoje { blocos, ..vazio };
    }
    let mensagem = mensagem_do_dia(&blocos, &arrastadas, hora);
    Hoje {
        situacao: Situacao::DiaDeEstudo,
        blocos,
        inicio_do_plano,
        arrastadas,
        dia_completo: plano.dias_completos.contains(&data),
        nome: plano.perfil.nome.clone(),
        saudacao: vazio.saudacao,
        mensagem,
    }
}

fn saudacao(hora: jiff::civil::Time, nome: &str) -> String {
    let momento = match hora.hour() {
        0..=11 => "Bom dia",
        12..=17 => "Boa tarde",
        _ => "Boa noite",
    };
    if nome.is_empty() {
        momento.into()
    } else {
        format!("{momento}, {nome}")
    }
}

/// A frase de contexto, na ordem: um arrasto (o primeiro), um bloco em andamento, todos os
/// blocos já fechados; senão vazia. Os nomes entram como a pessoa escreveu, sem artigo.
fn mensagem_do_dia(
    blocos: &[BlocoDoDia],
    arrastadas: &[Arrasto],
    hora: jiff::civil::Time,
) -> String {
    if let Some(a) = arrastadas.first() {
        format!("— {} não fechou: {} foi para {}.", a.de, a.nome, a.para)
    } else if let Some(b) = blocos.iter().find(|b| b.agora) {
        format!("— {} já começou.", b.nome)
    } else if blocos.last().is_some_and(|b| b.fim <= hora) {
        "— os blocos de hoje já fecharam.".into()
    } else {
        String::new()
    }
}

/// As tarefas de `data` em cada bloco, com o arrasto da hora `hora` (D3), e as arrastadas.
fn tarefas_de_hoje(
    plano: &Plano,
    data: Date,
    hora: jiff::civil::Time,
    blocos: &[Bloco],
) -> (Vec<Vec<TarefaDeHoje>>, Vec<Arrasto>) {
    let assuntos = assuntos(plano);
    let encaixe = encaixar(plano, data);
    let presas: BTreeMap<(AssuntoId, u8), u16> = plano
        .agendadas
        .iter()
        .map(|a| ((a.assunto, a.parte), minutos_da_agendada(plano, a)))
        .collect();
    let planejados = planejados(plano, data, &presas.keys().copied().collect());
    let bloco = |n: u8| blocos.get(usize::from(n));
    let nome_do_bloco = |n: u8| bloco(n).map_or_else(String::new, |b| b.nome.clone());
    let acabou = |n: u8| bloco(n).is_some_and(|b| b.fim <= hora);
    let ultimo = u8::try_from(blocos.len().saturating_sub(1)).unwrap_or(u8::MAX);
    // A aberta de um bloco que acabou aparece no primeiro bloco seguinte que não acabou; se todos
    // acabaram, no último. A do último bloco fica onde está (D3).
    let destino = |n: u8| {
        if n >= ultimo || !acabou(n) {
            n
        } else {
            (n + 1..ultimo).find(|j| !acabou(*j)).unwrap_or(ultimo)
        }
    };

    let mut arrastadas = Vec::new();
    let mut por_bloco: Vec<Vec<TarefaDeHoje>> = vec![Vec::new(); blocos.len()];
    for t in encaixe.tarefas.iter().filter(|t| t.dia == data) {
        let Some(a) = assuntos.get(&t.assunto) else {
            continue;
        };
        let feita = plano.feitas.iter().find(|f| f.tarefa == *t);
        let guardados = feita.map(|f| f.minutos).filter(|m| *m > 0);
        let feita = feita.is_some();
        let minutos_da_presa = presas.get(&(t.assunto, t.parte)).copied();
        let presa = minutos_da_presa.is_some();
        let onde = if feita || presa {
            t.bloco
        } else {
            destino(t.bloco)
        };
        let planejado = if feita && !presa {
            planejados
                .get(&(t.assunto, t.parte))
                .copied()
                .unwrap_or(t.bloco)
        } else {
            t.bloco
        };
        let origem = (onde != t.bloco).then(|| nome_do_bloco(t.bloco));
        if let Some(de) = &origem {
            arrastadas.push(Arrasto {
                tarefa: *t,
                nome: a.nome.clone(),
                de: de.clone(),
                para: nome_do_bloco(onde),
            });
        }
        let materia = plano.materias.get(&a.materia);
        let estado = if feita {
            EstadoTarefa::Feita
        } else if origem.is_some() {
            EstadoTarefa::Atrasada
        } else {
            EstadoTarefa::Pendente
        };
        if let Some(lista) = por_bloco.get_mut(usize::from(onde)) {
            lista.push(TarefaDeHoje {
                bloco: onde,
                assunto: t.assunto,
                nome: a.nome.clone(),
                materia_id: a.materia,
                materia: materia.map_or_else(String::new, |m| m.nome.clone()),
                materia_cor: materia.map_or_else(String::new, |m| m.cor.clone()),
                materia_icone: materia.map_or_else(String::new, |m| m.icone.clone()),
                tipo: a.tipo,
                parte: t.parte,
                blocos: a.blocos,
                feita,
                estado,
                origem,
                minutos: guardados
                    .or(minutos_da_presa)
                    .unwrap_or_else(|| minutos_em(plano, data, planejado)),
            });
        }
    }

    (por_bloco, arrastadas)
}

/// A `grade` põe Simulado no bloco `numero` de `data`.
fn simulado_na_grade(grade: &[Celula], data: Date, numero: u8) -> bool {
    let mut celulas = grade.iter();
    celulas.any(|c| {
        (c.dia_semana, c.bloco) == (data.weekday(), numero) && c.conteudo == Conteudo::Simulado
    })
}

/// A atividade do bloco `numero` de `data`: a marcada, com o nome e a duração guardados; senão,
/// a que a `grade` põe ali, com a duração do `bloco`.
fn atividade(
    plano: &Plano,
    grade: &[Celula],
    data: Date,
    numero: u8,
    bloco: &Bloco,
) -> Option<AtividadeDeHoje> {
    let mut marcadas = plano.atividades_feitas.iter();
    if let Some(a) = marcadas.find(|a| a.dia == data && a.bloco == numero) {
        return Some(AtividadeDeHoje {
            bloco: numero,
            nome: a.nome.clone(),
            minutos: a.minutos,
            feita: true,
        });
    }
    grade
        .iter()
        .filter(|c| c.dia_semana == data.weekday() && c.bloco == numero)
        .find_map(|c| match &c.conteudo {
            Conteudo::AtividadeFixa(nome) => Some(AtividadeDeHoje {
                bloco: numero,
                nome: nome.clone(),
                minutos: bloco.minutos(),
                feita: false,
            }),
            _ => None,
        })
}

/// As matérias que a grade põe no bloco `numero` de `data` e que não têm nada a encaixar.
fn sem_assuntos(
    plano: &Plano,
    grade: &[Celula],
    feitas: &BTreeSet<(AssuntoId, u8)>,
    data: Date,
    numero: u8,
) -> Vec<MateriaSemAssuntos> {
    grade
        .iter()
        .filter(|c| c.dia_semana == data.weekday() && c.bloco == numero)
        .filter_map(|c| match c.conteudo {
            Conteudo::Materia(m) => Some(m),
            _ => None,
        })
        .filter(|m| {
            !plano.filas.get(m).is_some_and(|fila| {
                fila.iter()
                    .any(|a| (1..=a.blocos).any(|p| !feitas.contains(&(a.id, p))))
            })
        })
        .filter_map(|id| {
            plano.materias.get(&id).map(|m| MateriaSemAssuntos {
                id,
                nome: m.nome.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::Ate;
    use jiff::civil::date;

    /// `troca_com_dia_livre` (tarefa 2 do plano 4): a quarta trocada com o domingo deixa de ser
    /// dia de estudo, e o domingo passa a ser.
    #[test]
    fn troca_com_dia_livre_muda_o_dia_de_estudo() -> Result<(), Box<dyn std::error::Error>> {
        let mut plano: Plano = serde_json::from_str(include_str!("../tests/fixtures/semana.json"))?;
        assert!(dia_de_estudo(&plano, date(2027, 1, 13)));
        assert!(!dia_de_estudo(&plano, date(2027, 1, 17)));
        plano.mudancas = vec![MudancaNaGrade::Troca {
            desde: date(2027, 1, 13),
            ate: Ate::Dia(date(2027, 1, 17)),
            a: Weekday::Wednesday,
            b: Weekday::Sunday,
        }];
        assert!(!dia_de_estudo(&plano, date(2027, 1, 13)));
        assert!(dia_de_estudo(&plano, date(2027, 1, 17)));
        // a semana seguinte fica como estava
        assert!(dia_de_estudo(&plano, date(2027, 1, 20)));
        assert!(!dia_de_estudo(&plano, date(2027, 1, 24)));
        Ok(())
    }

    /// Física (segunda à tarde, quarta à noite, sábado à tarde) apagada na quarta.
    #[test]
    fn apagada_vale_da_data_em_diante() -> Result<(), Box<dyn std::error::Error>> {
        const FIS: Conteudo = Conteudo::Materia(MateriaId(2));
        let plano: Plano = serde_json::from_str(include_str!("../tests/fixtures/semana.json"))?;
        let quarta = date(2027, 1, 13);
        let sem_fisica = |plano: &Plano| {
            let mut plano = plano.clone();
            if let Some(m) = plano.materias.get_mut(&MateriaId(2)) {
                m.apagada = Some(quarta);
            }
            plano
        };
        let no_dia = |plano: &Plano, dia: Date| -> Vec<Conteudo> {
            let grade = grade_por_baixo(plano, dia);
            let do_dia = grade.iter().filter(|c| c.dia_semana == dia.weekday());
            do_dia.map(|c| c.conteudo.clone()).collect()
        };
        let mat = Conteudo::Materia(MateriaId(1));
        let treino = Conteudo::AtividadeFixa("Treinamento".into());
        let apagada = sem_fisica(&plano);
        assert_eq!(
            no_dia(&apagada, date(2027, 1, 11)),
            [mat.clone(), FIS, treino.clone()]
        );
        assert_eq!(
            no_dia(&apagada, quarta),
            [mat.clone(), Conteudo::Revisao, Conteudo::Livre]
        );
        assert_eq!(
            no_dia(&apagada, date(2027, 1, 18)),
            [mat.clone(), Conteudo::Livre, treino.clone()]
        );

        // a data é a do dia mostrado, e vale por cima das mudanças: a segunda trocada com a quarta
        // perde Física, a quarta que veio para a segunda fica com ela, e a terça só até a data
        let mut mudada = plano;
        mudada.mudancas = vec![
            MudancaNaGrade::Celula {
                desde: date(2027, 1, 12),
                ate: Ate::Sempre,
                bloco: Linha(0),
                conteudo: FIS,
            },
            MudancaNaGrade::Troca {
                desde: date(2027, 1, 11),
                ate: Ate::Dia(quarta),
                a: Weekday::Monday,
                b: Weekday::Wednesday,
            },
        ];
        let mudada = sem_fisica(&mudada);
        assert_eq!(
            no_dia(&mudada, quarta),
            [mat.clone(), Conteudo::Livre, treino]
        );
        assert_eq!(
            no_dia(&mudada, date(2027, 1, 11)),
            [mat, Conteudo::Revisao, FIS]
        );
        assert!(no_dia(&mudada, date(2027, 1, 12)).contains(&FIS));
        assert!(!no_dia(&mudada, date(2027, 1, 19)).contains(&FIS));
        Ok(())
    }
}
