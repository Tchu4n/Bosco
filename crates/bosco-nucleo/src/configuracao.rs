//! O que a tela Configuração desenha, já calculado (Plano 5): o topo, as matérias e a fila de uma.

use std::collections::BTreeMap;

use jiff::civil::{Date, DateTime};
use serde::Serialize;

use crate::datas;
use crate::modelo::{Assunto, AssuntoId, MateriaId, Plano, TipoAssunto};
use crate::motor::{self, EstadoTarefa};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Configuracao {
    /// O nome do plano.
    pub nome: String,
    pub inicio: Date,
    pub reta_final: Option<Date>,
    pub limite: Date,
    pub materias: Vec<MateriaDaFila>,
    /// A matéria das `linhas`.
    pub materia: MateriaId,
    /// Os concluídos, pela data em que terminaram, e depois os abertos, na ordem da fila.
    pub linhas: Vec<LinhaDaFila>,
    /// Os intervalos das revisões que valem, em dias.
    pub intervalos: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MateriaDaFila {
    pub id: MateriaId,
    pub nome: String,
    pub icone: String,
    /// Token de cor como gravado (`materia/mat`).
    pub cor: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum SituacaoNaFila {
    /// O dia da última parte feita.
    Concluido {
        dia: Date,
    },
    /// Todas as partes que faltam estão presas; o dia mais próximo.
    Marcado {
        dia: Date,
    },
    /// A tarefa atual do Hoje é deste assunto.
    Atual {
        faltam: u8,
    },
    /// Sem tarefa atual nesta fila: o primeiro aberto com parte nem feita nem presa.
    Proximo {
        faltam: u8,
    },
    EmParte {
        feitos: u8,
    },
    Espera,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct LinhaDaFila {
    pub assunto: AssuntoId,
    pub nome: String,
    pub tipo: TipoAssunto,
    pub blocos: u8,
    pub situacao: SituacaoNaFila,
    /// O menor número de blocos que o assunto aceita: a última parte feita, ou 1.
    pub minimo_de_blocos: u8,
    /// Sem parte feita: pode mudar de lugar e de matéria, e ser apagado.
    pub solto: bool,
}

/// A tela com a fila de `materia`; sem ela (ou se não existe ou foi apagada), a da tarefa atual do
/// Hoje e, sem tarefa, a primeira ativa. `None` sem plano.
#[must_use]
pub fn configuracao(
    plano: &Plano,
    materia: Option<MateriaId>,
    agora: DateTime,
) -> Option<Configuracao> {
    if plano.fases.is_empty() {
        return None;
    }
    let atual = assunto_atual(plano, agora);
    let ativa = |m: &MateriaId| plano.materias_ativas().any(|(id, _)| id == *m);
    let materia = materia
        .filter(ativa)
        .or_else(|| {
            let m = motor::assuntos(plano).get(&atual?)?.materia;
            ativa(&m).then_some(m)
        })
        .or_else(|| plano.materias_ativas().next().map(|(id, _)| id))?;
    let materias = plano
        .materias_ativas()
        .map(|(id, m)| MateriaDaFila {
            id,
            nome: m.nome.clone(),
            icone: m.icone.clone(),
            cor: m.cor.clone(),
        })
        .collect();
    Some(Configuracao {
        nome: plano.nome.clone(),
        inicio: plano.inicio,
        reta_final: datas::reta_final(plano).map(|f| f.inicio),
        limite: plano.limite,
        materias,
        materia,
        linhas: linhas(
            plano,
            plano.filas.get(&materia).map_or(&[], Vec::as_slice),
            atual,
        ),
        intervalos: plano.intervalos_das_revisoes().to_vec(),
    })
}

/// O assunto da tarefa atual do Hoje, se há uma.
fn assunto_atual(plano: &Plano, agora: DateTime) -> Option<AssuntoId> {
    motor::hoje(plano, agora)
        .blocos
        .into_iter()
        .flat_map(|b| b.tarefas)
        .find(|t| t.estado == EstadoTarefa::Atual)
        .map(|t| t.assunto)
}

fn linhas(plano: &Plano, fila: &[Assunto], atual: Option<AssuntoId>) -> Vec<LinhaDaFila> {
    let mut concluidas = Vec::new();
    let mut abertas = Vec::new();
    // só uma linha em destaque: a atual, se está nesta fila, ou a próxima
    let mut tem_destaque = fila.iter().any(|a| Some(a.id) == atual);
    for a in fila {
        // parte feita -> o dia em que foi feita
        let feitas: BTreeMap<u8, Date> = plano
            .feitas
            .iter()
            .filter(|f| f.tarefa.assunto == a.id)
            .map(|f| (f.tarefa.parte, f.tarefa.dia))
            .collect();
        // o dia em que cada parte que falta está presa, se está
        let faltam: Vec<Option<Date>> = (1..=a.blocos)
            .filter(|parte| !feitas.contains_key(parte))
            .map(|parte| {
                plano
                    .agendadas
                    .iter()
                    .find(|x| x.assunto == a.id && x.parte == parte)
                    .map(|x| x.dia)
            })
            .collect();
        let quantas_faltam = u8::try_from(faltam.len()).unwrap_or(u8::MAX);
        let concluido_em = feitas.values().max().filter(|_| faltam.is_empty());
        // o dia mais próximo, se não há parte solta
        let marcado_para = faltam
            .iter()
            .copied()
            .collect::<Option<Vec<_>>>()
            .and_then(|dias| dias.into_iter().min());
        let situacao = if let Some(&dia) = concluido_em {
            SituacaoNaFila::Concluido { dia }
        } else if Some(a.id) == atual {
            SituacaoNaFila::Atual {
                faltam: quantas_faltam,
            }
        } else if let Some(dia) = marcado_para {
            SituacaoNaFila::Marcado { dia }
        } else if !tem_destaque {
            tem_destaque = true;
            SituacaoNaFila::Proximo {
                faltam: quantas_faltam,
            }
        } else if feitas.is_empty() {
            SituacaoNaFila::Espera
        } else {
            SituacaoNaFila::EmParte {
                feitos: a.blocos.saturating_sub(quantas_faltam),
            }
        };
        let linha = LinhaDaFila {
            assunto: a.id,
            nome: a.nome.clone(),
            tipo: a.tipo,
            blocos: a.blocos,
            situacao,
            minimo_de_blocos: feitas.keys().next_back().copied().unwrap_or(1),
            solto: feitas.is_empty(),
        };
        match concluido_em {
            Some(&dia) => concluidas.push((dia, linha)),
            None => abertas.push(linha),
        }
    }
    // a ordenação é estável: no mesmo dia vale a ordem da fila
    concluidas.sort_by_key(|(dia, _)| *dia);
    concluidas
        .into_iter()
        .map(|(_, linha)| linha)
        .chain(abertas)
        .collect()
}
