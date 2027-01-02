//! Categorias e registros de simulado inventados. A área `n` se chama "Área n".

use bosco_nucleo::modelo::{
    Acerto, Area, CategoriaDeSimulado, CategoriaDeSimuladoId, Formato, Simulado,
};
use jiff::civil::date;

pub fn area(id: u8) -> Area {
    Area {
        id,
        nome: format!("Área {id}"),
        cor: "materia/lin".into(),
        questoes: 45,
    }
}

pub fn com_areas(nome: &str, areas: &[u8]) -> CategoriaDeSimulado {
    CategoriaDeSimulado {
        nome: nome.into(),
        formato: Formato::Areas(areas.iter().map(|id| area(*id)).collect()),
        apagada: None,
    }
}

pub fn inteira(nome: &str, meta: Option<u16>) -> CategoriaDeSimulado {
    CategoriaDeSimulado {
        nome: nome.into(),
        formato: Formato::Inteira { questoes: 15, meta },
        apagada: None,
    }
}

/// Um registro da categoria 1, com (área, certas, questões).
pub fn simulado(prova: &str, acertos: &[(u8, u16, u16)]) -> Simulado {
    Simulado {
        categoria: CategoriaDeSimuladoId(1),
        prova: prova.into(),
        data: date(2027, 1, 2),
        minutos: None,
        acertos: acertos
            .iter()
            .map(|&(area, certas, questoes)| Acerto {
                area,
                certas,
                questoes,
            })
            .collect(),
        apagado: None,
    }
}
