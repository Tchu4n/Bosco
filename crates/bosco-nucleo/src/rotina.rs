//! A rotina que a Configuração muda (Plano 6): o perfil, as matérias e o que cada bloco recebe
//! toda semana. O efeito mostrado e o lote gravado saem da mesma função, `mudar`; o que a tela
//! mostra, de `ler`.

use std::collections::BTreeSet;

use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::fila::{self, EfeitoNaFila};
use crate::modelo::{
    AssuntoId, Ate, Conteudo, Linha, Materia, MateriaId, MudancaNaGrade, Perfil, Plano, Tarefa,
};
use crate::motor::{self, EventoRelevante};
use crate::ontem;
use crate::operacoes::{NOME_MATERIA, Operacao};
use crate::semana::{conteudo_em, em_conteudo};

/// Uma célula da grade semanal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LugarNaGrade {
    /// O dia da semana como número ISO 8601 (1 = segunda), como em `Celula`.
    #[serde(with = "crate::modelo::dia_iso")]
    #[cfg_attr(feature = "specta", specta(type = u8))]
    pub dia: Weekday,
    pub bloco: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum MudancaNaRotina {
    Perfil(Perfil),
    CriarMateria {
        nome: String,
        icone: String,
        cor: String,
    },
    EditarMateria {
        id: MateriaId,
        nome: String,
        icone: String,
        cor: String,
    },
    ApagarMateria {
        id: MateriaId,
    },
    /// Toda semana, sem fim: as células passam a ter este conteúdo.
    Grade {
        celulas: Vec<LugarNaGrade>,
        conteudo: Conteudo,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct EfeitoNaRotina {
    /// O dia em que a grade nova começa: a primeira das células, na atividade em vários dias.
    pub desde: Option<Date>,
    /// As matérias cuja data em que terminam mudou, como na fila.
    pub efeitos: Vec<EfeitoNaFila>,
    /// As mudanças com fim, feitas no Calendário, que continuam por cima da grade nova.
    pub continuam: Vec<TrocaQueContinua>,
    /// Quando o plano termina: a última data entre as matérias com assunto aberto (D6).
    pub termina_antes: Option<Date>,
    pub termina: Option<Date>,
    /// Só ao apagar uma matéria.
    pub saem: Option<OQueSai>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TrocaQueContinua {
    /// `Livre` se é de uma matéria apagada.
    pub conteudo: Conteudo,
    /// O nome da matéria do `conteudo`.
    pub materia: Option<String>,
    pub ate: Ate,
    /// O primeiro dia em que ela aparece no lugar da grade nova.
    pub desde: Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct OQueSai {
    /// Os que ainda têm parte a fazer.
    pub assuntos: u32,
    /// As células dela na `tabela`.
    pub blocos: u32,
    /// As tarefas já feitas, que continuam guardadas.
    pub feitas: u32,
}

/// O que os três cartões da Configuração mostram (`ler`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Rotina {
    pub perfil: Perfil,
    /// Os nomes dos blocos, na posição que `CelulaDaRotina::bloco` usa.
    pub blocos: Vec<String>,
    pub celulas: Vec<CelulaDaRotina>,
    pub materias: Vec<MateriaDaRotina>,
    /// As atividades fixas do menu: as da tabela e as que ainda aparecem de hoje em diante.
    pub atividades: Vec<String>,
    pub fim: FimDoPlano,
    /// Nenhuma célula abre, na reta final ou perto da data limite: a grade não vale mais.
    pub nada_abre: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CelulaDaRotina {
    #[serde(with = "crate::modelo::dia_iso")]
    #[cfg_attr(feature = "specta", specta(type = u8))]
    pub dia: Weekday,
    pub bloco: u8,
    pub conteudo: Conteudo,
    pub de_estudo: bool,
    /// Há data, até a data limite, para uma mudança nela começar (D4).
    pub abre: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaDaRotina {
    pub id: MateriaId,
    pub nome: String,
    pub icone: String,
    pub cor: String,
    /// As células dela na `tabela`.
    pub blocos_por_semana: u32,
    /// Sem assunto com parte a fazer.
    pub sem_assuntos: bool,
    pub termina: Option<Date>,
    /// Termina depois do `FimDoPlano::ultimo_dia`.
    pub passa: bool,
    pub pode_apagar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct FimDoPlano {
    pub evento: EventoRelevante,
    /// O último dia que recebe assunto antes do `evento`.
    pub ultimo_dia: Date,
    /// Como `EfeitoNaRotina::termina`.
    pub termina: Option<Date>,
    /// `termina - ultimo_dia`: negativo é antes, positivo é depois; 0 sem `termina`.
    pub dias: i32,
    pub passam: Vec<String>,
    /// As matérias com assunto aberto que não têm data para terminar.
    pub nao_terminam: Vec<String>,
}

/// O lote da mudança e o efeito dele. Ao apagar e na grade, o lote leva a proteção do dia em
/// andamento (`fila::proteger`); em todas, menos no perfil, o `dia_resolvido` até ontem se nenhum
/// dia passado ficou aberto (`ontem::dias_sem_aberta`).
///
/// # Errors
/// `LoteVazio` se nada mudaria, ou se a célula não valeria em nenhum dia até a data limite;
/// `UltimaMateria`; `OntemSemResposta`; `MateriaInexistente`, também para a já apagada;
/// `BlocoInexistente`, `DiaNaoTrocavel` (o dia não é de estudo), `NomeDeAtividadeInvalido`, e o
/// que as operações recusam (nome de matéria repetido, perfil inválido).
pub fn mudar(
    plano: &Plano,
    mudanca: &MudancaNaRotina,
    agora: DateTime,
) -> Result<(Vec<Operacao>, EfeitoNaRotina), Erro> {
    let hoje = agora.date();
    let mut ops = montar(plano, mudanca, agora)?;
    if ops.is_empty() {
        return Err(Erro::LoteVazio);
    }
    let mut depois = plano.clone();
    aplicar(&mut depois, &ops)?;
    // gravada antes de o plano começar, vale do primeiro dia dela no plano
    let no_plano = |d: Date| d.series(1.week()).find(|d| *d >= plano.inicio);
    let desde = ops.iter().filter_map(|op| no_plano(celula(op)?.0)).min();
    let continuam = continuam(&depois, &ops, hoje);
    if matches!(
        mudanca,
        MudancaNaRotina::ApagarMateria { .. } | MudancaNaRotina::Grade { .. }
    ) {
        ops.extend(fila::proteger(plano, &mut depois, agora)?);
    }
    if !matches!(mudanca, MudancaNaRotina::Perfil(_)) {
        ops.extend(ontem::dias_sem_aberta(plano, agora));
    }
    let termina = |p| fila::quando_terminam(p, hoje).into_values().max();
    let efeito = EfeitoNaRotina {
        desde,
        efeitos: fila::efeitos(plano, &depois, &mexidas(plano, mudanca), hoje),
        continuam,
        termina_antes: termina(plano),
        termina: termina(&depois),
        saem: match mudanca {
            MudancaNaRotina::ApagarMateria { id } => Some(o_que_sai(plano, *id)),
            _ => None,
        },
    };
    Ok((ops, efeito))
}

/// O que a página Configuração mostra, visto em `agora`. `None` sem plano.
#[must_use]
pub fn ler(plano: &Plano, agora: DateTime) -> Option<Rotina> {
    if plano.fases.is_empty() {
        return None;
    }
    let hoje = agora.date();
    let tabela = tabela(plano);
    let (rotina, segunda) = rotina(plano);
    // o banco do Plano 1 não tem blocos gravados, e `grade` recusaria qualquer célula
    let com_blocos = motor::tem_blocos(plano);
    // como em `trocar_celula`: um conteúdo que ninguém tem só pergunta se há data para a mudança
    let marca = Conteudo::AtividadeFixa(String::new());
    let celulas: Vec<CelulaDaRotina> = tabela
        .iter()
        .map(|(dia, bloco, conteudo)| {
            let lugar = LugarNaGrade {
                dia: *dia,
                bloco: *bloco,
            };
            let na_semana = segunda.saturating_add(i64::from(dia.to_monday_zero_offset()).days());
            let de_estudo = motor::dia_de_estudo(&rotina, na_semana);
            CelulaDaRotina {
                dia: *dia,
                bloco: *bloco,
                conteudo: conteudo.clone(),
                de_estudo,
                abre: com_blocos
                    && de_estudo
                    && trocar_celula(plano, plano, lugar, &marca, agora).is_some(),
            }
        })
        .collect();

    let termina = fila::quando_terminam(plano, hoje);
    let (evento, _) = motor::proximo_evento(plano, hoje);
    let ultimo_dia = motor::ultimo_dia_com_assunto(plano, hoje);
    let ativas = plano.materias_ativas().count();
    let materias: Vec<MateriaDaRotina> = plano
        .materias_ativas()
        .map(|(id, materia)| {
            let quando = termina.get(&id).copied();
            let dela = |c: &&(Weekday, u8, Conteudo)| c.2 == Conteudo::Materia(id);
            MateriaDaRotina {
                id,
                nome: materia.nome.clone(),
                icone: materia.icone.clone(),
                cor: materia.cor.clone(),
                blocos_por_semana: conta(tabela.iter().filter(dela).count()),
                sem_assuntos: fila::abertos(plano, id).is_empty(),
                termina: quando,
                passa: quando.is_some_and(|t| t > ultimo_dia),
                pode_apagar: ativas > 1,
            }
        })
        .collect();

    let ultima = termina.into_values().max();
    let nomes = |quais: fn(&MateriaDaRotina) -> bool| -> Vec<String> {
        let escolhidas = materias.iter().filter(|m| quais(m));
        escolhidas.map(|m| m.nome.clone()).collect()
    };
    let fim = FimDoPlano {
        evento,
        ultimo_dia,
        termina: ultima,
        dias: ultima
            .and_then(|t| ultimo_dia.until(t).ok())
            .map_or(0, |span| span.get_days()),
        passam: nomes(|m| m.passa),
        nao_terminam: nomes(|m| !m.sem_assuntos && m.termina.is_none()),
    };
    let blocos = motor::blocos_em(plano, segunda);
    Some(Rotina {
        perfil: plano.perfil.clone(),
        blocos: blocos.iter().map(|b| b.nome.clone()).collect(),
        atividades: atividades(plano, &tabela, hoje),
        nada_abre: com_blocos && !celulas.iter().any(|c| c.abre),
        celulas,
        materias,
        fim,
    })
}

/// As atividades fixas da `tabela` e as que ainda aparecem em algum dia de hoje até a data
/// limite, sem repetir. Olha a grade de cada dia: a mudança sem fim já coberta por outra
/// continua na lista, mas não vale mais.
fn atividades(plano: &Plano, tabela: &[(Weekday, u8, Conteudo)], hoje: Date) -> Vec<String> {
    let adiante = hoje
        .max(plano.inicio)
        .series(1.day())
        .take_while(|dia| *dia <= plano.limite)
        .flat_map(|dia| {
            let grade = motor::grade_por_baixo(plano, dia).into_owned();
            (0..=u8::MAX)
                .take(motor::blocos_em(plano, dia).len())
                .map(move |bloco| conteudo_em(&grade, dia, bloco))
        });
    let mut nomes = Vec::new();
    for conteudo in tabela.iter().map(|c| c.2.clone()).chain(adiante) {
        if let Conteudo::AtividadeFixa(nome) = conteudo
            && !nomes.contains(&nome)
        {
            nomes.push(nome);
        }
    }
    nomes
}

fn montar(
    plano: &Plano,
    mudanca: &MudancaNaRotina,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    match mudanca {
        MudancaNaRotina::Perfil(perfil) => {
            let perfil = Perfil {
                nome: perfil.nome.trim().to_owned(),
                ..perfil.clone()
            };
            let mudou = perfil != plano.perfil;
            Ok(mudou
                .then_some(Operacao::DefinirPerfil(perfil))
                .into_iter()
                .collect())
        }
        MudancaNaRotina::CriarMateria { nome, icone, cor } => {
            // o plano antigo pode ter a fila sem a matéria, e a nova não pode herdar essa fila
            let ids = plano.materias.keys().chain(plano.filas.keys());
            let maior = ids.max().map_or(0, |m| m.0);
            let nova = Materia {
                nome: nome.trim().to_owned(),
                icone: icone.clone(),
                cor: cor.clone(),
                apagada: None,
            };
            let id = MateriaId(maior.saturating_add(1));
            Ok(vec![Operacao::CriarMateria(id, nova)])
        }
        MudancaNaRotina::EditarMateria {
            id,
            nome,
            icone,
            cor,
        } => {
            let atual = ativa(plano, *id)?;
            let nova = Materia {
                nome: nome.trim().to_owned(),
                icone: icone.clone(),
                cor: cor.clone(),
                apagada: atual.apagada,
            };
            let mudou = nova != *atual;
            Ok(mudou
                .then_some(Operacao::DefinirMateria(*id, nova))
                .into_iter()
                .collect())
        }
        MudancaNaRotina::ApagarMateria { id } => apagar(plano, *id, agora),
        MudancaNaRotina::Grade { celulas, conteudo } => grade(plano, celulas, conteudo, agora),
    }
}

/// Como `Banco::aplicar_montando`: cada operação valida no estado deixado pela anterior.
pub(crate) fn aplicar(plano: &mut Plano, ops: &[Operacao]) -> Result<(), Erro> {
    for op in ops {
        op.validar(plano)?;
        op.aplicar(plano)?;
    }
    Ok(())
}

pub(crate) fn ativa(plano: &Plano, id: MateriaId) -> Result<&Materia, Erro> {
    plano
        .materias_ativas()
        .find_map(|(m, materia)| (m == id).then_some(materia))
        .ok_or(Erro::MateriaInexistente(id))
}

/// Dá a data à matéria e solta as partes abertas presas dela; nada é removido (D1).
fn apagar(plano: &Plano, id: MateriaId, agora: DateTime) -> Result<Vec<Operacao>, Erro> {
    let apagada = Materia {
        apagada: Some(agora.date()),
        ..ativa(plano, id)?.clone()
    };
    if plano.materias_ativas().count() == 1 {
        return Err(Erro::UltimaMateria);
    }
    let assuntos = motor::assuntos(plano);
    let dela = |a: AssuntoId| assuntos.get(&a).is_some_and(|a| a.materia == id);
    // a janela perguntaria sobre uma matéria que não existe mais (D3)
    if ontem::abertas(plano, agora.date())
        .iter()
        .any(|t| dela(t.assunto))
    {
        return Err(Erro::OntemSemResposta);
    }
    let feitas = motor::feitas(plano);
    let presas = plano
        .agendadas
        .iter()
        .filter(|a| dela(a.assunto) && !feitas.contains(&(a.assunto, a.parte)))
        .map(|a| Operacao::Desagendar(*a));
    Ok([Operacao::DefinirMateria(id, apagada)]
        .into_iter()
        .chain(presas)
        .collect())
}

pub(crate) fn conta(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn o_que_sai(plano: &Plano, id: MateriaId) -> OQueSai {
    let assuntos = motor::assuntos(plano);
    let dela = |t: &&Tarefa| assuntos.get(&t.assunto).is_some_and(|a| a.materia == id);
    let da_grade = |c: &&(Weekday, u8, Conteudo)| c.2 == Conteudo::Materia(id);
    OQueSai {
        assuntos: conta(fila::abertos(plano, id).len()),
        blocos: conta(tabela(plano).iter().filter(da_grade).count()),
        feitas: conta(plano.feitas.iter().filter(|f| dela(&&f.tarefa)).count()),
    }
}

/// As matérias que a mudança tira ou põe na grade: as que o efeito mostra se não terminam.
fn mexidas(plano: &Plano, mudanca: &MudancaNaRotina) -> Vec<MateriaId> {
    let MudancaNaRotina::Grade { celulas, conteudo } = mudanca else {
        return Vec::new();
    };
    tabela(plano)
        .into_iter()
        .filter(|(dia, bloco, _)| {
            celulas.contains(&LugarNaGrade {
                dia: *dia,
                bloco: *bloco,
            })
        })
        .map(|(_, _, era)| era)
        .chain([conteudo.clone()])
        .filter_map(|c| match c {
            Conteudo::Materia(id) => Some(id),
            _ => None,
        })
        .collect()
}

fn sem_fim(m: &MudancaNaGrade) -> bool {
    let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
    *ate == Ate::Sempre
}

/// O plano só com as mudanças sem fim, e a segunda de uma semana em que todas já valem e nada
/// mais muda: depois da data limite, das fases e de cada matéria apagada.
fn rotina(plano: &Plano) -> (Plano, Date) {
    let mut rotina = plano.clone();
    rotina.mudancas.retain(sem_fim);
    let apagadas = plano.materias.values().filter_map(|m| m.apagada);
    let fim = motor::ultimo_mexido(&rotina)
        .into_iter()
        .chain(apagadas)
        .fold(plano.limite, Date::max);
    (rotina, motor::segunda_de(fim.saturating_add(2.weeks())))
}

/// Os blocos da Grade semanal, na ordem dela, pela linha de cada um.
pub(crate) fn linhas_da_grade(plano: &Plano) -> Vec<Linha> {
    let (rotina, segunda) = rotina(plano);
    (0..=u8::MAX)
        .map_while(|bloco| motor::linha_em(&rotina, segunda, bloco))
        .collect()
}

/// O que cada bloco recebe toda semana, sem data para acabar, de segunda a domingo e em ordem de
/// bloco: a grade da última fase de Conteúdo com só as mudanças sem fim (D5). `Livre` no bloco
/// sem célula.
#[must_use]
pub fn tabela(plano: &Plano) -> Vec<(Weekday, u8, Conteudo)> {
    let (rotina, segunda) = rotina(plano);
    let blocos = motor::blocos_em(plano, segunda).len();
    segunda
        .series(1.day())
        .take(7)
        .flat_map(|dia| {
            let grade = motor::grade_por_baixo(&rotina, dia).into_owned();
            (0..=u8::MAX)
                .take(blocos)
                .map(move |bloco| (dia.weekday(), bloco, conteudo_em(&grade, dia, bloco)))
        })
        .collect()
}

/// As inserções de cada célula (`trocar_celula`), sobre o plano já com as anteriores. A que já tem
/// o conteúdo é pulada.
fn grade(
    plano: &Plano,
    celulas: &[LugarNaGrade],
    conteudo: &Conteudo,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    let conteudo = conferir_conteudo(plano, conteudo, agora.date())?;
    let (rotina, segunda) = rotina(plano);
    for lugar in celulas {
        // como o `Agendar`: o banco do Plano 1 não tem blocos gravados
        if !motor::tem_blocos(plano) || motor::linha_em(plano, segunda, lugar.bloco).is_none() {
            return Err(Erro::BlocoInexistente(lugar.bloco));
        }
        let mut dias = segunda.series(1.day()).take(7);
        if let Some(dia) = dias.find(|d| d.weekday() == lugar.dia)
            && !motor::dia_de_estudo(&rotina, dia)
        {
            return Err(Erro::DiaNaoTrocavel(dia));
        }
    }
    let mut depois = plano.clone();
    let mut ops = Vec::new();
    for lugar in celulas {
        if tabela(&depois).contains(&(lugar.dia, lugar.bloco, conteudo.clone())) {
            continue;
        }
        let novas =
            trocar_celula(plano, &depois, *lugar, &conteudo, agora).ok_or(Erro::LoteVazio)?;
        aplicar(&mut depois, &novas)?;
        ops.extend(novas);
    }
    Ok(ops)
}

/// O conteúdo como vai ser gravado: a atividade fixa sem espaços nas pontas. O limite de letras é
/// do nome novo: o assistente grava mais compridos, e o menu da célula os oferece.
fn conferir_conteudo(plano: &Plano, conteudo: &Conteudo, hoje: Date) -> Result<Conteudo, Erro> {
    match conteudo {
        Conteudo::Materia(id) => {
            ativa(plano, *id)?;
        }
        Conteudo::AtividadeFixa(nome) => {
            let nome = nome.trim();
            let comprido = nome.chars().count() > NOME_MATERIA;
            let do_plano = || {
                atividades(plano, &tabela(plano), hoje)
                    .iter()
                    .any(|a| a == nome)
            };
            if nome.is_empty() || (comprido && !do_plano()) {
                return Err(Erro::NomeDeAtividadeInvalido(nome.to_owned()));
            }
            return Ok(Conteudo::AtividadeFixa(nome.to_owned()));
        }
        Conteudo::Revisao | Conteudo::Simulado | Conteudo::Livre => {}
    }
    Ok(conteudo.clone())
}

/// As operações que dão `conteudo` à célula toda semana, em `atual`: o `plano` com as células
/// anteriores do lote (D4). A primeira é a que começa antes. `None` se não há dia, até a data
/// limite, em que ela possa começar e aparecer: a célula não abre.
///
/// Começa no primeiro dia da semana pedido, de hoje em diante, em fase de Conteúdo e de estudo na
/// rotina, que não mexe no que já passou ou começou (`respeita_o_dia`).
pub(crate) fn trocar_celula(
    plano: &Plano,
    atual: &Plano,
    lugar: LugarNaGrade,
    conteudo: &Conteudo,
    agora: DateTime,
) -> Option<Vec<Operacao>> {
    let (rotina, segunda) = rotina(plano);
    let linha = motor::linha_em(plano, segunda, lugar.bloco)?;
    let com = |desde: Date, conteudo: &Conteudo| {
        let ops = insercoes(atual, (lugar.dia, linha), desde, conteudo);
        let mut depois = atual.clone();
        let aplicou = ops.iter().all(|op| op.aplicar(&mut depois).is_ok());
        aplicou.then_some((ops, depois))
    };
    let mut dias = agora.date().max(plano.inicio).series(1.day());
    let primeiro = dias.find(|d| d.weekday() == lugar.dia)?;
    let (desde, ops) = primeiro
        .series(1.week())
        .take_while(|desde| *desde <= plano.limite)
        .filter(|desde| em_conteudo(plano, *desde) && motor::dia_de_estudo(&rotina, *desde))
        // o bloco pode ainda não existir nesse dia
        .filter(|desde| motor::posicao_em(plano, *desde, linha).is_some())
        .find_map(|desde| {
            let (ops, depois) = com(desde, conteudo)?;
            respeita_o_dia(plano, &depois, agora).then_some((desde, ops))
        })?;
    // com um conteúdo que ninguém tem, dá para ver onde ela aparece
    let marca = Conteudo::AtividadeFixa(String::new());
    let (_, marcado) = com(desde, &marca)?;
    // desde a segunda: com dois dias trocados, ela aparece no outro
    let aparece = motor::segunda_de(desde)
        .max(agora.date())
        .series(1.day())
        .take_while(|dia| *dia <= plano.limite)
        .any(|dia| {
            motor::posicao_em(plano, dia, linha).is_some_and(|bloco| {
                conteudo_em(&motor::grade_do_dia(&marcado, dia), dia, bloco) == marca
            })
        });
    if !aparece {
        return None;
    }
    // antes de o plano começar, grava desde já: o início adiantado não traz a grade de antes
    let mut dias = agora.date().series(1.day());
    let ja = dias.find(|d| d.weekday() == lugar.dia)?;
    if ja < plano.inicio {
        return com(ja, conteudo).map(|(ops, _)| ops);
    }
    Some(ops)
}

/// Quando `m` começa a valer na célula, se é sem fim e mexe nela. A troca de dias conta como se já
/// valesse (D4).
pub(crate) fn inicio_na_celula(m: &MudancaNaGrade, (dia, linha): (Weekday, Linha)) -> Option<Date> {
    match m {
        _ if !sem_fim(m) => None,
        MudancaNaGrade::Celula { desde, bloco, .. } => {
            ((desde.weekday(), *bloco) == (dia, linha)).then_some(*desde)
        }
        MudancaNaGrade::Troca { a, b, .. } => [*a, *b].contains(&dia).then_some(Date::MIN),
    }
}

/// Onde a mudança da célula entra na lista (D4): logo depois da última sem fim que já vale em
/// `desde`, para vencê-la e ficar por baixo das que têm fim; e outra igual logo depois de cada
/// célula sem fim que começa mais tarde, a partir do início daquela, para as com fim que estão
/// antes dela não sumirem.
// shortcut: depois da troca de dias sem fim, mesmo que ela comece mais tarde, e a célula com fim
// que estava antes dela some (o caso raro da spec). Antes da troca, a mudança iria com ela para o
// outro dia, que perderia o que tinha. Se incomodar, a grade precisa de mudança com começo e fim.
fn insercoes(
    atual: &Plano,
    lugar: (Weekday, Linha),
    desde: Date,
    conteudo: &Conteudo,
) -> Vec<Operacao> {
    let inicios: Vec<(usize, Date)> = atual
        .mudancas
        .iter()
        .enumerate()
        .filter_map(|(i, m)| Some((i + 1, inicio_na_celula(m, lugar)?)))
        .collect();
    let ja_vale = inicios.iter().rposition(|(_, d)| *d <= desde);
    let posicao = ja_vale.map_or(0, |i| inicios[i].0);
    let depois = &inicios[ja_vale.map_or(0, |i| i + 1)..];
    let mais_tarde = depois.iter().enumerate().filter(|(i, (posicao, d))| {
        // a que está por baixo de outra não aparece, e a que já tem o conteúdo não precisa
        let por_baixo = depois[i + 1..].iter().any(|(_, outra)| outra <= d);
        let igual = matches!(
            &atual.mudancas[posicao - 1],
            MudancaNaGrade::Celula { conteudo: c, .. } if c == conteudo
        );
        !por_baixo && !igual
    });
    std::iter::once((posicao, desde))
        .chain(mais_tarde.map(|(_, ponto)| *ponto))
        .enumerate()
        .map(|(n, (posicao, desde))| Operacao::InserirMudancaNaGrade {
            mudanca: MudancaNaGrade::Celula {
                desde,
                ate: Ate::Sempre,
                bloco: lugar.1,
                conteudo: conteudo.clone(),
            },
            // cada anterior empurra uma posição
            posicao: u32::try_from(posicao + n).unwrap_or(u32::MAX),
        })
        .collect()
}

/// A grade de `depois` não muda o que já passou nesta semana nem um bloco de hoje que já começou,
/// e nenhum desses, se tinha tarefa em `antes`, ganha outra (D4). As tarefas são as de depois do
/// `fila::proteger`: é ele que segura a que sairia, e a feita que ele prende pode abrir uma vaga.
fn respeita_o_dia(antes: &Plano, depois: &Plano, agora: DateTime) -> bool {
    let hoje = agora.date();
    let comecados: BTreeSet<u8> = (0..=u8::MAX)
        .zip(motor::blocos_em(antes, hoje).iter())
        .filter(|(_, b)| motor::bloco_de_hoje_comecou(hoje, b, agora))
        .map(|(bloco, _)| bloco)
        .collect();
    let muda = |dia: Date, bloco: u8| {
        let [era, fica] =
            [antes, depois].map(|p| conteudo_em(&motor::grade_por_baixo(p, dia), dia, bloco));
        era != fica
    };
    let mut passados = motor::segunda_de(hoje)
        .series(1.day())
        .take_while(|dia| *dia < hoje);
    let blocos = |dia| (0..=u8::MAX).take(motor::blocos_em(antes, dia).len());
    if passados.any(|dia| blocos(dia).any(|bloco| muda(dia, bloco)))
        || comecados.iter().any(|bloco| muda(hoje, *bloco))
    {
        return false;
    }
    if comecados.is_empty() {
        return true;
    }
    let mut protegido = depois.clone();
    if fila::proteger(antes, &mut protegido, agora).is_err() {
        // a recusa (`OntemSemResposta`) é do lote inteiro, em `mudar`
        return true;
    }
    let nos_comecados = |p: &Plano| -> Vec<Tarefa> {
        let mut tarefas = motor::encaixar(p, hoje).tarefas;
        tarefas.retain(|t| t.dia == hoje && comecados.contains(&t.bloco));
        tarefas
    };
    let era = nos_comecados(antes);
    // a presa feita em outro bloco deixa vazio o dela, que também não pode ganhar tarefa
    let mut comeco = antes.clone();
    comeco.feitas.retain(|f| f.tarefa.dia < hoje);
    let com_tarefa: BTreeSet<u8> = nos_comecados(&comeco)
        .iter()
        .chain(&era)
        .map(|t| t.bloco)
        .collect();
    nos_comecados(&protegido)
        .iter()
        .filter(|t| com_tarefa.contains(&t.bloco))
        .all(|t| {
            era.iter()
                .any(|x| (x.assunto, x.parte) == (t.assunto, t.parte))
        })
}

/// A célula sem fim que a operação põe: o início, a linha do bloco e o conteúdo.
fn celula(op: &Operacao) -> Option<(Date, Linha, &Conteudo)> {
    match op {
        Operacao::InserirMudancaNaGrade {
            mudanca:
                MudancaNaGrade::Celula {
                    desde,
                    bloco,
                    conteudo,
                    ..
                },
            ..
        } => Some((*desde, *bloco, conteudo)),
        _ => None,
    }
}

/// As mudanças com fim das células que `ops` trocou que, em `depois`, ainda aparecem de `hoje` em
/// diante, com outro conteúdo, em ordem de data.
fn continuam(depois: &Plano, ops: &[Operacao], hoje: Date) -> Vec<TrocaQueContinua> {
    let mut continuam = Vec::new();
    let mut vistas = Vec::new();
    for (inicio, no_bloco, novo) in ops.iter().filter_map(celula) {
        // a célula com várias inserções conta uma vez, da primeira
        let lugar = (inicio.weekday(), no_bloco);
        if vistas.contains(&lugar) {
            continue;
        }
        vistas.push(lugar);
        for (i, m) in depois.mudancas.iter().enumerate() {
            let MudancaNaGrade::Celula {
                desde,
                ate,
                bloco,
                conteudo,
            } = m
            else {
                continue;
            };
            let Some(fim) = ate.ultimo_dia(depois) else {
                continue;
            };
            let materia = match conteudo {
                Conteudo::Materia(id) => ativa(depois, *id).ok(),
                _ => None,
            };
            let conteudo = match conteudo {
                Conteudo::Materia(_) if materia.is_none() => &Conteudo::Livre,
                c => c,
            };
            if (desde.weekday(), *bloco) != lugar || conteudo == novo {
                continue;
            }
            // por semana inteira: com dois dias trocados, ela aparece no outro
            let marca = Conteudo::AtividadeFixa(String::new());
            let mut marcado = depois.clone();
            if let Some(MudancaNaGrade::Celula { conteudo, .. }) = marcado.mudancas.get_mut(i) {
                conteudo.clone_from(&marca);
            }
            let aparece = motor::segunda_de(inicio.max(*desde))
                .max(hoje)
                .series(1.day())
                .take_while(|dia| motor::segunda_de(*dia) <= fim)
                .find(|dia| {
                    motor::posicao_em(depois, *dia, *bloco).is_some_and(|bloco| {
                        conteudo_em(&motor::grade_por_baixo(&marcado, *dia), *dia, bloco) == marca
                    })
                });
            if let Some(desde) = aparece {
                continuam.push(TrocaQueContinua {
                    conteudo: conteudo.clone(),
                    materia: materia.map(|m| m.nome.clone()),
                    // a fase pode ter mudado de fim depois da mudança
                    ate: match ate {
                        Ate::FimDaFase { inicio, .. } => Ate::FimDaFase {
                            inicio: *inicio,
                            fim,
                        },
                        ate => ate.clone(),
                    },
                    desde,
                });
            }
        }
    }
    continuam.sort_by_key(|t| t.desde);
    continuam
}
