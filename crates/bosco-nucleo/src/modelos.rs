//! Os padrões do modelo: blocos e dias de estudo que um plano novo (ou um JSON do Plano 1, que
//! não os tinha) recebe, as matérias, as datas, as fases e a grade dos modelos ENEM e do zero
//! (`docs/specs/2026-12-13-assistente-configuracao-design.md`).

use jiff::ToSpan;
use jiff::civil::{Date, Weekday, time};
use serde::{Deserialize, Serialize};

use crate::modelo::{Bloco, Celula, Conteudo, Fase, Materia, MateriaId, TipoFase};

/// Os blocos padrão: Manhã 06:00–10:50, Tarde 14:00–18:00, Noite 19:00–21:00.
#[must_use]
pub fn blocos_padrao() -> Vec<Bloco> {
    [
        ("Manhã", time(6, 0, 0, 0), time(10, 50, 0, 0)),
        ("Tarde", time(14, 0, 0, 0), time(18, 0, 0, 0)),
        ("Noite", time(19, 0, 0, 0), time(21, 0, 0, 0)),
    ]
    .into_iter()
    .map(|(nome, inicio, fim)| Bloco {
        nome: nome.into(),
        inicio,
        fim,
    })
    .collect()
}

/// Os dias de estudo padrão: segunda a sábado.
#[must_use]
pub fn dias_padrao() -> Vec<Weekday> {
    vec![
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ]
}

/// Com o que o plano começa: a grade, as fases e as matérias do ENEM, ou nada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Modelo {
    Enem,
    DoZero,
}

/// Quando começa a reta final (fase de só simulados).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum RetaFinal {
    /// Sem reta final: o conteúdo vai até a data limite.
    Sem,
    /// 9 semanas (63 dias) antes da data limite.
    Padrao,
    /// Começa neste dia.
    Personalizada(Date),
}

/// Ícone e cor sugeridos para uma matéria nova.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SugestaoDeMateria {
    pub icone: String,
    pub cor: String,
}

/// Os ícones e cores sugeridos, em rodízio, por posição na lista de matérias (os do tema).
const SUGESTOES: [(&str, &str); 7] = [
    ("sigma", "materia/mat"),
    ("atom", "materia/fis"),
    ("flask", "materia/qui"),
    ("dna", "materia/bio"),
    ("book-open-text", "materia/lin"),
    ("globe", "materia/hum"),
    ("leaf", "materia/nat"),
];

/// A sugestão para a matéria que entra na `posicao` (a partir de 0); dá a volta depois de 7.
#[must_use]
pub fn sugestao_de_materia(posicao: usize) -> SugestaoDeMateria {
    let (icone, cor) = SUGESTOES[posicao % SUGESTOES.len()];
    SugestaoDeMateria {
        icone: icone.into(),
        cor: cor.into(),
    }
}

/// O bloco que "+ Bloco" acrescenta: começa onde o último termina (08:00 se não há bloco), dura
/// 1 hora e não passa de 23:59.
#[must_use]
pub fn bloco_novo(blocos: &[Bloco]) -> Bloco {
    let inicio = blocos.last().map_or(time(8, 0, 0, 0), |b| b.fim);
    let fim = if inicio.hour() >= 23 {
        time(23, 59, 0, 0)
    } else {
        time(inicio.hour() + 1, inicio.minute(), 0, 0)
    };
    Bloco {
        nome: format!("Bloco {}", blocos.len() + 1),
        inicio,
        fim,
    }
}

/// O dia em que a reta final começa se for `semanas` semanas antes da data limite.
#[must_use]
pub fn data_da_reta_final(limite: Date, semanas: u32) -> Date {
    let dias = i64::from(semanas).saturating_mul(7);
    limite.saturating_sub(dias.days())
}

/// Dias da reta final padrão, contados para trás a partir da data limite.
pub const DIAS_DA_RETA_FINAL: i32 = 63;

/// Dias mínimos entre o início e a data limite do ENEM (4 semanas).
const DIAS_ATE_A_PROVA: i32 = 28;

/// O primeiro domingo de novembro que caia pelo menos 4 semanas depois de `inicio`.
#[must_use]
pub fn data_limite_enem(inicio: Date) -> Date {
    let minimo = inicio.saturating_add(DIAS_ATE_A_PROVA.days());
    let domingo_de_novembro = |ano: i16| {
        let mut dia = Date::new(ano, 11, 1).unwrap_or(minimo);
        while dia.weekday() != Weekday::Sunday {
            dia = dia.saturating_add(1.day());
        }
        dia
    };
    let deste_ano = domingo_de_novembro(minimo.year());
    if deste_ano >= minimo {
        deste_ano
    } else {
        domingo_de_novembro(minimo.year().saturating_add(1))
    }
}

/// As fases do modelo, em ordem e sem sobreposição; fase sem nenhum dia não é criada. As
/// grades ficam `None` (quem monta o plano põe a grade na primeira fase; as outras herdam).
///
/// ENEM: "1º semestre" até 30 de junho, "2º semestre" até a véspera da reta final e a "Reta
/// final" (só simulados). Do zero: uma fase "Conteúdo" e, se a pessoa quiser, a reta final.
#[must_use]
pub fn fases(modelo: Modelo, inicio: Date, limite: Date, reta_final: RetaFinal) -> Vec<Fase> {
    // o início da reta final fica entre o início do plano e a data limite; depois do limite
    // não há reta final
    let reta_inicio = match reta_final {
        RetaFinal::Sem => None,
        RetaFinal::Padrao => Some(limite.saturating_sub(DIAS_DA_RETA_FINAL.days())),
        RetaFinal::Personalizada(dia) => (dia <= limite).then_some(dia),
    }
    .map(|dia| dia.max(inicio));
    let fim_do_conteudo = reta_inicio.map_or(limite, |dia| dia.saturating_sub(1.day()));

    let mut saida = Vec::new();
    let mut fase = |nome: &str, de: Date, ate: Date, tipo: TipoFase| {
        if de <= ate {
            saida.push(Fase {
                nome: nome.to_owned(),
                inicio: de,
                fim: ate,
                tipo,
                grade: None,
            });
        }
    };
    match modelo {
        Modelo::Enem => {
            // o semestre é o do ano da data limite: um plano de dez/2026 a nov/2027 tem 1º semestre
            let virada = Date::new(limite.year(), 7, 1).unwrap_or(limite);
            fase(
                "1º semestre",
                inicio,
                virada.saturating_sub(1.day()).min(fim_do_conteudo),
                TipoFase::Conteudo,
            );
            fase(
                "2º semestre",
                virada.max(inicio),
                fim_do_conteudo,
                TipoFase::Conteudo,
            );
        }
        Modelo::DoZero => fase("Conteúdo", inicio, fim_do_conteudo, TipoFase::Conteudo),
    }
    if let Some(dia) = reta_inicio {
        fase("Reta final", dia, limite, TipoFase::SoSimulados);
    }
    saida
}

/// As seis matérias do modelo ENEM, em ordem (ids 1 a 6 numa lista de matérias nova): nome,
/// ícone Phosphor e o token de cor do tema (decisão D3).
#[must_use]
pub fn materias_enem() -> Vec<Materia> {
    [
        ("Matemática", "sigma", "materia/mat"),
        ("Física", "atom", "materia/fis"),
        ("Química", "flask", "materia/qui"),
        ("Biologia", "dna", "materia/bio"),
        ("Linguagens", "book-open-text", "materia/lin"),
        ("Humanas", "globe", "materia/hum"),
    ]
    .into_iter()
    .map(|(nome, icone, cor)| Materia {
        nome: nome.into(),
        icone: icone.into(),
        cor: cor.into(),
        apagada: None,
    })
    .collect()
}

/// A grade do ENEM da tela "Assistente — 4 Dia": uma linha por bloco (Manhã, Tarde, Noite),
/// uma coluna por dia de segunda a sábado. 1 a 6 = Matemática, Física, Química, Biologia,
/// Linguagens, Humanas (a posição em `materias`); R = revisão; S = simulado; . = livre.
const GRADE_ENEM: [&str; 3] = ["11111S", "23R46S", "54235."];

/// A i-ésima matéria do ENEM é `materias[i]`; desmarcada (`None`) ou fora da lista, a célula
/// fica livre.
fn celula_enem(dia: Weekday, bloco: usize, materias: &[Option<MateriaId>]) -> Conteudo {
    let letra = usize::try_from(dia.to_monday_one_offset() - 1)
        .ok()
        .and_then(|coluna| GRADE_ENEM.get(bloco)?.chars().nth(coluna))
        .unwrap_or('.');
    match letra {
        'R' => Conteudo::Revisao,
        'S' => Conteudo::Simulado,
        n => n
            .to_digit(10)
            .and_then(|n| {
                materias
                    .get(usize::try_from(n).ok()?.checked_sub(1)?)
                    .copied()
                    .flatten()
            })
            .map_or(Conteudo::Livre, Conteudo::Materia),
    }
}

/// A grade semanal automática: uma célula para cada dia de `dias` e bloco de `0..blocos`.
///
/// `materias` tem uma posição por matéria do modelo, na ordem de `materias_enem()`:
/// `Some(id)` é marcada, com o id que ela terá, e `None`, desmarcada.
///
/// ENEM: a da tela (veja `GRADE_ENEM`); as células de matéria desmarcada (ou além do fim da
/// lista) e as de bloco ou dia que a tela não tem viram `Livre`. Do zero: os `None` são
/// ignorados; as matérias marcadas se revezam nos blocos, dia a dia, cada uma ganha ao menos
/// um por semana (se couber), e com 10 blocos ou mais na semana o último vira `Revisao`.
#[must_use]
pub fn grade(
    modelo: Modelo,
    materias: &[Option<MateriaId>],
    blocos: usize,
    dias: &[Weekday],
) -> Vec<Celula> {
    let posicoes = dias
        .iter()
        .flat_map(|dia| (0..blocos).map(move |bloco| (*dia, bloco)))
        .filter_map(|(dia, bloco)| Some((dia, u8::try_from(bloco).ok()?, bloco)));
    match modelo {
        Modelo::Enem => posicoes
            .map(|(dia_semana, bloco, indice)| Celula {
                dia_semana,
                bloco,
                conteudo: celula_enem(dia_semana, indice, materias),
            })
            .collect(),
        Modelo::DoZero => {
            let materias: Vec<MateriaId> = materias.iter().flatten().copied().collect();
            let total = dias.len() * blocos;
            // a revisão só entra se sobrar bloco para cada matéria
            let com_revisao = total >= 10 && total > materias.len();
            posicoes
                .enumerate()
                .map(|(n, (dia_semana, bloco, _))| Celula {
                    dia_semana,
                    bloco,
                    conteudo: if materias.is_empty() {
                        Conteudo::Livre
                    } else if com_revisao && n + 1 == total {
                        Conteudo::Revisao
                    } else {
                        Conteudo::Materia(materias[n % materias.len()])
                    },
                })
                .collect()
        }
    }
}
