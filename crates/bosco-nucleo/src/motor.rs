//! Motor de encaixe (`docs/sistema/motor.md`). Puro: o estado e o `hoje` entram por parâmetro.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use jiff::ToSpan;
use jiff::civil::{Date, DateTime};
use serde::Serialize;

use crate::modelo::{
    Agendada, Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, MateriaId, Plano, Tarefa,
    TipoAssunto, TipoFase,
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
/// Fases Só simulados e Folga não recebem assunto. Em cada semana, os últimos blocos de matéria
/// da grade, do fim para o começo, ficam livres, seja qual for a matéria, até somarem pelo menos
/// `tempo_livre_minutos_semana` minutos de duração (a de cada `Bloco`): arredonda para cima em
/// blocos inteiros, e com 0 nenhum fica livre. Depois da última fase, repete a grade da última fase de Conteúdo.
#[must_use]
pub fn encaixar(plano: &Plano, hoje: Date) -> Encaixe {
    let (grades, repetida, fim_do_plano) = grades_do_plano(plano);

    let assuntos = assuntos(plano);
    let feitas = feitas(plano);
    let agendadas = agendadas(plano, &assuntos);
    let presas: BTreeSet<(AssuntoId, u8)> =
        agendadas.iter().map(|a| (a.assunto, a.parte)).collect();
    let mut filas: BTreeMap<MateriaId, VecDeque<(AssuntoId, u8)>> = plano
        .filas
        .iter()
        .map(|(m, fila)| {
            let partes = fila
                .iter()
                .flat_map(|a| (1..=a.blocos).map(move |p| (a.id, p)))
                .filter(|parte| !feitas.contains(parte) && !presas.contains(parte))
                .collect();
            (*m, partes)
        })
        .collect();

    let mut tarefas = plano.feitas.clone();
    tarefas.extend(
        agendadas
            .iter()
            .filter(|a| !feitas.contains(&(a.assunto, a.parte))),
    );
    let mut previsao: BTreeMap<MateriaId, Date> = BTreeMap::new();
    for t in &tarefas {
        if let Some(a) = assuntos.get(&t.assunto) {
            let dia = previsao.entry(a.materia).or_insert(t.dia);
            *dia = (*dia).max(t.dia);
        }
    }

    let inicio = hoje.max(plano.inicio);
    let ocupadas = ocupadas(
        plano,
        |dia| grade_do_dia(&plano.fases, &grades, repetida, fim_do_plano, dia),
        &assuntos,
        &agendadas,
        &presas,
        inicio,
    );
    let blocos = blocos_do_plano(plano);
    // shortcut: perto de Date::MIN não há segunda anterior e a semana começa no próprio dia; irrelevante fora dessa borda.
    let mut segunda = inicio
        .iso_week_date()
        .first_of_week()
        .map_or(inicio, jiff::civil::ISOWeekDate::date);
    while !filas.values().all(VecDeque::is_empty) {
        let (celulas, _) = celulas_da_semana(
            plano,
            |dia| grade_do_dia(&plano.fases, &grades, repetida, fim_do_plano, dia),
            &blocos,
            segunda,
        );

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
                previsao.insert(m, dia);
                encaixou = true;
            }
        }
        // Depois do plano as semanas são iguais: uma semana inteira (sem dias antes de `hoje`)
        // vazia quer dizer que o resto não cabe nunca.
        let projetada = segunda >= inicio && fim_do_plano.is_none_or(|fim| segunda > fim);
        match segunda.checked_add(1.week()).ok() {
            Some(proxima) if encaixou || !projetada => segunda = proxima,
            _ => break,
        }
    }
    tarefas.sort_unstable();
    let avisos = avisos(plano, &filas, &mut previsao);
    Encaixe {
        tarefas,
        previsao,
        avisos,
    }
}

/// A grade em vigor em cada fase (a própria ou a herdada da anterior), a que se repete depois
/// da última fase e o último dia do plano.
#[allow(clippy::type_complexity)] // trio usado só por `encaixar` e `hoje`; um tipo nomeado não clareia
fn grades_do_plano(plano: &Plano) -> (Vec<Option<&[Celula]>>, Option<&[Celula]>, Option<Date>) {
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
    let fim_do_plano = plano.fases.iter().map(|f| f.fim).max();
    (grades, repetida, fim_do_plano)
}

/// Os blocos do plano; sem nenhum gravado (banco do Plano 1), os padrão, como nos dias ativos.
pub(crate) fn blocos_do_plano(plano: &Plano) -> Cow<'_, [Bloco]> {
    if plano.blocos.is_empty() {
        Cow::Owned(modelos::blocos_padrao())
    } else {
        Cow::Borrowed(&plano.blocos)
    }
}

/// Dia em que a pessoa estuda. Sem `dias_ativos` (estado gravado antes de eles existirem), todos.
pub(crate) fn dia_ativo(plano: &Plano, dia: Date) -> bool {
    plano.dias_ativos.is_empty() || plano.dias_ativos.contains(&dia.weekday())
}

/// Cada assunto das filas pelo id.
pub(crate) fn assuntos(plano: &Plano) -> BTreeMap<AssuntoId, &Assunto> {
    plano.filas.values().flatten().map(|a| (a.id, a)).collect()
}

/// As partes feitas, como (assunto, parte).
pub(crate) fn feitas(plano: &Plano) -> BTreeSet<(AssuntoId, u8)> {
    plano.feitas.iter().map(|t| (t.assunto, t.parte)).collect()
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
pub(crate) fn minutos_da_agendada(a: &Agendada, blocos: &[Bloco]) -> u16 {
    if a.minutos > 0 {
        a.minutos
    } else {
        blocos.get(usize::from(a.bloco)).map_or(0, Bloco::minutos)
    }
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
fn ocupadas<'a>(
    plano: &Plano,
    grade_do_dia: impl Fn(Date) -> &'a [Celula],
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
        .map(|t| t.dia)
        .filter(|d| *d >= inicio)
        .collect();
    for dia in dias {
        ocupadas.extend(
            planejados(plano, grade_do_dia(dia), dia, assuntos, presas)
                .into_values()
                .map(|(bloco, m)| (dia, bloco, m)),
        );
    }
    ocupadas
}

/// O bloco para o qual cada feita de `dia` foi planejada, fora as presas (que ficam no seu): as
/// partes da fila de cada matéria que o dia ainda tinha (nem feitas antes dele, nem presas)
/// tomam, em ordem, os blocos da matéria no dia que nenhuma agendada ocupa, como o encaixe do
/// começo do dia; ficam só as feitas no dia. Não importa o bloco em que foram marcadas: a
/// Atrasada feita no bloco seguinte (D3, R3) devolve o bloco de onde veio, e a tarefa marcada
/// adiantada fica com o seu. A feita além dos blocos da matéria no dia não ocupa nenhum.
fn planejados(
    plano: &Plano,
    grade: &[Celula],
    dia: Date,
    assuntos: &BTreeMap<AssuntoId, &Assunto>,
    presas: &BTreeSet<(AssuntoId, u8)>,
) -> BTreeMap<(AssuntoId, u8), (u8, MateriaId)> {
    let feitas_no_dia: BTreeSet<(AssuntoId, u8)> = plano
        .feitas
        .iter()
        .filter(|t| t.dia == dia)
        .map(|t| (t.assunto, t.parte))
        .filter(|parte| !presas.contains(parte))
        .collect();
    let mut planejados = BTreeMap::new();
    if feitas_no_dia.is_empty() {
        return planejados;
    }
    let feitas_antes: BTreeSet<(AssuntoId, u8)> = plano
        .feitas
        .iter()
        .filter(|t| t.dia < dia)
        .map(|t| (t.assunto, t.parte))
        .collect();
    for (m, fila) in &plano.filas {
        let agendados: Vec<u8> = plano
            .agendadas
            .iter()
            .filter(|a| a.dia == dia && assuntos.get(&a.assunto).is_some_and(|x| x.materia == *m))
            .map(|a| a.bloco)
            .collect();
        let livres = blocos_da_materia(grade, dia, *m)
            .into_iter()
            .filter(|b| !agendados.contains(b));
        let partes = fila
            .iter()
            .flat_map(|a| (1..=a.blocos).map(move |p| (a.id, p)))
            .filter(|parte| !feitas_antes.contains(parte) && !presas.contains(parte));
        planejados.extend(
            partes
                .zip(livres)
                .filter(|(parte, _)| feitas_no_dia.contains(parte))
                .map(|(parte, bloco)| (parte, (bloco, *m))),
        );
    }
    planejados
}

/// Os blocos que a grade dá à matéria `m` no `dia`, em ordem.
fn blocos_da_materia(grade: &[Celula], dia: Date, m: MateriaId) -> Vec<u8> {
    let mut blocos: Vec<u8> = grade
        .iter()
        .filter(|c| c.dia_semana == dia.weekday() && c.conteudo == Conteudo::Materia(m))
        .map(|c| c.bloco)
        .collect();
    blocos.sort_unstable();
    blocos
}

/// As células (dia, bloco, matéria) de matéria da semana que começa em `segunda`, nos dias de
/// estudo, em ordem de dia e bloco: as que recebem assunto e as que o tempo livre deixa livres.
#[allow(clippy::type_complexity)] // par usado só aqui e em `livres_da_semana`; um tipo nomeado não clareia
fn celulas_da_semana<'a>(
    plano: &Plano,
    grade_do_dia: impl Fn(Date) -> &'a [Celula],
    blocos: &[Bloco],
    segunda: Date,
) -> (Vec<(Date, u8, MateriaId)>, Vec<(Date, u8, MateriaId)>) {
    let mut celulas: Vec<(Date, u8, MateriaId)> = segunda
        .series(1.day())
        .take(7)
        .filter(|dia| dia_ativo(plano, *dia))
        .flat_map(|dia| {
            grade_do_dia(dia)
                .iter()
                .filter_map(move |c| match c.conteudo {
                    Conteudo::Materia(m) if c.dia_semana == dia.weekday() => {
                        Some((dia, c.bloco, m))
                    }
                    _ => None,
                })
        })
        .collect();
    celulas.sort_unstable();
    let livres = deixar_livre(
        &mut celulas,
        blocos,
        u32::from(plano.tempo_livre_minutos_semana),
    );
    (celulas, livres)
}

/// Os blocos (dia, bloco) que o tempo livre deixa sem assunto na semana que começa em `segunda`.
pub(crate) fn livres_da_semana(plano: &Plano, segunda: Date) -> Vec<(Date, u8)> {
    let (grades, repetida, fim_do_plano) = grades_do_plano(plano);
    let (_, livres) = celulas_da_semana(
        plano,
        |dia| grade_do_dia(&plano.fases, &grades, repetida, fim_do_plano, dia),
        &blocos_do_plano(plano),
        segunda,
    );
    livres
        .into_iter()
        .map(|(dia, bloco, _)| (dia, bloco))
        .collect()
}

/// Tira de `celulas` (em ordem de dia e bloco) as últimas, do fim para o começo, até somarem
/// pelo menos `livre` minutos, e as devolve; a duração do bloco `b` é a de `blocos[b]` (0 se
/// não houver).
fn deixar_livre(
    celulas: &mut Vec<(Date, u8, MateriaId)>,
    blocos: &[Bloco],
    livre: u32,
) -> Vec<(Date, u8, MateriaId)> {
    let mut liberado = 0;
    let mut corte = celulas.len();
    while liberado < livre && corte > 0 {
        corte -= 1;
        liberado += celulas
            .get(corte)
            .and_then(|(_, bloco, _)| blocos.get(usize::from(*bloco)))
            .map_or(0, |b| u32::from(b.minutos()));
    }
    celulas.split_off(corte)
}

/// Assuntos adiados e matérias que passam do limite. Tira da previsão a matéria cuja fila
/// não termina.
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

/// Células do dia: as da fase que o contém (só fase de Conteúdo), ou a grade repetida
/// depois da última fase.
fn grade_do_dia<'a>(
    fases: &[Fase],
    grades: &[Option<&'a [Celula]>],
    repetida: Option<&'a [Celula]>,
    fim_do_plano: Option<Date>,
    dia: Date,
) -> &'a [Celula] {
    let grade = match fases
        .iter()
        .zip(grades)
        .find(|(f, _)| f.inicio <= dia && dia <= f.fim)
    {
        Some((f, g)) if f.tipo == TipoFase::Conteudo => *g,
        None if fim_do_plano.is_some_and(|fim| dia > fim) => repetida,
        _ => None,
    };
    grade.unwrap_or_default()
}

/// Como o dia de hoje se apresenta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Situacao {
    /// Plano sem fases: nada começou, ou o Começar foi desfeito.
    SemPlano,
    AntesDoInicio,
    DiaDeEstudo,
    /// Dia fora dos `dias_ativos`, ou numa fase de Folga.
    DiaLivre,
    DepoisDoLimite,
    /// Dia de uma fase Só simulados (a reta final): sem assunto novo e sem blocos.
    SoSimulados,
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
    /// da sua matéria (a Atrasada feita) conta o último bloco da matéria antes dele, no dia.
    pub minutos: u16,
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
    pub tarefas: Vec<TarefaDeHoje>,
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
    /// Vazio fora de `DiaDeEstudo`.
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
fn situacao_do_dia(plano: &Plano, data: Date) -> Situacao {
    if plano.fases.is_empty() {
        Situacao::SemPlano
    } else if data < plano.inicio {
        Situacao::AntesDoInicio
    } else if data > plano.limite {
        Situacao::DepoisDoLimite
    } else {
        let fase = plano
            .fases
            .iter()
            .find(|f| f.inicio <= data && data <= f.fim);
        if !dia_ativo(plano, data) || fase.is_some_and(|f| f.tipo == TipoFase::Folga) {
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
/// gravados no plano, valem os padrão. Um dia livre com agendada (o "Ficou de ontem" pôs ali)
/// aparece como dia de estudo, só com os blocos que têm tarefa.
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
    let livre_com_agendada =
        situacao == Situacao::DiaLivre && plano.agendadas.iter().any(|a| a.dia == data);
    if situacao != Situacao::DiaDeEstudo && !livre_com_agendada {
        return vazio;
    }

    let (grades, repetida, fim_do_plano) = grades_do_plano(plano);
    let grade = grade_do_dia(&plano.fases, &grades, repetida, fim_do_plano, data);
    let feitas = feitas(plano);
    let hora = agora.time();
    let blocos = blocos_do_plano(plano);
    let (por_bloco, arrastadas) = tarefas_de_hoje(plano, grade, data, hora, &blocos);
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
            let sem_assuntos = sem_assuntos(plano, grade, &feitas, data, numero);
            BlocoDoDia {
                nome: b.nome.clone(),
                inicio: b.inicio,
                fim: b.fim,
                agora: agora_aqui,
                tarefas,
                sem_assuntos,
                cronometro_desde,
                minutos_planejados,
                minutos_feitos,
            }
        })
        .collect();
    if livre_com_agendada {
        blocos.retain(|b| !b.tarefas.is_empty());
        for b in &mut blocos {
            b.sem_assuntos.clear();
        }
        // agendada de assunto que não existe mais: o dia continua livre
        if blocos.is_empty() {
            return vazio;
        }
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
    grade: &[Celula],
    data: Date,
    hora: jiff::civil::Time,
    blocos: &[Bloco],
) -> (Vec<Vec<TarefaDeHoje>>, Vec<Arrasto>) {
    let assuntos = assuntos(plano);
    let encaixe = encaixar(plano, data);
    let presas: BTreeMap<(AssuntoId, u8), u16> = plano
        .agendadas
        .iter()
        .map(|a| ((a.assunto, a.parte), minutos_da_agendada(a, blocos)))
        .collect();
    let planejados = planejados(
        plano,
        grade,
        data,
        &assuntos,
        &presas.keys().copied().collect(),
    );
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
        let feita = plano.feitas.contains(t);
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
                .map_or(t.bloco, |(b, _)| *b)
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
                materia: materia.map_or_else(String::new, |m| m.nome.clone()),
                materia_cor: materia.map_or_else(String::new, |m| m.cor.clone()),
                materia_icone: materia.map_or_else(String::new, |m| m.icone.clone()),
                tipo: a.tipo,
                parte: t.parte,
                blocos: a.blocos,
                feita,
                estado,
                origem,
                minutos: minutos_da_presa
                    .unwrap_or_else(|| bloco(planejado).map_or(0, Bloco::minutos)),
            });
        }
    }

    (por_bloco, arrastadas)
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
