//! Toda mudança no plano é uma operação com inversa (`docs/sistema/operacoes-desfazer-ia.md`).

use serde::{Deserialize, Serialize};

use crate::banco::Erro;
use crate::modelo::{Assunto, AssuntoId, Estado, Tarefa};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operacao {
    CriarAssunto(Assunto),
    RemoverAssunto(AssuntoId),
    MarcarFeita(Tarefa),
    /// A inversa de `MarcarFeita`.
    DesmarcarFeita(Tarefa),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Autor {
    Pessoa,
    IaMcp,
}

/// Um passo do histórico: desfeito e refeito de uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lote {
    /// Ignorado na entrada: `Banco::aplicar` dá o próximo número e o devolve.
    pub id: u64,
    pub autor: Autor,
    pub operacoes: Vec<Operacao>,
}

impl Operacao {
    /// A operação que, aplicada depois desta, volta a `antes`. Se esta for recusada por
    /// `aplicar`, a inversa não é usada (o lote inteiro é recusado).
    #[must_use]
    pub fn inversa(&self, antes: &Estado) -> Operacao {
        match self {
            Operacao::CriarAssunto(a) => Operacao::RemoverAssunto(a.id),
            Operacao::RemoverAssunto(id) => antes
                .filas
                .values()
                .flatten()
                .find(|a| a.id == *id)
                .map_or_else(|| self.clone(), |a| Operacao::CriarAssunto(a.clone())),
            Operacao::MarcarFeita(t) => Operacao::DesmarcarFeita(*t),
            Operacao::DesmarcarFeita(t) => Operacao::MarcarFeita(*t),
        }
    }

    /// Aplica no estado, ou recusa sem mudar nada.
    ///
    /// Filas e feitas ficam em ordem (de id e de tarefa), e é a ordem que devolve um item
    /// removido ao lugar certo ao desfazer.
    /// shortcut: a fila em ordem de id não deixa reordenar; quando existir `MoverAssunto`,
    /// `CriarAssunto` precisa levar a posição.
    ///
    /// # Errors
    /// Assunto repetido ou inexistente; tarefa já feita ou não feita.
    pub fn aplicar(&self, estado: &mut Estado) -> Result<(), Erro> {
        match self {
            Operacao::CriarAssunto(a) => {
                if estado.filas.values().flatten().any(|b| b.id == a.id) {
                    return Err(Erro::AssuntoJaExiste(a.id));
                }
                let fila = estado.filas.entry(a.materia).or_default();
                let i = fila.partition_point(|b| b.id < a.id);
                fila.insert(i, a.clone());
            }
            Operacao::RemoverAssunto(id) => {
                let materia = estado
                    .filas
                    .iter_mut()
                    .find_map(|(m, fila)| {
                        let i = fila.iter().position(|a| a.id == *id)?;
                        fila.remove(i);
                        Some((*m, fila.is_empty()))
                    })
                    .ok_or(Erro::AssuntoInexistente(*id))?;
                // fila vazia sai do mapa, senão desfazer não volta ao estado de antes
                if let (m, true) = materia {
                    estado.filas.remove(&m);
                }
            }
            Operacao::MarcarFeita(t) => {
                let i = estado.feitas.partition_point(|f| f < t);
                if estado.feitas.get(i) == Some(t) {
                    return Err(Erro::TarefaJaFeita(*t));
                }
                estado.feitas.insert(i, *t);
            }
            Operacao::DesmarcarFeita(t) => {
                let i = estado
                    .feitas
                    .iter()
                    .position(|f| f == t)
                    .ok_or(Erro::TarefaNaoFeita(*t))?;
                estado.feitas.remove(i);
            }
        }
        Ok(())
    }
}
