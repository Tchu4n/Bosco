//! O plano de exemplo da tela Hoje (`docs/design/telas/Hoje.png`), a única fonte destes dados:
//! o app o grava no banco vazio, e `app/src/telas/semente.json` é gerado daqui.

use jiff::civil::{Weekday, date};

use crate::modelo::{
    Assunto, AssuntoId, Celula, Conteudo, Fase, Materia, MateriaId, TipoAssunto, TipoFase,
};
use crate::modelos;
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
            nome: String::new(),
            inicio: date(2026, 12, 14),
            fim: date(2027, 8, 8),
            tipo: TipoFase::Conteudo,
            grade: Some(grade),
        }],
        blocos: modelos::blocos_padrao(),
        dias_ativos: modelos::dias_padrao(),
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
                apagada: None,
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
        ops.push(Operacao::InserirAssunto {
            assunto: Assunto {
                id: AssuntoId(id),
                materia,
                nome: nome.into(),
                blocos: 1,
                adiamentos: 0,
                tipo: TipoAssunto::Aula,
            },
            antes_de: None,
        });
    }
    ops
}
