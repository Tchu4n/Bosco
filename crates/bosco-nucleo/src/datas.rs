//! O nome e as datas do plano (Plano 7), no cartão Plano da Configuração. O efeito mostrado e o
//! lote gravado saem da mesma função, `mudar`; o que o cartão mostra, de `ler`.

use std::collections::BTreeMap;

use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::fila::{self, EfeitoNaFila};
use crate::modelo::{Agendada, Ate, Fase, MateriaId, MudancaNaGrade, Plano, TipoDia, TipoFase};
use crate::motor::{self, EventoRelevante};
use crate::ontem;
use crate::operacoes::{LIMITE_MAXIMO, Operacao};
use crate::rotina::{aplicar, conta};
use crate::semana;

/// Limite do nome do plano, em caracteres.
const NOME_DO_PLANO: usize = 40;

/// Com menos semanas que isto, o efeito avisa, como no assistente.
const SEMANAS_MINIMAS: u32 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum MudancaNoPlano {
    Nome(String),
    /// As três datas como a pessoa as deixou; a que não mudou vai igual (na reta final, `Junto`).
    Datas {
        inicio: Date,
        limite: Date,
        reta_final: Reta,
    },
}

/// Para onde vai a reta final.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Reta {
    /// À mesma distância da data limite; a que já começou, ou a que não existe, fica como está.
    Junto,
    Sem,
    Em(Date),
}

/// O que o cartão Plano mostra (`ler`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct DadosDoPlano {
    pub nome: String,
    pub inicio: Date,
    pub limite: Date,
    pub reta_final: Option<Date>,
    /// Os campos que ainda dá para mudar.
    pub inicio_abre: bool,
    pub limite_abre: bool,
    pub reta_abre: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct EfeitoNoPlano {
    pub reta_antes: Option<Date>,
    pub reta: Option<Date>,
    /// O último dia que recebe assunto: a véspera da reta final que não começou, ou a data limite.
    /// `None` com a reta final em curso: nenhum dia mais recebe.
    pub ultimo_dia: Option<Date>,
    /// As matérias cuja data em que terminam mudou, e as que deixaram de caber.
    pub efeitos: Vec<EfeitoNaFila>,
    /// Quando o plano termina, como em `EfeitoNaRotina`.
    pub termina_antes: Option<Date>,
    pub termina: Option<Date>,
    /// Os nomes, sem a reta final.
    pub fases_que_saem: Vec<String>,
    /// Os dois dias de cada troca que deixa de valer nesta semana, com um deles de hoje em diante,
    /// ou na semana em que a reta final entra (sem ela, na da data limite).
    pub trocas_que_param: Vec<(Date, Date)>,
    /// As tarefas abertas presas a um dia que sai, que voltam para a fila.
    pub soltas: u32,
    /// Os dias de folga e de simulado que saem.
    pub dias_que_saem: u32,
    /// O plano ficou mais longo durante a reta final, e ela não mudou: os dias novos são dela.
    pub so_reta_final: bool,
    /// Quantas semanas o plano tem, se são menos de 4.
    pub semanas: Option<u32>,
}

/// O lote da mudança e o efeito dele. O das datas leva também o que sai com elas (as presas e os
/// dias de folga e de simulado), a proteção do dia em andamento (`proteger_hoje`)
/// e, se nenhum dia passado ficou aberto, o `dia_resolvido` até ontem (`ontem::dias_sem_aberta`).
///
/// # Errors
/// `LoteVazio` se nada mudaria, ou sem plano; `NomeDoPlanoInvalido`; `DiaPassado` com o plano já
/// terminado, ou com uma data antes de hoje; `PlanoJaComecou`; `LimiteAntesDoInicio`; `LimiteLongeDemais`;
/// `SemTempoAntesDaRetaFinal`; `RetaFinalInvalida`; `OntemSemResposta`.
pub fn mudar(
    plano: &Plano,
    mudanca: &MudancaNoPlano,
    agora: DateTime,
) -> Result<(Vec<Operacao>, EfeitoNoPlano), Erro> {
    if plano.fases.is_empty() {
        return Err(Erro::LoteVazio);
    }
    let hoje = agora.date();
    match mudanca {
        MudancaNoPlano::Nome(nome) => {
            let nome = nome.trim();
            if nome == plano.nome {
                return Err(Erro::LoteVazio);
            }
            if nome.is_empty() || nome.chars().count() > NOME_DO_PLANO {
                return Err(Erro::NomeDoPlanoInvalido);
            }
            let op = Operacao::DefinirDatas {
                nome: nome.to_owned(),
                inicio: plano.inicio,
                limite: plano.limite,
                fases: plano.fases.clone(),
                ate: Vec::new(),
            };
            let mut depois = plano.clone();
            aplicar(&mut depois, std::slice::from_ref(&op))?;
            Ok((vec![op], efeito(plano, &depois, Vec::new(), hoje)))
        }
        MudancaNoPlano::Datas {
            inicio,
            limite,
            reta_final: pedida,
        } => {
            let reta = conferir_datas(plano, *inicio, *limite, *pedida, hoje)?;
            let (fases, saem) = fases_novas(plano, *inicio, *limite, reta, hoje);
            let iguais = fases.iter().map(|(_, f)| f).eq(&plano.fases);
            if iguais && (*inicio, *limite) == (plano.inicio, plano.limite) {
                return Err(Erro::LoteVazio);
            }
            let ate = ate_novos(plano, &fases);
            let definir = Operacao::DefinirDatas {
                nome: plano.nome.clone(),
                inicio: *inicio,
                limite: *limite,
                fases: fases.into_iter().map(|(_, f)| f).collect(),
                ate,
            };
            let mut ops = com_o_que_sai(plano, definir, hoje)?;
            let mut depois = plano.clone();
            aplicar(&mut depois, &ops)?;
            ops.extend(proteger_hoje(plano, &mut depois, agora)?);
            let efeito = EfeitoNoPlano {
                so_reta_final: reta == NovaReta::Fica && *limite > plano.limite,
                ..efeito(plano, &depois, saem, hoje)
            };
            ops.extend(ontem::dias_sem_aberta(plano, agora));
            Ok((ops, efeito))
        }
    }
}

/// A mudança `definir` das datas, com o que sai com elas: as presas e os dias de folga e de simulado.
///
/// # Errors
/// Os de aplicar `definir`.
pub(crate) fn com_o_que_sai(
    plano: &Plano,
    definir: Operacao,
    hoje: Date,
) -> Result<Vec<Operacao>, Erro> {
    let mut depois = plano.clone();
    definir.aplicar(&mut depois)?;
    let presas = plano.agendadas.iter().filter(|a| sai(&depois, a.dia, hoje));
    let especiais = plano.dias_especiais.iter();
    let especiais = especiais.filter(|e| sai(&depois, e.dia, hoje));
    // antes das datas novas: o `DefinirTipoDia` pede um dia do plano
    let ops = presas
        .map(|a| Operacao::Desagendar(*a))
        .chain(especiais.map(|e| Operacao::DefinirTipoDia {
            dia: e.dia,
            tipo: TipoDia::Normal,
        }));
    Ok(ops.chain([definir]).collect())
}

/// O `dia` não fica com presa nem com folga: está fora do plano, ou na reta final que não começou (a
/// que entra, ou a Só simulados do meio que ficou por última, D16).
pub(crate) fn sai(plano: &Plano, dia: Date, hoje: Date) -> bool {
    let reta = reta_final(plano).filter(|f| f.inicio > hoje);
    dia < plano.inicio || dia > plano.limite || reta.is_some_and(|f| dia >= f.inicio)
}

/// O que o cartão Plano mostra, visto em `agora`. `None` sem plano.
#[must_use]
pub fn ler(plano: &Plano, agora: DateTime) -> Option<DadosDoPlano> {
    if plano.fases.is_empty() {
        return None;
    }
    let hoje = agora.date();
    Some(DadosDoPlano {
        nome: plano.nome.clone(),
        inicio: plano.inicio,
        limite: plano.limite,
        reta_final: reta_final(plano).map(|f| f.inicio),
        inicio_abre: hoje < plano.inicio,
        limite_abre: hoje <= plano.limite,
        reta_abre: hoje < plano.limite,
    })
}

/// A reta final: a última fase, se for Só simulados (D16 do plano 7). Uma no meio é uma fase como as
/// outras.
pub(crate) fn reta_final(plano: &Plano) -> Option<&Fase> {
    let ultima = plano.fases.last();
    ultima.filter(|f| f.tipo == TipoFase::SoSimulados)
}

/// O que acontece com a reta final nas datas novas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NovaReta {
    /// Já começou, e continua até a data limite.
    Fica,
    Entra(Date),
    Nenhuma,
}

fn conferir_datas(
    plano: &Plano,
    inicio: Date,
    limite: Date,
    pedida: Reta,
    hoje: Date,
) -> Result<NovaReta, Erro> {
    if plano.limite < hoje {
        return Err(Erro::DiaPassado(plano.limite));
    }
    if inicio != plano.inicio {
        if plano.inicio <= hoje {
            return Err(Erro::PlanoJaComecou);
        }
        if inicio < hoje {
            return Err(Erro::DiaPassado(inicio));
        }
    }
    if limite < hoje {
        return Err(Erro::DiaPassado(limite));
    }
    if limite > LIMITE_MAXIMO {
        return Err(Erro::LimiteLongeDemais);
    }
    if limite <= inicio {
        return Err(Erro::LimiteAntesDoInicio);
    }
    let cedo_demais = |reta: Date| reta <= hoje || reta <= inicio;
    match (pedida, reta_final(plano)) {
        (Reta::Em(reta), _) if cedo_demais(reta) || reta >= limite => Err(Erro::RetaFinalInvalida),
        // a que já começou e recomeçaria amanhã é a mesma
        (Reta::Em(reta), Some(f)) if f.inicio <= hoje && hoje.tomorrow().ok() == Some(reta) => {
            Ok(NovaReta::Fica)
        }
        (Reta::Em(reta), _) => Ok(NovaReta::Entra(reta)),
        (Reta::Sem, _) | (Reta::Junto, None) => Ok(NovaReta::Nenhuma),
        (Reta::Junto, Some(f)) if f.inicio <= hoje => Ok(NovaReta::Fica),
        (Reta::Junto, Some(f)) => {
            let reta = f.inicio.saturating_add(limite - plano.limite);
            if cedo_demais(reta) {
                return Err(Erro::SemTempoAntesDaRetaFinal);
            }
            Ok(NovaReta::Entra(reta))
        }
    }
}

/// Cada fase nova, com a posição da fase de antes que ela continua.
type FasesNovas = Vec<(Option<usize>, Fase)>;

/// As fases nas datas novas e os nomes das que saem, fora a reta final. As que já começaram não
/// mudam de início nem saem.
fn fases_novas(
    plano: &Plano,
    inicio: Date,
    limite: Date,
    reta: NovaReta,
    hoje: Date,
) -> (FasesNovas, Vec<String>) {
    let mut fases: FasesNovas = (0..).map(Some).zip(plano.fases.iter().cloned()).collect();
    let fim = match reta {
        NovaReta::Entra(dia) => dia.yesterday().unwrap_or(dia),
        NovaReta::Fica | NovaReta::Nenhuma => limite,
    };
    // a reta final que não começou sai, e entra de novo no fim; a que começou acaba hoje
    let mut velha = None;
    match reta_final(plano) {
        Some(f) if f.inicio > hoje => velha = fases.pop(),
        Some(_) if reta != NovaReta::Fica => {
            if let Some((_, f)) = fases.last_mut() {
                f.fim = hoje;
            }
        }
        _ => {}
    }

    let cabe = |f: &Fase| f.inicio <= fim && f.fim >= inicio;
    let de_conteudo = |(_, f): &(Option<usize>, Fase)| f.tipo == TipoFase::Conteudo;
    // o plano foi inteiro para outro período: fica a fase de Conteúdo mais próxima
    let mais_proxima = if fases.iter().any(|(_, f)| cabe(f)) {
        None
    } else if fases.first().is_some_and(|(_, f)| f.inicio > fim) {
        fases.iter().position(de_conteudo)
    } else {
        fases.iter().rposition(de_conteudo)
    };
    let mut novas = FasesNovas::new();
    let mut saem = Vec::new();
    // a grade da fase que sai passa para a seguinte, se ela a herdava
    let mut herdada = None;
    for (i, (origem, mut f)) in fases.into_iter().enumerate() {
        f.grade = f.grade.or(herdada.take());
        if cabe(&f) || mais_proxima == Some(i) {
            novas.push((origem, f));
        } else {
            saem.push(f.nome);
            herdada = f.grade;
        }
    }
    if inicio != plano.inicio
        && let Some((_, primeira)) = novas.first_mut()
    {
        primeira.inicio = inicio;
    }
    let abre = match novas.last_mut() {
        None => Some(inicio),
        // além de Conteúdo, só a reta final que já começou estica; depois de outra entra Conteúdo
        Some((_, f)) if f.tipo != TipoFase::Conteudo && f.fim < fim && reta != NovaReta::Fica => {
            f.fim.tomorrow().ok()
        }
        Some((_, f)) => {
            f.fim = fim;
            None
        }
    };
    if let Some(de) = abre {
        let mut fases = plano.fases.iter();
        let ultima = fases.rfind(|f| f.tipo == TipoFase::Conteudo);
        let nova = Fase {
            nome: ultima.map_or_else(String::new, |f| f.nome.clone()),
            inicio: de,
            fim,
            tipo: TipoFase::Conteudo,
            grade: herdada.take(),
        };
        novas.push((None, nova));
    }
    if let NovaReta::Entra(dia) = reta {
        let (origem, nome, grade) = velha.map_or_else(
            || (None, "Reta final".to_owned(), None),
            |(origem, f)| (origem, f.nome, f.grade),
        );
        let nova = Fase {
            nome,
            inicio: dia,
            fim: limite,
            tipo: TipoFase::SoSimulados,
            grade: grade.or(herdada),
        };
        novas.push((origem, nova));
    }
    // o trecho que sai pode ter o nome de uma fase que continua
    saem.retain(|nome| novas.iter().all(|(_, f)| f.nome != *nome));
    (novas, saem)
}

/// O fim novo das mudanças "até o fim da fase", pela posição na lista: a da fase que mudou de início
/// vai com ela, e a da que saiu fica com o fim que a fase tinha (D14 do plano 7). Se outra fase
/// começa agora no dia em que começava a que saiu, o fim vira um dia, senão a mudança passaria a
/// seguir essa outra.
fn ate_novos(plano: &Plano, fases: &FasesNovas) -> Vec<(u32, Ate)> {
    let mut novos = Vec::new();
    for (i, m) in (0..).zip(&plano.mudancas) {
        let (MudancaNaGrade::Celula { ate, .. } | MudancaNaGrade::Troca { ate, .. }) = m;
        let Ate::FimDaFase { inicio, fim } = ate else {
            continue;
        };
        let seguida = plano.fases.iter().position(|f| f.inicio == *inicio);
        let continua = fases
            .iter()
            .find(|(origem, _)| seguida.is_some() && *origem == seguida);
        let novo = if let Some((_, f)) = continua {
            Ate::FimDaFase {
                inicio: f.inicio,
                fim: *fim,
            }
        } else {
            let fim = ate.ultimo_dia(plano).unwrap_or(*fim);
            if fases.iter().any(|(_, f)| f.inicio == *inicio) {
                Ate::Dia(fim)
            } else {
                Ate::FimDaFase {
                    inicio: *inicio,
                    fim,
                }
            }
        };
        if novo != *ate {
            novos.push((i, novo));
        }
    }
    novos
}

/// Os blocos de hoje que já começaram e tinham tarefa: nenhuma sai e nenhuma entra. `segurar_hoje`
/// devolve o conteúdo que uma troca de dias levaria; o resto é de `fila::proteger_comecados`.
pub(crate) fn proteger_hoje(
    plano: &Plano,
    depois: &mut Plano,
    agora: DateTime,
) -> Result<Vec<Operacao>, Erro> {
    // o banco do Plano 1 não tem blocos gravados, e a mudança na grade os exige; antes do começo do
    // plano, os blocos de hoje estavam vazios e podem receber
    let mut ops = if motor::tem_blocos(plano) && plano.inicio <= agora.date() {
        segurar_hoje(plano, depois, agora)
    } else {
        Vec::new()
    };
    aplicar(depois, &ops)?;
    ops.extend(fila::proteger_comecados(plano, depois, agora)?);
    Ok(ops)
}

/// O bloco de hoje que já começou fica, só hoje, com o que tinha, se uma troca de dias desta semana
/// deixou de valer ou voltou a valer (D15 do plano 7): `fila::proteger` segura as tarefas dele, mas
/// não impede outra de entrar.
fn segurar_hoje(plano: &Plano, depois: &Plano, agora: DateTime) -> Vec<Operacao> {
    let hoje = agora.date();
    let [era, fica] = [plano, depois].map(|p| motor::grade_do_dia(p, hoje));
    (0..=u8::MAX)
        .zip(motor::blocos_em(plano, hoje).iter())
        .filter(|(_, b)| motor::bloco_de_hoje_comecou(hoje, b, agora))
        .filter_map(|(bloco, _)| {
            let conteudo = semana::conteudo_em(&era, hoje, bloco);
            let mudou = conteudo != semana::conteudo_em(&fica, hoje, bloco);
            let linha = motor::linha_em(plano, hoje, bloco).filter(|_| mudou)?;
            Some(fila::so_hoje(hoje, linha, conteudo))
        })
        .collect()
}

/// O evento contra o qual o efeito mede, e o último dia que recebe assunto antes dele. Não é
/// `motor::proximo_evento`: uma fase Só simulados no meio não é a reta final (D16 do plano 7).
fn evento(plano: &Plano, hoje: Date) -> (EventoRelevante, Date) {
    match reta_final(plano).filter(|f| f.inicio > hoje) {
        Some(f) => (
            EventoRelevante::RetaFinal,
            f.inicio.yesterday().unwrap_or(f.inicio),
        ),
        None => (EventoRelevante::DataLimite, plano.limite),
    }
}

fn efeito(antes: &Plano, depois: &Plano, saem: Vec<String>, hoje: Date) -> EfeitoNoPlano {
    let previsoes = [antes, depois].map(|p| fila::quando_terminam(p, hoje));
    let [termina_antes, termina] = previsoes
        .each_ref()
        .map(|previsao| previsao.values().max().copied());
    let feitas = motor::feitas(antes);
    let aberta = |a: &&Agendada| !feitas.contains(&(a.assunto, a.parte));
    let saiu = |a: &&Agendada| !depois.agendadas.contains(a);
    let soltas = antes.agendadas.iter().filter(aberta).filter(saiu).count();
    let reta = reta_final(depois).map(|f| motor::segunda_de(f.inicio));
    // a semana de hoje e a que o fim novo pode cortar ao meio
    let corte = reta.unwrap_or_else(|| motor::segunda_de(depois.limite));
    let segundas = [
        Some(motor::segunda_de(hoje)),
        Some(corte).filter(|s| *s > hoje),
    ];
    let mudancas = || antes.mudancas.iter().zip(&depois.mudancas);
    let trocas = segundas.into_iter().flatten();
    let mut trocas_que_param = Vec::new();
    for (segunda, (era, fica)) in trocas.flat_map(|s| mudancas().map(move |m| (s, m))) {
        let Some(par) = motor::troca_na_semana(antes, era, segunda) else {
            continue;
        };
        if par.1 < hoje || motor::troca_na_semana(depois, fica, segunda).is_some() {
            continue;
        }
        // a mesma troca duas vezes deixa os dias como estavam
        if let Some(i) = trocas_que_param.iter().position(|x| *x == par) {
            trocas_que_param.remove(i);
        } else {
            trocas_que_param.push(par);
        }
    }
    let semanas = u32::try_from((depois.limite - depois.inicio).get_days() / 7).unwrap_or(0);
    EfeitoNoPlano {
        reta_antes: reta_final(antes).map(|f| f.inicio),
        reta: reta_final(depois).map(|f| f.inicio),
        ultimo_dia: reta_final(depois)
            .is_none_or(|f| f.inicio > hoje)
            .then(|| evento(depois, hoje).1),
        efeitos: efeitos(antes, depois, &previsoes, hoje),
        termina_antes,
        termina,
        fases_que_saem: saem,
        trocas_que_param,
        soltas: conta(soltas),
        dias_que_saem: conta(antes.dias_especiais.len() - depois.dias_especiais.len()),
        so_reta_final: false,
        semanas: (semanas < SEMANAS_MINIMAS).then_some(semanas),
    }
}

/// As matérias cuja data mudou e as que deixaram de caber, cada plano medido pelo seu evento.
/// `fila::efeitos` não serve: mede os dois pelo limite de antes e só lista a que mudou de data.
fn efeitos(
    antes: &Plano,
    depois: &Plano,
    previsoes: &[BTreeMap<MateriaId, Date>; 2],
    hoje: Date,
) -> Vec<EfeitoNaFila> {
    let (_, ultimo_antes) = evento(antes, hoje);
    let (evento, ultimo) = evento(depois, hoje);
    depois
        .materias_ativas()
        .filter_map(|(id, materia)| {
            let [era, termina] = previsoes.each_ref().map(|p| p.get(&id).copied());
            let cabia = era.is_some_and(|t| t <= ultimo_antes);
            let passa = termina.is_some_and(|t| t > ultimo);
            let vazia = fila::abertos(depois, id).is_empty();
            (era != termina || (cabia && passa)).then(|| EfeitoNaFila {
                materia: id,
                nome: materia.nome.clone(),
                antes: era,
                termina,
                vazia,
                evento,
                vermelho: if termina.is_some() {
                    passa && (cabia || termina > era)
                } else {
                    !vazia
                },
            })
        })
        .collect()
}
