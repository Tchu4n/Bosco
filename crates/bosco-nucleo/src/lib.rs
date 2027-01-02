pub mod banco;
pub mod configuracao;
pub mod datas;
pub mod dia_livre;
pub mod exemplo;
pub mod fila;
pub mod historico;
pub mod horarios;
pub mod lembretes;
pub mod mes;
pub mod modelo;
pub mod modelos;
pub mod motor;
pub mod ontem;
pub mod operacoes;
pub mod rascunho;
pub mod revisao;
pub mod rotina;
pub mod semana;
pub mod simulados;
pub mod tabelas;

/// Versão do núcleo, a do `Cargo.toml`.
#[must_use]
pub fn versao() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn versao_nao_vazia() {
        assert_ne!(versao(), "");
    }
}
