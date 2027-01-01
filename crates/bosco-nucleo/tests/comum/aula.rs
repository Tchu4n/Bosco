//! O que a versão 9 do banco soma a um plano que não tinha categoria: a "Aula".

use bosco_nucleo::modelo::{Categoria, CategoriaId, Plano};

/// O plano como sai da migração ou da importação.
pub fn com_aula(mut plano: Plano) -> Plano {
    let aula = Categoria {
        nome: "Aula".into(),
        icone: "book-open".into(),
    };
    plano.categorias = [(CategoriaId(1), aula)].into();
    plano
}
