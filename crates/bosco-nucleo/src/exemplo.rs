//! O plano de exemplo da tela Hoje (`docs/design/telas/Hoje.png`), a única fonte destes dados:
//! o app o grava no banco vazio, e `app/src/telas/semente.json` é gerado daqui.

use jiff::civil::{Weekday, date, time};

use crate::modelo::{
    Assunto, AssuntoId, Bloco, Celula, Conteudo, Fase, Materia, MateriaId, TipoAssunto, TipoFase,
};
use crate::operacoes::Operacao;

const MATEMATICA: MateriaId = MateriaId(1);
const FISICA: MateriaId = MateriaId(2);
const BIOLOGIA: MateriaId = MateriaId(3);

const DIAS: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

/// Os blocos padrão do modelo: Manhã 06:00–10:50, Tarde 14:00–18:00, Noite 19:00–21:00.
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

/// Os dias de estudo padrão do modelo: segunda a sábado.
#[must_use]
pub fn dias_padrao() -> Vec<Weekday> {
    DIAS[..6].to_vec()
}

/// As operações do plano de exemplo: 3 matérias, uma por bloco (Manhã, Tarde, Noite) em todos
/// os dias, numa fase de Conteúdo de 34 semanas. A fila de Física fica vazia, para o primeiro
/// assunto que a IA criar cair no bloco da Tarde de hoje.
#[must_use]
pub fn operacoes() -> Vec<Operacao> {
    let grade = DIAS
        .iter()
        .flat_map(|dia| {
            [MATEMATICA, FISICA, BIOLOGIA]
                .into_iter()
                .zip(0..)
                .map(|(m, bloco)| Celula {
                    dia_semana: *dia,
                    bloco,
                    conteudo: Conteudo::Materia(m),
                })
        })
        .collect();
    let mut ops = vec![Operacao::DefinirPlano {
        nome: "Plano de exemplo".into(),
        inicio: date(2026, 12, 14),
        limite: date(2027, 8, 8),
        fases: vec![Fase {
            inicio: date(2026, 12, 14),
            fim: date(2027, 8, 8),
            tipo: TipoFase::Conteudo,
            grade: Some(grade),
        }],
        blocos: blocos_padrao(),
        dias_ativos: dias_padrao(),
        tempo_livre_minutos_semana: 0,
    }];
    for (id, nome, icone, cor) in [
        (MATEMATICA, "Matemática", "sigma", "materia/mat"),
        (FISICA, "Física", "atom", "materia/fis"),
        (BIOLOGIA, "Biologia", "dna", "materia/bio"),
    ] {
        ops.push(Operacao::CriarMateria(
            id,
            Materia {
                nome: nome.into(),
                icone: icone.into(),
                cor: cor.into(),
            },
        ));
    }
    let assuntos = [
        (MATEMATICA, "Razão e proporção — aulas 1 a 4"),
        (MATEMATICA, "Razão e proporção — 15 questões"),
        (MATEMATICA, "Cálculo mental"),
        (MATEMATICA, "Treinamento ENEM — lista 3"),
        (BIOLOGIA, "Membrana celular — função"),
    ];
    for ((materia, nome), id) in assuntos.into_iter().zip(1..) {
        ops.push(Operacao::CriarAssunto(Assunto {
            id: AssuntoId(id),
            materia,
            nome: nome.into(),
            blocos: 1,
            adiamentos: 0,
            tipo: TipoAssunto::Aula,
        }));
    }
    ops
}
