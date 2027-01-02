//! Os padrões do modelo: blocos e dias de estudo que um plano novo (ou um JSON do Plano 1, que
//! não os tinha) recebe, as matérias, as datas, as fases e a grade dos modelos ENEM e do zero
//! (`docs/specs/2026-12-13-assistente-configuracao-design.md`).

use std::collections::BTreeMap;

use jiff::ToSpan;
use jiff::civil::{Date, Weekday, time};
use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{
    Area, Bloco, Categoria, CategoriaDeSimulado, Celula, Conteudo, Fase, Formato, Materia,
    MateriaId, TipoFase,
};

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

/// O que a grade do ENEM faz quando um período (manhã, tarde ou noite) tem mais de um bloco.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum UsoDoPeriodo {
    /// Matérias diferentes no mesmo período.
    #[default]
    Variado,
    /// Uma matéria só em cada período.
    UmaMateria,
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

/// O `bloco` em `partes` iguais em minutos inteiros, com os nomes "<nome> 1", "<nome> 2"... (sem
/// nome, "1", "2"...); a última fica com a sobra.
///
/// # Errors
/// `BlocoInvalido` se `partes` é 0 ou 1, ou se não cabe um minuto em cada parte (o que inclui fim
/// antes ou igual ao início).
pub fn dividir_bloco(bloco: &Bloco, partes: u8) -> Result<Vec<Bloco>, Erro> {
    let total = bloco.inicio.duration_until(bloco.fim).as_secs() / 60;
    if partes < 2 || total < i64::from(partes) {
        return Err(Erro::BlocoInvalido);
    }
    let minutos = total / i64::from(partes);
    let corte = |n: u8| {
        bloco
            .inicio
            .saturating_add((i64::from(n) * minutos).minutes())
    };
    Ok((0..partes)
        .map(|n| Bloco {
            nome: format!("{} {}", bloco.nome, n + 1).trim_start().to_owned(),
            inicio: corte(n),
            fim: if n + 1 == partes {
                bloco.fim
            } else {
                corte(n + 1)
            },
        })
        .collect())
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

/// Os ícones de uma categoria de lembrete, na ordem da janela "Nova categoria" (nomes do Phosphor).
pub const ICONES_DE_CATEGORIA: [&str; 8] = [
    "pencil-simple",
    "book-open",
    "arrows-clockwise",
    "pen-nib",
    "file-text",
    "star",
    "bell",
    "flag",
];

/// As categorias de lembrete com que o plano começa: "Aula" e, no ENEM, também "Anki" e "Isolada".
#[must_use]
pub fn categorias(modelo: Modelo) -> Vec<Categoria> {
    let todas = [
        ("Aula", "book-open"),
        ("Anki", "star"),
        ("Isolada", "pen-nib"),
    ];
    let quantas = match modelo {
        Modelo::Enem => todas.len(),
        Modelo::DoZero => 1,
    };
    todas[..quantas]
        .iter()
        .map(|(nome, icone)| Categoria {
            nome: (*nome).into(),
            icone: (*icone).into(),
        })
        .collect()
}

/// As categorias de simulado prontas, no plano do modelo ENEM e em "Usar as do ENEM".
#[must_use]
pub fn categorias_de_simulado() -> Vec<CategoriaDeSimulado> {
    let areas = |areas: &[(&str, &str)], questoes| {
        let areas = (1..).zip(areas).map(|(id, (nome, cor))| Area {
            id,
            nome: (*nome).into(),
            cor: (*cor).into(),
            questoes,
        });
        Formato::Areas(areas.collect())
    };
    let do_enem = [
        ("Linguagens", "materia/lin"),
        ("Humanas", "materia/hum"),
        ("Natureza", "materia/nat"),
        ("Matemática", "materia/mat"),
    ];
    let treino = Formato::Inteira {
        questoes: 15,
        meta: Some(40),
    };
    [
        ("ENEM", areas(&do_enem, 45)),
        ("Treinamento ENEM", treino),
        ("ENCCEJA · Fatec · UERJ", areas(&do_enem[3..], 30)),
    ]
    .into_iter()
    .map(|(nome, formato)| CategoriaDeSimulado {
        nome: nome.into(),
        formato,
        apagada: None,
    })
    .collect()
}

/// O período em que um bloco começa: Manhã antes das 12:00, Tarde antes das 18:00, Noite depois.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Periodo {
    Manha,
    Tarde,
    Noite,
}

fn periodo(bloco: &Bloco) -> Periodo {
    match bloco.inicio.hour() {
        ..12 => Periodo::Manha,
        12..18 => Periodo::Tarde,
        _ => Periodo::Noite,
    }
}

/// As letras da grade do ENEM por dia ISO e bloco. 1 a 6 = Matemática, Física, Química, Biologia,
/// Linguagens, Humanas (a posição em `materias`); R = revisão; S = simulado; o que falta é livre.
type Letras = BTreeMap<(i8, usize), char>;

fn letras_enem(blocos: &[Bloco], dias: &[Weekday], uso: UsoDoPeriodo) -> Letras {
    let periodos: Vec<Periodo> = blocos.iter().map(periodo).collect();
    let um_por_periodo = [Periodo::Manha, Periodo::Tarde, Periodo::Noite]
        .iter()
        .all(|p| periodos.contains(p));
    // as matérias se repartem só entre os dias úteis marcados
    let uteis: Vec<i8> = (1..=5)
        .filter(|util| dias.iter().any(|dia| dia.to_monday_one_offset() == *util))
        .collect();
    // uma palavra por dia útil, na ordem; com menos dias, as últimas ficam de fora
    let fixa = match periodos.len() {
        1 => Some(["1", "1", "1", "1", "1"]),
        // Matemática não depende de haver manhã: quem só estuda à tarde e à noite também a tem
        2 => Some(["13", "12", "56", "14", "1R"]),
        // a da tela "Assistente — 4 Dia", com as trocas que dão um bloco a Humanas (D1 do plano 10)
        3 if um_por_periodo && uteis.len() == 5 => Some(["125", "134", "162", "143", "15R"]),
        _ => None,
    };
    let mut letras = fixa.map_or_else(
        || letras_divididas(&periodos, &uteis, uso),
        |semana| {
            uteis
                .iter()
                .zip(semana)
                .flat_map(|(dia, letras)| {
                    (0..)
                        .zip(letras.chars())
                        .map(move |(bloco, l)| ((*dia, bloco), l))
                })
                .collect()
        },
    );
    // sábado: simulado de manhã e à tarde
    letras.extend(
        (0..)
            .zip(&periodos)
            .filter(|(_, p)| **p != Periodo::Noite)
            .map(|(bloco, _)| ((6, bloco), 'S')),
    );
    letras
}

/// Os dias úteis marcados (`uteis`) quando nenhuma grade fixa serve: três ou mais blocos, com algum
/// período de mais de um ou algum dia útil desmarcado (D1 do plano 10). O primeiro faz o papel da
/// segunda, o último, o da sexta, e os do meio, o dos outros; um dia só faz o da sexta.
fn letras_divididas(periodos: &[Periodo], uteis: &[i8], uso: UsoDoPeriodo) -> Letras {
    let mut letras = Letras::new();
    let Some((ultimo_dia, outros_dias)) = uteis.split_last() else {
        return letras;
    };
    let da_manha: Vec<usize> = (0..)
        .zip(periodos)
        .filter(|(_, p)| **p == Periodo::Manha)
        .map(|(bloco, _)| bloco)
        .collect();
    let ultimo_bloco = periodos.len().saturating_sub(1);
    // Linguagens: um bloco no primeiro dia, o segundo da manhã ou, sem ele, o último do dia
    let de_linguagens = da_manha.get(1).copied().unwrap_or(ultimo_bloco);
    // Matemática: a manhã toda. Sem manhã, ou só com ela (senão nada sobraria para as outras), o
    // primeiro bloco do dia
    let de_matematica = if da_manha.is_empty() || da_manha.len() == periodos.len() {
        vec![0]
    } else {
        da_manha
    };

    for dia in uteis {
        letras.extend(de_matematica.iter().map(|bloco| ((*dia, *bloco), '1')));
    }
    if let Some(primeiro_dia) = outros_dias.first() {
        letras.insert((*primeiro_dia, de_linguagens), '5');
    }

    // até o penúltimo dia, as outras quatro: primeiro todas as tardes da semana, depois as noites
    // (a manhã só entra se o dia não tiver mais nada)
    let mut partilha = PARTILHA;
    for periodo in [Periodo::Manha, Periodo::Tarde, Periodo::Noite] {
        for dia in outros_dias {
            let vagas: Vec<usize> = (0..)
                .zip(periodos)
                .filter(|(bloco, p)| **p == periodo && !letras.contains_key(&(*dia, *bloco)))
                .map(|(bloco, _)| bloco)
                .collect();
            let por_materia = match uso {
                UsoDoPeriodo::Variado => 1,
                UsoDoPeriodo::UmaMateria => vagas.len().max(1),
            };
            let mut usadas = Vec::new();
            for juntos in vagas.chunks(por_materia) {
                let letra = proxima_da_partilha(&mut partilha, juntos.len(), &mut usadas);
                letras.extend(
                    juntos
                        .iter()
                        .filter_map(|bloco| Some(((*dia, *bloco), letra?))),
                );
            }
        }
    }

    // o último dia: Revisão, as matérias que ainda não apareceram, e o resto alterna Humanas e
    // Linguagens. O tempo livre sai do fim da semana, e assim não tira o único bloco de uma matéria
    // quando há dias para todas
    let vagas: Vec<usize> = (0..periodos.len())
        .filter(|bloco| !letras.contains_key(&(*ultimo_dia, *bloco)))
        .collect();
    let faltam: Vec<char> = ['3', '2', '6', '4', '5']
        .into_iter()
        .filter(|materia| !letras.values().any(|letra| letra == materia))
        .collect();
    // com uma vaga só, a matéria que falta vale mais que a Revisão
    let revisao = (vagas.len() > 1 || faltam.is_empty()).then_some('R');
    let do_ultimo_dia = revisao
        .into_iter()
        .chain(faltam)
        .chain(['6', '5'].into_iter().cycle());
    letras.extend(
        vagas
            .into_iter()
            .zip(do_ultimo_dia)
            .map(|(bloco, letra)| ((*ultimo_dia, bloco), letra)),
    );
    letras
}

/// Quanto cabe a cada matéria que divide a semana com Matemática e Linguagens: a letra, o peso e
/// os blocos já dados. No empate, ganha a que vem antes.
const PARTILHA: [(char, usize, usize); 4] = [('2', 4, 0), ('3', 5, 0), ('4', 3, 0), ('6', 4, 0)];

/// Dá `blocos` à matéria mais longe da sua parte, fora as `usadas` no período; quando as quatro já
/// foram usadas, todas voltam a valer.
fn proxima_da_partilha(
    partilha: &mut [(char, usize, usize)],
    blocos: usize,
    usadas: &mut Vec<char>,
) -> Option<char> {
    if usadas.len() == partilha.len() {
        usadas.clear();
    }
    let pesos: usize = partilha.iter().map(|(_, peso, _)| peso).sum();
    let total = blocos + partilha.iter().map(|(_, _, dados)| dados).sum::<usize>();
    let (letra, _, dados) = partilha
        .iter_mut()
        .filter(|(letra, _, _)| !usadas.contains(letra))
        // a ordem de `dados / total - peso / pesos`, sem fração nem número negativo
        .min_by_key(|(_, peso, dados)| pesos * *dados + (pesos - *peso) * total)?;
    *dados += blocos;
    usadas.push(*letra);
    Some(*letra)
}

/// A i-ésima matéria do ENEM é `materias[i]`; desmarcada (`None`) ou fora da lista, a célula
/// fica livre.
fn conteudo_enem(letra: Option<&char>, materias: &[Option<MateriaId>]) -> Conteudo {
    match letra {
        Some('R') => Conteudo::Revisao,
        Some('S') => Conteudo::Simulado,
        outra => outra
            .and_then(|n| {
                let posicao = usize::try_from(n.to_digit(10)?).ok()?.checked_sub(1)?;
                materias.get(posicao).copied().flatten()
            })
            .map_or(Conteudo::Livre, Conteudo::Materia),
    }
}

/// A grade semanal automática: uma célula para cada dia de `dias` e cada um dos `blocos`.
///
/// `materias` tem uma posição por matéria do modelo, na ordem de `materias_enem()`:
/// `Some(id)` é marcada, com o id que ela terá, e `None`, desmarcada.
///
/// ENEM: segue o período de cada bloco e o `uso` (veja `letras_enem` e
/// `letras_divididas`); as células de matéria desmarcada (ou além do fim da lista), a
/// noite de sábado e o domingo ficam `Livre`. Do zero: o `uso` não conta e os `None` são ignorados;
/// as matérias marcadas se revezam nos blocos, dia a dia, cada uma ganha ao menos
/// um por semana (se couber), e com 10 blocos ou mais na semana o último vira `Revisao`.
#[must_use]
pub fn grade(
    modelo: Modelo,
    materias: &[Option<MateriaId>],
    blocos: &[Bloco],
    dias: &[Weekday],
    uso: UsoDoPeriodo,
) -> Vec<Celula> {
    let posicoes = dias
        .iter()
        .flat_map(|dia| (0..blocos.len()).map(move |bloco| (*dia, bloco)))
        .filter_map(|(dia, bloco)| Some((dia, u8::try_from(bloco).ok()?, bloco)));
    match modelo {
        Modelo::Enem => {
            let letras = letras_enem(blocos, dias, uso);
            posicoes
                .map(|(dia_semana, bloco, indice)| Celula {
                    dia_semana,
                    bloco,
                    conteudo: conteudo_enem(
                        letras.get(&(dia_semana.to_monday_one_offset(), indice)),
                        materias,
                    ),
                })
                .collect()
        }
        Modelo::DoZero => {
            let materias: Vec<MateriaId> = materias.iter().flatten().copied().collect();
            let total = dias.len() * blocos.len();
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
